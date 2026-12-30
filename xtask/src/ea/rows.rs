//! Table by table comparison of two projects (`cargo xtask ea reference`
//! and `ea roundtrip`).
//!
//! Both projects are read with SQLite. Every row gets a key that does not
//! depend on identifiers: packages by path, elements by type and name,
//! features by owner and name, connectors by type, ends and name, diagram
//! objects and links by diagram and item. Columns that hold identifiers of
//! other rows are replaced by the key of that row, GUIDs inside text by the
//! key of the item they name, and values that are new on every write
//! (GUIDs, timestamps, the author, save tags and diagram object unique ids)
//! are left out. What remains must be equal column by column.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

/// One cell, as text that keeps the storage class visible: `NULL`, `12`,
/// `1.5`, `'text'` or `blob(n bytes, hash)`.
type Cell = String;

/// The rows of one table, by key.
#[derive(Debug, Default)]
struct Table {
    columns: Vec<String>,
    rows: BTreeMap<String, BTreeMap<String, Cell>>,
}

/// A project read for comparison.
#[derive(Debug, Default)]
pub(crate) struct Snapshot {
    tables: BTreeMap<String, Table>,
}

/// One difference between two snapshots.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Difference {
    /// The table exists on one side only.
    Table {
        /// Table name.
        table: String,
        /// `true` when only the left side has it.
        left_only: bool,
    },
    /// A row exists on one side only.
    Row {
        /// Table name.
        table: String,
        /// Row key.
        key: String,
        /// `true` when only the left side has it.
        left_only: bool,
        /// The row's non empty columns.
        summary: String,
    },
    /// A column differs between two rows with the same key.
    Column {
        /// Table name.
        table: String,
        /// Row key.
        key: String,
        /// Column name.
        column: String,
        /// Left value.
        left: Cell,
        /// Right value.
        right: Cell,
    },
}

/// Columns that never compare: new on every write.
const VOLATILE: &[&str] = &[
    "ea_guid",
    "CreatedDate",
    "ModifiedDate",
    "Author",
    "PkgOwner",
];

/// How the rows of a model table are keyed and which columns refer to
/// other rows.
struct TableRule {
    table: &'static str,
    /// The table's own identifier column(s), left out of the comparison.
    own_ids: &'static [&'static str],
    /// Columns holding the identifier of another row: (column, kind).
    refs: &'static [(&'static str, Kind)],
    /// Builds the key of a row from its (already resolved) cells.
    key: fn(&Resolved<'_>) -> String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Package,
    Object,
    Connector,
    Diagram,
    Attribute,
    Operation,
}

/// A row with its references resolved.
struct Resolved<'a> {
    cells: &'a BTreeMap<String, Cell>,
}

impl Resolved<'_> {
    fn get(&self, column: &str) -> String {
        self.cells.get(column).map_or_default(|c| unquote(c))
    }
}

fn unquote(cell: &str) -> String {
    cell.strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .map_or_else(|| cell.to_owned(), str::to_owned)
}

