//! Typed CRUD, storage invariants, preservation and recorded undo.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]
#![allow(
    clippy::many_single_char_names,
    reason = "short names for the items of small fixtures"
)]

mod common;

use oa_model::codec::Stereotype;
use oa_model::codec::{DiagramRect, Edge, LinkGeometry, LinkPath, LinkStyle};
use oa_model::{
    Aggregation, Attribute, Connector, ConnectorType, Constraint, ConstraintOwner, Diagram,
    DiagramLink, DiagramLinkId, DiagramObject, DiagramType, Element, ElementId, ElementType,
    Operation, Package, PackageId, Parameter, ParameterKind, StereotypeOwner, TagOwner,
};
use oa_repo::{
    ChangeKind, CheckKind, ItemRef, ModelRead, ModelWrite, Repository, SearchKind, SearchQuery,
    SqliteRepository,
};

fn repo() -> (SqliteRepository, PackageId) {
    let repo = SqliteRepository::create_in_memory().unwrap();
    let root = repo.root_packages().unwrap()[0].id;
    (repo, root)
}

fn write<T>(
    repo: &mut SqliteRepository,
    mut f: impl FnMut(&mut dyn ModelWrite) -> oa_repo::Result<T>,
) -> T {
    let mut out = None;
    repo.transact(&mut |w| {
        out = Some(f(w)?);
        Ok(())
    })
    .unwrap();
    out.unwrap()
}

/// FR-REPO-146, FR-REPO-147: packages have a twin element; roots do not.
#[test]
fn fr_repo_146_packages_keep_their_element_twin_in_sync() {
    let (mut repo, root) = repo();
    let view = write(&mut repo, |w| {
        w.insert_package(&Package::new("Logical View", Some(root)))
    });
    let package = repo.package(view).unwrap();
    assert_eq!(package.parent, Some(root));
    let twin = repo.element(package.element.unwrap()).unwrap();
    assert_eq!(twin.element_type, ElementType::Package);
    assert_eq!(twin.guid, package.guid);
    assert_eq!(twin.package, root);
    assert_eq!(twin.pdata[0], view.0.to_string());

    // Renaming the package renames the twin, and the reverse.
    let mut renamed = package.clone();
    renamed.name = "Domain".into();
    write(&mut repo, |w| w.update_package(&renamed));
    assert_eq!(repo.element(twin.id).unwrap().name, "Domain");
    let mut twin = repo.element(twin.id).unwrap();
    twin.name = "Model Domain".into();
    write(&mut repo, |w| w.update_element(&twin));
    assert_eq!(repo.package(view).unwrap().name, "Model Domain");

    // A second root has no twin (FR-REPO-168).
    let second = write(&mut repo, |w| {
        w.insert_package(&Package::new("Model B", None))
    });
    assert!(repo.package(second).unwrap().element.is_none());
    assert_eq!(repo.root_packages().unwrap().len(), 2);
    assert!(repo.check_integrity().unwrap().is_clean());
}

/// FR-REPO-207, FR-REPO-208: children come in stored position order, by
/// name while every position is 0 (new items, as Enterprise Architect
/// stores them).
#[test]
fn fr_repo_207_children_are_ordered_by_position_then_name() {
    let (mut repo, root) = repo();
    for name in ["B", "A", "C"] {
        write(&mut repo, |w| {
            w.insert_element(&Element::new(ElementType::Class, name, root))
        });
    }
    let names = |repo: &SqliteRepository| -> Vec<String> {
        repo.package_elements(root)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect()
    };
    assert_eq!(names(&repo), ["A", "B", "C"], "new items sort by name");
    let mut c = repo.package_elements(root).unwrap()[2].clone();
    c.position = Some(-1);
    write(&mut repo, |w| w.update_element(&c));
    assert_eq!(names(&repo), ["C", "A", "B"]);
}

