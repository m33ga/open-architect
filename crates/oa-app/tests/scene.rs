//! The projection of stored diagrams into renderer scenes (D-05, D-07):
//! positions, sizes, z-order, compartments, connector ends and labels,
//! hidden links and namespace labels.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{
    AttributeSpec, Command as Cmd, ElementSpec, EndSpec, OperationSpec, ParameterSpec, Placement,
    Ref, Session,
};
use oa_model::{ConnectorType, DiagramType, ElementType};
use oa_notation::{CompartmentKind, ConnectorKind, ElementKind, Visibility};
use proptest::prelude::*;

fn placement(element: &str, x: i64, y: i64, size: Option<(i64, i64)>) -> Placement {
    Placement {
        element: Ref::parse(element),
        x: Some(x),
        y: Some(y),
        width: size.map(|s| s.0),
        height: size.map(|s| s.1),
        inside: None,
        operand: None,
        covers: Vec::new(),
    }
}

#[expect(clippy::too_many_lines, reason = "one fixture batch")]
fn session() -> Session {
    let mut s = Session::in_memory().unwrap();
    let mut order = ElementSpec::new(ElementType::Class, "Order");
    order.is_abstract = true;
    order.attributes = vec![
        AttributeSpec {
            name: "total".into(),
            type_name: "double".into(),
            default: "0".into(),
            ..Default::default()
        },
        AttributeSpec {
            name: "secret".into(),
            type_name: "int".into(),
            scope: Some("Private".into()),
            is_static: true,
            ..Default::default()
        },
    ];
    order.operations = vec![OperationSpec {
        name: "add".into(),
        return_type: Some("void".into()),
        parameters: vec![ParameterSpec {
            name: "line".into(),
            type_name: "Line".into(),
            ..Default::default()
        }],
        ..Default::default()
    }];
    let mut colour = ElementSpec::new(ElementType::Enumeration, "Colour");
    colour.attributes = ["Red", "Green"]
        .iter()
        .map(|n| AttributeSpec {
            name: (*n).into(),
            is_literal: true,
            ..Default::default()
        })
        .collect();
    let element = |owner: &str, spec: ElementSpec, local: &str| Cmd::CreateElement {
        owner: Ref::parse(owner),
        spec,
        local: Some(local.into()),
    };
    s.execute_batch(
        "Build",
        &[
            Cmd::CreatePackage {
                parent: Ref::parse("Model"),
                name: "Sales".into(),
                notes: String::new(),
                local: Some("sales".into()),
            },
            Cmd::CreatePackage {
                parent: Ref::parse("Model"),
                name: "Common".into(),
                notes: String::new(),
                local: Some("common".into()),
            },
            element("$sales", order, "order"),
            element(
                "$sales",
                ElementSpec::new(ElementType::Class, "Customer"),
                "customer",
            ),
            element("$common", colour, "colour"),
            element(
                "$sales",
                ElementSpec::new(ElementType::Action, "Ship"),
                "ship",
            ),
            Cmd::CreateConnector {
                connector_type: ConnectorType::Association,
                source: Ref::parse("$customer"),
                target: Ref::parse("$order"),
                name: "places".into(),
                stereotypes: Vec::new(),
                direction: None,
                source_end: EndSpec {
                    role: Some("buyer".into()),
                    multiplicity: Some("1".into()),
                    ..Default::default()
                },
                target_end: EndSpec {
                    role: Some("orders".into()),
                    multiplicity: Some("0..*".into()),
                    access: Some("Private".into()),
                    ordered: Some(true),
                    ..Default::default()
                },
                guard: String::new(),
                notes: String::new(),
                local: None,
            },
            Cmd::CreateDiagram {
                owner: Ref::parse("$sales"),
                diagram_type: DiagramType::Logical,
                name: "Overview".into(),
                notes: String::new(),
                local: Some("d".into()),
            },
            Cmd::AddToDiagram {
                diagram: Ref::parse("$d"),
                elements: vec![
                    placement("$order", 300, 40, Some((160, 90))),
                    placement("$customer", 20, 40, None),
                    placement("$colour", 20, 200, Some((100, 80))),
                    placement("$ship", 300, 200, Some((100, 50))),
                ],
            },
        ],
    )
    .unwrap();
    s
}