const RULES: &[TableRule] = &[
    TableRule {
        table: "t_package",
        own_ids: &["Package_ID"],
        refs: &[("Parent_ID", Kind::Package)],
        key: |r| format!("{}/{}", r.get("Parent_ID"), r.get("Name")),
    },
    TableRule {
        table: "t_object",
        own_ids: &["Object_ID"],
        refs: &[
            ("Package_ID", Kind::Package),
            ("ParentID", Kind::Object),
            ("Classifier", Kind::Object),
            ("Diagram_ID", Kind::Diagram),
        ],
        key: |r| object_key(&r.get("Object_Type"), &r.get("Name"), &r.get("Note")),
    },
    TableRule {
        table: "t_attribute",
        own_ids: &["ID"],
        refs: &[("Object_ID", Kind::Object), ("Classifier", Kind::Object)],
        key: |r| format!("{}.{}", r.get("Object_ID"), r.get("Name")),
    },
    TableRule {
        table: "t_operation",
        own_ids: &["OperationID"],
        refs: &[("Object_ID", Kind::Object), ("Classifier", Kind::Object)],
        key: |r| format!("{}.{}()", r.get("Object_ID"), r.get("Name")),
    },
    TableRule {
        table: "t_operationparams",
        own_ids: &[],
        refs: &[
            ("OperationID", Kind::Operation),
            ("Classifier", Kind::Object),
        ],
        key: |r| format!("{}({})", r.get("OperationID"), r.get("Name")),
    },
    TableRule {
        table: "t_connector",
        own_ids: &["Connector_ID"],
        refs: &[
            ("Start_Object_ID", Kind::Object),
            ("End_Object_ID", Kind::Object),
            ("DiagramID", Kind::Diagram),
        ],
        key: |r| {
            connector_key(
                &r.get("Connector_Type"),
                &r.get("Start_Object_ID"),
                &r.get("End_Object_ID"),
                &r.get("Name"),
            )
        },
    },
    TableRule {
        table: "t_diagram",
        own_ids: &["Diagram_ID"],
        refs: &[("Package_ID", Kind::Package), ("ParentID", Kind::Object)],
        key: |r| format!("diagram {}", r.get("Name")),
    },
    TableRule {
        table: "t_diagramobjects",
        own_ids: &["Instance_ID"],
        refs: &[("Diagram_ID", Kind::Diagram), ("Object_ID", Kind::Object)],
        key: |r| format!("{} | {}", r.get("Diagram_ID"), r.get("Object_ID")),
    },
    TableRule {
        table: "t_diagramlinks",
        own_ids: &["Instance_ID"],
        refs: &[
            ("DiagramID", Kind::Diagram),
            ("ConnectorID", Kind::Connector),
        ],
        key: |r| format!("{} | {}", r.get("DiagramID"), r.get("ConnectorID")),
    },
    TableRule {
        table: "t_objectproperties",
        own_ids: &["PropertyID"],
        refs: &[("Object_ID", Kind::Object)],
        key: |r| format!("{} | {}", r.get("Object_ID"), r.get("Property")),
    },
    TableRule {
        table: "t_attributetag",
        own_ids: &["PropertyID"],
        refs: &[("ElementID", Kind::Attribute)],
        key: |r| format!("{} | {}", r.get("ElementID"), r.get("Property")),
    },
    TableRule {
        table: "t_operationtag",
        own_ids: &["PropertyID"],
        refs: &[("ElementID", Kind::Operation)],
        key: |r| format!("{} | {}", r.get("ElementID"), r.get("Property")),
    },
    TableRule {
        table: "t_connectortag",
        own_ids: &["PropertyID"],
        refs: &[("ElementID", Kind::Connector)],
        key: |r| format!("{} | {}", r.get("ElementID"), r.get("Property")),
    },
    TableRule {
        table: "t_objectconstraint",
        own_ids: &[],
        refs: &[("Object_ID", Kind::Object)],
        key: |r| format!("{} | {}", r.get("Object_ID"), r.get("Constraint")),
    },
    TableRule {
        table: "t_connectorconstraint",
        own_ids: &[],
        refs: &[("ConnectorID", Kind::Connector)],
        key: |r| format!("{} | {}", r.get("ConnectorID"), r.get("Constraint")),
    },
    TableRule {
        table: "t_attributeconstraints",
        own_ids: &[],
        refs: &[("ID", Kind::Attribute), ("Object_ID", Kind::Object)],
        key: |r| format!("{} | {}", r.get("ID"), r.get("Constraint")),
    },
    TableRule {
        table: "t_xref",
        own_ids: &["XrefID"],
        refs: &[],
        key: |r| {
            format!(
                "{} | {} | {} | {}",
                r.get("Client"),
                r.get("Name"),
                r.get("Type"),
                r.get("Behavior")
            )
        },
    },
    TableRule {
        table: "t_taggedvalue",
        own_ids: &["PropertyID"],
        refs: &[],
        key: |r| format!("{} | {}", r.get("ElementID"), r.get("BaseClass")),
    },
];