/// FR-REPO-153, FR-UML-295: feature positions stay contiguous on insert,
/// move and delete.
#[test]
fn fr_repo_153_feature_positions_stay_contiguous() {
    let (mut repo, root) = repo();
    let class = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "C", root))
    });
    for (i, name) in ["a", "b", "c", "d"].iter().enumerate() {
        let mut a = Attribute::new(class, *name);
        a.position = i64::try_from(i).unwrap();
        write(&mut repo, |w| w.insert_attribute(&a));
    }
    let order = |repo: &SqliteRepository| -> Vec<(String, i64)> {
        repo.attributes(class)
            .unwrap()
            .into_iter()
            .map(|a| (a.name, a.position))
            .collect()
    };
    let mut d = repo.attributes(class).unwrap()[3].clone();
    d.position = 0;
    write(&mut repo, |w| w.update_attribute(&d));
    assert_eq!(
        order(&repo),
        [
            ("d".into(), 0),
            ("a".into(), 1),
            ("b".into(), 2),
            ("c".into(), 3)
        ]
    );
    let a = repo.attributes(class).unwrap()[1].id;
    write(&mut repo, |w| w.delete_attribute(a));
    assert_eq!(
        order(&repo),
        [("d".into(), 0), ("b".into(), 1), ("c".into(), 2)]
    );

    // Moving to another owner closes the gap and opens one there.
    let other = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "O", root))
    });
    let mut b = repo.attributes(class).unwrap()[1].clone();
    b.owner = other;
    b.position = 0;
    write(&mut repo, |w| w.update_attribute(&b));
    assert_eq!(order(&repo), [("d".into(), 0), ("c".into(), 1)]);
    assert_eq!(repo.attributes(other).unwrap()[0].name, "b");
}

/// FR-REPO-153, FR-UML-293: operations with ordered parameters.
#[test]
fn fr_uml_293_operations_hold_ordered_parameters() {
    let (mut repo, root) = repo();
    let class = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "C", root))
    });
    let op = write(&mut repo, |w| {
        w.insert_operation(&Operation::new(class, "resize"))
    });
    for (i, name) in ["width", "height"].iter().enumerate() {
        let mut p = Parameter::new(op, *name, "int");
        p.position = i64::try_from(i).unwrap();
        write(&mut repo, |w| w.insert_parameter(&p));
    }
    let mut ret = Parameter::new(op, "width", "int");
    ret.kind = ParameterKind::Return;
    let duplicate = repo.transact(&mut |w| w.insert_parameter(&ret));
    assert!(duplicate.is_err(), "parameter names are the primary key");
    let params = repo.parameters(op).unwrap();
    assert_eq!(params.len(), 2);
    let mut renamed = params[1].clone();
    renamed.name = "h".into();
    renamed.position = 0;
    write(&mut repo, |w| w.update_parameter(&renamed));
    let names: Vec<String> = repo
        .parameters(op)
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["h", "width"]);
    let operation = repo.operation(op).unwrap();
    assert_eq!(operation.return_type, "void");
    assert_eq!(operation.concurrency, "Sequential");
}

/// FR-REPO-152: connectors with two ends, stored as EA stores them.
#[test]
fn fr_repo_152_connectors_store_both_ends() {
    let (mut repo, root) = repo();
    let a = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "Order", root))
    });
    let b = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "Line", root))
    });
    let mut c = Connector::new(ConnectorType::Aggregation, b, a);
    c.set_aggregation(Aggregation::Composite);
    c.source.multiplicity = "0..*".into();
    c.target.multiplicity = "1".into();
    c.target.role = "order".into();
    c.refresh_labels();
    let id = write(&mut repo, |w| w.insert_connector(&c));
    let stored = repo.connector(id).unwrap();
    assert_eq!(stored.subtype, "Strong");
    assert_eq!(stored.target.aggregation, Aggregation::Composite);
    assert_eq!(stored.source.multiplicity, "0..*");
    assert_eq!(stored.labels.top_end, "+order");
    assert_eq!(repo.element_connectors(a).unwrap().len(), 1);
    let raw: (i64, String) = repo
        .connection()
        .query_row(
            "SELECT DestIsAggregate, DestStyle FROM t_connector WHERE Connector_ID = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(raw.0, 2);
    // The whole's end is left unspecified, as Enterprise Architect's
    // editor leaves it.
    assert!(raw.1.contains("Navigable=Unspecified;"));
}

