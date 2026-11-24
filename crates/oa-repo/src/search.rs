//! Project statistics and model search (FR-MCP-020, FR-MCP-026).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use rusqlite::Connection;
use rusqlite::types::Value;
use serde::{Deserialize, Serialize};

use oa_model::{Guid, PackageId};

use crate::error::Result;
use crate::sql::{all, guid, int, one, text};

/// Counts and identity of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectStats {
    /// Number of packages, including root model nodes.
    pub packages: i64,
    /// Number of elements, excluding package twins.
    pub elements: i64,
    /// Number of connectors.
    pub connectors: i64,
    /// Number of diagrams.
    pub diagrams: i64,
    /// Number of attributes.
    pub attributes: i64,
    /// Number of operations.
    pub operations: i64,
    /// The schema release from the `usys_schema` column name, for example
    /// `1558`.
    pub schema_version: Option<String>,
    /// `usys_system.ProjectGUID`.
    pub project_guid: Option<String>,
    /// `true` when the file was created by Open Architect.
    pub created_by_open_architect: bool,
}

pub(crate) fn stats(conn: &Connection) -> Result<ProjectStats> {
    let count = |sql: &str| -> Result<i64> { Ok(conn.query_row(sql, [], |r| r.get(0))?) };
    let schema_version = one(
        conn,
        "SELECT name FROM pragma_table_info('usys_schema') LIMIT 1",
        [],
        |r| r.get::<_, String>(0),
    )?
    .map(|name| name.trim_start_matches(['V', 'v']).to_owned());
    let system = |property: &str| {
        one(
            conn,
            "SELECT Value FROM usys_system WHERE Property = ?1",
            [property],
            |r| text(r, "Value"),
        )
    };
    Ok(ProjectStats {
        packages: count("SELECT COUNT(*) FROM t_package")?,
        elements: count(
            "SELECT COUNT(*) FROM t_object WHERE IFNULL(Object_Type, '') <> 'Package'",
        )?,
        connectors: count("SELECT COUNT(*) FROM t_connector")?,
        diagrams: count("SELECT COUNT(*) FROM t_diagram")?,
        attributes: count("SELECT COUNT(*) FROM t_attribute")?,
        operations: count("SELECT COUNT(*) FROM t_operation")?,
        schema_version,
        project_guid: system("ProjectGUID")?,
        created_by_open_architect: system(crate::store::CREATED_BY_KEY)?.is_some(),
    })
}

/// The kinds of item a search can return.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    /// Packages.
    Package,
    /// Elements.
    Element,
    /// Diagrams.
    Diagram,
    /// Connectors.
    Connector,
    /// Attributes.
    Attribute,
    /// Operations.
    Operation,
}

impl SearchKind {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Package,
        Self::Element,
        Self::Diagram,
        Self::Connector,
        Self::Attribute,
        Self::Operation,
    ];
}

/// A model search. Text matches name, alias and notes case-insensitively;
/// the other fields narrow the result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchQuery {
    /// Text to find; empty matches everything.
    pub text: String,
    /// Kinds to search; empty means all kinds.
    pub kinds: Vec<SearchKind>,
    /// Element type (`Object_Type`) filter; restricts results to elements.
    pub element_type: Option<String>,
    /// Stereotype name filter (elements, connectors, features).
    pub stereotype: Option<String>,
    /// Only items inside this package or its sub-packages.
    pub package: Option<PackageId>,
    /// Element tagged value name, and optionally value, filter.
    pub tag: Option<(String, Option<String>)>,
    /// Element status filter.
    pub status: Option<String>,
    /// Only items modified at or after this `YYYY-MM-DD HH:MM:SS` time.
    pub modified_since: Option<String>,
    /// Maximum number of hits; 0 means 100.
    pub limit: usize,
}

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    /// Kind of item.
    pub kind: SearchKind,
    /// GUID of the item.
    pub guid: Guid,
    /// Name of the item.
    pub name: String,
    /// Element, connector or diagram type; empty for packages and features.
    pub item_type: String,
    /// First stereotype.
    pub stereotype: String,
    /// Package that holds the item, when it has one.
    pub package: Option<PackageId>,
}

fn like_pattern(text: &str) -> String {
    let mut pattern = String::from("%");
    for c in text.chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('%');
    pattern
}