fn object_key(object_type: &str, name: &str, note: &str) -> String {
    if name.is_empty() {
        let short: String = note.chars().take(40).collect();
        format!("{object_type} \"{short}\"")
    } else {
        format!("{object_type} {name}")
    }
}

fn connector_key(connector_type: &str, start: &str, end: &str, name: &str) -> String {
    let start = start.split_once(' ').map_or(start, |(_, n)| n);
    let end = end.split_once(' ').map_or(end, |(_, n)| n);
    if name.is_empty() {
        format!("{connector_type} {start} -> {end}")
    } else {
        format!("{connector_type} {start} -> {end} \"{name}\"")
    }
}

fn cell(value: ValueRef<'_>) -> Cell {
    match value {
        ValueRef::Null => "NULL".to_owned(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => format!("{f:?}"),
        ValueRef::Text(t) => format!("'{}'", String::from_utf8_lossy(t)),
        ValueRef::Blob(b) => {
            let hash = b.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, byte| {
                (h ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
            });
            format!("blob({} bytes, {hash:016x})", b.len())
        }
    }
}

type RawRow = BTreeMap<String, Cell>;

fn read_table(conn: &Connection, table: &str) -> Result<(Vec<String>, Vec<RawRow>)> {
    let mut stmt = conn.prepare(&format!("SELECT * FROM \"{table}\""))?;
    let columns: Vec<String> = stmt.column_names().map(str::to_owned).collect();
    let mut rows = Vec::new();
    let mut query = stmt.query([])?;
    while let Some(row) = query.next()? {
        let mut map = BTreeMap::new();
        for (i, c) in columns.iter().enumerate() {
            map.insert(c.clone(), cell(row.get_ref(i)?));
        }
        rows.push(map);
    }
    Ok((columns, rows))
}

/// Primary key columns that SQLite fills in (`INTEGER PRIMARY KEY`).
fn rowid_columns(conn: &Connection, table: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{table}\")"))?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, i64>(5)?,
        ))
    })?;
    let mut keys = Vec::new();
    for row in rows {
        let (name, decl, pk) = row?;
        if pk > 0 {
            keys.push((name, decl));
        }
    }
    Ok(
        if keys.len() == 1 && keys[0].1.eq_ignore_ascii_case("INTEGER") {
            vec![keys.remove(0).0]
        } else {
            Vec::new()
        },
    )
}

/// Identifier to key maps of one project.
#[derive(Default)]
struct Names {
    packages: HashMap<String, String>,
    objects: HashMap<String, String>,
    connectors: HashMap<String, String>,
    diagrams: HashMap<String, String>,
    attributes: HashMap<String, String>,
    operations: HashMap<String, String>,
    guids: HashMap<String, String>,
}

impl Names {
    fn map(&self, kind: Kind) -> &HashMap<String, String> {
        match kind {
            Kind::Package => &self.packages,
            Kind::Object => &self.objects,
            Kind::Connector => &self.connectors,
            Kind::Diagram => &self.diagrams,
            Kind::Attribute => &self.attributes,
            Kind::Operation => &self.operations,
        }
    }

    /// The key of the row a reference cell names, `none` for 0 or empty.
    fn resolve(&self, kind: Kind, cell: &str) -> Cell {
        let id = unquote(cell);
        let id = id.trim();
        if id.is_empty() || id == "0" || id == "NULL" {
            return cell.to_owned();
        }
        self.map(kind)
            .get(id)
            .map_or_else(|| format!("<unknown {kind:?} {id}>"), |k| format!("[{k}]"))
    }
}

