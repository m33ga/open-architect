//! Tolerant column readers and the generic row writers.
//!
//! EA files store some numbers as text and some flags as `'0'`/`'1'`, and
//! older rows contain NULL where newer ones hold a default. Readers accept
//! every storage class. Writers only touch columns whose mapped value
//! changed, so untouched columns keep their bytes (FR-REPO-144).

use std::cell::RefCell;
use std::collections::HashMap;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row};

use oa_model::Guid;

use crate::error::Result;

/// A column name with the value to store.
pub(crate) type Column = (&'static str, Value);

fn value_text(value: ValueRef<'_>) -> String {
    match value {
        ValueRef::Null => String::new(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(r) => r.to_string(),
        ValueRef::Text(t) | ValueRef::Blob(t) => String::from_utf8_lossy(t).into_owned(),
    }
}

/// Column positions found by name, by statement and column name.
type IndexCache = HashMap<(usize, usize, usize), usize>;

thread_local! {
    static COLUMNS: RefCell<IndexCache> = RefCell::new(HashMap::new());
}

/// The value of a named column. A lookup by name compares the name with
/// every column of the statement, and the rows of `SELECT *` on the wide
/// EA tables read 60 to 90 columns each, which made reading a row cost far
/// more than the query: a 400 element diagram took 450 ms to project. The
/// position found for a name is remembered for the statement and checked
/// against the statement's column name on every use, so a remembered
/// position is never applied to another statement's columns.
pub(crate) fn column<'r>(row: &'r Row<'_>, name: &str) -> rusqlite::Result<ValueRef<'r>> {
    let stmt: &rusqlite::Statement<'_> = row.as_ref();
    let key = (
        std::ptr::from_ref(stmt) as usize,
        name.as_ptr() as usize,
        name.len(),
    );
    let known = COLUMNS.with(|c| c.borrow().get(&key).copied());
    if let Some(i) = known
        && stmt
            .column_name(i)
            .is_ok_and(|n| n.eq_ignore_ascii_case(name))
    {
        return row.get_ref(i);
    }
    let i = stmt.column_index(name)?;
    COLUMNS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 8192 {
            c.clear();
        }
        c.insert(key, i);
    });
    row.get_ref(i)
}

/// Text of a column; NULL reads as empty.
pub(crate) fn text(row: &Row<'_>, column_name: &str) -> rusqlite::Result<String> {
    Ok(value_text(column(row, column_name)?))
}

/// Integer of a column; NULL and non numeric text read as `None`.
pub(crate) fn opt_int(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<i64>> {
    Ok(match column(row, name)? {
        ValueRef::Null => None,
        ValueRef::Integer(i) => Some(i),
        #[expect(
            clippy::cast_possible_truncation,
            reason = "stored reals in integer columns are whole numbers"
        )]
        ValueRef::Real(r) => Some(r as i64),
        ValueRef::Text(t) | ValueRef::Blob(t) => String::from_utf8_lossy(t).trim().parse().ok(),
    })
}

/// Integer of a column; missing values read as 0.
pub(crate) fn int(row: &Row<'_>, column: &str) -> rusqlite::Result<i64> {
    Ok(opt_int(row, column)?.unwrap_or(0))
}

/// A flag stored as an integer or as text: non zero and `true` are set.
pub(crate) fn flag(row: &Row<'_>, name: &str) -> rusqlite::Result<bool> {
    Ok(match column(row, name)? {
        ValueRef::Null => false,
        ValueRef::Integer(i) => i != 0,
        ValueRef::Real(r) => r != 0.0,
        ValueRef::Text(t) | ValueRef::Blob(t) => {
            let s = String::from_utf8_lossy(t);
            let s = s.trim();
            s.eq_ignore_ascii_case("true") || s.parse::<i64>().is_ok_and(|v| v != 0)
        }
    })
}

/// A GUID column, kept verbatim even when malformed.
pub(crate) fn guid(row: &Row<'_>, column: &str) -> rusqlite::Result<Guid> {
    Ok(Guid::from_stored(&text(row, column)?))
}

/// An id column where 0 or NULL means "none".
pub(crate) fn opt_id(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<i64>> {
    Ok(opt_int(row, column)?.filter(|v| *v != 0))
}

/// Text value; empty text is stored as NULL.
pub(crate) fn t(text: &str) -> Value {
    if text.is_empty() {
        Value::Null
    } else {
        Value::Text(text.to_owned())
    }
}

/// Integer value.
pub(crate) fn i(value: i64) -> Value {
    Value::Integer(value)
}

/// Optional integer value.
pub(crate) fn oi(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::Integer)
}

/// A flag stored as integer 0/1.
pub(crate) fn bi(value: bool) -> Value {
    Value::Integer(i64::from(value))
}

/// A flag stored as text `'0'`/`'1'`.
pub(crate) fn bt(value: bool) -> Value {
    Value::Text(if value { "1" } else { "0" }.to_owned())
}

/// Quotes an identifier.
pub(crate) fn q(name: &str) -> String {
    format!("\"{name}\"")
}

/// Reads one row with `mapper`, `None` when no row matches.
pub(crate) fn one<T>(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    mapper: impl FnOnce(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Option<T>> {
    Ok(conn
        .prepare_cached(sql)?
        .query_row(params, mapper)
        .optional()?)
}

/// Reads every matching row with `mapper`.
pub(crate) fn all<T>(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    mut mapper: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut stmt = conn.prepare_cached(sql)?;
    let rows = stmt.query_map(params, |row| mapper(row))?;
    Ok(rows.collect::<rusqlite::Result<Vec<T>>>()?)
}

/// The current local time as EA stores it (`YYYY-MM-DD HH:MM:SS`).
pub(crate) fn now(conn: &Connection) -> Result<String> {
    Ok(conn.query_row("SELECT datetime('now','localtime')", [], |r| r.get(0))?)
}
