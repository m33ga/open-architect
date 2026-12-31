//! Editing the Messages of a sequence diagram as Enterprise Architect
//! does: a Message inserted between others pushes what follows down, a
//! deleted one pulls it up, a moved one does both
//! (`docs/research/sequence-storage.md`, section 4).

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{Command as Cmd, ElementSpec, MessageSpec, Placement, Ref, Session};
use oa_model::{ConnectorType, DiagramType, ElementType};

fn placement(alias: &str, x: Option<i64>, y: Option<i64>) -> Placement {
    Placement {
        element: Ref::Alias(alias.into()),
        x,
        y,
        width: None,
        height: None,
        inside: None,
        operand: None,
        covers: Vec::new(),
    }
}

fn message(name: &str, spec: MessageSpec) -> Cmd {
    Cmd::CreateMessage {
        connector_type: ConnectorType::Sequence,
        source: Ref::parse("Model/a"),
        target: Ref::parse("Model/b"),
        name: name.into(),
        stereotypes: Vec::new(),
        notes: String::new(),
        spec,
        local: Some(name.into()),
    }
}

fn element(kind: &str, name: &str) -> Cmd {
    Cmd::CreateElement {
        owner: Ref::parse("Model"),
        spec: ElementSpec::new(ElementType::parse(kind), name),
        local: Some(name.into()),
    }
}

/// A sequence diagram with lifelines `a` and `b` and Messages `m0` to
/// `m{n-1}`, drawn at 135, 170, 205 ...
fn diagram(n: usize) -> Session {
    let mut s = Session::in_memory().unwrap();
    let mut commands = vec![
        Cmd::CreateDiagram {
            owner: Ref::parse("Model"),
            diagram_type: DiagramType::parse("Sequence"),
            name: "D".into(),
            notes: String::new(),
            local: None,
        },
        element("Sequence", "a"),
        element("Sequence", "b"),
        Cmd::AddToDiagram {
            diagram: Ref::parse("Model/D"),
            elements: vec![
                placement("a", Some(40), Some(50)),
                placement("b", Some(240), Some(50)),
            ],
        },
    ];
    commands.extend((0..n).map(|k| message(&format!("m{k}"), MessageSpec::default())));
    s.execute_batch("build", &commands).unwrap();
    s
}

/// The Messages of the diagram, top down, with their heights.
fn drawn(s: &Session) -> Vec<(String, i64)> {
    let d = s.query().diagram(&Ref::parse("Model/D")).unwrap();
    d.messages
        .iter()
        .map(|m| (m.name.clone(), m.y.unwrap()))
        .collect()
}

fn names(s: &Session) -> Vec<String> {
    drawn(s).into_iter().map(|(n, _)| n).collect()
}

fn ys(s: &Session) -> Vec<i64> {
    drawn(s).into_iter().map(|(_, y)| y).collect()
}

fn connector(s: &Session, name: &str) -> Ref {
    let d = s.query().diagram(&Ref::parse("Model/D")).unwrap();
    let m = d.messages.iter().find(|m| m.name == name).unwrap();
    Ref::parse(m.connector.as_str())
}

fn object(s: &Session, name: &str) -> (i64, i64) {
    let d = s.query().diagram(&Ref::parse("Model/D")).unwrap();
    let o = d.objects.iter().find(|o| o.element.name == name).unwrap();
    (o.y, o.y + o.height)
}

/// FR-UML-195: a Message drawn at a height between two others goes in
/// there; the ones below move down as far as it is below the one before
/// it, keeping their stored offsets, as in Enterprise Architect.
#[test]
fn fr_uml_195_an_inserted_message_pushes_the_later_ones_down() {
    let mut s = diagram(3);
    assert_eq!(ys(&s), [135, 170, 205]);
    let (_, bottom) = object(&s, "a");
    s.execute(&message(
        "new",
        MessageSpec {
            y: Some(150),
            ..MessageSpec::default()
        },
    ))
    .unwrap();
    assert_eq!(names(&s), ["m0", "new", "m1", "m2"]);
    assert_eq!(ys(&s), [135, 150, 185, 220]);
    assert_eq!(object(&s, "a").1, bottom + 15);
    // Drawn from a head, it goes below the others.
    s.execute(&message(
        "last",
        MessageSpec {
            y: Some(60),
            ..MessageSpec::default()
        },
    ))
    .unwrap();
    assert_eq!(names(&s).last().unwrap(), "last");
}