fn raw<'a>(rows: &'a [RawRow], column: &'a str) -> impl Iterator<Item = (String, &'a RawRow)> {
    rows.iter()
        .map(move |r| (r.get(column).map_or_default(|c| unquote(c)), r))
}

fn names(raw_tables: &BTreeMap<String, (Vec<String>, Vec<RawRow>)>) -> Names {
    let mut n = Names::default();
    let empty = Vec::new();
    let rows = |t: &str| raw_tables.get(t).map_or(&empty, |(_, r)| r);
    let text = |r: &RawRow, c: &str| r.get(c).map_or_default(|v| unquote(v));

    // Packages by path, resolving parents until stable.
    let packages = rows("t_package");
    let parent: HashMap<String, (String, String)> = raw(packages, "Package_ID")
        .map(|(id, r)| (id, (text(r, "Parent_ID"), text(r, "Name"))))
        .collect();
    for id in parent.keys() {
        let mut path = Vec::new();
        let mut cur = id.clone();
        for _ in 0..64 {
            let Some((p, name)) = parent.get(&cur) else {
                break;
            };
            path.push(name.clone());
            cur.clone_from(p);
        }
        path.reverse();
        n.packages.insert(id.clone(), path.join("/"));
    }
    for (_, r) in raw(packages, "Package_ID") {
        n.guids.insert(
            text(r, "ea_guid").to_ascii_uppercase(),
            format!("package {}", n.packages[&text(r, "Package_ID")]),
        );
    }
    for (id, r) in raw(rows("t_object"), "Object_ID") {
        let key = object_key(&text(r, "Object_Type"), &text(r, "Name"), &text(r, "Note"));
        n.guids
            .insert(text(r, "ea_guid").to_ascii_uppercase(), key.clone());
        n.objects.insert(id, key);
    }
    for (id, r) in raw(rows("t_diagram"), "Diagram_ID") {
        let key = format!("diagram {}", text(r, "Name"));
        n.guids
            .insert(text(r, "ea_guid").to_ascii_uppercase(), key.clone());
        n.diagrams.insert(id, key);
    }
    for (id, r) in raw(rows("t_attribute"), "ID") {
        let owner = n
            .objects
            .get(&text(r, "Object_ID"))
            .cloned()
            .unwrap_or_default();
        let key = format!("{owner}.{}", text(r, "Name"));
        n.guids
            .insert(text(r, "ea_guid").to_ascii_uppercase(), key.clone());
        n.attributes.insert(id, key);
    }
    for (id, r) in raw(rows("t_operation"), "OperationID") {
        let owner = n
            .objects
            .get(&text(r, "Object_ID"))
            .cloned()
            .unwrap_or_default();
        let key = format!("{owner}.{}()", text(r, "Name"));
        n.guids
            .insert(text(r, "ea_guid").to_ascii_uppercase(), key.clone());
        n.operations.insert(id, key);
    }
    for (id, r) in raw(rows("t_connector"), "Connector_ID") {
        let end = |c: &str| n.objects.get(&text(r, c)).cloned().unwrap_or_default();
        let key = connector_key(
            &text(r, "Connector_Type"),
            &end("Start_Object_ID"),
            &end("End_Object_ID"),
            &text(r, "Name"),
        );
        n.guids
            .insert(text(r, "ea_guid").to_ascii_uppercase(), key.clone());
        n.connectors.insert(id, key);
    }
    for (_, r) in raw(rows("t_operationparams"), "OperationID") {
        let op = n
            .operations
            .get(&text(r, "OperationID"))
            .cloned()
            .unwrap_or_default();
        n.guids.insert(
            text(r, "ea_guid").to_ascii_uppercase(),
            format!("{op}({})", text(r, "Name")),
        );
    }
    n.guids.remove("");
    n
}

