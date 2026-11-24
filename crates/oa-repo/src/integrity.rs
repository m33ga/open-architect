//! The project integrity check (SRS 2.8, FR-REPO-105 to FR-REPO-110).
//!
//! The check looks only at repository structure, never at modeling language
//! rules (FR-REPO-110). Report mode lists findings with the action recover
//! mode would take; recover mode applies those actions inside the caller's
//! transaction, so it is undoable and atomic.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fmt::Write as _;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use oa_model::{ElementId, Guid, Package, PackageId};

use crate::api::{ModelRead, ModelWrite};
use crate::error::{Error, Result};
use crate::read::HasConn;
use crate::sql::{all, text};
use crate::write::Writer;

/// The checks of the integrity dialog (FR-REPO-105).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    /// Package tree and package twins.
    PackageStructure,
    /// Element ownership.
    ObjectStructure,
    /// Feature and tag ownership.
    ObjectFeatures,
    /// Missing, malformed and duplicate GUIDs.
    AllGuids,
    /// Diagram content and cross reference rows.
    CrossReferences,
    /// Connector ends.
    Connectors,
}

impl fmt::Display for CheckKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PackageStructure => "Package Structure",
            Self::ObjectStructure => "Object Structure",
            Self::ObjectFeatures => "Object Features",
            Self::AllGuids => "All GUIDs",
            Self::CrossReferences => "Cross References",
            Self::Connectors => "Connectors",
        })
    }
}

/// What recover mode does about a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Delete the row and what it owns.
    Delete,
    /// Move the item under the `_Recovered_` package (FR-REPO-108).
    MoveToRecovered,
    /// Clear a dangling owner reference.
    ClearParent,
    /// Create or resynchronise the package element twin.
    RepairTwin,
    /// Give the item a new GUID.
    NewGuid,
    /// Nothing is done automatically.
    ReportOnly,
}

/// One problem found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// The check that found it.
    pub check: CheckKind,
    /// The table holding the bad row.
    pub table: String,
    /// The row key, as text.
    pub key: String,
    /// What is wrong.
    pub problem: String,
    /// What recover mode does.
    pub action: Action,
}

/// The result of an integrity check.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrityReport {
    /// Problems found, grouped by check.
    pub findings: Vec<Finding>,
    /// Number of findings fixed (recover mode only).
    pub fixed: usize,
}

impl IntegrityReport {
    /// `true` when nothing was found.
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }

    /// The report as log lines, one per finding (FR-REPO-109).
    pub fn to_log(&self) -> String {
        let mut out = String::new();
        for f in &self.findings {
            let _ = writeln!(
                out,
                "[{}] {} {}: {} (action: {:?})",
                f.check, f.table, f.key, f.problem, f.action
            );
        }
        let _ = writeln!(
            out,
            "{} finding(s), {} fixed",
            self.findings.len(),
            self.fixed
        );
        out
    }
}

/// Name of the package that receives recovered items.
pub const RECOVERED_PACKAGE: &str = "_Recovered_";

const GUID_TABLES: &[(&str, &str)] = &[
    ("t_package", "Package_ID"),
    ("t_object", "Object_ID"),
    ("t_diagram", "Diagram_ID"),
    ("t_connector", "Connector_ID"),
    ("t_attribute", "ID"),
    ("t_operation", "OperationID"),
];

struct Checker<'c> {
    conn: &'c Connection,
    findings: Vec<Finding>,
}

