//! Project file creation, schema fidelity, opening, locking and backups.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

mod common;

use oa_model::{Element, ElementType};
use oa_repo::{Error, ModelRead, OpenMode, Repository, SqliteRepository};
use rusqlite::Connection;

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// FR-REPO-141, FR-REPO-023: the created schema equals the research DDL,
/// table by table, column by column and index by index.
#[test]
fn fr_repo_023_created_schema_matches_the_research_ddl() {
    let dir = temp();
    let ours = dir.path().join("ours.qea");
    drop(SqliteRepository::create(&ours).unwrap());
    let reference = dir.path().join("reference.qea");
    let sql = std::fs::read_to_string(common::research_sql()).unwrap();
    Connection::open(&reference)
        .unwrap()
        .execute_batch(&sql)
        .unwrap();

    let a = common::signature(&Connection::open(&ours).unwrap());
    let b = common::signature(&Connection::open(&reference).unwrap());
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x, y);
    }
    let tables: std::collections::BTreeSet<&str> =
        a.iter().filter_map(|l| l.split('|').next()).collect();
    assert_eq!(tables.len(), 100, "99 EA tables plus sqlite_sequence");
    assert_eq!(a.iter().filter(|l| l.contains("|idx|")).count(), 223);
}

/// The research DDL was verified against EA's own empty project; when the
/// sample files are available, compare with them directly.
#[test]
fn fr_repo_141_created_schema_matches_ea_sample_files() {
    let samples = common::sample_files();
    if samples.is_empty() {
        eprintln!("OA_SAMPLE_QEA_DIR not set; skipping");
        return;
    }
    let dir = temp();
    let ours = dir.path().join("ours.qea");
    drop(SqliteRepository::create(&ours).unwrap());
    let a = common::signature(&Connection::open(&ours).unwrap());
    for sample in samples {
        let conn = Connection::open_with_flags(&sample, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
        assert_eq!(a, common::signature(&conn), "{}", sample.display());
    }
}

/// File level settings EA uses (research section 3).
#[test]
fn new_files_use_eas_container_settings() {
    let dir = temp();
    let path = dir.path().join("p.qea");
    drop(SqliteRepository::create(&path).unwrap());
    let conn = Connection::open(&path).unwrap();
    let get = |p: &str| -> String {
        conn.query_row(&format!("PRAGMA {p}"), [], |r| {
            r.get::<_, rusqlite::types::Value>(0)
        })
        .map(|v| match v {
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Text(t) => t,
            other => format!("{other:?}"),
        })
        .unwrap()
    };
    assert_eq!(get("page_size"), "4096");
    assert_eq!(get("journal_mode"), "delete");
    assert_eq!(get("auto_vacuum"), "0");
    assert_eq!(get("encoding"), "UTF-8");
    assert_eq!(get("user_version"), "0");
    assert_eq!(get("application_id"), "0");
    let header = std::fs::read(&path).unwrap();
    assert_eq!(&header[0..16], b"SQLite format 3\0");
    assert_eq!(
        (header[18], header[19]),
        (1, 1),
        "rollback journal, not WAL"
    );
}

/// FR-REPO-001, FR-REPO-002, FR-REPO-412, FR-REPO-414: a new project has one
/// root `Model`, the default reference data and a fresh project GUID.
#[test]
fn fr_repo_002_new_project_holds_default_reference_data() {
    let repo = SqliteRepository::create_in_memory().unwrap();
    let roots = repo.root_packages().unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].name, "Model");
    assert!(roots[0].element.is_none());
    let conn = repo.connection();
    let list = |sql: &str| -> Vec<String> {
        conn.prepare(sql)
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(
        list("SELECT Status FROM t_statustypes ORDER BY Status"),
        [
            "Approved",
            "Implemented",
            "Mandatory",
            "Proposed",
            "Validated"
        ]
    );
    assert!(list("SELECT \"Constraint\" FROM t_constrainttypes").contains(&"Invariant".into()));
    assert_eq!(list("SELECT Cardinality FROM t_cardinality").len(), 7);
    assert_eq!(list("SELECT Object_Type FROM t_objecttypes").len(), 80);
    assert!(
        list("SELECT DataType FROM t_datatypes WHERE ProductName = 'Java'").contains(&"int".into())
    );
    assert!(list("SELECT Stereotype FROM t_stereotypes").contains(&"trace".into()));
    let stats = repo.stats().unwrap();
    assert_eq!(stats.packages, 1);
    assert_eq!(stats.schema_version.as_deref(), Some("1558"));
    assert!(stats.project_guid.is_some_and(|g| g.len() == 38));
    assert!(stats.created_by_open_architect);
    let none: Vec<String> = list(
        "SELECT ConstantValue FROM t_constants WHERE ConstantName IN ('CompanyName', 'ProjectName')",
    );
    assert!(none.iter().all(String::is_empty));
}

