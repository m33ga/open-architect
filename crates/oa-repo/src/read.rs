//! Read queries shared by the repository and its transactions.

use rusqlite::Connection;
use rusqlite::types::Value;

use oa_model::codec::{Stereotype, StereotypeList};
use oa_model::{
    Attribute, AttributeId, Connector, ConnectorId, Constraint, ConstraintOwner, Diagram,
    DiagramId, DiagramLink, DiagramLinkId, DiagramObject, DiagramObjectId, Element, ElementId,
    Guid, Operation, OperationId, Package, PackageId, Parameter, StereotypeOwner, TagId, TagOwner,
    TaggedValue,
};

use crate::api::ModelRead;
use crate::error::{Error, ItemKind, Result};
use crate::integrity::{IntegrityReport, check};
use crate::rows;
use crate::search::{self, ProjectStats, SearchHit, SearchQuery};
use crate::sql::{all, guid, int, one, text};

/// Something that can run read queries.
pub(crate) trait HasConn {
    fn conn(&self) -> &Connection;
}

fn element_twin(conn: &Connection, guid: &Guid) -> Result<Option<ElementId>> {
    one(
        conn,
        "SELECT Object_ID FROM t_object WHERE ea_guid = ?1 AND Object_Type = 'Package'",
        [guid.as_str()],
        |r| r.get(0),
    )
    .map(|id| id.map(ElementId))
}

fn with_twin(conn: &Connection, mut package: Package) -> Result<Package> {
    if !package.is_root() {
        package.element = element_twin(conn, &package.guid)?;
    }
    Ok(package)
}

fn packages(conn: &Connection, sql: &str, param: Value) -> Result<Vec<Package>> {
    all(conn, sql, [param], rows::package_from_row)?
        .into_iter()
        .map(|p| with_twin(conn, p))
        .collect()
}

const PACKAGE_ORDER: &str = " ORDER BY IFNULL(TPos, 0), Name, Package_ID";
const ELEMENT_ORDER: &str = " ORDER BY IFNULL(TPos, 0), Name, Object_ID";
const DIAGRAM_ORDER: &str = " ORDER BY IFNULL(TPos, 0), Name, Diagram_ID";

/// The stereotype column and `t_xref` owner type of a stereotype owner.
pub(crate) struct StereoTarget {
    pub(crate) table: &'static str,
    pub(crate) key_column: &'static str,
    pub(crate) key: i64,
    pub(crate) column: &'static str,
    pub(crate) guid: Guid,
    pub(crate) xref_type: &'static str,
}

pub(crate) fn stereo_target(conn: &Connection, owner: StereotypeOwner) -> Result<StereoTarget> {
    let lookup = |table: &'static str,
                  key_column: &'static str,
                  key: i64,
                  column: &'static str,
                  xref_type: &'static str,
                  kind: ItemKind|
     -> Result<StereoTarget> {
        let guid = one(
            conn,
            &format!("SELECT ea_guid FROM {table} WHERE {key_column} = ?1"),
            [key],
            |r| guid(r, "ea_guid"),
        )?
        .ok_or_else(|| Error::not_found(kind, key))?;
        Ok(StereoTarget {
            table,
            key_column,
            key,
            column,
            guid,
            xref_type,
        })
    };
    match owner {
        StereotypeOwner::Element(id) => lookup(
            "t_object",
            "Object_ID",
            id.0,
            "Stereotype",
            "element property",
            ItemKind::Element,
        ),
        StereotypeOwner::Package(id) => {
            let package = conn.package(id)?;
            let twin = package.element.ok_or_else(|| {
                Error::Invalid(format!(
                    "package {} is a model root and has no element to carry stereotypes",
                    package.name
                ))
            })?;
            stereo_target(conn, StereotypeOwner::Element(twin))
        }
        StereotypeOwner::Attribute(id) => lookup(
            "t_attribute",
            "ID",
            id.0,
            "Stereotype",
            "attribute property",
            ItemKind::Attribute,
        ),
        StereotypeOwner::Operation(id) => lookup(
            "t_operation",
            "OperationID",
            id.0,
            "Stereotype",
            "operation property",
            ItemKind::Operation,
        ),
        StereotypeOwner::Connector(id) => lookup(
            "t_connector",
            "Connector_ID",
            id.0,
            "Stereotype",
            "connector property",
            ItemKind::Connector,
        ),
        StereotypeOwner::ConnectorSource(id) => lookup(
            "t_connector",
            "Connector_ID",
            id.0,
            "SourceStereotype",
            "connectorSrcEnd property",
            ItemKind::Connector,
        ),
        StereotypeOwner::ConnectorTarget(id) => lookup(
            "t_connector",
            "Connector_ID",
            id.0,
            "DestStereotype",
            "connectorDestEnd property",
            ItemKind::Connector,
        ),
        StereotypeOwner::Diagram(id) => lookup(
            "t_diagram",
            "Diagram_ID",
            id.0,
            "Stereotype",
            "diagram property",
            ItemKind::Diagram,
        ),
    }
}