/// Replaces GUIDs inside a text with the key of the item they name and
/// masks values that are new on every write.
fn normalize_text(text: &str, names: &Names) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' && i + 38 <= bytes.len() && bytes[i + 37] == b'}' {
            let candidate = &text[i..i + 38];
            if is_guid(candidate) {
                match names.guids.get(&candidate.to_ascii_uppercase()) {
                    Some(k) => {
                        let _ = write!(out, "{{={k}}}");
                    }
                    None => out.push_str("{guid}"),
                }
                i += 38;
                continue;
            }
        }
        let ch = text[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    mask_key(
        &mask_key(&drop_key(&out, "SaveTag="), "DUID="),
        "PackageID=",
    )
}

fn is_guid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 38
        && b[0] == b'{'
        && b[37] == b'}'
        && b[1..37].iter().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                *c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// `key=value` becomes `key=*` (values that are new on every write).
/// Removes a `key=value;` entry. Enterprise Architect computes `SaveTag`
/// each time it saves a diagram, so a writer leaves it out.
fn drop_key(text: &str, key: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(key) {
        let boundary = pos == 0 || matches!(rest.as_bytes()[pos - 1], b';' | b' ' | b'\'' | b'@');
        if boundary {
            out.push_str(&rest[..pos]);
            let after = &rest[pos..];
            let end = after.find(';').map_or(after.len(), |e| e + 1);
            rest = &after[end..];
        } else {
            out.push_str(&rest[..pos + key.len()]);
            rest = &rest[pos + key.len()..];
        }
    }
    out.push_str(rest);
    out
}

fn mask_key(text: &str, key: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(key) {
        let boundary = pos == 0 || matches!(rest.as_bytes()[pos - 1], b';' | b' ' | b'\'' | b'@');
        out.push_str(&rest[..pos + key.len()]);
        rest = &rest[pos + key.len()..];
        if boundary {
            let end = rest.find([';', '\'']).unwrap_or(rest.len());
            out.push('*');
            rest = &rest[end..];
        }
    }
    out.push_str(rest);
    out
}

