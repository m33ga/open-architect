//! Messages stored as Enterprise Architect 17.2 stores them
//! (`docs/research/sequence-storage.md`): the rows Open Architect writes
//! for sequence and communication Messages, compared with the rows
//! observed in Enterprise Architect's example model and in what it saves.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{
    Command as Cmd, ElementSpec, MessageKind, MessageSpec, OpenMode, Placement, Ref, Session,
};
use oa_model::{Connector, ConnectorType, DiagramType, ElementType};

fn place(alias: &str, x: i64, y: i64) -> Placement {
    Placement {
        element: Ref::Alias(alias.into()),
        x: Some(x),
        y: Some(y),
        width: None,
        height: None,
        inside: None,
        operand: None,
        covers: Vec::new(),
    }
}

fn message(source: &str, target: &str, name: &str, spec: MessageSpec) -> Cmd {
    Cmd::CreateMessage {
        connector_type: ConnectorType::Sequence,
        source: Ref::Alias(source.into()),
        target: Ref::Alias(target.into()),
        name: name.into(),
        stereotypes: Vec::new(),
        notes: String::new(),
        spec,
        local: None,
    }
}

/// A diagram of `kind` with two elements of `element` type, `a` above or
/// left of `b`, and the given Messages.
fn built(kind: &str, element: &str, positions: [(i64, i64); 2], messages: Vec<Cmd>) -> Session {
    let mut s = Session::in_memory().unwrap();
    s.execute_batch("build", &commands(kind, element, positions, messages))
        .unwrap();
    s
}

/// The commands of [`built`].
fn commands(kind: &str, element: &str, positions: [(i64, i64); 2], messages: Vec<Cmd>) -> Vec<Cmd> {
    let mut commands = vec![
        Cmd::CreateDiagram {
            owner: Ref::parse("Model"),
            diagram_type: DiagramType::parse(kind),
            name: "D".into(),
            notes: String::new(),
            local: None,
        },
        Cmd::CreateElement {
            owner: Ref::parse("Model"),
            spec: ElementSpec::new(ElementType::parse(element), "a"),
            local: Some("a".into()),
        },
        Cmd::CreateElement {
            owner: Ref::parse("Model"),
            spec: ElementSpec::new(ElementType::parse(element), "b"),
            local: Some("b".into()),
        },
        Cmd::AddToDiagram {
            diagram: Ref::parse("Model/D"),
            elements: vec![
                place("a", positions[0].0, positions[0].1),
                place("b", positions[1].0, positions[1].1),
            ],
        },
    ];
    commands.extend(messages);
    commands
}

/// The connectors of the project, in creation order.
fn connectors(s: &Session) -> Vec<Connector> {
    let model = s.model();
    let mut all: Vec<Connector> = model
        .package_elements(model.root_packages().unwrap()[0].id)
        .unwrap()
        .into_iter()
        .flat_map(|e| model.element_connectors(e.id).unwrap())
        .collect();
    all.sort_by_key(|c| c.id.0);
    all.dedup_by_key(|c| c.id);
    all
}

/// FR-UML-181: a sequence Message keeps its call details in `PDATA2`
/// (`retval`), its arguments in `StyleEx` `paramvalues`, the reply mark in
/// `PDATA4` and its label only in `Top_Mid_Label`, with the label box
/// Enterprise Architect writes in `PDATA5`.
#[test]
fn fr_uml_181_sequence_messages_are_written_as_enterprise_architect_writes_them() {
    let s = built(
        "Sequence",
        "Sequence",
        [(40, 30), (240, 30)],
        vec![
            message(
                "a",
                "b",
                "place",
                MessageSpec {
                    arguments: "cart".into(),
                    return_value: "Order".into(),
                    ..MessageSpec::default()
                },
            ),
            message(
                "b",
                "a",
                "ok",
                MessageSpec {
                    kind: MessageKind::Reply,
                    ..MessageSpec::default()
                },
            ),
        ],
    );
    let all = connectors(&s);
    let (call, reply) = (&all[0], &all[1]);
    assert_eq!(call.pdata[1], "retval=Order;");
    assert_eq!(call.style_ex.to_string(), "paramvalues=cart;");
    assert_eq!(call.pdata[3], "0");
    assert_eq!(call.labels.top_mid, " place(cart): Order");
    assert_eq!(call.labels.bottom_mid, "");
    assert_eq!((call.start_edge, call.end_edge), (2, 4));
    assert!(
        call.default_geometry.starts_with("$LLB=;LLT=;LMT=CX=")
            && call.default_geometry.contains(":CY=14:OX=0:OY=0:HDN=0:"),
        "{}",
        call.default_geometry
    );
    assert_eq!(reply.pdata[1], "retval=void;");
    assert_eq!(reply.pdata[3], "1");
    assert_eq!(reply.labels.top_mid, " ok()");
    assert_eq!((reply.start_edge, reply.end_edge), (4, 2));
    let scene = s
        .query()
        .diagram_scene(&Ref::parse("Model/D"))
        .unwrap()
        .scene;
    let labels: Vec<&str> = scene.messages.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels, ["place(cart): Order", "ok()"]);
}