impl Checker<'_> {
    fn rows(
        &mut self,
        check: CheckKind,
        table: &str,
        action: Action,
        problem: &str,
        sql: &str,
    ) -> Result<()> {
        let keys = all(self.conn, sql, [], |r| text(r, "K"))?;
        for key in keys {
            self.findings.push(Finding {
                check,
                table: table.to_owned(),
                key,
                problem: problem.to_owned(),
                action,
            });
        }
        Ok(())
    }

    fn package_cycles(&mut self) -> Result<()> {
        let parents: HashMap<i64, i64> = all(
            self.conn,
            "SELECT Package_ID, IFNULL(Parent_ID, 0) FROM t_package",
            [],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )?
        .into_iter()
        .collect();
        for &start in parents.keys() {
            let mut seen = HashSet::new();
            let mut at = start;
            while let Some(&parent) = parents.get(&at) {
                if parent == 0 {
                    break;
                }
                if !seen.insert(at) || parent == start {
                    self.findings.push(Finding {
                        check: CheckKind::PackageStructure,
                        table: "t_package".to_owned(),
                        key: start.to_string(),
                        problem: "package is its own ancestor".to_owned(),
                        action: Action::MoveToRecovered,
                    });
                    break;
                }
                at = parent;
            }
        }
        Ok(())
    }

    fn guids(&mut self) -> Result<()> {
        let mut owners: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for (table, key) in GUID_TABLES {
            for (id, guid) in all(
                self.conn,
                &format!("SELECT {key} AS K, ea_guid AS G FROM {table}"),
                [],
                |r| Ok((text(r, "K")?, text(r, "G")?)),
            )? {
                if guid.is_empty() {
                    self.findings.push(Finding {
                        check: CheckKind::AllGuids,
                        table: (*table).to_owned(),
                        key: id,
                        problem: "missing GUID".to_owned(),
                        action: Action::NewGuid,
                    });
                    continue;
                }
                if !Guid::from_stored(&guid).is_well_formed() {
                    self.findings.push(Finding {
                        check: CheckKind::AllGuids,
                        table: (*table).to_owned(),
                        key: id.clone(),
                        problem: format!("malformed GUID {guid}"),
                        action: Action::ReportOnly,
                    });
                }
                owners
                    .entry(guid.to_ascii_uppercase())
                    .or_default()
                    .push(((*table).to_owned(), id));
            }
        }
        for (guid, mut rows) in owners {
            // A package and its element twin share a GUID by design.
            rows.retain(|(table, _)| table != "t_package");
            if rows.len() > 1 {
                for (table, id) in rows.iter().skip(1) {
                    self.findings.push(Finding {
                        check: CheckKind::AllGuids,
                        table: table.clone(),
                        key: id.clone(),
                        problem: format!("duplicate GUID {guid}"),
                        action: Action::NewGuid,
                    });
                }
            }
        }
        Ok(())
    }
}