impl Snapshot {
    /// Reads every table of a project.
    pub(crate) fn read(path: &Path) -> Result<Self> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .with_context(|| format!("open {}", path.display()))?;
        let table_names: Vec<String> = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name <> 'sqlite_sequence' \
                 ORDER BY name",
            )?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut raw_tables = BTreeMap::new();
        let mut rowids = HashMap::new();
        for t in &table_names {
            raw_tables.insert(t.to_ascii_lowercase(), read_table(&conn, t)?);
            rowids.insert(t.to_ascii_lowercase(), rowid_columns(&conn, t)?);
        }
        let names = names(&raw_tables);
        let mut snapshot = Self::default();
        for (table, (columns, rows)) in raw_tables {
            let rule = RULES.iter().find(|r| r.table == table);
            let mut out = Table {
                columns: columns.clone(),
                rows: BTreeMap::new(),
            };
            for row in rows {
                let mut cells = BTreeMap::new();
                for (column, value) in &row {
                    if VOLATILE.iter().any(|v| v.eq_ignore_ascii_case(column)) {
                        continue;
                    }
                    if rule.is_some_and(|r| r.own_ids.contains(&column.as_str()))
                        || (rule.is_none() && rowids[&table].contains(column))
                    {
                        continue;
                    }
                    let resolved = match rule
                        .and_then(|r| r.refs.iter().find(|(c, _)| c == column).map(|(_, k)| *k))
                    {
                        Some(kind) => names.resolve(kind, value),
                        None if table == "t_object" && column == "PDATA1" && is_package(&row) => {
                            names.resolve(Kind::Package, value)
                        }
                        None => normalize_text(value, &names),
                    };
                    cells.insert(column.clone(), resolved);
                }
                let key = match rule {
                    Some(r) => (r.key)(&Resolved { cells: &cells }),
                    None => cells
                        .values()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join(" | "),
                };
                let mut unique = key.clone();
                let mut n = 2;
                while out.rows.contains_key(&unique) {
                    unique = format!("{key} #{n}");
                    n += 1;
                }
                out.rows.insert(unique, cells);
            }
            snapshot.tables.insert(table, out);
        }
        Ok(snapshot)
    }

    /// Every difference between `self` (left) and `other` (right), limited
    /// to the tables `filter` accepts.
    pub(crate) fn diff(&self, other: &Self, filter: &dyn Fn(&str) -> bool) -> Vec<Difference> {
        let mut out = Vec::new();
        let names: BTreeSet<&String> = self.tables.keys().chain(other.tables.keys()).collect();
        for table in names.into_iter().filter(|t| filter(t)) {
            let (Some(l), Some(r)) = (self.tables.get(table), other.tables.get(table)) else {
                out.push(Difference::Table {
                    table: table.clone(),
                    left_only: self.tables.contains_key(table),
                });
                continue;
            };
            let keyed = RULES.iter().any(|rule| rule.table == table);
            for (key, lrow) in &l.rows {
                match r.rows.get(key) {
                    None => out.push(Difference::Row {
                        table: table.clone(),
                        key: key.clone(),
                        left_only: true,
                        summary: summary(lrow, keyed),
                    }),
                    Some(rrow) => {
                        let columns: BTreeSet<&String> = lrow.keys().chain(rrow.keys()).collect();
                        for c in columns {
                            let lv = lrow.get(c).map_or("<no column>", String::as_str);
                            let rv = rrow.get(c).map_or("<no column>", String::as_str);
                            if lv != rv {
                                out.push(Difference::Column {
                                    table: table.clone(),
                                    key: key.clone(),
                                    column: c.clone(),
                                    left: lv.to_owned(),
                                    right: rv.to_owned(),
                                });
                            }
                        }
                    }
                }
            }
            for (key, rrow) in &r.rows {
                if !l.rows.contains_key(key) {
                    out.push(Difference::Row {
                        table: table.clone(),
                        key: key.clone(),
                        left_only: false,
                        summary: summary(rrow, keyed),
                    });
                }
            }
            let _ = &l.columns;
        }
        out
    }
}

fn is_package(row: &RawRow) -> bool {
    row.get("Object_Type").is_some_and(|t| t == "'Package'")
}