/// Positions, sizes and z-order come from the stored placement; elements
/// placed without a size take the Table VIS-T4 default (FR-VIS-148).
#[test]
fn elements_keep_their_stored_geometry() {
    let s = session();
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Sales/Overview"))
        .unwrap();
    let scene = &p.scene;
    assert_eq!(scene.name, "Overview");
    assert_eq!(scene.kind.as_deref(), Some("class"));
    let order = scene
        .elements
        .iter()
        .find(|e| e.content.name == "Order")
        .unwrap();
    assert_eq!((order.x, order.y), (300.0, 40.0));
    assert_eq!((order.width, order.height), (Some(160.0), Some(90.0)));
    let customer = scene
        .elements
        .iter()
        .find(|e| e.content.name == "Customer")
        .unwrap();
    assert_eq!((customer.width, customer.height), (Some(90.0), Some(70.0)));
    // New placements go in front, as in Enterprise Architect: a later
    // placement has a higher z.
    assert!(customer.z > order.z);
}

/// FR-VIS-124 to FR-VIS-129: compartments with formatted features listed
/// by name, literals for enumerations, the abstract flag and the
/// placeholder for types without a shape, and `(from Package)` for
/// foreign elements.
#[test]
fn compartments_and_content() {
    let s = session();
    let p = s.query().diagram_scene(&Ref::parse("$x")).err();
    assert!(p.is_some(), "an unknown reference fails");
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Sales/Overview"))
        .unwrap();
    let by_name = |n: &str| {
        p.scene
            .elements
            .iter()
            .find(|e| e.content.name == n)
            .unwrap()
    };
    let order = &by_name("Order").content;
    assert!(order.is_abstract);
    let attributes = &order.compartments[0];
    assert_eq!(attributes.kind, CompartmentKind::Attributes);
    let texts: Vec<&str> = attributes.items.iter().map(|f| f.text.as_str()).collect();
    // Listed by name, as Enterprise Architect lists them (F10).
    assert_eq!(texts, ["secret: int", "total: double = 0"]);
    assert_eq!(attributes.items[0].visibility, Some(Visibility::Private));
    assert!(attributes.items[0].is_static);
    assert_eq!(order.compartments[1].items[0].text, "add(Line): void");

    let colour = &by_name("Colour").content;
    assert_eq!(colour.kind, ElementKind::Enumeration);
    assert_eq!(colour.namespace.as_deref(), Some("Common"));
    let literals = colour
        .compartments
        .iter()
        .find(|c| c.kind == CompartmentKind::Literals)
        .unwrap();
    assert_eq!(literals.items.len(), 2);
    assert_eq!(by_name("Order").content.namespace, None);

    let ship = &by_name("Ship").content;
    // Actions have their own notation since milestone M5.
    assert_eq!(ship.kind, ElementKind::Action);
    assert_eq!(ship.keyword, None);
    assert_eq!(p.approximations, Vec::<String>::new());
}

/// FR-VIS-255, FR-VIS-264: connector ends carry roles with their
/// visibility, multiplicities and the ordered constraint.
#[test]
fn connector_ends_and_labels() {
    let s = session();
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Sales/Overview"))
        .unwrap();
    assert_eq!(p.scene.connectors.len(), 1);
    let c = &p.scene.connectors[0];
    assert_eq!(c.kind, ConnectorKind::Association);
    assert_eq!(c.name, "places");
    assert_eq!(c.source_end.role, "+buyer");
    assert_eq!(c.source_end.multiplicity, "1");
    assert_eq!(c.target_end.role, "-orders");
    assert_eq!(c.target_end.constraint, "ordered");
    let ids: Vec<&str> = p.scene.elements.iter().map(|e| e.id.as_str()).collect();
    assert!(ids.contains(&c.source.as_str()) && ids.contains(&c.target.as_str()));
}