fn package_scope(conn: &Connection, root: PackageId) -> Result<BTreeSet<i64>> {
    let ids = all(
        conn,
        "WITH RECURSIVE s(id) AS (SELECT ?1 UNION SELECT p.Package_ID FROM t_package p \
         JOIN s ON p.Parent_ID = s.id) SELECT id FROM s",
        [root.0],
        |r| r.get::<_, i64>(0),
    )?;
    Ok(ids.into_iter().collect())
}

struct Filter {
    sql: String,
    params: Vec<Value>,
}

impl Filter {
    fn new(base: &str, pattern: &str, columns: &[&str]) -> Self {
        let matches: Vec<String> = columns
            .iter()
            .map(|c| format!("IFNULL({c}, '') LIKE ?1 ESCAPE '\\'"))
            .collect();
        Self {
            sql: format!("{base} AND ({})", matches.join(" OR ")),
            params: vec![Value::Text(pattern.to_owned())],
        }
    }

    /// Appends `clause`, numbering its `?` placeholders after the existing
    /// parameters.
    fn and(&mut self, clause: &str, values: Vec<Value>) {
        let mut numbered = String::with_capacity(clause.len() + 8);
        for c in clause.chars() {
            numbered.push(c);
            if c == '?' {
                let _ = write!(numbered, "{}", self.params.len() + 1);
                self.params.push(Value::Null);
            }
        }
        let start = self.params.len() - values.len();
        for (slot, value) in self.params[start..].iter_mut().zip(values) {
            *slot = value;
        }
        let _ = write!(self.sql, " AND {numbered}");
    }

    fn scope(&mut self, column: &str, scope: Option<&BTreeSet<i64>>) {
        if let Some(scope) = scope {
            let list: Vec<String> = scope.iter().map(ToString::to_string).collect();
            let _ = write!(self.sql, " AND {column} IN ({})", list.join(","));
        }
    }
}

fn stereotype_clause(column: &str, guid_column: &str) -> String {
    format!(
        "(IFNULL({column}, '') = ? OR EXISTS (SELECT 1 FROM t_xref x WHERE x.Client = {guid_column} \
         AND x.Name = 'Stereotypes' AND x.Description LIKE ? ESCAPE '\\'))"
    )
}

fn stereotype_values(name: &str) -> Vec<Value> {
    vec![
        Value::Text(name.to_owned()),
        Value::Text(like_pattern(&format!("Name={name};"))),
    ]
}