/// Runs every check without changing anything.
#[expect(
    clippy::too_many_lines,
    reason = "a flat list of independent structural checks"
)]
pub(crate) fn check(conn: &Connection) -> Result<IntegrityReport> {
    use Action::{ClearParent, Delete, MoveToRecovered, RepairTwin};
    use CheckKind::{
        Connectors, CrossReferences, ObjectFeatures, ObjectStructure, PackageStructure,
    };
    let mut c = Checker {
        conn,
        findings: Vec::new(),
    };
    c.rows(
        PackageStructure,
        "t_package",
        MoveToRecovered,
        "parent package does not exist",
        "SELECT Package_ID AS K FROM t_package p WHERE IFNULL(Parent_ID, 0) <> 0 \
         AND NOT EXISTS (SELECT 1 FROM t_package q WHERE q.Package_ID = p.Parent_ID)",
    )?;
    c.package_cycles()?;
    c.rows(PackageStructure, "t_package", RepairTwin, "package element twin is missing",
        "SELECT Package_ID AS K FROM t_package p WHERE IFNULL(Parent_ID, 0) <> 0 \
         AND NOT EXISTS (SELECT 1 FROM t_object o WHERE o.ea_guid = p.ea_guid AND o.Object_Type = 'Package')")?;
    c.rows(
        PackageStructure,
        "t_package",
        RepairTwin,
        "package element twin does not match its package",
        "SELECT p.Package_ID AS K FROM t_package p JOIN t_object o ON o.ea_guid = p.ea_guid \
         AND o.Object_Type = 'Package' WHERE IFNULL(o.Name, '') <> IFNULL(p.Name, '') \
         OR o.Package_ID <> p.Parent_ID OR IFNULL(o.PDATA1, '') <> CAST(p.Package_ID AS TEXT)",
    )?;
    c.rows(
        ObjectStructure,
        "t_object",
        MoveToRecovered,
        "owning package does not exist",
        "SELECT Object_ID AS K FROM t_object o WHERE IFNULL(Object_Type, '') <> 'Package' \
         AND NOT EXISTS (SELECT 1 FROM t_package p WHERE p.Package_ID = o.Package_ID)",
    )?;
    c.rows(
        ObjectStructure,
        "t_object",
        Delete,
        "package element without a package",
        "SELECT Object_ID AS K FROM t_object o WHERE Object_Type = 'Package' \
         AND NOT EXISTS (SELECT 1 FROM t_package p WHERE p.ea_guid = o.ea_guid)",
    )?;
    c.rows(
        ObjectStructure,
        "t_object",
        ClearParent,
        "parent element does not exist",
        "SELECT Object_ID AS K FROM t_object o WHERE IFNULL(ParentID, 0) <> 0 \
         AND NOT EXISTS (SELECT 1 FROM t_object p WHERE p.Object_ID = o.ParentID)",
    )?;
    for (table, owner_column, problem, owner_table, owner_key) in [
        (
            "t_attribute",
            "Object_ID",
            "attribute owner does not exist",
            "t_object",
            "Object_ID",
        ),
        (
            "t_operation",
            "Object_ID",
            "operation owner does not exist",
            "t_object",
            "Object_ID",
        ),
        (
            "t_operationparams",
            "OperationID",
            "parameter operation does not exist",
            "t_operation",
            "OperationID",
        ),
        (
            "t_objectproperties",
            "Object_ID",
            "tagged value owner does not exist",
            "t_object",
            "Object_ID",
        ),
        (
            "t_attributetag",
            "ElementID",
            "tagged value owner does not exist",
            "t_attribute",
            "ID",
        ),
        (
            "t_operationtag",
            "ElementID",
            "tagged value owner does not exist",
            "t_operation",
            "OperationID",
        ),
        (
            "t_connectortag",
            "ElementID",
            "tagged value owner does not exist",
            "t_connector",
            "Connector_ID",
        ),
    ] {
        c.rows(
            ObjectFeatures,
            table,
            Delete,
            problem,
            &format!(
                "SELECT rowid AS K FROM {table} f WHERE NOT EXISTS \
             (SELECT 1 FROM {owner_table} o WHERE o.{owner_key} = f.{owner_column})"
            ),
        )?;
    }
    c.guids()?;
    c.rows(
        CrossReferences,
        "t_diagram",
        MoveToRecovered,
        "owning package does not exist",
        "SELECT Diagram_ID AS K FROM t_diagram d WHERE NOT EXISTS \
         (SELECT 1 FROM t_package p WHERE p.Package_ID = d.Package_ID)",
    )?;
    c.rows(
        CrossReferences,
        "t_diagram",
        ClearParent,
        "owning element does not exist",
        "SELECT Diagram_ID AS K FROM t_diagram d WHERE IFNULL(ParentID, 0) <> 0 AND NOT EXISTS \
         (SELECT 1 FROM t_object o WHERE o.Object_ID = d.ParentID)",
    )?;
    c.rows(
        CrossReferences,
        "t_diagramobjects",
        Delete,
        "diagram or element does not exist",
        "SELECT Instance_ID AS K FROM t_diagramobjects d WHERE \
         NOT EXISTS (SELECT 1 FROM t_diagram g WHERE g.Diagram_ID = d.Diagram_ID) \
         OR NOT EXISTS (SELECT 1 FROM t_object o WHERE o.Object_ID = d.Object_ID)",
    )?;
    c.rows(
        CrossReferences,
        "t_diagramlinks",
        Delete,
        "diagram or connector does not exist",
        "SELECT Instance_ID AS K FROM t_diagramlinks d WHERE \
         NOT EXISTS (SELECT 1 FROM t_diagram g WHERE g.Diagram_ID = d.DiagramID) \
         OR NOT EXISTS (SELECT 1 FROM t_connector c WHERE c.Connector_ID = d.ConnectorID)",
    )?;
    c.rows(CrossReferences, "t_xref", Delete, "cross reference owner does not exist",
        "SELECT XrefID AS K FROM t_xref x WHERE x.Name IN ('Stereotypes', 'CustomProperties', 'MOFProps') \
         AND NOT EXISTS (SELECT 1 FROM t_object o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_package o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_diagram o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_connector o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_attribute o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_operation o WHERE o.ea_guid = x.Client) \
         AND NOT EXISTS (SELECT 1 FROM t_operationparams o WHERE o.ea_guid = x.Client)")?;
    c.rows(
        Connectors,
        "t_connector",
        Delete,
        "source or target element does not exist",
        "SELECT Connector_ID AS K FROM t_connector c WHERE \
         NOT EXISTS (SELECT 1 FROM t_object o WHERE o.Object_ID = c.Start_Object_ID) \
         OR NOT EXISTS (SELECT 1 FROM t_object o WHERE o.Object_ID = c.End_Object_ID)",
    )?;
    Ok(IntegrityReport {
        findings: c.findings,
        fixed: 0,
    })
}