fn summary(row: &BTreeMap<String, Cell>, keyed: bool) -> String {
    if !keyed {
        return String::new();
    }
    row.iter()
        .filter(|(_, v)| *v != "NULL" && *v != "''" && *v != "0")
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The differences as JSON for the report file.
pub(crate) fn to_json(diffs: &[Difference], left: &str, right: &str) -> Value {
    let items: Vec<Value> = diffs
        .iter()
        .map(|d| match d {
            Difference::Table { table, left_only } => json!({
                "kind": "table", "table": table,
                "only_in": if *left_only { left } else { right },
            }),
            Difference::Row {
                table,
                key,
                left_only,
                summary,
            } => json!({
                "kind": "row", "table": table, "key": key,
                "only_in": if *left_only { left } else { right }, "row": summary,
            }),
            Difference::Column {
                table,
                key,
                column,
                left: l,
                right: r,
            } => json!({
                "kind": "column", "table": table, "key": key, "column": column,
                left: l, right: r,
            }),
        })
        .collect();
    json!({ "left": left, "right": right, "differences": items })
}

/// The differences as a Markdown report: per table, rows only on one side,
/// then columns that differ, grouped by column so a value that differs on
/// many rows reads as one finding.
pub(crate) fn to_markdown(diffs: &[Difference], left: &str, right: &str) -> String {
    let mut out = String::new();
    let mut by_table: BTreeMap<&str, Vec<&Difference>> = BTreeMap::new();
    for d in diffs {
        let t = match d {
            Difference::Table { table, .. }
            | Difference::Row { table, .. }
            | Difference::Column { table, .. } => table.as_str(),
        };
        by_table.entry(t).or_default().push(d);
    }
    let _ = writeln!(
        out,
        "{} differences between {left} and {right}.\n",
        diffs.len()
    );
    for (table, list) in by_table {
        let _ = writeln!(out, "## {table}\n");
        for d in &list {
            match d {
                Difference::Table { left_only, .. } => {
                    let _ = writeln!(
                        out,
                        "- table only in {}\n",
                        if *left_only { left } else { right }
                    );
                }
                Difference::Row {
                    key,
                    left_only,
                    summary,
                    ..
                } => {
                    let _ = writeln!(
                        out,
                        "- row only in {}: `{key}`{}",
                        if *left_only { left } else { right },
                        if summary.is_empty() {
                            String::new()
                        } else {
                            format!(" ({summary})")
                        }
                    );
                }
                Difference::Column { .. } => {}
            }
        }
        let mut columns: BTreeMap<(&str, &str, &str), Vec<&str>> = BTreeMap::new();
        for d in &list {
            if let Difference::Column {
                key,
                column,
                left: l,
                right: r,
                ..
            } = d
            {
                columns
                    .entry((column.as_str(), l.as_str(), r.as_str()))
                    .or_default()
                    .push(key.as_str());
            }
        }
        if !columns.is_empty() {
            let _ = writeln!(out, "\n| Column | Rows | {left} | {right} |");
            let _ = writeln!(out, "|---|---|---|---|");
            for ((column, l, r), keys) in columns {
                let rows = if keys.len() > 6 {
                    format!("{} rows: {}, ...", keys.len(), keys[..6].join("; "))
                } else {
                    keys.join("; ")
                };
                let _ = writeln!(out, "| {column} | {} | {} | {} |", md(&rows), md(l), md(r));
            }
        }
        out.push('\n');
    }
    out
}

fn md(s: &str) -> String {
    let s = s.replace('|', "\\|").replace(['\r', '\n'], " ");
    if s.chars().count() > 400 {
        format!("{}...", s.chars().take(400).collect::<String>())
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::{Difference, Snapshot, drop_key, is_guid, mask_key};

    /// Two projects made independently differ only in identifiers, GUIDs
    /// and dates, which the comparison leaves out; a changed column is
    /// reported with its table, row key and both values.
    #[test]
    fn independent_projects_compare_equal_until_a_column_changes() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let (a, b) = (dir.path().join("a.qea"), dir.path().join("b.qea"));
        for path in [&a, &b] {
            drop(oa_repo::SqliteRepository::create(path).expect("new project"));
        }
        let model = |t: &str| t == "t_package";
        let left = Snapshot::read(&a).expect("read a");
        assert_eq!(left.diff(&Snapshot::read(&b).expect("read b"), &model), []);

        Connection::open(&b)
            .expect("open b")
            .execute(
                "UPDATE t_package SET Notes = 'changed' WHERE Parent_ID = 0",
                [],
            )
            .expect("update");
        let diffs = left.diff(&Snapshot::read(&b).expect("read b"), &model);
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert!(
            matches!(&diffs[0], Difference::Column { table, column, .. } if table == "t_package" && column == "Notes"),
            "{diffs:?}"
        );
    }

    #[test]
    fn masks_volatile_style_values() {
        assert_eq!(drop_key("a=1;SaveTag=ABCD;b=2;", "SaveTag="), "a=1;b=2;");
        assert_eq!(drop_key("a=1;", "SaveTag="), "a=1;");
        assert_eq!(mask_key("DUID=1234ABCD;", "DUID="), "DUID=*;");
        assert_eq!(mask_key("XDUID=1;", "DUID="), "XDUID=1;");
    }

    #[test]
    fn recognizes_guids() {
        assert!(is_guid("{EB44855F-3DEA-45e4-A564-B3884913F593}"));
        assert!(!is_guid("{EB44855F-3DEA-45e4-A564-B3884913F59}"));
    }
}