/// Where the tags of an owner live.
pub(crate) enum TagTable {
    /// Integer keyed: table, owner column, value column, notes column, owner id.
    Rows {
        table: &'static str,
        owner_column: &'static str,
        value_column: &'static str,
        notes_column: &'static str,
        owner: i64,
    },
    /// `t_taggedvalue`, keyed by owner GUID and base class.
    Guid {
        owner: Guid,
        base_class: Option<&'static str>,
    },
}

/// `BaseClass` written for parameter tags. The research did not observe
/// one; this value is an Open Architect choice [inferred].
pub(crate) const PARAMETER_BASE_CLASS: &str = "PARAMETER";

pub(crate) fn tag_table(conn: &Connection, owner: &TagOwner) -> Result<TagTable> {
    let rows = |table, owner_column, value_column, notes_column, owner| TagTable::Rows {
        table,
        owner_column,
        value_column,
        notes_column,
        owner,
    };
    Ok(match owner {
        TagOwner::Element(id) => rows("t_objectproperties", "Object_ID", "Value", "Notes", id.0),
        TagOwner::Attribute(id) => rows("t_attributetag", "ElementID", "VALUE", "NOTES", id.0),
        TagOwner::Operation(id) => rows("t_operationtag", "ElementID", "VALUE", "NOTES", id.0),
        TagOwner::Connector(id) => rows("t_connectortag", "ElementID", "VALUE", "NOTES", id.0),
        TagOwner::ConnectorSource(id) => TagTable::Guid {
            owner: conn.connector(*id)?.guid,
            base_class: Some("ASSOCIATION_SOURCE"),
        },
        TagOwner::ConnectorTarget(id) => TagTable::Guid {
            owner: conn.connector(*id)?.guid,
            base_class: Some("ASSOCIATION_TARGET"),
        },
        TagOwner::Parameter(guid) => TagTable::Guid {
            owner: guid.clone(),
            base_class: None,
        },
    })
}

impl<T: HasConn> ModelRead for T {
    fn stats(&self) -> Result<ProjectStats> {
        search::stats(self.conn())
    }