#[expect(clippy::too_many_lines, reason = "one query block per item kind")]
pub(crate) fn search(conn: &Connection, query: &SearchQuery) -> Result<Vec<SearchHit>> {
    let limit = if query.limit == 0 { 100 } else { query.limit };
    let pattern = like_pattern(&query.text);
    let scope = query.package.map(|p| package_scope(conn, p)).transpose()?;
    let wants = |kind: SearchKind| {
        (query.kinds.is_empty() || query.kinds.contains(&kind))
            && (query.element_type.is_none() || kind == SearchKind::Element)
            && (query.tag.is_none() && query.status.is_none() || kind == SearchKind::Element)
    };
    let mut hits = Vec::new();
    let mut run = |kind: SearchKind, filter: Filter| -> Result<()> {
        let sql = format!("{} LIMIT {limit}", filter.sql);
        hits.extend(all(
            conn,
            &sql,
            rusqlite::params_from_iter(filter.params),
            |r| {
                let package = int(r, "P")?;
                Ok(SearchHit {
                    kind,
                    guid: guid(r, "G")?,
                    name: text(r, "N")?,
                    item_type: text(r, "T")?,
                    stereotype: text(r, "S")?,
                    package: (package != 0).then_some(PackageId(package)),
                })
            },
        )?);
        Ok(())
    };

    if wants(SearchKind::Package) {
        let mut f = Filter::new(
            "SELECT p.ea_guid AS G, p.Name AS N, '' AS T, IFNULL(o.Stereotype, '') AS S, \
             p.Package_ID AS P FROM t_package p LEFT JOIN t_object o ON o.ea_guid = p.ea_guid \
             AND o.Object_Type = 'Package' WHERE 1 = 1",
            &pattern,
            &["p.Name", "p.Notes", "o.Alias"],
        );
        f.scope("p.Package_ID", scope.as_ref());
        if let Some(s) = &query.stereotype {
            f.and(
                &stereotype_clause("o.Stereotype", "p.ea_guid"),
                stereotype_values(s),
            );
        }
        if let Some(since) = &query.modified_since {
            f.and("p.ModifiedDate >= ?", vec![Value::Text(since.clone())]);
        }
        run(SearchKind::Package, f)?;
    }
    if wants(SearchKind::Element) {
        let mut f = Filter::new(
            "SELECT ea_guid AS G, Name AS N, Object_Type AS T, IFNULL(Stereotype, '') AS S, \
             Package_ID AS P FROM t_object WHERE IFNULL(Object_Type, '') <> 'Package'",
            &pattern,
            &["Name", "Alias", "Note", "PDATA5"],
        );
        f.scope("Package_ID", scope.as_ref());
        if let Some(t) = &query.element_type {
            f.and("Object_Type = ?", vec![Value::Text(t.clone())]);
        }
        if let Some(s) = &query.stereotype {
            f.and(
                &stereotype_clause("Stereotype", "t_object.ea_guid"),
                stereotype_values(s),
            );
        }
        if let Some(status) = &query.status {
            f.and("Status = ?", vec![Value::Text(status.clone())]);
        }
        if let Some(since) = &query.modified_since {
            f.and("ModifiedDate >= ?", vec![Value::Text(since.clone())]);
        }
        if let Some((name, value)) = &query.tag {
            match value {
                Some(value) => f.and(
                    "EXISTS (SELECT 1 FROM t_objectproperties tp WHERE tp.Object_ID = t_object.Object_ID \
                     AND tp.Property = ? AND (tp.Value = ? OR (tp.Value = '<memo>' AND tp.Notes = ?)))",
                    vec![
                        Value::Text(name.clone()),
                        Value::Text(value.clone()),
                        Value::Text(value.clone()),
                    ],
                ),
                None => f.and(
                    "EXISTS (SELECT 1 FROM t_objectproperties tp WHERE tp.Object_ID = t_object.Object_ID \
                     AND tp.Property = ?)",
                    vec![Value::Text(name.clone())],
                ),
            }
        }
        run(SearchKind::Element, f)?;
    }
    if wants(SearchKind::Diagram) {
        let mut f = Filter::new(
            "SELECT ea_guid AS G, Name AS N, Diagram_Type AS T, IFNULL(Stereotype, '') AS S, \
             Package_ID AS P FROM t_diagram WHERE 1 = 1",
            &pattern,
            &["Name", "Notes"],
        );
        f.scope("Package_ID", scope.as_ref());
        if let Some(s) = &query.stereotype {
            f.and("IFNULL(Stereotype, '') = ?", vec![Value::Text(s.clone())]);
        }
        if let Some(since) = &query.modified_since {
            f.and("ModifiedDate >= ?", vec![Value::Text(since.clone())]);
        }
        run(SearchKind::Diagram, f)?;
    }
    if wants(SearchKind::Connector) && query.modified_since.is_none() {
        let mut f = Filter::new(
            "SELECT c.ea_guid AS G, IFNULL(c.Name, '') AS N, c.Connector_Type AS T, \
             IFNULL(c.Stereotype, '') AS S, IFNULL(o.Package_ID, 0) AS P FROM t_connector c \
             LEFT JOIN t_object o ON o.Object_ID = c.Start_Object_ID WHERE 1 = 1",
            &pattern,
            &["c.Name", "c.Notes"],
        );
        f.scope("o.Package_ID", scope.as_ref());
        if let Some(s) = &query.stereotype {
            f.and(
                &stereotype_clause("c.Stereotype", "c.ea_guid"),
                stereotype_values(s),
            );
        }
        run(SearchKind::Connector, f)?;
    }
    for (kind, table) in [
        (SearchKind::Attribute, "t_attribute"),
        (SearchKind::Operation, "t_operation"),
    ] {
        if wants(kind) && query.modified_since.is_none() {
            let mut f = Filter::new(
                &format!(
                    "SELECT a.ea_guid AS G, a.Name AS N, '' AS T, IFNULL(a.Stereotype, '') AS S, \
                     IFNULL(o.Package_ID, 0) AS P FROM {table} a \
                     LEFT JOIN t_object o ON o.Object_ID = a.Object_ID WHERE 1 = 1"
                ),
                &pattern,
                &["a.Name", "a.Notes"],
            );
            f.scope("o.Package_ID", scope.as_ref());
            if let Some(s) = &query.stereotype {
                f.and(
                    &stereotype_clause("a.Stereotype", "a.ea_guid"),
                    stereotype_values(s),
                );
            }
            run(kind, f)?;
        }
    }
    hits.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.kind.cmp(&b.kind))
    });
    hits.truncate(limit);
    Ok(hits)
}