/// Every diagram, including element child diagrams, is listed.
#[test]
fn diagrams_are_listed_with_paths() {
    let s = session();
    let list = s.query().diagrams().unwrap();
    let paths: Vec<&str> = list.iter().map(|d| d.path.as_str()).collect();
    assert_eq!(paths, ["Model/Sales/Overview"]);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 16, ..ProptestConfig::default() })]

    /// Any stored placement projects to the same pixel rectangle.
    #[test]
    fn placements_project_one_to_one(
        x in 0i64..2000,
        y in 0i64..2000,
        w in 1i64..400,
        h in 1i64..400,
    ) {
        let mut s = Session::in_memory().unwrap();
        s.execute_batch(
            "Build",
            &[
                Cmd::CreateElement {
                    owner: Ref::parse("Model"),
                    spec: ElementSpec::new(ElementType::Class, "A"),
                    local: Some("a".into()),
                },
                Cmd::CreateDiagram {
                    owner: Ref::parse("Model"),
                    diagram_type: DiagramType::Logical,
                    name: "D".into(),
                    notes: String::new(),
                    local: Some("d".into()),
                },
                Cmd::AddToDiagram {
                    diagram: Ref::parse("$d"),
                    elements: vec![placement("$a", x, y, Some((w, h)))],
                },
            ],
        )
        .unwrap();
        let p = s.query().diagram_scene(&Ref::parse("Model/D")).unwrap();
        let e = &p.scene.elements[0];
        #[expect(clippy::cast_precision_loss, reason = "small test values")]
        let expected = (x as f64, y as f64, Some(w as f64), Some(h as f64));
        prop_assert_eq!((e.x, e.y, e.width, e.height), expected);
    }
}

/// FR-UML-181, FR-UML-186, FR-VIS-178: diagram bound Messages (connectors
/// of type `Sequence` with `DiagramID`, no diagram link) project to scene
/// Messages at their stored y, with synch, return and arguments; sequence
/// elements get lifelines; a note linked to a Message attaches to it.
#[test]
fn fr_uml_181_stored_messages_project_to_scene_messages() {
    use oa_model::codec::DiagramRect;
    use oa_model::{Connector, Diagram, DiagramObject, Element};
    use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let d = w.insert_diagram(&Diagram::new(DiagramType::Sequence, "Flow", model))?;
        let a = w.insert_element(&Element::new(ElementType::Sequence, "a", model))?;
        let b = w.insert_element(&Element::new(ElementType::Sequence, "b", model))?;
        let mut note = Element::new(ElementType::Note, "", model);
        note.subtype = 1;
        for (e, x) in [(a, 50), (b, 250)] {
            w.insert_diagram_object(&DiagramObject::new(
                d,
                e,
                DiagramRect::from_xywh(x, 20, 90, 300),
            ))?;
        }
        let mut call = Connector::new(ConnectorType::Sequence, a, b);
        call.name = "load".into();
        call.diagram = Some(d);
        call.sequence = 1;
        call.start_point = (100, -120);
        call.pdata[0] = "Synchronous".into();
        call.style_ex = oa_model::codec::KvList::parse("paramvalues=id;");
        let call = w.insert_connector(&call)?;
        let mut reply = Connector::new(ConnectorType::Sequence, b, a);
        reply.name = "done".into();
        reply.diagram = Some(d);
        reply.sequence = 2;
        reply.start_point = (290, -180);
        reply.pdata[3] = "1".into();
        w.insert_connector(&reply)?;
        note.pdata[3] = format!("idref1={};", call.0);
        let note = w.insert_element(&note)?;
        w.insert_diagram_object(&DiagramObject::new(
            d,
            note,
            DiagramRect::from_xywh(400, 100, 100, 50),
        ))?;
        Ok(())
    })
    .unwrap();
    let s = Session::new(Box::new(repo));
    let p = s.query().diagram_scene(&Ref::parse("Model/Flow")).unwrap();
    let scene = &p.scene;
    assert_eq!(p.approximations, Vec::<String>::new());
    assert!(
        scene
            .elements
            .iter()
            .filter(|e| e.content.kind == ElementKind::Lifeline)
            .all(|e| e.lifeline.is_some())
    );
    assert_eq!(scene.messages.len(), 2);
    let (call, reply) = (&scene.messages[0], &scene.messages[1]);
    assert_eq!(call.label, "load(id)");
    assert!(call.synchronous);
    // Drawn where Enterprise Architect draws the first Message (top margin
    // 50 plus 85), not at the stale `PtStartY` cache of 120.
    assert!((call.y - 135.0).abs() < 1e-9, "{}", call.y);
    assert_eq!(reply.sort, oa_layout::MessageSort::Reply);
    assert!(
        scene
            .connectors
            .iter()
            .any(|c| c.kind == ConnectorKind::NoteLink && c.target == call.id)
    );
    oa_render::Renderer::new(oa_text::FontDb::bundled())
        .render(scene, None)
        .unwrap();
}