/// FR-REPO-149 to FR-REPO-151: diagrams, placements in EA coordinates and
/// links with EA encodings.
#[test]
fn fr_repo_150_diagram_objects_use_eas_coordinates() {
    let (mut repo, root) = repo();
    let a = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "A", root))
    });
    let b = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "B", root))
    });
    let c = write(&mut repo, |w| {
        w.insert_connector(&Connector::new(ConnectorType::Association, a, b))
    });
    let d = write(&mut repo, |w| {
        w.insert_diagram(&Diagram::new(DiagramType::Logical, "Main", root))
    });
    let oa = DiagramObject::new(d, a, DiagramRect::from_xywh(100, 203, 183, 92));
    let ob = DiagramObject::new(d, b, DiagramRect::from_xywh(400, 203, 100, 70));
    write(&mut repo, |w| w.insert_diagram_object(&oa));
    write(&mut repo, |w| w.insert_diagram_object(&ob));
    let link = DiagramLink {
        id: DiagramLinkId(0),
        diagram: d,
        connector: c,
        geometry: LinkGeometry::new(Edge::Right),
        style: LinkStyle::new(oa.style.duid().unwrap(), ob.style.duid().unwrap()),
        path: LinkPath::from_waypoints(&[oa_model::codec::DiagramPoint::new(340, 250)]),
        hidden: false,
    };
    write(&mut repo, |w| w.insert_diagram_link(&link));

    let raw: (i64, i64, i64, i64, String) = repo
        .connection()
        .query_row(
            "SELECT RectTop, RectLeft, RectRight, RectBottom, ObjectStyle FROM t_diagramobjects \
             WHERE Object_ID = ?1",
            [a.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap();
    assert_eq!((raw.0, raw.1, raw.2, raw.3), (-203, 100, 283, -295));
    assert!(raw.4.starts_with("DUID="));
    let links = repo.diagram_links(d).unwrap();
    assert_eq!(links[0].path.to_string(), "340:-250;");
    assert_eq!(repo.diagram_objects(d).unwrap().len(), 2);
    assert_eq!(repo.diagrams_showing(a).unwrap(), [d]);
    let diagram = repo.diagram(d).unwrap();
    assert_eq!(diagram.scale, 100);
    assert!(diagram.options.to_string().starts_with("HideRel=0;"));
}

/// FR-REPO-154, FR-ELM-129: tags on every owner, memo values.
#[test]
fn fr_repo_154_tagged_values_live_in_the_owner_tables() {
    let (mut repo, root) = repo();
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", root))
    });
    let f = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "F", root))
    });
    let a = write(&mut repo, |w| w.insert_attribute(&Attribute::new(e, "x")));
    let o = write(&mut repo, |w| w.insert_operation(&Operation::new(e, "run")));
    let c = write(&mut repo, |w| {
        w.insert_connector(&Connector::new(ConnectorType::Association, e, f))
    });
    let long = "y".repeat(400);
    for owner in [
        TagOwner::Element(e),
        TagOwner::Attribute(a),
        TagOwner::Operation(o),
        TagOwner::Connector(c),
        TagOwner::ConnectorSource(c),
        TagOwner::ConnectorTarget(c),
    ] {
        write(&mut repo, |w| w.set_tagged_value(&owner, "owner", "Joe"));
        write(&mut repo, |w| w.set_tagged_value(&owner, "spec", &long));
        let tags = repo.tagged_values(&owner).unwrap();
        assert_eq!(tags.len(), 2, "{owner:?}");
        assert_eq!(tags[0].text(), "Joe");
        assert_eq!(tags[1].text(), long);
        write(&mut repo, |w| w.set_tagged_value(&owner, "owner", "Ann"));
        assert_eq!(repo.tagged_values(&owner).unwrap()[0].text(), "Ann");
        assert!(write(&mut repo, |w| w.remove_tagged_value(&owner, "owner")));
        assert_eq!(repo.tagged_values(&owner).unwrap().len(), 1);
    }
    let memo: String = repo
        .connection()
        .query_row(
            "SELECT Value FROM t_objectproperties WHERE Property = 'spec'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(memo, "<memo>");
}

