//! Command layer behaviour: batches, validation, undo, events, panics and
//! queries.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::sync::{Arc, Mutex};

use oa_app::{
    AppError, AttributeSpec, ChangeEvent, Command, Details, ElementSpec, EndSpec, OperationSpec,
    Origin, ParameterSpec, Placement, Ref, Session, SessionOptions, Traverse,
};
use oa_model::{Aggregation, ConnectorType, DiagramType, Element, ElementType};
use oa_repo::{ChangeKind, ItemRef, SearchQuery};

fn session() -> Session {
    Session::in_memory().unwrap()
}

fn class(owner: &str, name: &str, local: &str) -> Command {
    Command::CreateElement {
        owner: Ref::parse(owner),
        spec: ElementSpec::new(ElementType::Class, name),
        local: Some(local.into()),
    }
}

fn connector(kind: ConnectorType, source: &str, target: &str) -> Command {
    connector_with(
        kind,
        source,
        target,
        EndSpec::default(),
        EndSpec::default(),
        None,
    )
}

fn connector_with(
    kind: ConnectorType,
    source: &str,
    target: &str,
    source_end: EndSpec,
    target_end: EndSpec,
    local: Option<&str>,
) -> Command {
    Command::CreateConnector {
        connector_type: kind,
        source: Ref::parse(source),
        target: Ref::parse(target),
        name: String::new(),
        stereotypes: Vec::new(),
        direction: None,
        source_end,
        target_end,
        guard: String::new(),
        notes: String::new(),
        local: local.map(str::to_owned),
    }
}

/// FR-MCP-041, FR-MCP-048: one batch builds packages, classes with
/// features and connectors, using aliases.
#[test]
fn fr_mcp_048_batches_build_models_with_aliases() {
    let mut s = session();
    let mut order = ElementSpec::new(ElementType::Class, "Order");
    order.attributes = vec![
        AttributeSpec {
            name: "id".into(),
            type_name: "int".into(),
            ..Default::default()
        },
        AttributeSpec {
            name: "total".into(),
            ..Default::default()
        },
    ];
    order.operations = vec![OperationSpec {
        name: "add".into(),
        parameters: vec![ParameterSpec {
            name: "item".into(),
            type_name: "Item".into(),
            ..Default::default()
        }],
        ..Default::default()
    }];
    let outcome = s
        .execute_batch(
            "Build sales",
            &[
                Command::CreatePackage {
                    parent: Ref::parse("Model"),
                    name: "Sales".into(),
                    notes: String::new(),
                    local: Some("sales".into()),
                },
                Command::CreateElement {
                    owner: Ref::parse("$sales"),
                    spec: order,
                    local: Some("order".into()),
                },
                class("$sales", "Customer", "customer"),
                connector_with(
                    ConnectorType::Association,
                    "$order",
                    "$customer",
                    EndSpec::default(),
                    EndSpec {
                        multiplicity: Some("1".into()),
                        role: Some("buyer".into()),
                        ..Default::default()
                    },
                    None,
                ),
            ],
        )
        .unwrap();
    assert_eq!(outcome.step, "Build sales");
    assert!(
        outcome
            .created
            .iter()
            .any(|c| c.alias.as_deref() == Some("order"))
    );
    assert_eq!(s.undo_names(), ["Build sales"]);

    let details = s.query().element(&Ref::parse("Model/Sales/Order")).unwrap();
    assert_eq!(details.attributes.len(), 2);
    assert_eq!(
        details.attributes[1].type_name, "int",
        "FR-UML-289 default type"
    );
    assert_eq!(details.operations[0].parameters[0].name, "item");
    assert_eq!(details.connectors.len(), 1);
    assert_eq!(details.connectors[0].other.name, "Customer");
    assert_eq!(details.summary.path, "Model/Sales/Order");
}

