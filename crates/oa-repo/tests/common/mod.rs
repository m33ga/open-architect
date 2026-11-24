//! Helpers shared by the repository tests.

#![allow(dead_code, reason = "each test binary uses a different subset")]
#![allow(
    clippy::unwrap_used,
    reason = "test helpers fail the test on any error"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rusqlite::types::Value;

/// Every row of every table, keyed by table and rowid.
pub(crate) type Dump = BTreeMap<String, BTreeMap<i64, Vec<(String, Value)>>>;

/// Reads every row of every table of `conn`, including `sqlite_sequence`.
pub(crate) fn dump(conn: &Connection) -> Dump {
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut out = Dump::new();
    for table in tables {
        let select = format!("SELECT rowid, * FROM \"{table}\"");
        let mut stmt = conn.prepare(&select).unwrap();
        let names: Vec<String> = stmt.column_names().map(str::to_owned).collect();
        let rows: BTreeMap<i64, Vec<(String, Value)>> = stmt
            .query_map([], |r| {
                let id: i64 = r.get(0)?;
                let values = (1..names.len())
                    .map(|i| Ok((names[i].clone(), r.get::<_, Value>(i)?)))
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok((id, values))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        out.insert(table, rows);
    }
    out
}

/// Opens a file read only and dumps it.
pub(crate) fn dump_file(path: &Path) -> Dump {
    let conn =
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    dump(&conn)
}

/// One difference between two dumps.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RowDiff {
    /// A row only in the second dump.
    Added { table: String, rowid: i64 },
    /// A row only in the first dump.
    Removed { table: String, rowid: i64 },
    /// A row in both, with the named columns changed.
    Changed {
        table: String,
        rowid: i64,
        columns: Vec<String>,
    },
}

/// Row level diff of two dumps (NFR-024).
pub(crate) fn diff(before: &Dump, after: &Dump) -> Vec<RowDiff> {
    let mut out = Vec::new();
    let empty = BTreeMap::new();
    let tables: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    for table in tables {
        let a = before.get(table).unwrap_or(&empty);
        let b = after.get(table).unwrap_or(&empty);
        for (rowid, row) in a {
            match b.get(rowid) {
                None => out.push(RowDiff::Removed {
                    table: table.clone(),
                    rowid: *rowid,
                }),
                Some(other) if other != row => out.push(RowDiff::Changed {
                    table: table.clone(),
                    rowid: *rowid,
                    columns: row
                        .iter()
                        .zip(other)
                        .filter(|(x, y)| x != y)
                        .map(|(x, _)| x.0.clone())
                        .collect(),
                }),
                Some(_) => {}
            }
        }
        for rowid in b.keys() {
            if !a.contains_key(rowid) {
                out.push(RowDiff::Added {
                    table: table.clone(),
                    rowid: *rowid,
                });
            }
        }
    }
    out
}

/// Schema signature: per table the `table_xinfo` columns and per index its
/// uniqueness and `index_xinfo` columns, in name order.
pub(crate) fn signature(conn: &Connection) -> Vec<String> {
    let mut out = Vec::new();
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for table in tables {
        let mut stmt = conn
            .prepare(&format!("PRAGMA table_xinfo(\"{table}\")"))
            .unwrap();
        for row in stmt
            .query_map([], |r| {
                Ok(format!(
                    "{table}|col|{}|{}|{}|{:?}|{}|{}",
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?
                ))
            })
            .unwrap()
        {
            out.push(row.unwrap());
        }
        let mut stmt = conn
            .prepare(&format!("PRAGMA index_list(\"{table}\")"))
            .unwrap();
        let mut indexes: Vec<(String, i64)> = stmt
            .query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        indexes.sort();
        for (index, unique) in indexes {
            let mut stmt = conn
                .prepare(&format!("PRAGMA index_xinfo(\"{index}\")"))
                .unwrap();
            let columns: Vec<String> = stmt
                .query_map([], |r| {
                    Ok(format!(
                        "{}:{}:{}:{}",
                        r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        r.get::<_, i64>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, i64>(5)?
                    ))
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            out.push(format!(
                "{table}|idx|{index}|{unique}|{}",
                columns.join(",")
            ));
        }
    }
    out
}

/// The research DDL file of the repository.
pub(crate) fn research_sql() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/research/repository-schema.sql")
}

/// The directory of third party sample files, when configured.
pub(crate) fn sample_dir() -> Option<PathBuf> {
    std::env::var_os("OA_SAMPLE_QEA_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
}

/// The `.qea` files in the sample directory.
pub(crate) fn sample_files() -> Vec<PathBuf> {
    let Some(dir) = sample_dir() else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("qea")))
        .collect();
    files.sort();
    files
}