fn recovered_package<W: ModelWrite + ?Sized>(w: &mut W) -> Result<PackageId> {
    let roots = w.root_packages()?;
    let root = match roots.first() {
        Some(root) => root.id,
        None => w.insert_package(&Package::new("Model", None))?,
    };
    if let Some(existing) = w
        .child_packages(root)?
        .into_iter()
        .find(|p| p.name == RECOVERED_PACKAGE)
    {
        return Ok(existing.id);
    }
    w.insert_package(&Package::new(RECOVERED_PACKAGE, Some(root)))
}

/// Applies the automatic action of one finding. Returns whether it was fixed;
/// a row already removed by an earlier fix counts as not fixed.
fn fix(w: &mut Writer<'_>, finding: &Finding) -> Result<bool> {
    use rusqlite::params;
    let key: i64 = finding.key.parse().unwrap_or(0);
    Ok(match (&finding.action, finding.table.as_str()) {
        (Action::MoveToRecovered, "t_package") => {
            let target = recovered_package(w)?;
            let mut package = w.package(PackageId(key))?;
            package.parent = Some(target);
            w.update_package(&package)?;
            true
        }
        (Action::MoveToRecovered, "t_object") => {
            let target = recovered_package(w)?;
            let mut element = w.element(ElementId(key))?;
            element.package = target;
            element.parent = None;
            w.update_element(&element)?;
            true
        }
        (Action::MoveToRecovered, "t_diagram") => {
            let target = recovered_package(w)?;
            let mut diagram = w.diagram(oa_model::DiagramId(key))?;
            diagram.package = target;
            w.update_diagram(&diagram)?;
            true
        }
        (Action::RepairTwin, "t_package") => {
            let package = w.package(PackageId(key))?;
            match (package.element, package.parent) {
                (Some(twin), Some(parent)) => {
                    w.update(
                        "t_object",
                        "Name = ?, Package_ID = ?, PDATA1 = ?",
                        params![package.name, parent.0, package.id.0.to_string()],
                        "Object_ID = ?",
                        params![twin.0],
                    )?;
                }
                // Without a twin, rewriting the package creates one.
                _ => w.update_package(&package)?,
            }
            true
        }
        (Action::ClearParent, "t_object") => {
            w.update(
                "t_object",
                "ParentID = 0",
                &[],
                "Object_ID = ?",
                params![key],
            )? > 0
        }
        (Action::ClearParent, "t_diagram") => {
            w.update(
                "t_diagram",
                "ParentID = 0",
                &[],
                "Diagram_ID = ?",
                params![key],
            )? > 0
        }
        (Action::Delete, "t_connector") => {
            w.delete_connector(oa_model::ConnectorId(key))?;
            true
        }
        (Action::Delete, "t_diagramobjects" | "t_diagramlinks") => {
            w.delete(&finding.table, "Instance_ID = ?", params![key])? > 0
        }
        (Action::Delete, "t_xref") => w.delete("t_xref", "XrefID = ?", params![finding.key])? > 0,
        (Action::Delete, "t_object") => w.delete("t_object", "Object_ID = ?", params![key])? > 0,
        (Action::Delete, table) => w.delete(table, "rowid = ?", params![key])? > 0,
        (Action::NewGuid, table) => match GUID_TABLES.iter().find(|(t, _)| *t == table) {
            Some((_, column)) => {
                w.update(
                    table,
                    "ea_guid = ?",
                    params![Guid::new_random().as_str()],
                    &format!("{column} = ?"),
                    params![key],
                )? > 0
            }
            None => false,
        },
        _ => false,
    })
}

/// Runs the check and fixes every finding that has an automatic action.
pub(crate) fn recover(w: &mut Writer<'_>) -> Result<IntegrityReport> {
    let mut report = check(w.conn())?;
    let mut fixed = 0;
    for finding in &report.findings {
        match fix(w, finding) {
            Ok(true) => fixed += 1,
            Ok(false) | Err(Error::NotFound { .. }) => {}
            Err(other) => return Err(other),
        }
    }
    report.fixed = fixed;
    Ok(report)
}
