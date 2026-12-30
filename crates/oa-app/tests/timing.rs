//! Timing diagrams stored as Enterprise Architect stores them
//! (`docs/research/timing-diagrams.md`): the rows of its example timing diagram project into the
//! scene Open Architect draws, and the timing diagrams Open Architect
//! builds are written in the same form.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{
    Command as Cmd, ElementSpec, MessageSpec, Placement, Ref, Session, TimelineSpec, TransitionSpec,
};
use oa_model::codec::{DiagramRect, KvList};
use oa_model::{
    Connector, ConnectorType, Diagram, DiagramObject, DiagramType, Element, ElementType,
};
use oa_notation::ElementKind;
use oa_repo::{ModelRead, ModelWrite, Repository, SqliteRepository};

/// A lifeline of Enterprise Architect's example timing diagram: its
/// `NType`, `RunState` and `Partitions` payload, as stored.
struct Stored {
    name: &'static str,
    value: bool,
    run_state: &'static str,
    partitions: &'static str,
    rect: DiagramRect,
}

const USER: Stored = Stored {
    name: "User",
    value: false,
    run_state: "@VAR;Variable=Idle;Value=70;Op==;Event=OK;TConst=t..t+3;@ENDVAR;\
                @VAR;Variable=WaitAccess;Value=60;Op==;@ENDVAR;\
                @VAR;Variable=WaitCard;Value=20;Op==;Event=Code;DConst=d..d*3;@ENDVAR;\
                @VAR;Variable=Idle;Value=0;Op==;Event=Start;@ENDVAR;",
    partitions: "@PAR;Name=Idle;Size=40;@ENDPAR;@PAR;Name=WaitCard;Size=40;@ENDPAR;\
                 @PAR;Name=WaitAccess;Size=40;@ENDPAR;",
    rect: DiagramRect {
        left: 25,
        top: 30,
        right: 656,
        bottom: 133,
    },
};

const ACCEPTED: Stored = Stored {
    name: "UserAccepted",
    value: true,
    run_state: "@VAR;Variable=Idle;Value=75;Op==;@ENDVAR;\
                @VAR;Variable=WaitAccess;Value=60;Op==;@ENDVAR;\
                @VAR;Variable=WaitCard;Value=20;Op==;DConst=d..d*3;@ENDVAR;\
                @VAR;Variable=Idle;Value=0;Op==;@ENDVAR;",
    partitions: "@PAR;Name=Idle;Size=40;@ENDPAR;@PAR;Name=WaitCard;Size=40;@ENDPAR;\
                 @PAR;Name=WaitAccess;Size=40;@ENDPAR;",
    rect: DiagramRect {
        left: 25,
        top: 132,
        right: 656,
        bottom: 222,
    },
};