/// FR-MCP-048: a failing batch changes nothing and names the failing
/// command.
#[test]
fn fr_mcp_048_failing_batches_change_nothing() {
    let mut s = session();
    let before = s.model().stats().unwrap();
    let error = s
        .execute_batch(
            "Broken",
            &[
                class("Model", "A", "a"),
                connector(ConnectorType::Association, "$a", "$missing"),
            ],
        )
        .unwrap_err();
    assert!(
        matches!(error, AppError::InBatch { index: 1, .. }),
        "{error}"
    );
    assert!(error.to_string().contains("$missing"), "{error}");
    assert_eq!(s.model().stats().unwrap(), before);
    assert_eq!(s.undo_names(), Vec::<String>::new());
}

/// FR-UML-356, FR-MCP-045: strict syntax refuses illegal connectors and
/// can be turned off.
#[test]
fn fr_mcp_045_strict_syntax_refuses_illegal_connectors() {
    let mut s = session();
    s.execute_batch(
        "Setup",
        &[
            Command::CreateElement {
                owner: Ref::parse("Model"),
                spec: ElementSpec::new(ElementType::UseCase, "Pay"),
                local: None,
            },
            class("Model", "Invoice", "i"),
        ],
    )
    .unwrap();
    let generalization = connector(ConnectorType::Generalization, "Model/Pay", "Model/Invoice");
    let error = s.execute(&generalization).unwrap_err();
    assert!(error.to_string().contains("strict UML syntax"), "{error}");
    s.set_options(SessionOptions {
        strict_syntax: false,
        ..SessionOptions::default()
    });
    s.execute(&generalization).unwrap();
}

/// FR-UML-360: self generalization and leaf generals are refused.
#[test]
fn fr_uml_360_generalization_rules() {
    let mut s = session();
    s.execute(&class("Model", "A", "a")).unwrap();
    let error = s
        .execute(&connector(
            ConnectorType::Generalization,
            "Model/A",
            "Model/A",
        ))
        .unwrap_err();
    assert!(error.to_string().contains("itself"), "{error}");
    s.execute(&class("Model", "B", "b")).unwrap();
    s.execute(&Command::UpdateElement {
        element: Ref::parse("Model/A"),
        patch: oa_app::ElementPatch {
            is_leaf: Some(true),
            ..Default::default()
        },
    })
    .unwrap();
    let error = s
        .execute(&connector(
            ConnectorType::Generalization,
            "Model/B",
            "Model/A",
        ))
        .unwrap_err();
    assert!(error.to_string().contains("leaf"), "{error}");
}

/// Ownership rules: no package cycles, no nesting cycles, owner types.
#[test]
fn ownership_and_cycle_rules() {
    let mut s = session();
    s.execute_batch(
        "Tree",
        &[
            Command::CreatePackage {
                parent: Ref::parse("Model"),
                name: "A".into(),
                notes: String::new(),
                local: None,
            },
            Command::CreatePackage {
                parent: Ref::parse("Model/A"),
                name: "B".into(),
                notes: String::new(),
                local: None,
            },
            class("Model/A", "Outer", "o"),
            class("$o", "Inner", "i"),
        ],
    )
    .unwrap();
    let error = s
        .execute(&Command::MovePackage {
            package: Ref::parse("Model/A"),
            parent: Ref::parse("Model/A/B"),
        })
        .unwrap_err();
    assert!(error.to_string().contains("into itself"), "{error}");
    let error = s
        .execute(&Command::MoveElement {
            element: Ref::parse("Model/A/Outer"),
            owner: Ref::parse("Model/A/Outer/Inner"),
        })
        .unwrap_err();
    assert!(error.to_string().contains("inside itself"), "{error}");
    let error = s
        .execute(&Command::CreateElement {
            owner: Ref::parse("Model"),
            spec: ElementSpec::new(ElementType::Port, "p"),
            local: None,
        })
        .unwrap_err();
    assert!(error.to_string().contains("owned by an element"), "{error}");
    let error = s.execute(&Command::DeletePackage {
        package: Ref::parse("Model"),
    });
    assert!(
        error.is_err(),
        "a non empty root cannot be deleted (FR-REPO-174)"
    );
    s.execute(&Command::MovePackage {
        package: Ref::parse("Model/A/B"),
        parent: Ref::parse("Model"),
    })
    .unwrap();
    assert!(s.query().details(&Ref::parse("Model/B")).is_ok());
}