    fn package(&self, id: PackageId) -> Result<Package> {
        let conn = self.conn();
        let package = one(
            conn,
            "SELECT * FROM t_package WHERE Package_ID = ?1",
            [id.0],
            rows::package_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Package, id))?;
        with_twin(conn, package)
    }

    fn find_package(&self, guid: &Guid) -> Result<Option<Package>> {
        let conn = self.conn();
        one(
            conn,
            "SELECT * FROM t_package WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::package_from_row,
        )?
        .map(|p| with_twin(conn, p))
        .transpose()
    }

    fn root_packages(&self) -> Result<Vec<Package>> {
        packages(
            self.conn(),
            &format!("SELECT * FROM t_package WHERE IFNULL(Parent_ID, 0) = ?1{PACKAGE_ORDER}"),
            Value::Integer(0),
        )
    }

    fn child_packages(&self, parent: PackageId) -> Result<Vec<Package>> {
        packages(
            self.conn(),
            &format!(
                "SELECT * FROM t_package WHERE Parent_ID = ?1 AND Package_ID <> Parent_ID{PACKAGE_ORDER}"
            ),
            Value::Integer(parent.0),
        )
    }

    fn element(&self, id: ElementId) -> Result<Element> {
        one(
            self.conn(),
            "SELECT * FROM t_object WHERE Object_ID = ?1",
            [id.0],
            rows::element_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Element, id))
    }

    fn find_element(&self, guid: &Guid) -> Result<Option<Element>> {
        one(
            self.conn(),
            "SELECT * FROM t_object WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::element_from_row,
        )
    }

    fn package_element_summaries(
        &self,
        package: PackageId,
    ) -> Result<Vec<crate::api::ElementSummary>> {
        all(
            self.conn(),
            &format!(
                "SELECT Object_ID, ea_guid, Name, Object_Type, Stereotype, Scope FROM t_object \
                 WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = 0 \
                 AND IFNULL(Object_Type, '') <> 'Package'{ELEMENT_ORDER}"
            ),
            [package.0],
            |row| {
                Ok(crate::api::ElementSummary {
                    id: ElementId(int(row, "Object_ID")?),
                    guid: guid(row, "ea_guid")?,
                    name: text(row, "Name")?,
                    element_type: rows::stored_element_type(
                        &text(row, "Object_Type")?,
                        &text(row, "Stereotype")?,
                    ),
                    stereotype: text(row, "Stereotype")?,
                    scope: text(row, "Scope")?,
                })
            },
        )
    }

    fn package_child_count(&self, package: PackageId) -> Result<usize> {
        let n: i64 = self.conn().query_row(
            "SELECT (SELECT COUNT(*) FROM t_package WHERE Parent_ID = ?1) \
             + (SELECT COUNT(*) FROM t_diagram WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = 0) \
             + (SELECT COUNT(*) FROM t_object WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = 0 \
                AND IFNULL(Object_Type, '') <> 'Package')",
            [package.0],
            |r| r.get(0),
        )?;
        Ok(usize::try_from(n).unwrap_or(0))
    }

    fn package_element_child_counts(
        &self,
        package: PackageId,
    ) -> Result<std::collections::HashMap<ElementId, usize>> {
        // One grouped query per kind of child instead of four queries per
        // element; the elements are those `package_elements` lists.
        const ELEMENTS: &str = "SELECT Object_ID FROM t_object WHERE Package_ID = ?1 \
                                AND IFNULL(ParentID, 0) = 0";
        let mut out = std::collections::HashMap::new();
        for sql in [
            format!(
                "SELECT ParentID, COUNT(*) FROM t_object WHERE ParentID IN ({ELEMENTS}) \
                 AND Object_ID <> ParentID GROUP BY ParentID"
            ),
            format!(
                "SELECT ParentID, COUNT(*) FROM t_diagram WHERE ParentID IN ({ELEMENTS}) \
                 GROUP BY ParentID"
            ),
            format!(
                "SELECT Object_ID, COUNT(*) FROM t_attribute WHERE Object_ID IN ({ELEMENTS}) \
                 GROUP BY Object_ID"
            ),
            format!(
                "SELECT Object_ID, COUNT(*) FROM t_operation WHERE Object_ID IN ({ELEMENTS}) \
                 GROUP BY Object_ID"
            ),
        ] {
            for (id, n) in all(self.conn(), &sql, [package.0], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })? {
                *out.entry(ElementId(id)).or_insert(0) += usize::try_from(n).unwrap_or(0);
            }
        }
        Ok(out)
    }

    fn package_elements(&self, package: PackageId) -> Result<Vec<Element>> {
        all(
            self.conn(),
            &format!(
                "SELECT * FROM t_object WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = 0 \
                 AND IFNULL(Object_Type, '') <> 'Package'{ELEMENT_ORDER}"
            ),
            [package.0],
            rows::element_from_row,
        )
    }

    fn child_elements(&self, parent: ElementId) -> Result<Vec<Element>> {
        all(
            self.conn(),
            &format!(
                "SELECT * FROM t_object WHERE ParentID = ?1 AND Object_ID <> ParentID{ELEMENT_ORDER}"
            ),
            [parent.0],
            rows::element_from_row,
        )
    }

    fn attribute(&self, id: AttributeId) -> Result<Attribute> {
        one(
            self.conn(),
            "SELECT * FROM t_attribute WHERE ID = ?1",
            [id.0],
            rows::attribute_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Attribute, id))
    }

    fn find_attribute(&self, guid: &Guid) -> Result<Option<Attribute>> {
        one(
            self.conn(),
            "SELECT * FROM t_attribute WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::attribute_from_row,
        )
    }

    fn attributes(&self, owner: ElementId) -> Result<Vec<Attribute>> {
        all(
            self.conn(),
            "SELECT * FROM t_attribute WHERE Object_ID = ?1 ORDER BY IFNULL(Pos, 0), ID",
            [owner.0],
            rows::attribute_from_row,
        )
    }

    fn operation(&self, id: OperationId) -> Result<Operation> {
        one(
            self.conn(),
            "SELECT * FROM t_operation WHERE OperationID = ?1",
            [id.0],
            rows::operation_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Operation, id))
    }

    fn find_operation(&self, guid: &Guid) -> Result<Option<Operation>> {
        one(
            self.conn(),
            "SELECT * FROM t_operation WHERE ea_guid = ?1 ORDER BY OperationID LIMIT 1",
            [guid.as_str()],
            rows::operation_from_row,
        )
    }

    fn operations(&self, owner: ElementId) -> Result<Vec<Operation>> {
        all(
            self.conn(),
            "SELECT * FROM t_operation WHERE Object_ID = ?1 ORDER BY IFNULL(Pos, 0), OperationID",
            [owner.0],
            rows::operation_from_row,
        )
    }

    fn find_parameter(&self, guid: &Guid) -> Result<Option<Parameter>> {
        one(
            self.conn(),
            "SELECT * FROM t_operationparams WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::parameter_from_row,
        )
    }

    fn parameters(&self, operation: OperationId) -> Result<Vec<Parameter>> {
        all(
            self.conn(),
            "SELECT * FROM t_operationparams WHERE OperationID = ?1 ORDER BY IFNULL(Pos, 0), Name",
            [operation.0],
            rows::parameter_from_row,
        )
    }

    fn connector(&self, id: ConnectorId) -> Result<Connector> {
        one(
            self.conn(),
            "SELECT * FROM t_connector WHERE Connector_ID = ?1",
            [id.0],
            rows::connector_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Connector, id))
    }

    fn find_connector(&self, guid: &Guid) -> Result<Option<Connector>> {
        one(
            self.conn(),
            "SELECT * FROM t_connector WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::connector_from_row,
        )
    }

    fn element_connectors(&self, element: ElementId) -> Result<Vec<Connector>> {
        all(
            self.conn(),
            "SELECT * FROM t_connector WHERE Start_Object_ID = ?1 OR End_Object_ID = ?1 \
             ORDER BY Connector_ID",
            [element.0],
            rows::connector_from_row,
        )
    }

    fn diagram(&self, id: DiagramId) -> Result<Diagram> {
        one(
            self.conn(),
            "SELECT * FROM t_diagram WHERE Diagram_ID = ?1",
            [id.0],
            rows::diagram_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::Diagram, id))
    }

    fn find_diagram(&self, guid: &Guid) -> Result<Option<Diagram>> {
        one(
            self.conn(),
            "SELECT * FROM t_diagram WHERE ea_guid = ?1",
            [guid.as_str()],
            rows::diagram_from_row,
        )
    }

    fn package_diagrams(&self, package: PackageId) -> Result<Vec<Diagram>> {
        all(
            self.conn(),
            &format!(
                "SELECT * FROM t_diagram WHERE Package_ID = ?1 AND IFNULL(ParentID, 0) = 0{DIAGRAM_ORDER}"
            ),
            [package.0],
            rows::diagram_from_row,
        )
    }

    fn element_diagrams(&self, element: ElementId) -> Result<Vec<Diagram>> {
        all(
            self.conn(),
            &format!("SELECT * FROM t_diagram WHERE ParentID = ?1{DIAGRAM_ORDER}"),
            [element.0],
            rows::diagram_from_row,
        )
    }

    fn diagrams_showing(&self, element: ElementId) -> Result<Vec<DiagramId>> {
        all(
            self.conn(),
            "SELECT DISTINCT Diagram_ID FROM t_diagramobjects WHERE Object_ID = ?1 ORDER BY Diagram_ID",
            [element.0],
            |r| r.get(0).map(DiagramId),
        )
    }

    fn diagram_object(&self, id: DiagramObjectId) -> Result<DiagramObject> {
        one(
            self.conn(),
            "SELECT * FROM t_diagramobjects WHERE Instance_ID = ?1",
            [id.0],
            rows::diagram_object_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::DiagramObject, id))
    }

    fn diagram_objects(&self, diagram: DiagramId) -> Result<Vec<DiagramObject>> {
        all(
            self.conn(),
            "SELECT * FROM t_diagramobjects WHERE Diagram_ID = ?1 \
             ORDER BY IFNULL(Sequence, 0) DESC, Instance_ID",
            [diagram.0],
            rows::diagram_object_from_row,
        )
    }

    fn diagram_link(&self, id: DiagramLinkId) -> Result<DiagramLink> {
        one(
            self.conn(),
            "SELECT * FROM t_diagramlinks WHERE Instance_ID = ?1",
            [id.0],
            rows::diagram_link_from_row,
        )?
        .ok_or_else(|| Error::not_found(ItemKind::DiagramLink, id))
    }

    fn diagram_links(&self, diagram: DiagramId) -> Result<Vec<DiagramLink>> {
        all(
            self.conn(),
            "SELECT * FROM t_diagramlinks WHERE DiagramID = ?1 ORDER BY Instance_ID",
            [diagram.0],
            rows::diagram_link_from_row,
        )
    }

    fn tagged_values(&self, owner: &TagOwner) -> Result<Vec<TaggedValue>> {
        let conn = self.conn();
        match tag_table(conn, owner)? {
            TagTable::Rows {
                table,
                owner_column,
                value_column,
                notes_column,
                owner: id,
            } => all(
                conn,
                &format!(
                    "SELECT PropertyID, Property, {value_column} AS V, {notes_column} AS N, ea_guid \
                     FROM {table} WHERE {owner_column} = ?1 ORDER BY PropertyID"
                ),
                [id],
                |r| {
                    let tag_guid = text(r, "ea_guid")?;
                    Ok(TaggedValue {
                        id: TagId::Row(int(r, "PropertyID")?),
                        owner: owner.clone(),
                        name: text(r, "Property")?,
                        value: text(r, "V")?,
                        notes: text(r, "N")?,
                        guid: (!tag_guid.is_empty()).then(|| Guid::from_stored(&tag_guid)),
                    })
                },
            ),
            TagTable::Guid {
                owner: owner_guid,
                base_class,
            } => {
                let mut sql =
                    "SELECT PropertyID, TagValue, Notes FROM t_taggedvalue WHERE ElementID = ?1"
                        .to_owned();
                let mut params = vec![Value::Text(owner_guid.to_string())];
                if let Some(base) = base_class {
                    sql.push_str(" AND BaseClass = ?2");
                    params.push(Value::Text(base.to_owned()));
                }
                sql.push_str(" ORDER BY rowid");
                all(conn, &sql, rusqlite::params_from_iter(params), |r| {
                    Ok(TaggedValue {
                        id: TagId::Guid(guid(r, "PropertyID")?),
                        owner: owner.clone(),
                        name: text(r, "TagValue")?,
                        value: text(r, "Notes")?,
                        notes: String::new(),
                        guid: None,
                    })
                })
            }
        }
    }

    fn stereotypes(&self, owner: StereotypeOwner) -> Result<Vec<Stereotype>> {
        let conn = self.conn();
        let target = stereo_target(conn, owner)?;
        let description = one(
            conn,
            "SELECT Description FROM t_xref WHERE Client = ?1 AND Name = 'Stereotypes' \
             AND Type = ?2 ORDER BY rowid LIMIT 1",
            [target.guid.as_str(), target.xref_type],
            |r| text(r, "Description"),
        )?;
        if let Some(list) = description.as_deref().and_then(StereotypeList::parse)
            && !list.items.is_empty()
        {
            return Ok(list.items);
        }
        let column = one(
            conn,
            &format!(
                "SELECT {} AS S FROM {} WHERE {} = ?1",
                target.column, target.table, target.key_column
            ),
            [target.key],
            |r| text(r, "S"),
        )?
        .unwrap_or_default();
        Ok(if column.is_empty() {
            Vec::new()
        } else {
            vec![Stereotype::new(&column)]
        })
    }

    fn cross_references(&self, client: &Guid) -> Result<Vec<crate::CrossReference>> {
        all(
            self.conn(),
            "SELECT Name, Type, Description, Supplier, Behavior FROM t_xref WHERE Client = ?1 \
             ORDER BY rowid",
            [client.as_str()],
            |r| {
                Ok(crate::CrossReference {
                    name: text(r, "Name")?,
                    kind: text(r, "Type")?,
                    description: text(r, "Description")?,
                    supplier: text(r, "Supplier")?,
                    behavior: text(r, "Behavior")?,
                })
            },
        )
    }

    fn constraints(&self, owner: ConstraintOwner) -> Result<Vec<Constraint>> {
        let conn = self.conn();
        let simple = |sql: &str, id: i64| {
            all(conn, sql, [id], |r| {
                Ok(Constraint {
                    owner,
                    name: text(r, "C")?,
                    kind: text(r, "T")?,
                    notes: text(r, "Notes")?,
                    status: String::new(),
                    weight: None,
                })
            })
        };
        match owner {
            ConstraintOwner::Element(id) => all(
                conn,
                "SELECT \"Constraint\" AS C, ConstraintType AS T, Notes, Status, Weight \
                 FROM t_objectconstraint WHERE Object_ID = ?1 ORDER BY rowid",
                [id.0],
                |r| {
                    let weight = text(r, "Weight")?;
                    Ok(Constraint {
                        owner,
                        name: text(r, "C")?,
                        kind: text(r, "T")?,
                        notes: text(r, "Notes")?,
                        status: text(r, "Status")?,
                        weight: (!weight.is_empty()).then_some(weight),
                    })
                },
            ),
            ConstraintOwner::Attribute(id) => simple(
                "SELECT \"Constraint\" AS C, Type AS T, Notes FROM t_attributeconstraints \
                 WHERE ID = ?1 ORDER BY rowid",
                id.0,
            ),
            ConstraintOwner::OperationPre(id) => simple(
                "SELECT PreCondition AS C, Type AS T, Notes FROM t_operationpres \
                 WHERE OperationID = ?1 ORDER BY rowid",
                id.0,
            ),
            ConstraintOwner::OperationPost(id) => simple(
                "SELECT PostCondition AS C, Type AS T, Notes FROM t_operationposts \
                 WHERE OperationID = ?1 ORDER BY rowid",
                id.0,
            ),
            ConstraintOwner::Connector(id) => simple(
                "SELECT \"Constraint\" AS C, ConstraintType AS T, Notes FROM t_connectorconstraint \
                 WHERE ConnectorID = ?1 ORDER BY rowid",
                id.0,
            ),
        }
    }

    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchHit>> {
        search::search(self.conn(), query)
    }

    fn check_integrity(&self) -> Result<IntegrityReport> {
        check(self.conn())
    }
}

impl HasConn for Connection {
    fn conn(&self) -> &Connection {
        self
    }
}