/// FR-UML-228 to FR-UML-242: a timing diagram as Enterprise Architect
/// stores it projects with its axis, the lifelines' states top to bottom,
/// their transitions in time order, the ruler on the lowest lifeline and
/// the message times.
#[test]
fn fr_uml_232_timing_diagrams_of_enterprise_architect_project() {
    let mut repo = SqliteRepository::create_in_memory().unwrap();
    let model = repo.root_packages().unwrap()[0].id;
    let mut guids = Vec::new();
    repo.transact(&mut |w: &mut dyn ModelWrite| {
        let mut d = Diagram::new(DiagramType::parse("Timing"), "Timing Diagram", model);
        d.style_ex = KvList::parse(
            "SuppressFOC=1;TDurLow=0;TDurHigh=190;TDurUnit=Time (ms);TDurHide=0;StartPos=80;\
             TimeIntervalList=;",
        );
        let d = w.insert_diagram(&d)?;
        let mut ids = Vec::new();
        for s in [&USER, &ACCEPTED] {
            let mut e = Element::new(ElementType::parse("TimeLine"), s.name, model);
            e.subtype = i64::from(s.value);
            e.run_state = s.run_state.into();
            let id = w.insert_element(&e)?;
            w.insert_diagram_object(&DiagramObject::new(d, id, s.rect))?;
            guids.push(w.element(id)?.guid);
            ids.push(id);
        }
        let mut message = Connector::new(ConnectorType::Sequence, ids[0], ids[1]);
        message.subtype = "Timing".into();
        message.name = "go".into();
        message.diagram = Some(d);
        message.pdata[0] = "Synchronous".into();
        message.style_ex = KvList::parse("SEQTE=60;SEQTS=40;SEQTX=WaitAccess;");
        w.insert_connector(&message)?;
        Ok(())
    })
    .unwrap();
    for (s, guid) in [&USER, &ACCEPTED].iter().zip(&guids) {
        repo.connection()
            .execute(
                "INSERT INTO t_xref (XrefID, Name, Type, Visibility, Description, Client, \
                 Supplier) VALUES (?1, 'Partitions', 'element property', 'Public', ?2, ?3, \
                 '<none>')",
                [
                    oa_model::Guid::new_random().as_str(),
                    s.partitions,
                    guid.as_str(),
                ],
            )
            .unwrap();
    }
    let s = Session::new(Box::new(repo));
    let p = s
        .query()
        .diagram_scene(&Ref::parse("Model/Timing Diagram"))
        .unwrap();
    assert_eq!(p.approximations, Vec::<String>::new());
    let lifeline = |name: &str| {
        p.scene
            .elements
            .iter()
            .find(|e| e.content.kind == ElementKind::Timeline && e.content.name == name)
            .and_then(|e| e.content.timeline.clone())
            .unwrap()
    };
    let user = lifeline("User");
    assert!(!user.value);
    assert_eq!(user.states, ["WaitAccess", "WaitCard", "Idle"]);
    let changes: Vec<(f64, &str)> = user
        .transitions
        .iter()
        .map(|t| (t.time, t.state.as_str()))
        .collect();
    assert_eq!(
        changes,
        [
            (0.0, "Idle"),
            (20.0, "WaitCard"),
            (60.0, "WaitAccess"),
            (70.0, "Idle")
        ]
    );
    assert_eq!(user.transitions[1].event, "Code");
    assert_eq!(user.transitions[1].duration_constraint, "d..d*3");
    assert_eq!(user.transitions[3].time_constraint, "t..t+3");
    assert!((user.axis.end - 190.0).abs() < 1e-9);
    assert_eq!(user.axis.unit, "Time (ms)");
    assert!(!user.ruler);
    let accepted = lifeline("UserAccepted");
    assert!(accepted.value && accepted.ruler);
    let m = &p.scene.messages[0];
    assert_eq!((m.source_time, m.target_time), (Some(40.0), Some(60.0)));
    assert_eq!(m.label, "go");
    oa_render::Renderer::new(oa_text::FontDb::bundled())
        .render(&p.scene, None)
        .unwrap();
}