/// NFR-022: undo and redo restore named steps; the history holds more
/// than 1,000 steps.
#[test]
fn nfr_022_more_than_a_thousand_undo_steps() {
    let mut s = session();
    for i in 0..1_050 {
        s.execute(&Command::CreateElement {
            owner: Ref::parse("Model"),
            spec: ElementSpec::new(ElementType::Class, format!("C{i}")),
            local: None,
        })
        .unwrap();
    }
    assert_eq!(s.undo_names().len(), 1_050);
    assert_eq!(s.undo_names()[0], "Create Class C1049");
    for _ in 0..1_050 {
        assert!(s.undo().unwrap().is_some());
    }
    assert_eq!(s.model().stats().unwrap().elements, 0);
    assert_eq!(s.undo().unwrap(), None);
    assert_eq!(s.redo().unwrap().as_deref(), Some("Create Class C0"));
    assert_eq!(s.model().stats().unwrap().elements, 1);
}

/// Change events describe executed, undone and redone steps.
#[test]
fn change_events_reach_subscribers() {
    let mut s = session();
    let events: Arc<Mutex<Vec<ChangeEvent>>> = Arc::default();
    let sink = Arc::clone(&events);
    let id = s.subscribe(move |e| sink.lock().unwrap().push(e.clone()));
    s.execute(&class("Model", "A", "a")).unwrap();
    s.undo().unwrap();
    s.redo().unwrap();
    {
        let events = events.lock().unwrap();
        let origins: Vec<Origin> = events.iter().map(|e| e.origin).collect();
        assert_eq!(origins, [Origin::Execute, Origin::Undo, Origin::Redo]);
        let created = &events[0].changes;
        assert!(created.iter().any(|c| c.kind == ChangeKind::Created
            && matches!(c.item, ItemRef::Element { .. })));
        assert!(
            events[1]
                .changes
                .iter()
                .any(|c| c.kind == ChangeKind::Deleted)
        );
    }
    assert!(s.unsubscribe(id));
    s.execute(&class("Model", "B", "b")).unwrap();
    assert_eq!(events.lock().unwrap().len(), 3);
}

/// NFR-026: a panic inside a command leaves the model unchanged and the
/// session usable.
#[test]
fn nfr_026_panics_do_not_corrupt_the_session() {
    let mut s = session();
    s.execute(&class("Model", "Keep", "k")).unwrap();
    let before = s.model().stats().unwrap();
    let result = s.run("Faulty", &mut |w| {
        let root = w.root_packages()?[0].id;
        w.insert_element(&Element::new(ElementType::Class, "Half", root))?;
        panic!("injected fault");
    });
    let Err(AppError::Panic(message)) = result else {
        panic!("expected a panic error, got {result:?}");
    };
    assert!(message.contains("injected fault"));
    assert_eq!(s.model().stats().unwrap(), before);
    assert_eq!(s.undo_names().len(), 1);
    s.execute(&class("Model", "After", "a")).unwrap();
    assert!(s.check_integrity().unwrap().is_clean());
}

