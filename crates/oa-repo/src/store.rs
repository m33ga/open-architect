//! The SQLite project file repository (FR-REPO-023, decision D-03).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior};

use oa_model::{Guid, Package};

use crate::api::{ModelWrite, Repository};
use crate::changes::{ChangeSet, ModelChange, describe, read_sequence, replay, write_sequence};
use crate::error::{Error, Result};
use crate::read::HasConn;
use crate::rows;
use crate::sql::{now, q};
use crate::write::Writer;

/// The project schema: EA schema release 1558 as found in `.qea` files.
pub const SCHEMA_SQL: &str = include_str!("../schema/qea-1558.sql");
/// Seed rows an EA-created empty project holds (small reference tables).
pub const SEED_SQL: &str = include_str!("../schema/seed.sql");
/// Open Architect's own minimal reference data (types and stereotypes).
pub const OA_SEED_SQL: &str = include_str!("../schema/oa-seed.sql");

/// `usys_system` property marking files created by Open Architect. Files
/// without it get a backup copy before the first write (NFR-027).
pub const CREATED_BY_KEY: &str = "OA_CreatedBy";

/// How to open a project file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    /// Read only; never writes and takes no lasting lock.
    ReadOnly,
    /// Read and write. A `.qea` file is held with an exclusive lock for the
    /// whole session (single user, FR-REPO-026); a `.qeax` file is shared
    /// with other clients (FR-REPO-024).
    ReadWrite,
}

/// A project stored in a SQLite file with the EA repository schema.
#[derive(Debug)]
pub struct SqliteRepository {
    conn: Connection,
    path: PathBuf,
    read_only: bool,
    created_by_oa: bool,
    backup: Option<PathBuf>,
}

impl HasConn for SqliteRepository {
    fn conn(&self) -> &Connection {
        &self.conn
    }
}

fn locked_or(error: rusqlite::Error, path: &Path) -> Error {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Error::Locked(path.to_owned()),
        _ => Error::Sqlite(error),
    }
}

fn is_shared(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("qeax"))
}

/// Connection settings that do not change the file: a page cache of
/// 64 MB, so that large models (a package of 50,000 elements and its
/// fifteen indexes) are read and written from memory instead of the disk,
/// and room for every statement the projection of a diagram prepares.
fn tune(conn: &Connection) -> Result<()> {
    conn.pragma_update(None, "cache_size", -65_536)?;
    conn.set_prepared_statement_cache_capacity(256);
    Ok(())
}

/// Builds the schema and seed rows of a new project on `conn`.
fn initialise(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "PRAGMA page_size = 4096; PRAGMA encoding = 'UTF-8'; PRAGMA auto_vacuum = NONE; \
         PRAGMA journal_mode = DELETE;",
    )?;
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    tx.execute_batch(SCHEMA_SQL)?;
    tx.execute_batch(SEED_SQL)?;
    tx.execute_batch(OA_SEED_SQL)?;
    let mut root = Package::new("Model", None);
    root.position = Some(0);
    let stamp = now(&tx)?;
    root.created.clone_from(&stamp);
    root.modified.clone_from(&stamp);
    let mut columns = rows::package_columns(&root);
    columns.insert(0, ("Package_ID", rusqlite::types::Value::Integer(1)));
    let names: Vec<String> = columns.iter().map(|(n, _)| q(n)).collect();
    let marks: Vec<&str> = columns.iter().map(|_| "?").collect();
    tx.execute(
        &format!(
            "INSERT INTO t_package ({}) VALUES ({})",
            names.join(", "),
            marks.join(", ")
        ),
        rusqlite::params_from_iter(columns.iter().map(|(_, v)| v)),
    )?;
    tx.execute(
        "INSERT INTO usys_system (Property, Value) VALUES ('ProjectGUID', ?1), (?2, ?3)",
        [
            Guid::new_random().to_string(),
            CREATED_BY_KEY.to_owned(),
            format!("Open Architect {}", env!("CARGO_PKG_VERSION")),
        ],
    )?;
    tx.commit()?;
    Ok(())
}

impl SqliteRepository {
    /// Creates a new project file with the full schema, the seed rows and
    /// one root package named `Model` (FR-REPO-001, FR-REPO-002), and opens
    /// it for writing.
    ///
    /// # Errors
    ///
    /// Fails when the file exists or cannot be written.
    pub fn create(path: &Path) -> Result<Self> {
        if path.exists() {
            return Err(Error::AlreadyExists(path.to_owned()));
        }
        {
            let conn = Connection::open(path)?;
            tune(&conn)?;
            initialise(&conn)?;
        }
        Self::open(path, OpenMode::ReadWrite)
    }

