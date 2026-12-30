//! Write operations inside a transaction.
//!
//! Every operation keeps the storage invariants the research lists: the
//! package and element twin rule (research section 6), contiguous feature
//! positions, cascading deletes of everything an item owns, and minimal
//! updates that leave untouched columns as they are (FR-REPO-144).
//!
//! All row writes go through [`Writer::insert`], [`Writer::update`] and
//! [`Writer::delete`], which record full before and after row images in the
//! journal that becomes the transaction's change set.

use std::cell::RefCell;
use std::collections::HashMap;

use rusqlite::types::Value;
use rusqlite::{Connection, ToSql, params};

use oa_model::codec::{Stereotype, StereotypeList};
use oa_model::{
    Attribute, AttributeId, Connector, ConnectorId, Constraint, ConstraintOwner, Diagram,
    DiagramId, DiagramLink, DiagramLinkId, DiagramObject, DiagramObjectId, Element, ElementId,
    ElementType, Guid, Operation, OperationId, Package, PackageId, Parameter, StereotypeOwner,
    TagId, TagOwner, TaggedValue,
};

use crate::api::{ModelRead, ModelWrite};
use crate::changes::{RowChange, row_image};
use crate::error::{Error, ItemKind, Result};
use crate::integrity::{IntegrityReport, recover};
use crate::read::{
    HasConn, PARAMETER_BASE_CLASS, StereoTarget, TagTable, stereo_target, tag_table,
};
use crate::rows;
use crate::sql::{Column, all, i, now, one, q, t, text};

/// Write access bound to an open transaction.
pub(crate) struct Writer<'c> {
    conn: &'c Connection,
    now: String,
    journal: RefCell<Vec<RowChange>>,
    /// The next free position per position query and owner, so a batch
    /// that creates many items in one owner reads the largest position
    /// once instead of once per item (a package of 50,000 elements).
    positions: RefCell<HashMap<(&'static str, i64, i64), i64>>,
}

impl HasConn for Writer<'_> {
    fn conn(&self) -> &Connection {
        self.conn
    }
}

/// The `CustomProperties` cross reference Enterprise Architect writes for
/// every attribute: the `isID` flag, off.
const ATTRIBUTE_CUSTOM_PROPERTIES: &str =
    "@PROP=@NAME=isID@ENDNAME;@TYPE=Boolean@ENDTYPE;@VALU=0@ENDVALU;@PRMT=@ENDPRMT;@ENDPROP;";

/// Stereotypes Enterprise Architect builds in rather than defines in
/// `t_stereotypes`, with the GUID it writes for them (observed in
/// Enterprise Architect 17.2's automation interface).
const BUILT_IN_STEREOTYPES: &[(&str, &str)] = &[
    ("datastore", "{15CD3734-85C7-47f2-970B-5195665C6E5F}"),
    ("derived", "{4E970150-8BD2-4ef5-A089-C5D9901455A5}"),
    ("manifest", "{558EECE1-B698-4d30-8382-2D2E0551B00D}"),
];

/// The `MOFProps` cross reference Enterprise Architect writes for an
/// extend relationship: its extension location.
const EXTENSION_LOCATION: (&str, &str) = ("extensionLocation", "-1;0;0");

/// The grid settings that start the `CustomProperties` cross reference
/// of a new diagram.
const DIAGRAM_GRID: &str = "DGS=On=0:CNT=8:W=120:H=40:SG=0:SGH=0:AEB=0:;AR=0;DCL=0;";
/// The swimlane font that ends it.
const DIAGRAM_SWIMLANE_FONT: &str = "SwimlaneFont=lfh:-13,lfw:0,lfi:0,lfu:0,lfs:0,\
lfface:Calibri,lfe:0,lfo:0,lfchar:1,lfop:0,lfcp:0,lfq:0,lfpf=0,lfWidth=0;;";

/// The `t_stereotypes.AppliesTo` value for an element or connector type.
fn applies_to(kind: &str) -> String {
    match kind {
        "Dependency" | "Abstraction" | "Usage" | "Realisation" | "Realization" => {
            "dependency".to_owned()
        }
        "UseCase" => "uses".to_owned(),
        other => other.to_ascii_lowercase(),
    }
}

/// Element compartment tables keyed by `Object_ID` that die with the element.
const ELEMENT_OWNED_TABLES: &[&str] = &[
    "t_objectproperties",
    "t_objectconstraint",
    "t_objectrequires",
    "t_objectscenarios",
    "t_objecttests",
    "t_objectfiles",
    "t_objectresource",
    "t_objectrisks",
    "t_objectmetrics",
    "t_objecteffort",
    "t_objectproblems",
    "t_objecttrx",
];

fn set_dates(columns: &mut [Column], now: &str) {
    for (name, value) in columns.iter_mut() {
        if (*name == "CreatedDate" || *name == "ModifiedDate") && *value == Value::Null {
            *value = Value::Text(now.to_owned());
        }
    }
}

fn changed_columns<'a>(old: &[Column], new: &'a [Column]) -> Vec<&'a Column> {
    new.iter()
        .filter(|(name, value)| {
            old.iter()
                .find(|(n, _)| n == name)
                .is_none_or(|(_, v)| v != value)
        })
        .collect()
}

impl<'c> Writer<'c> {
    pub(crate) fn new(conn: &'c Connection) -> Result<Self> {
        Ok(Self {
            conn,
            now: now(conn)?,
            journal: RefCell::new(Vec::new()),
            positions: RefCell::new(HashMap::new()),
        })
    }

    /// The recorded row writes, in order.
    pub(crate) fn into_journal(self) -> Vec<RowChange> {
        self.journal.into_inner()
    }

    fn rowids(&self, table: &str, filter: &str, values: &[&dyn ToSql]) -> Result<Vec<i64>> {
        all(
            self.conn,
            &format!("SELECT rowid FROM {table} WHERE {filter} ORDER BY rowid"),
            values,
            |r| r.get(0),
        )
    }