/// FR-UML-195: `before` and `after` put a Message in another's place; that
/// one and the rest move down a pitch.
#[test]
fn fr_uml_195_before_and_after_make_room() {
    let mut s = diagram(3);
    let before = connector(&s, "m1");
    s.execute(&message(
        "x",
        MessageSpec {
            before: Some(before),
            ..MessageSpec::default()
        },
    ))
    .unwrap();
    assert_eq!(names(&s), ["m0", "x", "m1", "m2"]);
    assert_eq!(ys(&s), [135, 170, 205, 240]);
    let after = connector(&s, "m2");
    s.execute(&message(
        "y",
        MessageSpec {
            after: Some(after),
            ..MessageSpec::default()
        },
    ))
    .unwrap();
    assert_eq!(names(&s), ["m0", "x", "m1", "m2", "y"]);
    assert_eq!(ys(&s)[4], 275);
}

/// FR-UML-195: deleting a Message pulls the ones below up into its room.
#[test]
fn fr_uml_195_a_deleted_message_pulls_the_later_ones_up() {
    let mut s = diagram(6);
    let (_, bottom) = object(&s, "b");
    s.execute(&Cmd::DeleteConnector {
        connector: connector(&s, "m1"),
    })
    .unwrap();
    assert_eq!(names(&s), ["m0", "m2", "m3", "m4", "m5"]);
    assert_eq!(ys(&s), [135, 170, 205, 240, 275]);
    assert_eq!(object(&s, "b").1, bottom - 35);
}

/// FR-UML-195: a Message dragged down moves what follows by as much; one
/// dragged past another changes places with it; `before` moves it up.
#[test]
fn fr_uml_195_a_moved_message_takes_its_room_along() {
    let mut s = diagram(3);
    let (_, bottom) = object(&s, "a");
    s.execute(&Cmd::MoveMessage {
        connector: connector(&s, "m1"),
        y: Some(180),
        reorder: false,
        before: None,
        after: None,
    })
    .unwrap();
    assert_eq!(
        drawn(&s),
        [("m0".into(), 135), ("m1".into(), 180), ("m2".into(), 215)]
    );
    assert_eq!(object(&s, "a").1, bottom + 10);
    // Without reordering it stops 10 px below the Message before it.
    s.execute(&Cmd::MoveMessage {
        connector: connector(&s, "m1"),
        y: Some(100),
        reorder: false,
        before: None,
        after: None,
    })
    .unwrap();
    assert_eq!(ys(&s), [135, 145, 180]);
    assert_eq!(names(&s), ["m0", "m1", "m2"]);
    s.execute(&Cmd::MoveMessage {
        connector: connector(&s, "m1"),
        y: Some(170),
        reorder: false,
        before: None,
        after: None,
    })
    .unwrap();
    // Shift held: it passes the Messages it is dragged over.
    s.execute(&Cmd::MoveMessage {
        connector: connector(&s, "m0"),
        y: Some(230),
        reorder: true,
        before: None,
        after: None,
    })
    .unwrap();
    assert_eq!(names(&s), ["m1", "m2", "m0"]);
    assert_eq!(ys(&s), [135, 170, 195]);
    s.execute(&Cmd::MoveMessage {
        connector: connector(&s, "m0"),
        y: None,
        reorder: false,
        before: Some(connector(&s, "m1")),
        after: None,
    })
    .unwrap();
    assert_eq!(names(&s), ["m0", "m1", "m2"]);
    assert_eq!(ys(&s), [135, 170, 205]);
}

/// FR-UML-213: a Message added to a fragment makes room in it: the
/// fragment grows and what follows it moves down.
#[test]
fn fr_uml_213_a_message_added_to_a_fragment_pushes_what_follows() {
    let mut s = diagram(1);
    s.execute_batch(
        "fragment",
        &[
            element("InteractionFragment", "loop"),
            Cmd::AddToDiagram {
                diagram: Ref::parse("Model/D"),
                elements: vec![placement("loop", None, None)],
            },
            message(
                "inside",
                MessageSpec {
                    fragment: Some(Ref::Alias("loop".into())),
                    ..MessageSpec::default()
                },
            ),
            message("after", MessageSpec::default()),
        ],
    )
    .unwrap();
    let (top, bottom) = object(&s, "loop");
    let before = drawn(&s);
    s.execute(&message(
        "second",
        MessageSpec {
            fragment: Some(connector_free_ref("loop")),
            ..MessageSpec::default()
        },
    ))
    .unwrap();
    let after = drawn(&s);
    assert_eq!(names(&s), ["m0", "inside", "second", "after"]);
    let (top2, bottom2) = object(&s, "loop");
    assert_eq!(top2, top);
    let grow = bottom2 - bottom;
    assert!(grow > 0);
    // The Message after the fragment moves down with its bottom.
    assert_eq!(after[3].1 - before[2].1, grow);
    assert!(after[2].1 < bottom2 && after[2].1 > after[1].1);
}

fn connector_free_ref(name: &str) -> Ref {
    Ref::parse(&format!("Model/{name}"))
}