/// FR-UML-221: a communication Message is drawn along a link. Open
/// Architect makes an Association when none joins the ends, as in
/// Enterprise Architect's example model, and stores the Message with its
/// number in `PDATA4`, the reply mark in `StateFlags`, the link in
/// `SourceIsAggregate`, `<number>: <label>` in `Top_Start_Label` and a
/// `Mode=1` diagram link.
#[test]
fn fr_uml_221_communication_messages_ride_on_a_link() {
    let s = built(
        "Collaboration",
        "Object",
        [(30, 30), (30, 200)],
        vec![
            message("a", "b", "place", MessageSpec::default()),
            message(
                "b",
                "a",
                "ok",
                MessageSpec {
                    kind: MessageKind::Reply,
                    ..MessageSpec::default()
                },
            ),
        ],
    );
    let all = connectors(&s);
    let types: Vec<&str> = all.iter().map(|c| c.connector_type.as_str()).collect();
    assert_eq!(types, ["Association", "Collaboration", "Collaboration"]);
    let (link, call, reply) = (&all[0], &all[1], &all[2]);
    assert_eq!(call.message_link(), Some(link.id));
    assert_eq!(reply.message_link(), Some(link.id));
    assert_eq!(
        (call.pdata[3].as_str(), reply.pdata[3].as_str()),
        ("1", "2")
    );
    assert_eq!(call.state_flags, "IsReturn=false;");
    assert_eq!(reply.state_flags, "IsReturn=true;");
    assert_eq!(call.labels.top_start, "1: place()");
    assert_eq!(reply.labels.top_start, "2: ok()");
    assert_eq!(call.labels.top_mid, "");
    assert_eq!(call.default_geometry, "SX=0;SY=0;EX=0;EY=0;EDGE=3;");
    // The second Message on the link is moved down, beside the first.
    assert_eq!(reply.default_geometry, "SX=0;SY=-20;EX=0;EY=-20;EDGE=1;");
    assert_eq!(
        call.source.style.get("Navigable"),
        Some("Non-Navigable"),
        "{}",
        call.source.style
    );
    let model = s.model();
    let d = model
        .package_diagrams(model.root_packages().unwrap()[0].id)
        .unwrap()
        .remove(0);
    let links = model.diagram_links(d.id).unwrap();
    let mode = |id| {
        links
            .iter()
            .find(|l| l.connector == id)
            .map(|l| {
                (
                    l.style.0.get("Mode").unwrap_or_default().to_owned(),
                    l.geometry.to_string(),
                )
            })
            .unwrap()
    };
    assert_eq!(mode(link.id).0, "3");
    assert_eq!(
        mode(call.id),
        (
            "1".to_owned(),
            "SX=0;SY=0;EX=0;EY=0;EDGE=3;$LLB=;LLT=;LMT=;LMB=;LRT=;LRB=;IRHS=;ILHS=;".to_owned()
        )
    );
    let scene = s
        .query()
        .diagram_scene(&Ref::parse("Model/D"))
        .unwrap()
        .scene;
    let drawn: Vec<&str> = scene
        .connectors
        .iter()
        .flat_map(|c| c.messages.iter().map(|m| m.label.as_str()))
        .collect();
    assert_eq!(drawn, ["1: place()", "2: ok()"]);
}