    /// Inserts a row and records it.
    pub(crate) fn insert(&self, table: &str, columns: &[Column]) -> Result<i64> {
        let names: Vec<String> = columns.iter().map(|(n, _)| q(n)).collect();
        let marks: Vec<&str> = columns.iter().map(|_| "?").collect();
        self.conn
            .prepare_cached(&format!(
                "INSERT INTO {table} ({}) VALUES ({})",
                names.join(", "),
                marks.join(", ")
            ))?
            .execute(rusqlite::params_from_iter(columns.iter().map(|(_, v)| v)))?;
        let rowid = self.conn.last_insert_rowid();
        let after = row_image(self.conn, table, rowid)?;
        self.journal.borrow_mut().push(RowChange {
            table: table.to_owned(),
            rowid,
            before: None,
            after,
        });
        Ok(rowid)
    }

    /// Updates every row matching `filter` with `set` (`col = ?` pairs whose
    /// values are `set_values`) and records each row. Returns the count.
    pub(crate) fn update(
        &self,
        table: &str,
        set: &str,
        set_values: &[&dyn ToSql],
        filter: &str,
        filter_values: &[&dyn ToSql],
    ) -> Result<usize> {
        let ids = self.rowids(table, filter, filter_values)?;
        let sql = format!("UPDATE {table} SET {set} WHERE rowid = ?");
        for &rowid in &ids {
            let before = row_image(self.conn, table, rowid)?;
            let mut values: Vec<&dyn ToSql> = set_values.to_vec();
            values.push(&rowid);
            self.conn.prepare_cached(&sql)?.execute(values.as_slice())?;
            let after = row_image(self.conn, table, rowid)?;
            if before != after {
                self.journal.borrow_mut().push(RowChange {
                    table: table.to_owned(),
                    rowid,
                    before,
                    after,
                });
            }
        }
        Ok(ids.len())
    }

    /// Deletes every row matching `filter` and records each. Returns the
    /// count.
    pub(crate) fn delete(&self, table: &str, filter: &str, values: &[&dyn ToSql]) -> Result<usize> {
        let ids = self.rowids(table, filter, values)?;
        let sql = format!("DELETE FROM {table} WHERE rowid = ?1");
        for &rowid in &ids {
            let before = row_image(self.conn, table, rowid)?;
            self.conn.prepare_cached(&sql)?.execute([rowid])?;
            self.journal.borrow_mut().push(RowChange {
                table: table.to_owned(),
                rowid,
                before,
                after: None,
            });
        }
        Ok(ids.len())
    }

    /// Writes the columns that differ between `old` and `new`, stamping
    /// `ModifiedDate` when asked. Returns whether anything changed.
    fn update_columns(
        &self,
        table: &str,
        key: (&str, &Value),
        old: &[Column],
        new: &[Column],
        stamp: bool,
    ) -> Result<bool> {
        let changed = changed_columns(old, new);
        if changed.is_empty() {
            return Ok(false);
        }
        let mut sets: Vec<String> = changed
            .iter()
            .map(|(n, _)| format!("{} = ?", q(n)))
            .collect();
        let mut values: Vec<&dyn ToSql> = changed.iter().map(|(_, v)| v as &dyn ToSql).collect();
        if stamp && !changed.iter().any(|(n, _)| *n == "ModifiedDate") {
            sets.push("ModifiedDate = ?".to_owned());
            values.push(&self.now);
        }
        self.update(
            table,
            &sets.join(", "),
            &values,
            &format!("{} = ?", q(key.0)),
            &[key.1],
        )?;
        Ok(true)
    }

    /// The position of a new item in the owner (a, b), from the largest
    /// one sql finds ([`oa_model::next_position`]: 0 until the siblings are
    /// ordered by hand); sql takes ?1 and, when it names it, ?2.
    fn next_position(&self, sql: &'static str, a: i64, b: i64) -> Result<i64> {
        let key = (sql, a, b);
        if let Some(next) = self.positions.borrow_mut().get_mut(&key) {
            if *next == 0 {
                return Ok(0);
            }
            *next += 1;
            return Ok(*next - 1);
        }
        let largest = if sql.contains("?2") {
            self.conn
                .query_row(sql, params![a, b], |r| r.get::<_, Option<i64>>(0))?
        } else {
            self.conn
                .query_row(sql, params![a], |r| r.get::<_, Option<i64>>(0))?
        };
        let next = oa_model::next_position(largest);
        self.positions
            .borrow_mut()
            .insert(key, if next == 0 { 0 } else { next + 1 });
        Ok(next)
    }

    /// The stereotypes with the GUID of their definition added where
    /// Enterprise Architect writes one: a stereotype named without a
    /// profile that the project defines in `t_stereotypes` (preferring the
    /// definition for the owner's type) or that Enterprise Architect
    /// builds in.
    fn with_definition_guids(
        &self,
        target: &StereoTarget,
        stereotypes: &[Stereotype],
    ) -> Result<Vec<Stereotype>> {
        let applies_to = match target.table {
            "t_object" | "t_connector" => {
                let column = if target.table == "t_object" {
                    "Object_Type"
                } else {
                    "Connector_Type"
                };
                let kind = one(
                    self.conn,
                    &format!(
                        "SELECT {column} AS K FROM {} WHERE {} = ?1",
                        target.table, target.key_column
                    ),
                    [target.key],
                    |r| text(r, "K"),
                )?
                .unwrap_or_default();
                applies_to(&kind)
            }
            "t_attribute" => "attribute".to_owned(),
            "t_operation" => "operation".to_owned(),
            _ => String::new(),
        };
        let mut out = stereotypes.to_vec();
        for s in &mut out {
            if s.definition_guid().is_some() || s.fq_name().is_some() || s.name().is_empty() {
                continue;
            }
            let defined = one(
                self.conn,
                "SELECT ea_guid AS G FROM t_stereotypes WHERE Stereotype = ?1 \
                 ORDER BY LOWER(IFNULL(AppliesTo, '')) = ?2 DESC, rowid LIMIT 1",
                params![s.name(), applies_to],
                |r| text(r, "G"),
            )?
            .filter(|g| !g.is_empty());
            let built_in = || {
                BUILT_IN_STEREOTYPES
                    .iter()
                    .find(|(name, _)| *name == s.name())
                    .map(|(_, guid)| (*guid).to_owned())
            };
            if let Some(guid) = defined.or_else(built_in) {
                s.set_definition_guid(&guid);
            }
        }
        Ok(out)
    }

    fn delete_xrefs(&self, guid: &Guid) -> Result<()> {
        self.delete("t_xref", "Client = ?", params![guid.as_str()])?;
        Ok(())
    }