/// Decision 0014: a new project holds Enterprise Architect's base project
/// rows (counts observed in EABase.qea of Enterprise Architect 17.2), its
/// root package as stored there, and its own identity.
#[test]
fn new_projects_hold_the_base_project_rows() {
    let a = SqliteRepository::create_in_memory().unwrap();
    let b = SqliteRepository::create_in_memory().unwrap();
    let conn = a.connection();
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(count("t_datatypes"), 625);
    assert_eq!(count("t_stereotypes"), 120);
    assert_eq!(count("t_genopt"), 4);
    assert_eq!(count("t_trxtypes"), 1);
    assert_eq!(
        count("usys_system"),
        110,
        "109 rows of EABase and OA_CreatedBy"
    );
    assert_eq!(count("usysTables"), 94);
    // Stereotypes keep Enterprise Architect's fixed GUIDs, not their
    // descriptions.
    let (guid, description, visual): (String, Option<String>, String) = conn
        .query_row(
            "SELECT ea_guid, Description, VisualType FROM t_stereotypes \
             WHERE Stereotype = 'process' AND AppliesTo = 'activity'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(guid, "{823AC82E-EF53-4cf6-8E64-FBBD359B6FF4}");
    assert_eq!(description, None);
    assert_eq!(visual, "1");
    // Code generation options keep their separator characters.
    let class: String = conn
        .query_row(
            "SELECT Option FROM t_genopt WHERE AppliesTo = 'class'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(class.contains("CPPWrappers=unique_ptr<#TYPE#>\u{1f}shared_ptr"));
    // The root package as the base project stores it: empty texts, no
    // position, no batch flags.
    let root: (String, Option<i64>, Option<i64>, String, String) = conn
        .query_row(
            "SELECT Notes, TPos, BatchSave, PackageFlags, LastLoadDate FROM t_package \
             WHERE Package_ID = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap();
    assert_eq!(
        root,
        (
            String::new(),
            None,
            None,
            String::new(),
            "2012-04-17 00:01:01".to_owned()
        )
    );
    // Every project gets its own root GUID and ProjectGUID.
    let identity = |repo: &SqliteRepository| -> (String, String) {
        repo.connection()
            .query_row(
                "SELECT (SELECT ea_guid FROM t_package WHERE Package_ID = 1), \
                 (SELECT Value FROM usys_system WHERE Property = 'ProjectGUID')",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap()
    };
    let (root_a, project_a) = identity(&a);
    let (root_b, project_b) = identity(&b);
    assert_ne!(root_a, root_b);
    assert_ne!(project_a, project_b);
    assert_ne!(root_a, "{02BAEABD-6A12-4489-BCA3-8D33C05B81DB}");
    assert_ne!(project_a, "{ABDCA88E-C920-4347-8F1C-297D44344459}");
}

/// A new package carries the values Enterprise Architect writes for one:
/// batch flags 0 and its zero date as the last load and save.
#[test]
fn new_packages_carry_eas_defaults() {
    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let root = repo.root_packages().unwrap()[0].id;
    let id = std::cell::Cell::new(None);
    repo.transact(&mut |w| {
        id.set(Some(w.insert_package(&oa_model::Package::new(
            "Sales",
            Some(root),
        ))?));
        Ok(())
    })
    .unwrap();
    let row: (i64, i64, String, String, Option<String>) = repo
        .connection()
        .query_row(
            "SELECT BatchSave, BatchLoad, LastLoadDate, LastSaveDate, Notes FROM t_package \
             WHERE Package_ID = ?1",
            [id.get().unwrap().0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (
            0,
            0,
            "1899-12-30 00:00:00".to_owned(),
            "1899-12-30 00:00:00".to_owned(),
            None
        )
    );
}

/// FR-REPO-001: create, close and reopen keeps the content.
#[test]
fn fr_repo_001_create_close_reopen() {
    let dir = temp();
    let path = dir.path().join("model.qea");
    let guid = {
        let mut repo = SqliteRepository::create(&path).unwrap();
        let root = repo.root_packages().unwrap()[0].id;
        let mut element = Element::new(ElementType::Class, "Customer", root);
        element.notes = "Buys things".into();
        let guid = element.guid.clone();
        repo.transact(&mut |w| w.insert_element(&element).map(|_| ()))
            .unwrap();
        guid
    };
    let repo = SqliteRepository::open(&path, OpenMode::ReadOnly).unwrap();
    let found = repo.find_element(&guid).unwrap().unwrap();
    assert_eq!(found.name, "Customer");
    assert_eq!(found.notes, "Buys things");
    assert_eq!(found.version, "1.0");
    assert_ne!(found.created, "");
    assert!(matches!(
        SqliteRepository::create(&path),
        Err(Error::AlreadyExists(_))
    ));
}

/// FR-REPO-026: a `.qea` is held exclusively while open for writing.
#[test]
fn fr_repo_026_qea_files_are_opened_single_user() {
    let dir = temp();
    let path = dir.path().join("locked.qea");
    let first = SqliteRepository::create(&path).unwrap();
    assert!(matches!(
        SqliteRepository::open(&path, OpenMode::ReadWrite),
        Err(Error::Locked(_))
    ));
    drop(first);
    assert!(SqliteRepository::open(&path, OpenMode::ReadWrite).is_ok());
}

/// FR-REPO-024: a `.qeax` file is shared.
#[test]
fn fr_repo_024_qeax_files_are_shared() {
    let dir = temp();
    let qea = dir.path().join("shared.qea");
    drop(SqliteRepository::create(&qea).unwrap());
    let qeax = dir.path().join("shared.qeax");
    std::fs::rename(&qea, &qeax).unwrap();
    let mut a = SqliteRepository::open(&qeax, OpenMode::ReadWrite).unwrap();
    let b = SqliteRepository::open(&qeax, OpenMode::ReadWrite).unwrap();
    let root = a.root_packages().unwrap()[0].id;
    let element = Element::new(ElementType::Actor, "User", root);
    a.transact(&mut |w| w.insert_element(&element).map(|_| ()))
        .unwrap();
    assert_eq!(b.package_elements(root).unwrap().len(), 1);
}

#[test]
fn read_only_repositories_refuse_writes() {
    let dir = temp();
    let path = dir.path().join("ro.qea");
    drop(SqliteRepository::create(&path).unwrap());
    let mut repo = SqliteRepository::open(&path, OpenMode::ReadOnly).unwrap();
    assert!(repo.is_read_only());
    assert!(matches!(
        repo.transact(&mut |_| Ok(())),
        Err(Error::ReadOnly)
    ));
}

#[test]
fn non_repository_files_are_rejected() {
    let dir = temp();
    let path = dir.path().join("other.qea");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE x (a INTEGER)")
        .unwrap();
    assert!(matches!(
        SqliteRepository::open(&path, OpenMode::ReadOnly),
        Err(Error::NotARepository(_))
    ));
    let text = dir.path().join("text.qea");
    std::fs::write(&text, "not a database at all, just some text").unwrap();
    assert!(SqliteRepository::open(&text, OpenMode::ReadOnly).is_err());
}

/// NFR-027: a file Open Architect did not create is copied before the first
/// write; files it created are not.
#[test]
fn nfr_027_backup_before_first_write_to_a_foreign_file() {
    let dir = temp();
    let path = dir.path().join("foreign.qea");
    drop(SqliteRepository::create(&path).unwrap());
    // Make it look like a file written by another tool.
    Connection::open(&path)
        .unwrap()
        .execute(
            "DELETE FROM usys_system WHERE Property = 'OA_CreatedBy'",
            [],
        )
        .unwrap();
    let original = std::fs::read(&path).unwrap();

    let mut repo = SqliteRepository::open(&path, OpenMode::ReadWrite).unwrap();
    assert!(repo.backup_path().is_none());
    let root = repo.root_packages().unwrap()[0].id;
    let element = Element::new(ElementType::Class, "A", root);
    repo.transact(&mut |w| w.insert_element(&element).map(|_| ()))
        .unwrap();
    let backup = repo.backup_path().unwrap().to_owned();
    assert_eq!(std::fs::read(&backup).unwrap(), original);
    repo.transact(&mut |w| {
        w.insert_element(&Element::new(ElementType::Class, "B", root))
            .map(|_| ())
    })
    .unwrap();
    assert_eq!(
        repo.backup_path().unwrap(),
        backup,
        "only one backup per session"
    );

    let own = dir.path().join("own.qea");
    let mut repo = SqliteRepository::create(&own).unwrap();
    repo.transact(&mut |w| {
        w.insert_element(&Element::new(
            ElementType::Class,
            "C",
            oa_model::PackageId(1),
        ))
        .map(|_| ())
    })
    .unwrap();
    assert!(repo.backup_path().is_none());
}