/// FR-UML-209, FR-UML-210: a Combined Fragment's stored partitions become
/// its operands with their guards and sizes, top first: Enterprise
/// Architect stores them bottom first.
#[test]
fn fr_uml_209_stored_operands_project_to_regions() {
    use oa_model::codec::DiagramRect;
    use oa_model::{Diagram, DiagramObject, Element};
    use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    let mut fragment = None;
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let d = w.insert_diagram(&Diagram::new(DiagramType::Sequence, "Flow", model))?;
        let f = w.insert_element(&Element::new(
            ElementType::parse("InteractionFragment"),
            "check",
            model,
        ))?;
        w.insert_diagram_object(&DiagramObject::new(
            d,
            f,
            DiagramRect::from_xywh(20, 20, 300, 120),
        ))?;
        fragment = Some(f);
        Ok(())
    })
    .unwrap();
    let guid = repo.element(fragment.unwrap()).unwrap().guid;
    repo.connection()
        .execute(
            "INSERT INTO t_xref (XrefID, Name, Type, Visibility, Partition, Description, Client, \
             Supplier) VALUES ('{22222222-2222-2222-2222-222222222222}', 'Partitions', \
             'element property', 'Public', '0', \
             '@PAR;Name=else;Size=50;@ENDPAR;@PAR;Name=ok;Size=70;@ENDPAR;', ?1, '<none>')",
            [guid.as_str()],
        )
        .unwrap();
    let s = Session::new(Box::new(repo));
    let p = s.query().diagram_scene(&Ref::parse("Model/Flow")).unwrap();
    let el = p
        .scene
        .elements
        .iter()
        .find(|e| e.content.kind == ElementKind::CombinedFragment)
        .unwrap();
    let regions: Vec<(&str, Option<f64>)> = el
        .content
        .regions
        .iter()
        .map(|r| (r.label.as_str(), r.size))
        .collect();
    assert_eq!(regions, [("ok", Some(70.0)), ("else", Some(50.0))]);
}

/// Enterprise Architect 17.2 (`docs/research/sequence-storage.md`, section
/// 5): a framed sequence diagram (`SF=1`) hides its own Interaction; a
/// Lifeline classified by an Actor is drawn as an Actor; a Note keeps its
/// stored style (`NS`).
#[test]
fn enterprise_architect_sequence_heads_frames_and_note_styles() {
    use oa_model::codec::{DiagramRect, KvList};
    use oa_model::{Diagram, DiagramObject, Element};
    use oa_notation::NoteStyle;
    use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let own = w.insert_element(&Element::new(
            ElementType::parse("Interaction"),
            "Own",
            model,
        ))?;
        let mut diagram = Diagram::new(DiagramType::Sequence, "Flow", model);
        diagram.parent = Some(own);
        diagram.style_ex = KvList::parse("SF=1;");
        let d = w.insert_diagram(&diagram)?;
        let person = w.insert_element(&Element::new(ElementType::Actor, "Person", model))?;
        let mut user = Element::new(ElementType::Sequence, "user", model);
        user.classifier = Some(person);
        let user = w.insert_element(&user)?;
        let mut note = Element::new(ElementType::Note, "", model);
        note.notes = "pinned".into();
        note.style_ex = KvList::parse("NS=3;");
        let note = w.insert_element(&note)?;
        for (e, rect) in [
            (own, DiagramRect::from_xywh(10, 10, 500, 400)),
            (user, DiagramRect::from_xywh(50, 50, 90, 300)),
            (note, DiagramRect::from_xywh(200, 100, 100, 50)),
        ] {
            w.insert_diagram_object(&DiagramObject::new(d, e, rect))?;
        }
        Ok(())
    })
    .unwrap();
    let s = Session::new(Box::new(repo));
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Own/Flow"))
        .unwrap();
    let kinds: Vec<ElementKind> = p.scene.elements.iter().map(|e| e.content.kind).collect();
    assert_eq!(kinds, [ElementKind::Actor, ElementKind::Note]);
    let user = &p.scene.elements[0];
    assert!(user.lifeline.is_some());
    assert_eq!(user.content.classifier.as_deref(), Some("Person"));
    assert_eq!(p.scene.elements[1].content.note_style, NoteStyle::Pinned);
}