/// FR-REPO-155: the full stereotype list goes to `t_xref`, the first to the
/// owner's column.
#[test]
fn fr_repo_155_stereotype_lists_use_t_xref() {
    let (mut repo, root) = repo();
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", root))
    });
    let list = [
        Stereotype::new("SysML1.4::block"),
        Stereotype::new("audited"),
    ];
    write(&mut repo, |w| {
        w.set_stereotypes(StereotypeOwner::Element(e), &list)
    });
    assert_eq!(repo.element(e).unwrap().stereotype, "block");
    let read = repo.stereotypes(StereotypeOwner::Element(e)).unwrap();
    assert_eq!(read, list);
    let (description, kind): (String, String) = repo
        .connection()
        .query_row(
            "SELECT Description, Type FROM t_xref WHERE Name = 'Stereotypes'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        description,
        "@STEREO;Name=block;FQName=SysML1.4::block;@ENDSTEREO;@STEREO;Name=audited;@ENDSTEREO;"
    );
    assert_eq!(kind, "element property");
    write(&mut repo, |w| {
        w.set_stereotypes(StereotypeOwner::Element(e), &[])
    });
    assert_eq!(
        repo.stereotypes(StereotypeOwner::Element(e)).unwrap(),
        Vec::<Stereotype>::new()
    );
    assert_eq!(repo.element(e).unwrap().stereotype, "");
}

/// FR-UML-292, FR-UML-304: constraints on each owner kind.
#[test]
fn fr_uml_292_constraints_on_each_owner() {
    let (mut repo, root) = repo();
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", root))
    });
    let a = write(&mut repo, |w| w.insert_attribute(&Attribute::new(e, "x")));
    let o = write(&mut repo, |w| w.insert_operation(&Operation::new(e, "run")));
    let c = write(&mut repo, |w| {
        w.insert_connector(&Connector::new(ConnectorType::Dependency, e, e))
    });
    for owner in [
        ConstraintOwner::Element(e),
        ConstraintOwner::Attribute(a),
        ConstraintOwner::OperationPre(o),
        ConstraintOwner::OperationPost(o),
        ConstraintOwner::Connector(c),
    ] {
        let constraint = Constraint {
            owner,
            name: "x > 0".into(),
            kind: "Invariant".into(),
            notes: "n".into(),
            status: String::new(),
            weight: None,
        };
        write(&mut repo, |w| w.put_constraint(&constraint));
        write(&mut repo, |w| w.put_constraint(&constraint));
        assert_eq!(
            repo.constraints(owner).unwrap(),
            std::slice::from_ref(&constraint)
        );
        assert!(write(&mut repo, |w| w.remove_constraint(owner, "x > 0")));
        assert_eq!(repo.constraints(owner).unwrap(), Vec::<Constraint>::new());
    }
}