/// FR-MCP-062, FR-MCP-063, FR-MCP-064, FR-MCP-067: placing elements without
/// coordinates avoids overlap and shows connectors between placed ends.
#[test]
fn fr_mcp_063_diagrams_show_connectors_between_placed_elements() {
    let mut s = session();
    s.execute_batch(
        "Build",
        &[
            class("Model", "A", "a"),
            class("Model", "B", "b"),
            class("Model", "C", "c"),
            connector_with(
                ConnectorType::Aggregation,
                "$b",
                "$a",
                EndSpec::default(),
                EndSpec {
                    aggregation: Some(Aggregation::Composite),
                    multiplicity: Some("0..*".into()),
                    ..Default::default()
                },
                None,
            ),
            Command::CreateDiagram {
                owner: Ref::parse("Model"),
                diagram_type: DiagramType::Logical,
                name: "Main".into(),
                notes: String::new(),
                local: Some("d".into()),
            },
            Command::AddToDiagram {
                diagram: Ref::parse("$d"),
                elements: ["$a", "$b", "$c"]
                    .iter()
                    .map(|e| Placement {
                        element: Ref::parse(e),
                        x: None,
                        y: None,
                        width: None,
                        height: None,
                        inside: None,
                        operand: None,
                        covers: Vec::new(),
                    })
                    .collect(),
            },
        ],
    )
    .unwrap();
    let d = s.query().diagram(&Ref::parse("Model/Main")).unwrap();
    assert_eq!(d.objects.len(), 3);
    for (i, a) in d.objects.iter().enumerate() {
        for b in &d.objects[i + 1..] {
            let separate = a.x + a.width <= b.x
                || b.x + b.width <= a.x
                || a.y + a.height <= b.y
                || b.y + b.height <= a.y;
            assert!(separate, "{a:?} overlaps {b:?}");
        }
    }
    assert_eq!(d.links.len(), 1);
    let c = s
        .query()
        .connector(&Ref::Guid(d.links[0].connector.clone()))
        .unwrap();
    assert_eq!(c.subtype, "Strong");
    assert_eq!(c.target.aggregation, Aggregation::Composite);

    s.execute(&Command::MoveDiagramObject {
        diagram: Ref::parse("Model/Main"),
        element: Ref::parse("Model/C"),
        x: Some(500),
        y: Some(400),
        width: None,
        height: None,
        z_order: Some(1),
    })
    .unwrap();
    s.execute(&Command::SetAppearance {
        diagram: Ref::parse("Model/Main"),
        element: Ref::parse("Model/C"),
        appearance: oa_model::codec::Appearance {
            fill: Some(oa_model::codec::Colorref::from_rgb(255, 0, 0)),
            ..Default::default()
        },
    })
    .unwrap();
    s.execute(&Command::RemoveFromDiagram {
        diagram: Ref::parse("Model/Main"),
        elements: vec![Ref::parse("Model/A")],
    })
    .unwrap();
    let d = s.query().diagram(&Ref::parse("Model/Main")).unwrap();
    assert_eq!(d.objects.len(), 2);
    assert!(d.links.is_empty(), "the link goes with its end");
    let moved = d.objects.iter().find(|o| o.element.name == "C").unwrap();
    assert_eq!((moved.x, moved.y), (500, 400));
    assert_eq!(moved.appearance.fill, Some(oa_model::codec::Colorref(255)));
    assert!(
        s.query().details(&Ref::parse("Model/A")).is_ok(),
        "still in the model"
    );
}