    fn insert_element_row(&self, element: &Element) -> Result<ElementId> {
        let mut columns = rows::element_columns(element);
        set_dates(&mut columns, &self.now);
        Ok(ElementId(self.insert("t_object", &columns)?))
    }

    fn update_package_row(&self, old: &Package, new: &Package) -> Result<bool> {
        self.update_columns(
            "t_package",
            ("Package_ID", &i(new.id.0)),
            &rows::package_columns(old),
            &rows::package_columns(new),
            true,
        )
    }

    /// The ids of every element nested below `element`.
    fn descendants(&self, element: ElementId) -> Result<Vec<i64>> {
        all(
            self.conn,
            "WITH RECURSIVE d(id) AS (SELECT Object_ID FROM t_object WHERE ParentID = ?1 \
             AND Object_ID <> ?1 UNION SELECT o.Object_ID FROM t_object o JOIN d ON o.ParentID = d.id) \
             SELECT id FROM d",
            [element.0],
            |r| r.get(0),
        )
    }

    /// Writes an element row diff, cascading a package move to nested
    /// elements and child diagrams.
    fn update_element_row(&self, old: &Element, new: &Element) -> Result<bool> {
        let changed = self.update_columns(
            "t_object",
            ("Object_ID", &i(new.id.0)),
            &rows::element_columns(old),
            &rows::element_columns(new),
            true,
        )?;
        if old.package != new.package {
            let mut owners = self.descendants(new.id)?;
            for id in &owners {
                self.update(
                    "t_object",
                    "Package_ID = ?",
                    params![new.package.0],
                    "Object_ID = ? AND Package_ID <> ?",
                    params![id, new.package.0],
                )?;
            }
            owners.push(new.id.0);
            for id in owners {
                self.update(
                    "t_diagram",
                    "Package_ID = ?",
                    params![new.package.0],
                    "ParentID = ? AND Package_ID <> ?",
                    params![id, new.package.0],
                )?;
            }
        }
        Ok(changed)
    }

    fn twin_for(&self, package: &Package, id: PackageId, parent: PackageId) -> Element {
        let mut twin = Element::new(ElementType::Package, package.name.clone(), parent);
        twin.guid = package.guid.clone();
        twin.pdata[0] = id.0.to_string();
        twin.notes.clone_from(&package.notes);
        twin.version.clone_from(&package.version);
        twin.position = package.position;
        twin.created.clone_from(&self.now);
        twin.modified.clone_from(&self.now);
        twin
    }

    /// Opens a gap at `position` (clamped to the end) in a feature list and
    /// returns the position to store.
    fn open_slot(&self, table: &str, owner_column: &str, owner: i64, position: i64) -> Result<i64> {
        let count: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE {owner_column} = ?1"),
            [owner],
            |r| r.get(0),
        )?;
        let position = position.clamp(0, count);
        if position < count {
            self.update(
                table,
                "Pos = Pos + 1",
                &[],
                &format!("{owner_column} = ? AND Pos >= ?"),
                params![owner, position],
            )?;
        }
        Ok(position)
    }

    /// Closes the gap left at `position`.
    fn close_slot(&self, table: &str, owner_column: &str, owner: i64, position: i64) -> Result<()> {
        self.update(
            table,
            "Pos = Pos - 1",
            &[],
            &format!("{owner_column} = ? AND Pos > ?"),
            params![owner, position],
        )?;
        Ok(())
    }

    /// Moves a feature to `new_position` in the list of `new_owner`,
    /// shifting siblings in both lists. Returns the stored position. The
    /// feature's own row is then written by the caller.
    #[expect(
        clippy::too_many_arguments,
        reason = "one helper serves three feature tables"
    )]
    fn reposition(
        &self,
        table: &str,
        owner_column: &str,
        key: (&str, &Value),
        old_owner: i64,
        old_position: i64,
        new_owner: i64,
        new_position: i64,
    ) -> Result<i64> {
        if old_owner == new_owner && old_position == new_position {
            return Ok(new_position);
        }
        let not_self = format!("{} <> ?", q(key.0));
        self.update(
            table,
            "Pos = Pos - 1",
            &[],
            &format!("{owner_column} = ? AND Pos > ? AND {not_self}"),
            params![old_owner, old_position, key.1],
        )?;
        let count: i64 = self.conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM {table} WHERE {owner_column} = ?1 AND {} <> ?2",
                q(key.0)
            ),
            params![new_owner, key.1],
            |r| r.get(0),
        )?;
        let position = new_position.clamp(0, count);
        self.update(
            table,
            "Pos = Pos + 1",
            &[],
            &format!("{owner_column} = ? AND Pos >= ? AND {not_self}"),
            params![new_owner, position, key.1],
        )?;
        Ok(position)
    }

    fn delete_parameter_rows(&self, operation: OperationId) -> Result<()> {
        for p in self.parameters(operation)? {
            self.delete("t_taggedvalue", "ElementID = ?", params![p.guid.as_str()])?;
            self.delete_xrefs(&p.guid)?;
        }
        self.delete("t_operationparams", "OperationID = ?", params![operation.0])?;
        Ok(())
    }

    fn exists(&self, sql: &str, id: i64) -> Result<bool> {
        Ok(one(self.conn, sql, [id], |r| r.get::<_, i64>(0))?.is_some())
    }

    fn feature_columns_with_parked_position(mut columns: Vec<Column>, moved: bool) -> Vec<Column> {
        if moved {
            // The stored position was shifted by `reposition`; force a write.
            for (name, value) in &mut columns {
                if *name == "Pos" {
                    *value = Value::Integer(i64::MIN);
                }
            }
        }
        columns
    }
}

