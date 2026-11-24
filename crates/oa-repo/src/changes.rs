//! Recorded change sets and the model level description of what changed.
//!
//! Every row a transaction writes goes through the writer, which records the
//! full before and after image of the row together with its rowid,
//! including columns Open Architect does not model. Undo restores the before
//! images in reverse order and redo the after images in order, so both
//! reproduce rows, rowids and the `sqlite_sequence` counters exactly
//! (NFR-022).

use std::collections::HashMap;

use rusqlite::Connection;
use rusqlite::types::Value;
use serde::{Deserialize, Serialize};

use oa_model::{
    AttributeId, ConnectorId, DiagramId, DiagramLinkId, DiagramObjectId, ElementId, OperationId,
    PackageId,
};

use crate::error::{Error, Result};
use crate::sql::{all, one};

/// How an item changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// The item was created.
    Created,
    /// The item or something it owns (tags, stereotypes, constraints,
    /// parameters) changed.
    Updated,
    /// The item was deleted.
    Deleted,
}

impl ChangeKind {
    const fn reversed(self) -> Self {
        match self {
            Self::Created => Self::Deleted,
            Self::Deleted => Self::Created,
            Self::Updated => Self::Updated,
        }
    }
}

/// A model item named by its key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemRef {
    /// A package (changes to its element twin are reported here too).
    Package {
        /// Package id.
        id: PackageId,
    },
    /// An element.
    Element {
        /// Element id.
        id: ElementId,
    },
    /// An attribute.
    Attribute {
        /// Attribute id.
        id: AttributeId,
    },
    /// An operation (parameter changes are reported here).
    Operation {
        /// Operation id.
        id: OperationId,
    },
    /// A connector.
    Connector {
        /// Connector id.
        id: ConnectorId,
    },
    /// A diagram.
    Diagram {
        /// Diagram id.
        id: DiagramId,
    },
    /// A diagram object.
    DiagramObject {
        /// The diagram it is on.
        diagram: DiagramId,
        /// Placement id.
        id: DiagramObjectId,
    },
    /// A diagram link.
    DiagramLink {
        /// The diagram it is on.
        diagram: DiagramId,
        /// Link id.
        id: DiagramLinkId,
    },
    /// A row of a table without a model level meaning (reference data).
    Other {
        /// Table name.
        table: String,
    },
}

/// One change of one item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ModelChange {
    /// What happened.
    pub kind: ChangeKind,
    /// To which item.
    pub item: ItemRef,
}

/// A `sqlite_sequence` row: rowid, table name and counter.
pub(crate) type SequenceRow = (i64, String, i64);

/// A full row: column names with values.
pub(crate) type RowImage = Vec<(String, Value)>;

/// One recorded row write.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowChange {
    pub(crate) table: String,
    pub(crate) rowid: i64,
    pub(crate) before: Option<RowImage>,
    pub(crate) after: Option<RowImage>,
}

/// The recorded effect of one transaction.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChangeSet {
    pub(crate) rows: Vec<RowChange>,
    pub(crate) sequence_before: Vec<SequenceRow>,
    pub(crate) sequence_after: Vec<SequenceRow>,
    pub(crate) changes: Vec<ModelChange>,
}

impl ChangeSet {
    /// `true` when the transaction changed nothing.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.sequence_before == self.sequence_after
    }

    /// What changed, applying the change set forward.
    pub fn changes(&self) -> &[ModelChange] {
        &self.changes
    }

    /// What changes when the change set is applied in reverse (undo).
    pub fn reverse_changes(&self) -> Vec<ModelChange> {
        self.changes
            .iter()
            .map(|c| ModelChange {
                kind: c.kind.reversed(),
                item: c.item.clone(),
            })
            .collect()
    }

    /// Number of row writes recorded.
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
}