/// FR-MCP-020, FR-MCP-022, FR-MCP-026, FR-MCP-028: the queries.
#[test]
fn fr_mcp_022_queries_cover_the_model() {
    let mut s = session();
    s.execute_batch(
        "Build",
        &[
            Command::CreatePackage {
                parent: Ref::parse("Model"),
                name: "P".into(),
                notes: String::new(),
                local: Some("p".into()),
            },
            class("$p", "A", "a"),
            class("$p", "B", "b"),
            class("$p", "C", "c"),
            connector(ConnectorType::Dependency, "$a", "$b"),
            connector(ConnectorType::Dependency, "$b", "$c"),
            Command::SetTaggedValue {
                owner: Ref::parse("$a"),
                end: None,
                name: "owner".into(),
                value: "Ann".into(),
            },
            Command::ApplyStereotype {
                owner: Ref::parse("$a"),
                end: None,
                stereotype: "entity".into(),
            },
        ],
    )
    .unwrap();
    let q = s.query();
    let info = q.project_info().unwrap();
    assert_eq!(info.name, "Model");
    assert_eq!(info.stats.elements, 3);
    let tree = q.package_tree(None, 1).unwrap();
    assert_eq!(tree[0].children.len(), 1);
    assert!(
        tree[0].children[0].children.is_empty(),
        "depth 1 stops here"
    );
    assert_eq!(tree[0].children[0].child_count, 3);
    let deep = q.package_tree(None, 2).unwrap();
    assert_eq!(deep[0].children[0].children.len(), 3);

    let one = q
        .relationships(&Ref::parse("Model/P/A"), 1, &[], Traverse::Both)
        .unwrap();
    assert_eq!(one.len(), 1);
    let two = q
        .relationships(&Ref::parse("Model/P/A"), 2, &[], Traverse::Outgoing)
        .unwrap();
    assert_eq!(
        two.iter()
            .map(|r| (r.element.name.as_str(), r.depth))
            .collect::<Vec<_>>(),
        [("B", 1), ("C", 2)]
    );
    assert_eq!(
        q.relationships(&Ref::parse("Model/P/A"), 2, &[], Traverse::Incoming)
            .unwrap()
            .len(),
        0
    );
    assert!(
        q.relationships(&Ref::parse("Model/P/A"), 6, &[], Traverse::Both)
            .is_err()
    );

    let hits = q
        .search(&SearchQuery {
            text: "b".into(),
            kinds: vec![oa_repo::SearchKind::Element],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(hits.len(), 1);
    let Details::Element(a) = q.details(&Ref::parse("Model/P/A")).unwrap() else {
        panic!("not an element");
    };
    assert_eq!(a.tags[0].value, "Ann");
    assert_eq!(a.stereotypes, ["entity"]);
    let json = serde_json::to_value(&*a).unwrap();
    assert_eq!(json["type"], "Class");
    assert!(matches!(
        q.details(&Ref::parse("Model/P")).unwrap(),
        Details::Package(_)
    ));
}

/// FR-UML-305: reversing swaps ends and keeps diagram links consistent.
#[test]
fn fr_uml_305_reverse_connector() {
    let mut s = session();
    s.execute_batch(
        "Build",
        &[
            class("Model", "A", "a"),
            class("Model", "B", "b"),
            Command::CreateElement {
                owner: Ref::parse("Model"),
                spec: ElementSpec::new(ElementType::Note, ""),
                local: Some("note".into()),
            },
            connector_with(
                ConnectorType::Association,
                "$a",
                "$b",
                EndSpec {
                    role: Some("from".into()),
                    ..Default::default()
                },
                EndSpec::default(),
                Some("c"),
            ),
        ],
    )
    .unwrap();
    let guid = s
        .query()
        .element(&Ref::parse("Model/A"))
        .unwrap()
        .connectors[0]
        .guid
        .clone();
    s.execute(&Command::ReverseConnector {
        connector: Ref::Guid(guid.clone()),
    })
    .unwrap();
    let c = s.query().connector(&Ref::Guid(guid)).unwrap();
    assert_eq!(c.source.element.name, "B");
    assert_eq!(c.target.role, "from");
}

/// A use case relationship names its kind in `SubType`, an extend gets
/// the `MOFProps` cross reference, and an association navigable to its
/// target points there, as Enterprise Architect stores them.
#[test]
fn connectors_are_stored_as_enterprise_architect_writes_them() {
    let mut s = session();
    let usecase = |name: &str, local: &str| Command::CreateElement {
        owner: Ref::parse("Model"),
        spec: ElementSpec::new(ElementType::UseCase, name),
        local: Some(local.into()),
    };
    let mut extend = connector(ConnectorType::UseCase, "$voucher", "$pay");
    if let Command::CreateConnector { stereotypes, .. } = &mut extend {
        *stereotypes = vec!["extend".into()];
    }
    s.execute_batch(
        "Build",
        &[
            usecase("Pay", "pay"),
            usecase("Apply voucher", "voucher"),
            extend,
            class("Model", "A", "a"),
            class("Model", "B", "b"),
            Command::CreateElement {
                owner: Ref::parse("Model"),
                spec: ElementSpec::new(ElementType::Note, "Remark"),
                local: Some("note".into()),
            },
            connector_with(
                ConnectorType::Association,
                "$a",
                "$b",
                EndSpec::default(),
                EndSpec {
                    navigability: Some(oa_model::Navigability::Navigable),
                    ..Default::default()
                },
                None,
            ),
            connector(ConnectorType::NoteLink, "$note", "$a"),
        ],
    )
    .unwrap();
    let model = s.model();
    let root = model.root_packages().unwrap()[0].id;
    let elements = model.package_elements(root).unwrap();
    let id = |name: &str| elements.iter().find(|e| e.name == name).unwrap().id;
    let uc = model
        .element_connectors(id("Apply voucher"))
        .unwrap()
        .remove(0);
    assert_eq!(
        (uc.subtype.as_str(), uc.stereotype.as_str()),
        ("Extends", "extend")
    );
    let xrefs = model.cross_references(&uc.guid).unwrap();
    let mof = xrefs.iter().find(|x| x.name == "MOFProps").unwrap();
    assert_eq!(
        (
            mof.kind.as_str(),
            mof.behavior.as_str(),
            mof.description.as_str()
        ),
        ("connector property", "extensionLocation", "-1;0;0")
    );
    let links = model.element_connectors(id("A")).unwrap();
    let assoc = links
        .iter()
        .find(|c| c.connector_type == ConnectorType::Association)
        .unwrap();
    assert_eq!(assoc.direction.as_str(), "Source -> Destination");
    assert_eq!(assoc.target.navigable_flag, Some(0));
    let note = links
        .iter()
        .find(|c| c.connector_type == ConnectorType::NoteLink)
        .unwrap();
    assert_eq!(note.source.style.to_string(), "Navigable=Non-Navigable;");
    assert!(note.target.changeable.is_empty() && note.target.scope.is_empty());
}

/// An object node is stored as an Object and a partition as a dock, as
/// Enterprise Architect's activity toolbox stores them.
#[test]
fn activity_elements_are_stored_as_enterprise_architect_writes_them() {
    let mut s = session();
    let element = |kind: ElementType, name: &str, local: &str| Command::CreateElement {
        owner: Ref::parse("Model"),
        spec: ElementSpec::new(kind, name),
        local: Some(local.into()),
    };
    s.execute_batch(
        "Build",
        &[
            element(ElementType::ObjectNode, "Parcel", "parcel"),
            element(ElementType::ActivityPartition, "Courier", "lane"),
            element(ElementType::Action, "Pack", "pack"),
            element(ElementType::Action, "Abort", "abort"),
            Command::CreateDiagram {
                owner: Ref::parse("Model"),
                diagram_type: DiagramType::Activity,
                name: "Flow".into(),
                notes: String::new(),
                local: Some("d".into()),
            },
            Command::AddToDiagram {
                diagram: Ref::parse("$d"),
                elements: ["$parcel", "$lane", "$pack", "$abort"]
                    .iter()
                    .map(|e| Placement {
                        element: Ref::parse(e),
                        x: None,
                        y: None,
                        width: None,
                        height: None,
                        inside: None,
                        operand: None,
                        covers: Vec::new(),
                    })
                    .collect(),
            },
            connector(ConnectorType::InterruptFlow, "$pack", "$abort"),
        ],
    )
    .unwrap();
    let model = s.model();
    let root = model.root_packages().unwrap()[0].id;
    let elements = model.package_elements(root).unwrap();
    // An interrupt flow is a direct line, on the connector and its link.
    let pack = elements.iter().find(|e| e.name == "Pack").unwrap();
    let interrupt = model.element_connectors(pack.id).unwrap().remove(0);
    assert_eq!(interrupt.route_style, 1);
    let parcel = elements.iter().find(|e| e.name == "Parcel").unwrap();
    assert_eq!(parcel.element_type, ElementType::Object);
    let lane = elements.iter().find(|e| e.name == "Courier").unwrap();
    let diagram = model.package_diagrams(root).unwrap().remove(0);
    let objects = model.diagram_objects(diagram.id).unwrap();
    let placed = objects.iter().find(|o| o.element == lane.id).unwrap();
    assert!(placed.style.0.to_string().starts_with("Dockable=on;DUID="));
    let link = model.diagram_links(diagram.id).unwrap().remove(0);
    assert!(link.style.0.to_string().starts_with("Mode=1;"));
}