impl ModelWrite for Writer<'_> {
    fn insert_package(&mut self, package: &Package) -> Result<PackageId> {
        if let Some(parent) = package.parent {
            self.package(parent)?;
        }
        let parent_id = package.parent.map_or(0, |p| p.0);
        let mut stored = package.clone();
        if stored.position.is_none() {
            stored.position = Some(self.next_position(
                "SELECT MAX(TPos) FROM t_package WHERE IFNULL(Parent_ID, 0) = ?1",
                parent_id,
                0,
            )?);
        }
        let mut columns = rows::package_columns(&stored);
        set_dates(&mut columns, &self.now);
        let id = PackageId(self.insert("t_package", &columns)?);
        if let Some(parent) = package.parent {
            self.insert_element_row(&self.twin_for(&stored, id, parent))?;
        }
        Ok(id)
    }

    fn update_package(&mut self, package: &Package) -> Result<()> {
        let old = self.package(package.id)?;
        if package.parent == Some(package.id) {
            return Err(Error::Invalid(format!(
                "package {} cannot be its own parent",
                package.name
            )));
        }
        if let Some(parent) = package.parent {
            self.package(parent)?;
        }
        self.update_package_row(&old, package)?;
        match (old.element, package.parent) {
            (Some(twin_id), Some(parent)) => {
                let twin = self.element(twin_id)?;
                let mut new_twin = twin.clone();
                new_twin.name.clone_from(&package.name);
                new_twin.package = parent;
                new_twin.notes.clone_from(&package.notes);
                new_twin.version.clone_from(&package.version);
                new_twin.position = package.position;
                self.update_element_row(&twin, &new_twin)?;
            }
            (None, Some(parent)) => {
                self.insert_element_row(&self.twin_for(package, package.id, parent))?;
            }
            (Some(twin_id), None) => {
                self.delete("t_object", "Object_ID = ?", params![twin_id.0])?;
            }
            (None, None) => {}
        }
        Ok(())
    }

    fn delete_package(&mut self, id: PackageId) -> Result<()> {
        let package = self.package(id)?;
        for child in self.child_packages(id)? {
            self.delete_package(child.id)?;
        }
        for diagram in all(
            self.conn,
            "SELECT Diagram_ID FROM t_diagram WHERE Package_ID = ?1",
            [id.0],
            |r| r.get::<_, i64>(0),
        )? {
            if self.exists("SELECT 1 FROM t_diagram WHERE Diagram_ID = ?1", diagram)? {
                self.delete_diagram(DiagramId(diagram))?;
            }
        }
        // Child packages and their twins are gone, so what is left here are
        // the package's own elements.
        while let Some(element) = one(
            self.conn,
            "SELECT Object_ID FROM t_object WHERE Package_ID = ?1 \
             ORDER BY IFNULL(ParentID, 0), Object_ID LIMIT 1",
            [id.0],
            |r| r.get::<_, i64>(0),
        )? {
            self.delete_element(ElementId(element))?;
        }
        if let Some(twin) = package.element {
            for table in ELEMENT_OWNED_TABLES {
                self.delete(table, "Object_ID = ?", params![twin.0])?;
            }
            self.delete("t_diagramobjects", "Object_ID = ?", params![twin.0])?;
            for connector in self.element_connectors(twin)? {
                self.delete_connector(connector.id)?;
            }
            self.delete("t_object", "Object_ID = ?", params![twin.0])?;
        }
        self.delete_xrefs(&package.guid)?;
        self.delete("t_package", "Package_ID = ?", params![id.0])?;
        Ok(())
    }

    fn insert_element(&mut self, element: &Element) -> Result<ElementId> {
        if element.is_package() {
            return Err(Error::Invalid(
                "a Package element is created by creating the package".to_owned(),
            ));
        }
        self.package(element.package)?;
        if let Some(parent) = element.parent {
            self.element(parent)?;
        }
        let mut stored = element.clone();
        if stored.position.is_none() {
            stored.position = Some(self.next_position(
                "SELECT MAX(TPos) FROM t_object WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = ?2",
                element.package.0,
                element.parent.map_or(0, |p| p.0),
            )?);
        }
        self.insert_element_row(&stored)
    }

    fn update_element(&mut self, element: &Element) -> Result<()> {
        let old = self.element(element.id)?;
        if old.is_package() != element.is_package() {
            return Err(Error::Invalid(
                "the type of a package element cannot change".to_owned(),
            ));
        }
        if element.parent == Some(element.id) {
            return Err(Error::Invalid(format!(
                "element {} cannot be its own parent",
                element.name
            )));
        }
        if element.package != old.package {
            self.package(element.package)?;
        }
        if let Some(parent) = element.parent
            && Some(parent) != old.parent
        {
            self.element(parent)?;
        }
        self.update_element_row(&old, element)?;
        if let Some(package_id) = old.twin_package()
            && let Ok(package) = self.package(package_id)
        {
            let mut new_package = package.clone();
            new_package.name.clone_from(&element.name);
            new_package.parent = Some(element.package);
            new_package.notes.clone_from(&element.notes);
            new_package.version.clone_from(&element.version);
            new_package.position = element.position;
            self.update_package_row(&package, &new_package)?;
        }
        Ok(())
    }

    fn delete_element(&mut self, id: ElementId) -> Result<()> {
        let element = self.element(id)?;
        if let Some(package) = element.twin_package()
            && self.find_package(&element.guid)?.is_some()
        {
            return self.delete_package(package);
        }
        for child in all(
            self.conn,
            "SELECT Object_ID FROM t_object WHERE ParentID = ?1 AND Object_ID <> ?1",
            [id.0],
            |r| r.get::<_, i64>(0),
        )? {
            if self.exists("SELECT 1 FROM t_object WHERE Object_ID = ?1", child)? {
                self.delete_element(ElementId(child))?;
            }
        }
        for attribute in self.attributes(id)? {
            self.delete_attribute(attribute.id)?;
        }
        for operation in self.operations(id)? {
            self.delete_operation(operation.id)?;
        }
        for connector in self.element_connectors(id)? {
            self.delete_connector(connector.id)?;
        }
        for diagram in self.element_diagrams(id)? {
            self.delete_diagram(diagram.id)?;
        }
        self.delete("t_diagramobjects", "Object_ID = ?", params![id.0])?;
        for table in ELEMENT_OWNED_TABLES {
            self.delete(table, "Object_ID = ?", params![id.0])?;
        }
        self.delete_xrefs(&element.guid)?;
        self.delete("t_object", "Object_ID = ?", params![id.0])?;
        Ok(())
    }

    fn insert_attribute(&mut self, attribute: &Attribute) -> Result<AttributeId> {
        self.element(attribute.owner)?;
        let mut stored = attribute.clone();
        stored.position = self.open_slot(
            "t_attribute",
            "Object_ID",
            attribute.owner.0,
            attribute.position,
        )?;
        let id = AttributeId(self.insert("t_attribute", &rows::attribute_columns(&stored))?);
        // Enterprise Architect gives every attribute its `isID` custom
        // property, and adds it on save when it is missing.
        self.insert(
            "t_xref",
            &[
                ("XrefID", t(Guid::new_random().as_str())),
                ("Name", t("CustomProperties")),
                ("Type", t("attribute property")),
                ("Visibility", t("Public")),
                ("Partition", t("0")),
                ("Description", t(ATTRIBUTE_CUSTOM_PROPERTIES)),
                ("Client", t(attribute.guid.as_str())),
                ("Supplier", t("<none>")),
            ],
        )?;
        Ok(id)
    }

    fn update_attribute(&mut self, attribute: &Attribute) -> Result<()> {
        let old = self.attribute(attribute.id)?;
        if old.owner != attribute.owner {
            self.element(attribute.owner)?;
        }
        let key = i(attribute.id.0);
        let mut new = attribute.clone();
        new.position = self.reposition(
            "t_attribute",
            "Object_ID",
            ("ID", &key),
            old.owner.0,
            old.position,
            attribute.owner.0,
            attribute.position,
        )?;
        let moved = new.position != old.position || new.owner != old.owner;
        if old.owner != new.owner {
            self.update(
                "t_attributeconstraints",
                "Object_ID = ?",
                params![new.owner.0],
                "ID = ?",
                params![new.id.0],
            )?;
        }
        self.update_columns(
            "t_attribute",
            ("ID", &key),
            &Self::feature_columns_with_parked_position(rows::attribute_columns(&old), moved),
            &rows::attribute_columns(&new),
            false,
        )?;
        Ok(())
    }

    fn delete_attribute(&mut self, id: AttributeId) -> Result<()> {
        let attribute = self.attribute(id)?;
        self.delete("t_attributetag", "ElementID = ?", params![id.0])?;
        self.delete("t_attributeconstraints", "ID = ?", params![id.0])?;
        self.delete_xrefs(&attribute.guid)?;
        self.delete("t_attribute", "ID = ?", params![id.0])?;
        self.close_slot(
            "t_attribute",
            "Object_ID",
            attribute.owner.0,
            attribute.position,
        )
    }

    fn insert_operation(&mut self, operation: &Operation) -> Result<OperationId> {
        self.element(operation.owner)?;
        let mut stored = operation.clone();
        stored.position = self.open_slot(
            "t_operation",
            "Object_ID",
            operation.owner.0,
            operation.position,
        )?;
        Ok(OperationId(self.insert(
            "t_operation",
            &rows::operation_columns(&stored),
        )?))
    }

    fn update_operation(&mut self, operation: &Operation) -> Result<()> {
        let old = self.operation(operation.id)?;
        if old.owner != operation.owner {
            self.element(operation.owner)?;
        }
        let key = i(operation.id.0);
        let mut new = operation.clone();
        new.position = self.reposition(
            "t_operation",
            "Object_ID",
            ("OperationID", &key),
            old.owner.0,
            old.position,
            operation.owner.0,
            operation.position,
        )?;
        let moved = new.position != old.position || new.owner != old.owner;
        self.update_columns(
            "t_operation",
            ("OperationID", &key),
            &Self::feature_columns_with_parked_position(rows::operation_columns(&old), moved),
            &rows::operation_columns(&new),
            false,
        )?;
        Ok(())
    }

    fn delete_operation(&mut self, id: OperationId) -> Result<()> {
        let operation = self.operation(id)?;
        self.delete_parameter_rows(id)?;
        self.delete("t_operationtag", "ElementID = ?", params![id.0])?;
        self.delete("t_operationpres", "OperationID = ?", params![id.0])?;
        self.delete("t_operationposts", "OperationID = ?", params![id.0])?;
        self.delete_xrefs(&operation.guid)?;
        self.delete("t_operation", "OperationID = ?", params![id.0])?;
        self.close_slot(
            "t_operation",
            "Object_ID",
            operation.owner.0,
            operation.position,
        )
    }

    fn insert_parameter(&mut self, parameter: &Parameter) -> Result<()> {
        self.operation(parameter.operation)?;
        if self
            .parameters(parameter.operation)?
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&parameter.name))
        {
            return Err(Error::Invalid(format!(
                "operation already has a parameter named {}",
                parameter.name
            )));
        }
        let mut stored = parameter.clone();
        stored.position = self.open_slot(
            "t_operationparams",
            "OperationID",
            parameter.operation.0,
            parameter.position,
        )?;
        self.insert("t_operationparams", &rows::parameter_columns(&stored))?;
        Ok(())
    }

    fn update_parameter(&mut self, parameter: &Parameter) -> Result<()> {
        let old = self
            .find_parameter(&parameter.guid)?
            .ok_or_else(|| Error::not_found(ItemKind::Parameter, &parameter.guid))?;
        if old.operation != parameter.operation {
            self.operation(parameter.operation)?;
        }
        if self
            .parameters(parameter.operation)?
            .iter()
            .any(|p| p.guid != parameter.guid && p.name.eq_ignore_ascii_case(&parameter.name))
        {
            return Err(Error::Invalid(format!(
                "operation already has a parameter named {}",
                parameter.name
            )));
        }
        let key = Value::Text(old.guid.to_string());
        let mut new = parameter.clone();
        new.position = self.reposition(
            "t_operationparams",
            "OperationID",
            ("ea_guid", &key),
            old.operation.0,
            old.position,
            parameter.operation.0,
            parameter.position,
        )?;
        let moved = new.position != old.position || new.operation != old.operation;
        // The GUID is the lookup key and keeps its stored text.
        new.guid.clone_from(&old.guid);
        self.update_columns(
            "t_operationparams",
            ("ea_guid", &key),
            &Self::feature_columns_with_parked_position(rows::parameter_columns(&old), moved),
            &rows::parameter_columns(&new),
            false,
        )?;
        Ok(())
    }

    fn delete_parameter(&mut self, guid: &Guid) -> Result<()> {
        let parameter = self
            .find_parameter(guid)?
            .ok_or_else(|| Error::not_found(ItemKind::Parameter, guid))?;
        self.delete(
            "t_taggedvalue",
            "ElementID = ?",
            params![parameter.guid.as_str()],
        )?;
        self.delete_xrefs(&parameter.guid)?;
        self.delete(
            "t_operationparams",
            "ea_guid = ?",
            params![parameter.guid.as_str()],
        )?;
        self.close_slot(
            "t_operationparams",
            "OperationID",
            parameter.operation.0,
            parameter.position,
        )
    }

    fn insert_connector(&mut self, connector: &Connector) -> Result<ConnectorId> {
        self.element(connector.source.element)?;
        self.element(connector.target.element)?;
        let id = ConnectorId(self.insert("t_connector", &rows::connector_columns(connector))?);
        if connector.subtype == "Extends" {
            let (behavior, description) = EXTENSION_LOCATION;
            self.insert(
                "t_xref",
                &[
                    ("XrefID", t(Guid::new_random().as_str())),
                    ("Name", t("MOFProps")),
                    ("Type", t("connector property")),
                    ("Visibility", t("Public")),
                    ("Behavior", t(behavior)),
                    ("Partition", t("0")),
                    ("Description", t(description)),
                    ("Client", t(connector.guid.as_str())),
                    ("Supplier", t("<none>")),
                ],
            )?;
        }
        Ok(id)
    }

    fn update_connector(&mut self, connector: &Connector) -> Result<()> {
        let old = self.connector(connector.id)?;
        if old.source.element != connector.source.element {
            self.element(connector.source.element)?;
        }
        if old.target.element != connector.target.element {
            self.element(connector.target.element)?;
        }
        self.update_columns(
            "t_connector",
            ("Connector_ID", &i(connector.id.0)),
            &rows::connector_columns(&old),
            &rows::connector_columns(connector),
            false,
        )?;
        Ok(())
    }

    fn delete_connector(&mut self, id: ConnectorId) -> Result<()> {
        let connector = self.connector(id)?;
        self.delete("t_diagramlinks", "ConnectorID = ?", params![id.0])?;
        self.delete("t_connectortag", "ElementID = ?", params![id.0])?;
        self.delete("t_connectorconstraint", "ConnectorID = ?", params![id.0])?;
        self.delete("t_roleconstraint", "ConnectorID = ?", params![id.0])?;
        self.delete(
            "t_taggedvalue",
            "ElementID = ?",
            params![connector.guid.as_str()],
        )?;
        self.delete_xrefs(&connector.guid)?;
        self.delete("t_connector", "Connector_ID = ?", params![id.0])?;
        Ok(())
    }

    fn insert_diagram(&mut self, diagram: &Diagram) -> Result<DiagramId> {
        self.package(diagram.package)?;
        if let Some(parent) = diagram.parent {
            self.element(parent)?;
        }
        let mut stored = diagram.clone();
        if stored.position.is_none() {
            stored.position = Some(self.next_position(
                "SELECT MAX(TPos) FROM t_diagram WHERE Package_ID = ?1",
                diagram.package.0,
                0,
            )?);
        }
        let mut columns = rows::diagram_columns(&stored);
        set_dates(&mut columns, &self.now);
        let id = DiagramId(self.insert("t_diagram", &columns)?);
        // Enterprise Architect keeps a diagram's grid, swimlane and
        // swimlane font settings in a cross reference it adds to every
        // diagram.
        let description = format!(
            "{DIAGRAM_GRID}Swimlanes={}{DIAGRAM_SWIMLANE_FONT}",
            diagram.swimlanes
        );
        self.insert(
            "t_xref",
            &[
                ("XrefID", t(Guid::new_random().as_str())),
                ("Name", t("CustomProperties")),
                ("Type", t("diagram properties")),
                ("Visibility", t("Public")),
                ("Partition", t("0")),
                ("Description", t(&description)),
                ("Client", t(diagram.guid.as_str())),
            ],
        )?;
        Ok(id)
    }

    fn update_diagram(&mut self, diagram: &Diagram) -> Result<()> {
        let old = self.diagram(diagram.id)?;
        if old.package != diagram.package {
            self.package(diagram.package)?;
        }
        if let Some(parent) = diagram.parent
            && old.parent != diagram.parent
        {
            self.element(parent)?;
        }
        self.update_columns(
            "t_diagram",
            ("Diagram_ID", &i(diagram.id.0)),
            &rows::diagram_columns(&old),
            &rows::diagram_columns(diagram),
            true,
        )?;
        Ok(())
    }

    fn delete_diagram(&mut self, id: DiagramId) -> Result<()> {
        let diagram = self.diagram(id)?;
        self.delete("t_diagramobjects", "Diagram_ID = ?", params![id.0])?;
        self.delete("t_diagramlinks", "DiagramID = ?", params![id.0])?;
        for connector in all(
            self.conn,
            "SELECT Connector_ID FROM t_connector WHERE DiagramID = ?1",
            [id.0],
            |r| r.get::<_, i64>(0),
        )? {
            self.delete_connector(ConnectorId(connector))?;
        }
        self.update(
            "t_object",
            "Diagram_ID = 0",
            &[],
            "Diagram_ID = ?",
            params![id.0],
        )?;
        self.delete_xrefs(&diagram.guid)?;
        self.delete("t_diagram", "Diagram_ID = ?", params![id.0])?;
        Ok(())
    }

    fn insert_diagram_object(&mut self, object: &DiagramObject) -> Result<DiagramObjectId> {
        self.diagram(object.diagram)?;
        self.element(object.element)?;
        Ok(DiagramObjectId(self.insert(
            "t_diagramobjects",
            &rows::diagram_object_columns(object),
        )?))
    }

    fn update_diagram_object(&mut self, object: &DiagramObject) -> Result<()> {
        let old = self.diagram_object(object.id)?;
        self.update_columns(
            "t_diagramobjects",
            ("Instance_ID", &i(object.id.0)),
            &rows::diagram_object_columns(&old),
            &rows::diagram_object_columns(object),
            false,
        )?;
        Ok(())
    }

    fn delete_diagram_object(&mut self, id: DiagramObjectId) -> Result<()> {
        self.diagram_object(id)?;
        self.delete("t_diagramobjects", "Instance_ID = ?", params![id.0])?;
        Ok(())
    }

    fn insert_diagram_link(&mut self, link: &DiagramLink) -> Result<DiagramLinkId> {
        self.diagram(link.diagram)?;
        self.connector(link.connector)?;
        Ok(DiagramLinkId(self.insert(
            "t_diagramlinks",
            &rows::diagram_link_columns(link),
        )?))
    }

    fn update_diagram_link(&mut self, link: &DiagramLink) -> Result<()> {
        let old = self.diagram_link(link.id)?;
        self.update_columns(
            "t_diagramlinks",
            ("Instance_ID", &i(link.id.0)),
            &rows::diagram_link_columns(&old),
            &rows::diagram_link_columns(link),
            false,
        )?;
        Ok(())
    }

    fn delete_diagram_link(&mut self, id: DiagramLinkId) -> Result<()> {
        self.diagram_link(id)?;
        self.delete("t_diagramlinks", "Instance_ID = ?", params![id.0])?;
        Ok(())
    }

    fn set_tagged_value(&mut self, owner: &TagOwner, name: &str, value: &str) -> Result<()> {
        let existing = self
            .tagged_values(owner)?
            .into_iter()
            .find(|tag| tag.name == name);
        match tag_table(self.conn, owner)? {
            TagTable::Rows {
                table,
                owner_column,
                value_column,
                notes_column,
                owner: id,
            } => {
                let mut tag = existing.clone().unwrap_or_else(|| TaggedValue {
                    id: TagId::Row(0),
                    owner: owner.clone(),
                    name: name.to_owned(),
                    value: String::new(),
                    notes: String::new(),
                    guid: Some(Guid::new_random()),
                });
                tag.set_text(value);
                let new_columns = [(value_column, t(&tag.value)), (notes_column, t(&tag.notes))];
                if let Some(old) = existing
                    && let TagId::Row(row) = old.id
                {
                    self.update_columns(
                        table,
                        ("PropertyID", &i(row)),
                        &[(value_column, t(&old.value)), (notes_column, t(&old.notes))],
                        &new_columns,
                        false,
                    )?;
                } else {
                    let mut columns = vec![
                        (owner_column, i(id)),
                        ("Property", t(name)),
                        ("ea_guid", t(tag.guid.as_ref().map_or("", Guid::as_str))),
                    ];
                    columns.extend(new_columns);
                    self.insert(table, &columns)?;
                }
            }
            TagTable::Guid {
                owner: owner_guid,
                base_class,
            } => match existing {
                Some(tag) => {
                    if tag.value != value
                        && let TagId::Guid(key) = &tag.id
                    {
                        self.update(
                            "t_taggedvalue",
                            "Notes = ?",
                            params![value],
                            "PropertyID = ?",
                            params![key.as_str()],
                        )?;
                    }
                }
                None => {
                    self.insert(
                        "t_taggedvalue",
                        &[
                            ("PropertyID", t(Guid::new_random().as_str())),
                            ("ElementID", t(owner_guid.as_str())),
                            ("BaseClass", t(base_class.unwrap_or(PARAMETER_BASE_CLASS))),
                            ("TagValue", t(name)),
                            ("Notes", t(value)),
                        ],
                    )?;
                }
            },
        }
        Ok(())
    }

    fn remove_tagged_value(&mut self, owner: &TagOwner, name: &str) -> Result<bool> {
        let removed = match tag_table(self.conn, owner)? {
            TagTable::Rows {
                table,
                owner_column,
                owner: id,
                ..
            } => self.delete(
                table,
                &format!("{owner_column} = ? AND Property = ?"),
                params![id, name],
            )?,
            TagTable::Guid {
                owner: owner_guid,
                base_class: Some(base),
            } => self.delete(
                "t_taggedvalue",
                "ElementID = ? AND BaseClass = ? AND TagValue = ?",
                params![owner_guid.as_str(), base, name],
            )?,
            TagTable::Guid {
                owner: owner_guid,
                base_class: None,
            } => self.delete(
                "t_taggedvalue",
                "ElementID = ? AND TagValue = ?",
                params![owner_guid.as_str(), name],
            )?,
        };
        Ok(removed > 0)
    }

    fn set_stereotypes(
        &mut self,
        owner: StereotypeOwner,
        stereotypes: &[Stereotype],
    ) -> Result<()> {
        let target = stereo_target(self.conn, owner)?;
        let first = stereotypes.first().map_or("", Stereotype::name);
        let current = one(
            self.conn,
            &format!(
                "SELECT {} AS S FROM {} WHERE {} = ?1",
                target.column, target.table, target.key_column
            ),
            [target.key],
            |r| text(r, "S"),
        )?
        .unwrap_or_default();
        if current != first {
            self.update(
                target.table,
                &format!("{} = ?", target.column),
                params![t(first)],
                &format!("{} = ?", target.key_column),
                params![target.key],
            )?;
        }
        let row = one(
            self.conn,
            "SELECT XrefID, Description FROM t_xref WHERE Client = ?1 AND Name = 'Stereotypes' \
             AND Type = ?2 ORDER BY rowid LIMIT 1",
            [target.guid.as_str(), target.xref_type],
            |r| Ok((text(r, "XrefID")?, text(r, "Description")?)),
        )?;
        let description = StereotypeList {
            items: self.with_definition_guids(&target, stereotypes)?,
        }
        .to_string();
        match (row, stereotypes.is_empty()) {
            (Some((xref, _)), true) => {
                self.delete("t_xref", "XrefID = ?", params![xref])?;
            }
            (Some((xref, old)), false) => {
                if old != description {
                    self.update(
                        "t_xref",
                        "Description = ?",
                        params![description],
                        "XrefID = ?",
                        params![xref],
                    )?;
                }
            }
            (None, false) => {
                self.insert(
                    "t_xref",
                    &[
                        ("XrefID", t(Guid::new_random().as_str())),
                        ("Name", t("Stereotypes")),
                        ("Type", t(target.xref_type)),
                        ("Visibility", t("Public")),
                        ("Partition", t("0")),
                        ("Description", t(&description)),
                        ("Client", t(target.guid.as_str())),
                        ("Supplier", t("<none>")),
                    ],
                )?;
            }
            (None, true) => {}
        }
        Ok(())
    }

    fn set_partitions(
        &mut self,
        element: ElementId,
        partitions: &[crate::StoredPartition],
    ) -> Result<()> {
        let guid = self.element(element)?.guid;
        let previous = crate::xref::partitions(&self.cross_references(&guid)?);
        let description = crate::xref::partitions_text(partitions, &previous);
        self.set_element_xref(element, crate::xref::PARTITIONS, &description)
    }

    fn set_timeline(&mut self, element: ElementId, timeline: &crate::StoredTimeline) -> Result<()> {
        let guid = self.element(element)?.guid;
        let previous = crate::xref::partitions(&self.cross_references(&guid)?);
        let states = crate::xref::timeline_states_text(timeline, &previous);
        self.set_element_xref(element, crate::xref::PARTITIONS, &states)?;
        let run_state = crate::xref::timeline_run_state(timeline);
        self.update(
            "t_object",
            "RunState = ?",
            params![(!run_state.is_empty()).then_some(run_state)],
            "Object_ID = ?",
            params![element.0],
        )?;
        // The record Open Architect 0.1 wrote gives way to the stored form.
        self.set_element_xref(element, crate::xref::LEGACY_TIMELINE, "")
    }

    fn put_constraint(&mut self, constraint: &Constraint) -> Result<()> {
        let c = constraint;
        match c.owner {
            ConstraintOwner::Element(id) => {
                self.element(id)?;
                self.delete(
                    "t_objectconstraint",
                    "Object_ID = ? AND \"Constraint\" = ? AND ConstraintType = ?",
                    params![id.0, c.name, c.kind],
                )?;
                let weight = c
                    .weight
                    .as_deref()
                    .and_then(|w| w.parse::<f64>().ok())
                    .map_or(Value::Null, Value::Real);
                self.insert(
                    "t_objectconstraint",
                    &[
                        ("Object_ID", i(id.0)),
                        ("Constraint", Value::Text(c.name.clone())),
                        ("ConstraintType", Value::Text(c.kind.clone())),
                        ("Weight", weight),
                        ("Notes", t(&c.notes)),
                        ("Status", t(&c.status)),
                    ],
                )?;
            }
            ConstraintOwner::Attribute(id) => {
                let attribute = self.attribute(id)?;
                self.delete(
                    "t_attributeconstraints",
                    "ID = ? AND \"Constraint\" = ?",
                    params![id.0, c.name],
                )?;
                self.insert(
                    "t_attributeconstraints",
                    &[
                        ("Object_ID", i(attribute.owner.0)),
                        ("Constraint", Value::Text(c.name.clone())),
                        ("AttName", t(&attribute.name)),
                        ("Type", t(&c.kind)),
                        ("Notes", t(&c.notes)),
                        ("ID", i(id.0)),
                    ],
                )?;
            }
            ConstraintOwner::OperationPre(id) | ConstraintOwner::OperationPost(id) => {
                self.operation(id)?;
                let (table, column) = if matches!(c.owner, ConstraintOwner::OperationPre(_)) {
                    ("t_operationpres", "PreCondition")
                } else {
                    ("t_operationposts", "PostCondition")
                };
                self.delete(
                    table,
                    &format!("OperationID = ? AND {column} = ?"),
                    params![id.0, c.name],
                )?;
                self.insert(
                    table,
                    &[
                        ("OperationID", i(id.0)),
                        (column, Value::Text(c.name.clone())),
                        ("Type", t(&c.kind)),
                        ("Notes", t(&c.notes)),
                    ],
                )?;
            }
            ConstraintOwner::Connector(id) => {
                self.connector(id)?;
                self.delete(
                    "t_connectorconstraint",
                    "ConnectorID = ? AND \"Constraint\" = ?",
                    params![id.0, c.name],
                )?;
                self.insert(
                    "t_connectorconstraint",
                    &[
                        ("ConnectorID", i(id.0)),
                        ("Constraint", Value::Text(c.name.clone())),
                        ("ConstraintType", t(&c.kind)),
                        ("Notes", t(&c.notes)),
                    ],
                )?;
            }
        }
        Ok(())
    }

    fn remove_constraint(&mut self, owner: ConstraintOwner, name: &str) -> Result<bool> {
        let (table, filter, id) = match owner {
            ConstraintOwner::Element(id) => (
                "t_objectconstraint",
                "Object_ID = ? AND \"Constraint\" = ?",
                id.0,
            ),
            ConstraintOwner::Attribute(id) => (
                "t_attributeconstraints",
                "ID = ? AND \"Constraint\" = ?",
                id.0,
            ),
            ConstraintOwner::OperationPre(id) => (
                "t_operationpres",
                "OperationID = ? AND PreCondition = ?",
                id.0,
            ),
            ConstraintOwner::OperationPost(id) => (
                "t_operationposts",
                "OperationID = ? AND PostCondition = ?",
                id.0,
            ),
            ConstraintOwner::Connector(id) => (
                "t_connectorconstraint",
                "ConnectorID = ? AND \"Constraint\" = ?",
                id.0,
            ),
        };
        Ok(self.delete(table, filter, params![id, name])? > 0)
    }

    fn recover_integrity(&mut self) -> Result<IntegrityReport> {
        recover(self)
    }
}