    /// A new project held in memory, for tests and scratch work.
    ///
    /// # Errors
    ///
    /// Fails when SQLite cannot build the schema.
    pub fn create_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        initialise(&conn)?;
        Ok(Self {
            conn,
            path: PathBuf::from(":memory:"),
            read_only: false,
            created_by_oa: true,
            backup: None,
        })
    }

    /// Opens an existing project file.
    ///
    /// Opening never writes to the file. In read and write mode the file
    /// is locked as described for [`OpenMode::ReadWrite`].
    ///
    /// # Errors
    ///
    /// Fails when the file is missing, is not an EA repository, or is in use.
    pub fn open(path: &Path, mode: OpenMode) -> Result<Self> {
        if !path.is_file() {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{} does not exist", path.display()),
            )));
        }
        let read_only = mode == OpenMode::ReadOnly;
        let flags = if read_only {
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
        };
        let conn = Connection::open_with_flags(path, flags)?;
        if read_only || is_shared(path) {
            conn.busy_timeout(std::time::Duration::from_secs(5))?;
        } else {
            conn.busy_timeout(std::time::Duration::ZERO)?;
            conn.pragma_update(None, "locking_mode", "EXCLUSIVE")
                .map_err(|e| locked_or(e, path))?;
            conn.execute_batch("BEGIN EXCLUSIVE; COMMIT;")
                .map_err(|e| locked_or(e, path))?;
        }
        let core: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' \
                 AND name IN ('t_package', 't_object')",
                [],
                |r| r.get(0),
            )
            .map_err(|e| match e.sqlite_error_code() {
                Some(ErrorCode::NotADatabase) => Error::NotARepository(path.to_owned()),
                _ => locked_or(e, path),
            })?;
        if core != 2 {
            return Err(Error::NotARepository(path.to_owned()));
        }
        // After the lock: a file in use reports `Locked`, not a failed
        // setting.
        tune(&conn)?;
        let created_by_oa = conn
            .query_row(
                "SELECT COUNT(*) FROM usys_system WHERE Property = ?1",
                [CREATED_BY_KEY],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            > 0;
        Ok(Self {
            conn,
            path: path.to_owned(),
            read_only,
            created_by_oa,
            backup: None,
        })
    }

    /// The underlying connection, for read only inspection.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Copies the file before the first write when Open Architect did not
    /// create it (NFR-027).
    fn ensure_backup(&mut self) -> Result<()> {
        if self.read_only {
            return Err(Error::ReadOnly);
        }
        if self.created_by_oa || self.backup.is_some() || !self.path.is_file() {
            return Ok(());
        }
        let stamp: String = self.conn.query_row(
            "SELECT strftime('%Y%m%d-%H%M%S', 'now', 'localtime')",
            [],
            |r| r.get(0),
        )?;
        let stem = self
            .path
            .file_stem()
            .map_or_else(|| "project".into(), |s| s.to_string_lossy().into_owned());
        let extension = self
            .path
            .extension()
            .map_or_else(|| "qea".into(), |s| s.to_string_lossy().into_owned());
        let directory = self.path.parent().unwrap_or_else(|| Path::new("."));
        let mut target = directory.join(format!("{stem}.oa-backup-{stamp}.{extension}"));
        let mut n = 1;
        while target.exists() {
            target = directory.join(format!("{stem}.oa-backup-{stamp}-{n}.{extension}"));
            n += 1;
        }
        if std::fs::copy(&self.path, &target).is_err() {
            // Large files can have their lock byte range read blocked while
            // locked; SQLite can still write a consistent copy.
            self.conn
                .execute("VACUUM INTO ?1", [target.to_string_lossy().into_owned()])?;
        }
        self.backup = Some(target);
        Ok(())
    }
}

impl Repository for SqliteRepository {
    fn location(&self) -> &Path {
        &self.path
    }

    fn is_read_only(&self) -> bool {
        self.read_only
    }

    fn backup_path(&self) -> Option<&Path> {
        self.backup.as_deref()
    }

    fn transact(
        &mut self,
        work: &mut dyn FnMut(&mut dyn ModelWrite) -> Result<()>,
    ) -> Result<ChangeSet> {
        self.ensure_backup()?;
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)
            .map_err(|e| locked_or(e, &self.path))?;
        let sequence_before = read_sequence(&tx)?;
        let mut writer = Writer::new(&tx)?;
        work(&mut writer)?;
        let rows = writer.into_journal();
        let sequence_after = read_sequence(&tx)?;
        let changes = describe(&tx, &rows)?;
        tx.commit().map_err(|e| locked_or(e, &self.path))?;
        Ok(ChangeSet {
            rows,
            sequence_before,
            sequence_after,
            changes,
        })
    }

    fn apply(&mut self, changes: &ChangeSet, reverse: bool) -> Result<Vec<ModelChange>> {
        self.ensure_backup()?;
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)
            .map_err(|e| locked_or(e, &self.path))?;
        replay(&tx, &changes.rows, reverse)?;
        write_sequence(
            &tx,
            if reverse {
                &changes.sequence_before
            } else {
                &changes.sequence_after
            },
        )?;
        tx.commit().map_err(|e| locked_or(e, &self.path))?;
        Ok(if reverse {
            changes.reverse_changes()
        } else {
            changes.changes.clone()
        })
    }
}