/// A timing diagram built with commands: a State Lifeline with three
/// states and two transitions, one without, and a message up from the
/// lower to the upper one.
fn built() -> Session {
    let mut s = Session::in_memory().unwrap();
    let mut user = ElementSpec::new(ElementType::parse("TimeLine"), "User");
    user.timeline = Some(TimelineSpec {
        states: vec!["WaitAccess".into(), "WaitCard".into(), "Idle".into()],
        transitions: vec![
            TransitionSpec {
                time: 0.0,
                state: "Idle".into(),
                event: "Start".into(),
                ..TransitionSpec::default()
            },
            TransitionSpec {
                time: 20.0,
                state: "WaitCard".into(),
                event: "Code".into(),
                duration_constraint: "{d..d*3}".into(),
                ..TransitionSpec::default()
            },
        ],
    });
    let other = ElementSpec::new(ElementType::parse("TimeLine"), "System");
    let place = |alias: &str| Placement {
        element: Ref::Alias(alias.into()),
        x: None,
        y: None,
        width: None,
        height: None,
        inside: None,
        operand: None,
        covers: Vec::new(),
    };
    s.execute_batch(
        "build",
        &[
            Cmd::CreateDiagram {
                owner: Ref::parse("Model"),
                diagram_type: DiagramType::parse("Timing"),
                name: "T".into(),
                notes: String::new(),
                local: None,
            },
            Cmd::CreateElement {
                owner: Ref::parse("Model"),
                spec: user,
                local: Some("u".into()),
            },
            Cmd::CreateElement {
                owner: Ref::parse("Model"),
                spec: other,
                local: Some("s".into()),
            },
            Cmd::AddToDiagram {
                diagram: Ref::parse("Model/T"),
                elements: vec![place("u"), place("s")],
            },
            Cmd::CreateMessage {
                connector_type: ConnectorType::Sequence,
                source: Ref::Alias("s".into()),
                target: Ref::Alias("u".into()),
                name: "card".into(),
                stereotypes: Vec::new(),
                notes: String::new(),
                spec: MessageSpec {
                    send_time: Some(10.0),
                    receive_time: Some(20.0),
                    ..MessageSpec::default()
                },
                local: None,
            },
        ],
    )
    .unwrap();
    s
}

/// FR-UML-230, FR-UML-233 to FR-UML-236: a timing diagram built in Open
/// Architect is written as Enterprise Architect writes one: the axis in
/// the diagram's `StyleEx`, the states bottom to top in `Partitions`, the
/// transitions latest first in `RunState`, the message times in its
/// `StyleEx` with the state its target enters and the borders it leaves.
#[test]
fn fr_uml_234_timing_diagrams_are_written_as_enterprise_architect_writes_them() {
    let s = built();
    let d = s.query().diagram(&Ref::parse("Model/T")).unwrap();
    let rows = s.query().diagram_scene(&Ref::parse("Model/T")).unwrap();
    assert_eq!(rows.scene.elements.len(), 2);
    let size = |name: &str| {
        let o = d.objects.iter().find(|o| o.element.name == name).unwrap();
        (o.width, o.height)
    };
    // Enterprise Architect's default size, taller for more states.
    assert_eq!(size("User"), (390, 120));
    assert_eq!(size("System"), (390, 90));
    let model = s.model();
    let stored = model
        .package_diagrams(model.root_packages().unwrap()[0].id)
        .unwrap();
    let style = stored[0].style_ex.to_string();
    assert!(
        style.contains("TDurLow=0;TDurHigh=100;TDurUnit=;TDurHide=0;StartPos=80;"),
        "{style}"
    );
    let user = model
        .package_elements(model.root_packages().unwrap()[0].id)
        .unwrap()
        .into_iter()
        .find(|e| e.name == "User")
        .unwrap();
    assert_eq!(
        user.run_state,
        "@VAR;Variable=WaitCard;Value=20;Op==;Event=Code;DConst=d..d*3;@ENDVAR;\
         @VAR;Variable=Idle;Value=0;Op==;Event=Start;@ENDVAR;"
    );
    // The message from the lower lifeline up to the upper one, received
    // as the User enters WaitCard.
    let message = model.element_connectors(user.id).unwrap().remove(0);
    assert_eq!(message.subtype, "Timing");
    assert_eq!(
        message.style_ex.to_string(),
        "SEQTE=20;SEQTS=10;SEQTX=WaitCard;"
    );
    assert_eq!((message.start_edge, message.end_edge), (1, 3));
    assert_eq!(message.default_geometry, "SX=0;SY=0;EX=0;EY=0;EDGE=1;");
    assert_eq!(message.pdata[1], "void");
    let parts = oa_repo::partitions(&model.cross_references(&user.guid).unwrap());
    let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
    // Stored bottom first, read top first.
    assert_eq!(names, ["WaitAccess", "WaitCard", "Idle"]);
    assert!(
        parts
            .iter()
            .all(|p| p.size == Some(40.0) && !p.guid.is_empty())
    );
}