impl Writer<'_> {
    /// Replaces the `t_xref` record `name` of an element with
    /// `description`; removes it when `description` is empty.
    fn set_element_xref(
        &mut self,
        element: ElementId,
        name: &str,
        description: &str,
    ) -> Result<()> {
        let guid = self.element(element)?.guid;
        let row = one(
            self.conn,
            "SELECT XrefID, Description FROM t_xref WHERE Client = ?1 AND Name = ?2 \
             ORDER BY rowid LIMIT 1",
            [guid.as_str(), name],
            |r| Ok((text(r, "XrefID")?, text(r, "Description")?)),
        )?;
        match (row, description.is_empty()) {
            (Some((xref, _)), true) => {
                self.delete("t_xref", "XrefID = ?", params![xref])?;
            }
            (Some((xref, old)), false) => {
                if old != description {
                    self.update(
                        "t_xref",
                        "Description = ?",
                        params![description],
                        "XrefID = ?",
                        params![xref],
                    )?;
                }
            }
            (None, false) => {
                self.insert(
                    "t_xref",
                    &[
                        ("XrefID", t(Guid::new_random().as_str())),
                        ("Name", t(name)),
                        ("Type", t("element property")),
                        ("Visibility", t("Public")),
                        ("Partition", t("0")),
                        ("Description", t(description)),
                        ("Client", t(guid.as_str())),
                        ("Supplier", t("<none>")),
                    ],
                )?;
            }
            (None, true) => {}
        }
        Ok(())
    }
}