/// Deleting an element removes everything it owns and its placements.
#[test]
fn deleting_cascades_to_owned_items() {
    let (mut repo, root) = repo();
    let pkg = write(&mut repo, |w| {
        w.insert_package(&Package::new("P", Some(root)))
    });
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", pkg))
    });
    let mut child = Element::new(ElementType::Class, "Inner", pkg);
    child.parent = Some(e);
    write(&mut repo, |w| w.insert_element(&child));
    let other = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "O", root))
    });
    write(&mut repo, |w| w.insert_attribute(&Attribute::new(e, "x")));
    write(&mut repo, |w| {
        w.insert_connector(&Connector::new(ConnectorType::Association, e, other))
    });
    let d = write(&mut repo, |w| {
        w.insert_diagram(&Diagram::new(DiagramType::Logical, "D", root))
    });
    write(&mut repo, |w| {
        w.insert_diagram_object(&DiagramObject::new(
            d,
            e,
            DiagramRect::from_xywh(0, 0, 10, 10),
        ))
    });
    write(&mut repo, |w| {
        w.set_tagged_value(&TagOwner::Element(e), "t", "v")
    });

    write(&mut repo, |w| w.delete_package(pkg));
    let conn = repo.connection();
    let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(count("SELECT COUNT(*) FROM t_object"), 1, "only O remains");
    assert_eq!(count("SELECT COUNT(*) FROM t_attribute"), 0);
    assert_eq!(count("SELECT COUNT(*) FROM t_connector"), 0);
    assert_eq!(count("SELECT COUNT(*) FROM t_diagramobjects"), 0);
    assert_eq!(count("SELECT COUNT(*) FROM t_objectproperties"), 0);
    assert_eq!(count("SELECT COUNT(*) FROM t_package"), 1);
    assert!(repo.check_integrity().unwrap().is_clean());
}

/// Moving an element moves its nested elements and child diagrams.
#[test]
fn moving_an_element_moves_what_it_owns() {
    let (mut repo, root) = repo();
    let p = write(&mut repo, |w| {
        w.insert_package(&Package::new("P", Some(root)))
    });
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Activity, "E", root))
    });
    let mut child = Element::new(ElementType::Action, "Do", root);
    child.parent = Some(e);
    let child = write(&mut repo, |w| w.insert_element(&child));
    let mut d = Diagram::new(DiagramType::Activity, "Flow", root);
    d.parent = Some(e);
    let d = write(&mut repo, |w| w.insert_diagram(&d));
    let mut moved = repo.element(e).unwrap();
    moved.package = p;
    write(&mut repo, |w| w.update_element(&moved));
    assert_eq!(repo.element(child).unwrap().package, p);
    assert_eq!(repo.diagram(d).unwrap().package, p);
}

/// FR-REPO-144, NFR-025: unknown columns, unknown style keys and columns
/// the model does not edit keep their bytes through an edit.
#[test]
fn nfr_025_unknown_data_survives_edits() {
    let (mut repo, root) = repo();
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", root))
    });
    let conn = repo.connection();
    conn.execute_batch(
        "ALTER TABLE t_object ADD COLUMN FutureColumn TEXT; \
         CREATE TABLE t_future (k TEXT PRIMARY KEY, v BLOB); \
         INSERT INTO t_future VALUES ('a', x'00ff');",
    )
    .unwrap();
    conn.execute(
        "UPDATE t_object SET FutureColumn = 'keep', StyleEx = 'Zed=1;MDoc=1;', \
         PDATA3 = 'opaque', GenFile = NULL, Phase = '1.0 ', \
         ModifiedDate = '2001-01-01 00:00:00' WHERE Object_ID = ?1",
        [e.0],
    )
    .unwrap();
    let before = common::dump(repo.connection());
    let mut element = repo.element(e).unwrap();
    element.notes = "changed".into();
    write(&mut repo, |w| w.update_element(&element));
    let diff = common::diff(&before, &common::dump(repo.connection()));
    assert_eq!(
        diff,
        [common::RowDiff::Changed {
            table: "t_object".into(),
            rowid: e.0,
            columns: vec!["Note".into(), "ModifiedDate".into()],
        }]
    );
}