pub(crate) fn read_sequence(conn: &Connection) -> Result<Vec<SequenceRow>> {
    all(
        conn,
        "SELECT rowid, name, seq FROM sqlite_sequence ORDER BY rowid",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
}

pub(crate) fn write_sequence(conn: &Connection, values: &[SequenceRow]) -> Result<()> {
    if read_sequence(conn)? == values {
        return Ok(());
    }
    conn.execute("DELETE FROM sqlite_sequence", [])?;
    for (rowid, name, seq) in values {
        conn.execute(
            "INSERT INTO sqlite_sequence (rowid, name, seq) VALUES (?1, ?2, ?3)",
            rusqlite::params![rowid, name, seq],
        )?;
    }
    Ok(())
}

/// Reads the full image of one row.
pub(crate) fn row_image(conn: &Connection, table: &str, rowid: i64) -> Result<Option<RowImage>> {
    let mut stmt = conn.prepare_cached(&format!("SELECT * FROM {table} WHERE rowid = ?1"))?;
    let names: Vec<String> = stmt.column_names().map(str::to_owned).collect();
    let values = one_row(&mut stmt, rowid, names.len())?;
    Ok(values.map(|values| names.into_iter().zip(values).collect()))
}

fn one_row(
    stmt: &mut rusqlite::CachedStatement<'_>,
    rowid: i64,
    width: usize,
) -> Result<Option<Vec<Value>>> {
    let mut rows = stmt.query([rowid])?;
    match rows.next()? {
        Some(row) => Ok(Some(
            (0..width)
                .map(|i| row.get::<_, Value>(i))
                .collect::<rusqlite::Result<Vec<Value>>>()?,
        )),
        None => Ok(None),
    }
}

/// `true` when the table's rowid is an alias of its INTEGER PRIMARY KEY.
fn has_rowid_alias(conn: &Connection, table: &str) -> Result<bool> {
    let keys = all(
        conn,
        "SELECT type FROM pragma_table_info(?1) WHERE pk > 0",
        [table],
        |r| r.get::<_, String>(0),
    )?;
    Ok(keys.len() == 1 && keys[0].eq_ignore_ascii_case("INTEGER"))
}

/// Puts a row back to `image`, or removes it when `image` is `None`.
/// `expected` is the image the row must currently have.
fn restore(
    conn: &Connection,
    table: &str,
    rowid: i64,
    expected: Option<&RowImage>,
    image: Option<&RowImage>,
) -> Result<()> {
    let current = row_image(conn, table, rowid)?;
    if current.as_ref() != expected {
        return Err(Error::Invalid(format!(
            "row {rowid} of {table} changed outside the recorded history; undo is not possible"
        )));
    }
    match image {
        None => {
            conn.execute(&format!("DELETE FROM {table} WHERE rowid = ?1"), [rowid])?;
        }
        Some(image) if current.is_some() => {
            let sets: Vec<String> = image.iter().map(|(n, _)| format!("\"{n}\" = ?")).collect();
            let mut values: Vec<&Value> = image.iter().map(|(_, v)| v).collect();
            let rowid_value = Value::Integer(rowid);
            values.push(&rowid_value);
            conn.execute(
                &format!("UPDATE {table} SET {} WHERE rowid = ?", sets.join(", ")),
                rusqlite::params_from_iter(values),
            )?;
        }
        Some(image) => {
            let mut names: Vec<String> = image.iter().map(|(n, _)| format!("\"{n}\"")).collect();
            let mut values: Vec<Value> = image.iter().map(|(_, v)| v.clone()).collect();
            if !has_rowid_alias(conn, table)? {
                names.push("rowid".to_owned());
                values.push(Value::Integer(rowid));
            }
            let marks: Vec<&str> = names.iter().map(|_| "?").collect();
            conn.execute(
                &format!(
                    "INSERT INTO {table} ({}) VALUES ({})",
                    names.join(", "),
                    marks.join(", ")
                ),
                rusqlite::params_from_iter(values),
            )?;
        }
    }
    Ok(())
}

/// Applies recorded rows forward (redo) or backward (undo).
pub(crate) fn replay(conn: &Connection, rows: &[RowChange], reverse: bool) -> Result<()> {
    if reverse {
        for row in rows.iter().rev() {
            restore(
                conn,
                &row.table,
                row.rowid,
                row.after.as_ref(),
                row.before.as_ref(),
            )?;
        }
    } else {
        for row in rows {
            restore(
                conn,
                &row.table,
                row.rowid,
                row.before.as_ref(),
                row.after.as_ref(),
            )?;
        }
    }
    Ok(())
}

fn get<'a>(image: &'a RowImage, column: &str) -> Option<&'a Value> {
    image
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(column))
        .map(|(_, v)| v)
}