/// Enterprise Architect 17.2 (`docs/research/vis-measurements.md`,
/// "Diagram frames drawn by the owner"): a framed state machine diagram
/// (`SF=1`) draws its owner as the diagram's frame, titled with the
/// diagram's kind and name and grown over an element sticking out of it;
/// an entry point on its border does not grow it.
#[test]
fn enterprise_architect_owner_draws_the_frame_of_its_diagram() {
    use oa_model::codec::{DiagramRect, KvList};
    use oa_model::{Diagram, DiagramObject, Element};
    use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let owner = w.insert_element(&Element::new(
            ElementType::parse("StateMachine"),
            "Machine",
            model,
        ))?;
        let mut diagram = Diagram::new(DiagramType::parse("Statechart"), "Lifecycle", model);
        diagram.parent = Some(owner);
        diagram.style_ex = KvList::parse("SF=1;");
        let d = w.insert_diagram(&diagram)?;
        let mut inside = Element::new(ElementType::State, "Idle", model);
        inside.parent = Some(owner);
        let inside = w.insert_element(&inside)?;
        let outside = w.insert_element(&Element::new(ElementType::State, "Away", model))?;
        let mut entry = Element::new(ElementType::parse("EntryPoint"), "in", model);
        entry.parent = Some(owner);
        let entry = w.insert_element(&entry)?;
        for (e, rect) in [
            (owner, DiagramRect::from_xywh(100, 100, 300, 200)),
            (inside, DiagramRect::from_xywh(150, 150, 100, 50)),
            (outside, DiagramRect::from_xywh(350, 150, 180, 40)),
            (entry, DiagramRect::from_xywh(93, 193, 15, 15)),
        ] {
            w.insert_diagram_object(&DiagramObject::new(d, e, rect))?;
        }
        Ok(())
    })
    .unwrap();
    let s = Session::new(Box::new(repo));
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Machine/Lifecycle"))
        .unwrap();
    let frame = p
        .scene
        .elements
        .iter()
        .find(|e| e.content.frames_diagram)
        .expect("the owner draws the frame");
    assert_eq!(frame.content.keyword.as_deref(), Some("stm"));
    assert_eq!(frame.content.name, "Lifecycle");
    assert_eq!(frame.content.regions.len(), 0);
    // Right side 37 px past the State sticking out; the bottom stays.
    assert_eq!(
        (frame.x, frame.y, frame.width, frame.height),
        (100.0, 100.0, Some(467.0), Some(200.0))
    );
}

/// Enterprise Architect 17.2 (`docs/research/vis-measurements.md`,
/// "Activity nodes"): a lane is vertical when its placement has
/// `VPartition=1`, whatever its subtype; an Event with `NType` 0 is a send
/// signal and one with 1 an accept event.
#[test]
fn enterprise_architect_lane_orientation_and_event_kinds() {
    use oa_model::codec::{DiagramRect, KvList, ObjectStyle};
    use oa_model::{Diagram, DiagramObject, Element};
    use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let d = w.insert_diagram(&Diagram::new(DiagramType::parse("Activity"), "Flow", model))?;
        let column = w.insert_element(&Element::new(
            ElementType::parse("ActivityPartition"),
            "Column",
            model,
        ))?;
        let row = w.insert_element(&Element::new(
            ElementType::parse("ActivityPartition"),
            "Row",
            model,
        ))?;
        let mut send = Element::new(ElementType::Event, "send", model);
        send.subtype = 0;
        let send = w.insert_element(&send)?;
        let mut accept = Element::new(ElementType::Event, "accept", model);
        accept.subtype = 1;
        let accept = w.insert_element(&accept)?;
        let mut o = DiagramObject::new(d, column, DiagramRect::from_xywh(400, 20, 150, 300));
        o.style = ObjectStyle(KvList::parse("Dockable=on;VPartition=1;"));
        w.insert_diagram_object(&o)?;
        for (e, rect) in [
            (row, DiagramRect::from_xywh(20, 20, 300, 100)),
            (send, DiagramRect::from_xywh(20, 200, 100, 40)),
            (accept, DiagramRect::from_xywh(150, 200, 100, 40)),
        ] {
            w.insert_diagram_object(&DiagramObject::new(d, e, rect))?;
        }
        Ok(())
    })
    .unwrap();
    let s = Session::new(Box::new(repo));
    let p = s.query().diagram_scene(&Ref::parse("Model/Flow")).unwrap();
    let find = |name: &str| {
        p.scene
            .elements
            .iter()
            .find(|e| e.content.name == name)
            .unwrap()
    };
    assert!(find("Column").content.vertical);
    assert!(!find("Row").content.vertical);
    assert_eq!(find("send").content.kind, ElementKind::SendSignal);
    assert_eq!(find("accept").content.kind, ElementKind::AcceptEvent);
}