/// A second Message between the same ends rides on the same link.
#[test]
fn communication_messages_share_the_link_between_their_ends() {
    let s = built(
        "Collaboration",
        "Object",
        [(30, 30), (300, 30)],
        vec![
            message("a", "b", "first", MessageSpec::default()),
            message("a", "b", "second", MessageSpec::default()),
        ],
    );
    let all = connectors(&s);
    assert_eq!(all.len(), 3);
    assert_eq!(all[1].message_link(), Some(all[0].id));
    assert_eq!(all[2].message_link(), Some(all[0].id));
    assert_eq!(all[2].default_geometry, "SX=0;SY=20;EX=0;EY=20;EDGE=2;");
}

/// FR-UML-180: Enterprise Architect draws sequence Messages from their
/// order and `PDATA5` `SY` offsets, not from the cached `PtStartY`
/// (its example model, diagram 41: offsets -7, 0, 0, 0, -24 drawn at 142,
/// 177, 212, 247, 306). Open Architect reads them the same way.
#[test]
fn fr_uml_180_messages_are_read_where_enterprise_architect_draws_them() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("messages.qea");
    {
        let mut s = Session::create(&path).unwrap();
        let five = (0..5)
            .map(|k| message("a", "b", &format!("m{k}"), MessageSpec::default()))
            .collect();
        s.execute_batch(
            "build",
            &commands("Sequence", "Sequence", [(40, 30), (240, 30)], five),
        )
        .unwrap();
    }
    let db = rusqlite::Connection::open(&path).unwrap();
    // Offsets as stored, with stale caches as older versions of Enterprise
    // Architect left them.
    for (k, sy) in [-7, 0, 0, 0, -24].into_iter().enumerate() {
        let geometry = if sy == 0 {
            String::new()
        } else {
            format!("SX=0;SY={sy};EX=0;EY={sy};")
        };
        db.execute(
            "UPDATE t_connector SET PDATA5 = ?1, PtStartY = -100, PtEndY = -100 \
             WHERE Name = ?2",
            rusqlite::params![geometry, format!("m{k}")],
        )
        .unwrap();
    }
    drop(db);
    let s = Session::open(&path, OpenMode::ReadOnly).unwrap();
    let d = s.query().diagram(&Ref::parse("Model/D")).unwrap();
    let ys: Vec<Option<i64>> = d.messages.iter().map(|m| m.y).collect();
    assert_eq!(ys, [Some(142), Some(177), Some(212), Some(247), Some(306)]);
    let scene = s
        .query()
        .diagram_scene(&Ref::parse("Model/D"))
        .unwrap()
        .scene;
    let drawn: Vec<f64> = scene.messages.iter().map(|m| m.y).collect();
    assert_eq!(drawn, [142.0, 177.0, 212.0, 247.0, 306.0]);
}

/// FR-UML-180: Open Architect stores the heights it lays Messages out at
/// as Enterprise Architect computes them: the heads at the 50 px top
/// margin, the first Message 85 px below it, each Message 35 px below the
/// one before without an offset, and an `SY` offset where the layout
/// leaves more room (here below a create message).
#[test]
fn fr_uml_180_message_heights_are_stored_as_enterprise_architect_computes_them() {
    let s = built(
        "Sequence",
        "Sequence",
        [(40, 30), (240, 30)],
        vec![
            message("a", "b", "first", MessageSpec::default()),
            message("a", "b", "second", MessageSpec::default()),
        ],
    );
    let all = connectors(&s);
    assert_eq!(all[0].start_point.1, -135);
    assert_eq!(all[1].start_point.1, -170);
    assert!(
        !all[0].default_geometry.contains("SY="),
        "{}",
        all[0].default_geometry
    );
    assert!(
        !all[1].default_geometry.contains("SY="),
        "{}",
        all[1].default_geometry
    );
    let d = s.query().diagram(&Ref::parse("Model/D")).unwrap();
    assert!(d.objects.iter().all(|o| o.y == 50), "{:?}", d.objects);
}