fn int_of(image: &RowImage, column: &str) -> i64 {
    match get(image, column) {
        Some(Value::Integer(i)) => *i,
        Some(Value::Text(t)) => t.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

fn text_of(image: &RowImage, column: &str) -> String {
    match get(image, column) {
        Some(Value::Text(t)) => t.clone(),
        Some(Value::Integer(i)) => i.to_string(),
        _ => String::new(),
    }
}

/// The item that owns the row with the given GUID.
fn by_guid(conn: &Connection, guid: &str) -> Result<Option<ItemRef>> {
    type Make = fn(i64) -> ItemRef;
    let tables: [(&str, &str, Make); 7] = [
        ("t_package", "Package_ID", |id| ItemRef::Package {
            id: PackageId(id),
        }),
        ("t_object", "Object_ID", |id| ItemRef::Element {
            id: ElementId(id),
        }),
        ("t_diagram", "Diagram_ID", |id| ItemRef::Diagram {
            id: DiagramId(id),
        }),
        ("t_connector", "Connector_ID", |id| ItemRef::Connector {
            id: ConnectorId(id),
        }),
        ("t_attribute", "ID", |id| ItemRef::Attribute {
            id: AttributeId(id),
        }),
        ("t_operation", "OperationID", |id| ItemRef::Operation {
            id: OperationId(id),
        }),
        ("t_operationparams", "OperationID", |id| {
            ItemRef::Operation {
                id: OperationId(id),
            }
        }),
    ];
    for (table, key, make) in tables {
        if let Some(id) = one(
            conn,
            &format!("SELECT {key} FROM {table} WHERE ea_guid = ?1 LIMIT 1"),
            [guid],
            |r| r.get::<_, i64>(0),
        )? {
            return Ok(Some(make(id)));
        }
    }
    Ok(None)
}

fn describe_row(conn: &Connection, row: &RowChange) -> Result<Option<ModelChange>> {
    let kind = match (&row.before, &row.after) {
        (None, Some(_)) => ChangeKind::Created,
        (Some(_), None) => ChangeKind::Deleted,
        _ => ChangeKind::Updated,
    };
    let Some(image) = row.after.as_ref().or(row.before.as_ref()) else {
        return Ok(None);
    };
    let updated = |item| ModelChange {
        kind: ChangeKind::Updated,
        item,
    };
    let with = |item| ModelChange { kind, item };
    let table = row.table.as_str();
    let change = match table {
        "t_package" => with(ItemRef::Package {
            id: PackageId(int_of(image, "Package_ID")),
        }),
        "t_object" if text_of(image, "Object_Type") == "Package" => with(ItemRef::Package {
            id: PackageId(int_of(image, "PDATA1")),
        }),
        "t_object" => with(ItemRef::Element {
            id: ElementId(int_of(image, "Object_ID")),
        }),
        "t_attribute" => with(ItemRef::Attribute {
            id: AttributeId(int_of(image, "ID")),
        }),
        "t_operation" => with(ItemRef::Operation {
            id: OperationId(int_of(image, "OperationID")),
        }),
        "t_operationparams" | "t_operationpres" | "t_operationposts" => {
            updated(ItemRef::Operation {
                id: OperationId(int_of(image, "OperationID")),
            })
        }
        "t_operationtag" => updated(ItemRef::Operation {
            id: OperationId(int_of(image, "ElementID")),
        }),
        "t_connector" => with(ItemRef::Connector {
            id: ConnectorId(int_of(image, "Connector_ID")),
        }),
        "t_connectortag" => updated(ItemRef::Connector {
            id: ConnectorId(int_of(image, "ElementID")),
        }),
        "t_connectorconstraint" | "t_roleconstraint" => updated(ItemRef::Connector {
            id: ConnectorId(int_of(image, "ConnectorID")),
        }),
        "t_diagram" => with(ItemRef::Diagram {
            id: DiagramId(int_of(image, "Diagram_ID")),
        }),
        "t_diagramobjects" => with(ItemRef::DiagramObject {
            diagram: DiagramId(int_of(image, "Diagram_ID")),
            id: DiagramObjectId(int_of(image, "Instance_ID")),
        }),
        "t_diagramlinks" => with(ItemRef::DiagramLink {
            diagram: DiagramId(int_of(image, "DiagramID")),
            id: DiagramLinkId(int_of(image, "Instance_ID")),
        }),
        "t_attributetag" => updated(ItemRef::Attribute {
            id: AttributeId(int_of(image, "ElementID")),
        }),
        "t_attributeconstraints" => updated(ItemRef::Attribute {
            id: AttributeId(int_of(image, "ID")),
        }),
        "t_xref" | "t_taggedvalue" => {
            let column = if table == "t_xref" {
                "Client"
            } else {
                "ElementID"
            };
            match by_guid(conn, &text_of(image, column))? {
                Some(owner) => updated(owner),
                None => return Ok(None),
            }
        }
        t if t.starts_with("t_object") => {
            let id = int_of(image, "Object_ID");
            let twin = one(
                conn,
                "SELECT PDATA1 FROM t_object WHERE Object_ID = ?1 AND Object_Type = 'Package'",
                [id],
                |r| r.get::<_, Option<String>>(0),
            )?
            .flatten()
            .and_then(|p| p.trim().parse().ok());
            updated(match twin {
                Some(package) => ItemRef::Package {
                    id: PackageId(package),
                },
                None => ItemRef::Element { id: ElementId(id) },
            })
        }
        _ => updated(ItemRef::Other {
            table: table.to_owned(),
        }),
    };
    Ok(Some(change))
}

/// Describes recorded rows at model level, one entry per item. Runs while
/// the written rows are visible.
pub(crate) fn describe(conn: &Connection, rows: &[RowChange]) -> Result<Vec<ModelChange>> {
    let mut merged: Vec<ModelChange> = Vec::new();
    let mut index: HashMap<ItemRef, usize> = HashMap::new();
    for row in rows {
        let Some(change) = describe_row(conn, row)? else {
            continue;
        };
        let Some(&at) = index.get(&change.item) else {
            index.insert(change.item.clone(), merged.len());
            merged.push(change);
            continue;
        };
        let existing = &mut merged[at];
        match (existing.kind, change.kind) {
            (ChangeKind::Updated, kind) => existing.kind = kind,
            // Created and deleted (or the reverse) in one transaction.
            (ChangeKind::Created, ChangeKind::Deleted)
            | (ChangeKind::Deleted, ChangeKind::Created) => existing.kind = ChangeKind::Updated,
            _ => {}
        }
    }
    Ok(merged)
}