/// NFR-022: a recorded transaction undoes and redoes exactly.
#[test]
fn nfr_022_change_sets_undo_and_redo_exactly() {
    let (mut repo, root) = repo();
    let start = common::dump(repo.connection());
    let changes = repo
        .transact(&mut |w| {
            let p = w.insert_package(&Package::new("P", Some(root)))?;
            let e = w.insert_element(&Element::new(ElementType::Class, "E", p))?;
            w.insert_attribute(&Attribute::new(e, "x"))?;
            w.set_tagged_value(&TagOwner::Element(e), "k", "v")?;
            w.set_stereotypes(StereotypeOwner::Element(e), &[Stereotype::new("entity")])?;
            Ok(())
        })
        .unwrap();
    let after = common::dump(repo.connection());
    assert!(
        changes
            .changes()
            .iter()
            .any(|c| c.kind == ChangeKind::Created && matches!(c.item, ItemRef::Element { .. }))
    );
    let undone = repo.apply(&changes, true).unwrap();
    assert!(undone.iter().all(|c| c.kind != ChangeKind::Created));
    assert_eq!(common::dump(repo.connection()), start);
    repo.apply(&changes, false).unwrap();
    assert_eq!(common::dump(repo.connection()), after);
    repo.apply(&changes, true).unwrap();

    // A delete is undone with every owned row and the same rowids.
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "Gone", root))
    });
    write(&mut repo, |w| w.insert_attribute(&Attribute::new(e, "x")));
    let before = common::dump(repo.connection());
    let deletion = repo.transact(&mut |w| w.delete_element(e)).unwrap();
    repo.apply(&deletion, true).unwrap();
    assert_eq!(common::dump(repo.connection()), before);
}

/// A failing transaction writes nothing (NFR-020).
#[test]
fn nfr_020_failed_transactions_write_nothing() {
    let (mut repo, root) = repo();
    let before = common::dump(repo.connection());
    let result = repo.transact(&mut |w| {
        w.insert_element(&Element::new(ElementType::Class, "A", root))?;
        w.element(ElementId(999_999)).map(|_| ())
    });
    assert!(result.is_err());
    assert_eq!(common::dump(repo.connection()), before);
}

/// FR-REPO-107, FR-REPO-108: faults are found and recovered.
#[test]
fn fr_repo_107_integrity_check_finds_and_recovers_faults() {
    let (mut repo, root) = repo();
    let p = write(&mut repo, |w| {
        w.insert_package(&Package::new("P", Some(root)))
    });
    let e = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "E", p))
    });
    let f = write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Class, "F", root))
    });
    let c = write(&mut repo, |w| {
        w.insert_connector(&Connector::new(ConnectorType::Association, e, f))
    });
    let _ = c;
    let conn = repo.connection();
    conn.execute_batch(&format!(
        "INSERT INTO t_attribute (Object_ID, Name, ea_guid) VALUES (987654, 'orphan', '{{00000000-0000-4000-8000-000000000001}}');
         UPDATE t_object SET Package_ID = 4242 WHERE Object_ID = {e};
         UPDATE t_object SET ea_guid = NULL WHERE Object_ID = {f};
         UPDATE t_object SET ParentID = 5555 WHERE Object_ID = {f};
         DELETE FROM t_object WHERE Object_ID = {f};
         INSERT INTO t_diagramobjects (Diagram_ID, Object_ID) VALUES (777, 1);",
        e = e.0,
        f = f.0
    ))
    .unwrap();
    let report = repo.check_integrity().unwrap();
    let checks: std::collections::BTreeSet<CheckKind> =
        report.findings.iter().map(|f| f.check).collect();
    assert!(
        checks.contains(&CheckKind::ObjectFeatures),
        "{}",
        report.to_log()
    );
    assert!(checks.contains(&CheckKind::ObjectStructure));
    assert!(checks.contains(&CheckKind::Connectors));
    assert!(checks.contains(&CheckKind::CrossReferences));
    assert!(report.to_log().lines().count() > 4);

    // Report only changed nothing; recover fixes everything.
    let mut recovered = None;
    repo.transact(&mut |w| {
        recovered = Some(w.recover_integrity()?);
        Ok(())
    })
    .unwrap();
    assert!(recovered.unwrap().fixed >= 4);
    let after = repo.check_integrity().unwrap();
    assert!(after.is_clean(), "{}", after.to_log());
    let moved = repo.element(e).unwrap();
    assert_eq!(
        repo.package(moved.package).unwrap().name,
        oa_repo::RECOVERED_PACKAGE
    );
}

/// FR-MCP-026: search by text and filters.
#[test]
fn fr_mcp_026_search_finds_items_by_text_and_filters() {
    let (mut repo, root) = repo();
    let p = write(&mut repo, |w| {
        w.insert_package(&Package::new("Sales", Some(root)))
    });
    let mut order = Element::new(ElementType::Class, "Order", p);
    order.notes = "An order placed by a customer".into();
    order.status = "Approved".into();
    let order = write(&mut repo, |w| w.insert_element(&order));
    write(&mut repo, |w| {
        w.insert_element(&Element::new(ElementType::Actor, "Customer", root))
    });
    write(&mut repo, |w| {
        w.set_tagged_value(&TagOwner::Element(order), "owner", "Ann")
    });
    write(&mut repo, |w| {
        w.set_stereotypes(
            StereotypeOwner::Element(order),
            &[Stereotype::new("x"), Stereotype::new("entity")],
        )
    });

    let find = |q: SearchQuery| -> Vec<String> {
        repo.search(&q)
            .unwrap()
            .into_iter()
            .map(|h| h.name)
            .collect()
    };
    assert_eq!(
        find(SearchQuery {
            text: "placed by".into(),
            ..Default::default()
        }),
        ["Order"]
    );
    assert_eq!(
        find(SearchQuery {
            text: "customer".into(),
            kinds: vec![SearchKind::Element],
            ..Default::default()
        }),
        ["Customer", "Order"]
    );
    assert_eq!(
        find(SearchQuery {
            element_type: Some("Actor".into()),
            ..Default::default()
        }),
        ["Customer"]
    );
    assert_eq!(
        find(SearchQuery {
            package: Some(p),
            kinds: vec![SearchKind::Element],
            ..Default::default()
        }),
        ["Order"]
    );
    assert_eq!(
        find(SearchQuery {
            status: Some("Approved".into()),
            ..Default::default()
        }),
        ["Order"]
    );
    assert_eq!(
        find(SearchQuery {
            stereotype: Some("entity".into()),
            kinds: vec![SearchKind::Element],
            ..Default::default()
        }),
        ["Order"]
    );
    assert_eq!(
        find(SearchQuery {
            tag: Some(("owner".into(), Some("Ann".into()))),
            ..Default::default()
        }),
        ["Order"]
    );
    assert_eq!(
        find(SearchQuery {
            text: "100%".into(),
            ..Default::default()
        }),
        Vec::<String>::new()
    );
}

/// FR-UML-209, FR-UML-210: an element's `t_xref` rows are read as stored,
/// and a `Partitions` row yields its operands top first (this one in the
/// order Open Architect 0.1 wrote, without a size on the last entry).
#[test]
fn fr_uml_209_cross_references_and_partitions_are_read() {
    let (mut repo, root) = repo();
    let fragment = write(&mut repo, |w| {
        w.insert_element(&Element::new(
            ElementType::parse("InteractionFragment"),
            "",
            root,
        ))
    });
    let guid = repo.element(fragment).unwrap().guid;
    repo.connection()
        .execute(
            "INSERT INTO t_xref (XrefID, Name, Type, Visibility, Partition, Description, Client, Supplier) \
             VALUES ('{11111111-1111-1111-1111-111111111111}', 'Partitions', 'element property', 'Public', '0', \
             '@PAR;Name=x > 0;Size=50;@ENDPAR;@PAR;Name=else;@ENDPAR;', ?1, '<none>')",
            [guid.as_str()],
        )
        .unwrap();
    let refs = repo.cross_references(&guid).unwrap();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].name, "Partitions");
    assert_eq!(refs[0].kind, "element property");
    let parts = oa_repo::partitions(&refs);
    assert_eq!(parts.len(), 2);
    assert_eq!(
        (parts[0].name.as_str(), parts[0].size),
        ("x > 0", Some(50.0))
    );
    assert_eq!((parts[1].name.as_str(), parts[1].size), ("else", None));
}
