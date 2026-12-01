//! Commands and queries added for the desktop editor's direct manipulation
//! (docs/decisions/0008-smooth-editing.md): the incremental projection of
//! geometry changes, paste as link and as new, space evenly, autosize and
//! connector labels. Every command is undone.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{Command, ElementSpec, EndSpec, PastedElement, Placement, Ref, Session};
use oa_model::codec::{DiagramPoint, LabelSlot};
use oa_model::{ConnectorType, DiagramType, ElementType};

/// Package `Model/P` with classes A, B, C on diagram `D` at (0,0),
/// (200,0), (400,100), an association A-B named `ab` and an attribute on
/// A, and an empty diagram `E`.
fn fixture() -> Session {
    let mut s = Session::in_memory().unwrap();
    let place = |name: &str, x: i64, y: i64| Placement {
        element: Ref::parse(&format!("Model/P/{name}")),
        x: Some(x),
        y: Some(y),
        width: Some(120),
        height: Some(70),
        inside: None,
        operand: None,
        covers: Vec::new(),
    };
    let diagram = |name: &str| Command::CreateDiagram {
        owner: Ref::parse("Model/P"),
        diagram_type: DiagramType::Logical,
        name: name.into(),
        notes: String::new(),
        local: None,
    };
    s.execute_batch(
        "fixture",
        &[
            Command::CreatePackage {
                parent: Ref::parse("Model"),
                name: "P".into(),
                notes: String::new(),
                local: None,
            },
            class("A"),
            class("B"),
            class("C"),
            Command::AddAttribute {
                owner: Ref::parse("Model/P/A"),
                spec: oa_app::AttributeSpec {
                    name: "id".into(),
                    ..Default::default()
                },
                position: None,
            },
            Command::CreateConnector {
                connector_type: ConnectorType::Association,
                source: Ref::parse("Model/P/A"),
                target: Ref::parse("Model/P/B"),
                name: "ab".into(),
                stereotypes: Vec::new(),
                direction: None,
                source_end: EndSpec::default(),
                target_end: EndSpec::default(),
                guard: String::new(),
                notes: String::new(),
                local: None,
            },
            diagram("D"),
            diagram("E"),
            Command::AddToDiagram {
                diagram: Ref::parse("Model/P/D"),
                elements: vec![place("A", 0, 0), place("B", 200, 0), place("C", 400, 100)],
            },
        ],
    )
    .unwrap();
    s
}

fn class(name: &str) -> Command {
    Command::CreateElement {
        owner: Ref::parse("Model/P"),
        spec: ElementSpec::new(ElementType::Class, name),
        local: None,
    }
}

fn d() -> Ref {
    Ref::parse("Model/P/D")
}

fn bounds(s: &Session, diagram: &Ref, name: &str) -> (i64, i64, i64, i64) {
    let o = s
        .query()
        .diagram(diagram)
        .unwrap()
        .objects
        .into_iter()
        .find(|o| o.element.name == name)
        .unwrap();
    (o.x, o.y, o.width, o.height)
}

/// Moves, resizes, line points and label moves are projected
/// incrementally, and the result equals a full projection; any other
/// change projects everything again.
#[test]
fn incremental_projection_equals_a_full_one() {
    let mut s = fixture();
    let check = |s: &mut Session, command: Command| {
        let before = s.query().diagram_scene(&d()).unwrap();
        let outcome = s.execute(&command).unwrap();
        let after = s
            .query()
            .diagram_scene_after(&d(), &before, &outcome.changes)
            .unwrap();
        assert_eq!(after, s.query().diagram_scene(&d()).unwrap(), "{command:?}");
    };
    check(
        &mut s,
        Command::MoveDiagramObject {
            diagram: d(),
            element: Ref::parse("Model/P/A"),
            x: Some(30),
            y: Some(40),
            width: Some(150),
            height: None,
            z_order: Some(1),
        },
    );
    let connector = s.query().diagram(&d()).unwrap().links[0]
        .connector
        .to_string();
    check(
        &mut s,
        Command::SetDiagramLink {
            diagram: d(),
            connector: Ref::parse(&connector),
            hidden: None,
            line_style: None,
            waypoints: Some(vec![DiagramPoint { x: 150, y: 200 }]),
            labels_hidden: None,
        },
    );
    check(
        &mut s,
        Command::SetLinkLabel {
            diagram: d(),
            connector: Ref::parse(&connector),
            slot: LabelSlot::MiddleTop,
            moved_by: Some((5, -7)),
            reset: false,
            hidden: None,
        },
    );
    // A rename changes content: the whole diagram is projected again.
    check(
        &mut s,
        Command::UpdateElement {
            element: Ref::parse("Model/P/B"),
            patch: oa_app::ElementPatch {
                name: Some("Renamed".into()),
                ..Default::default()
            },
        },
    );
}

/// FR-DGM-525, FR-DGM-526: a label moves by its stored offset and hides.
#[test]
fn connector_labels_move_and_hide() {
    let mut s = fixture();
    let connector = s.query().diagram(&d()).unwrap().links[0]
        .connector
        .to_string();
    let label = |s: &Session| {
        s.query().diagram_scene(&d()).unwrap().scene.connectors[0]
            .label_offsets
            .get(&oa_layout::LabelSlot::MiddleTop)
            .copied()
    };
    let move_by = |dx, dy| Command::SetLinkLabel {
        diagram: d(),
        connector: Ref::parse(&connector),
        slot: LabelSlot::MiddleTop,
        moved_by: Some((dx, dy)),
        reset: false,
        hidden: None,
    };
    s.execute(&move_by(10, 4)).unwrap();
    s.execute(&move_by(-2, 1)).unwrap();
    assert_eq!(label(&s), Some(oa_geom::Point::new(8.0, 5.0)));
    s.execute(&Command::SetLinkLabel {
        diagram: d(),
        connector: Ref::parse(&connector),
        slot: LabelSlot::MiddleTop,
        moved_by: None,
        reset: true,
        hidden: Some(true),
    })
    .unwrap();
    let scene = s.query().diagram_scene(&d()).unwrap().scene;
    assert_eq!(scene.connectors[0].label_offsets.len(), 0);
    assert_eq!(
        scene.connectors[0]
            .labels
            .get(&oa_layout::LabelSlot::MiddleTop),
        Some(&String::new()),
        "a hidden label shows no text"
    );
    for _ in 0..3 {
        s.undo().unwrap();
    }
    assert_eq!(label(&s), None);
}

fn pasted(name: &str, x: i64, y: i64) -> PastedElement {
    PastedElement {
        element: Ref::parse(&format!("Model/P/{name}")),
        x,
        y,
        name: None,
        local: None,
    }
}

/// FR-DGM-389, FR-DGM-390: pasting as links places the elements and shows
/// the connectors between them; an element already shown is refused.
#[test]
fn paste_as_link_places_the_elements_with_their_connectors() {
    let mut s = fixture();
    let e = Ref::parse("Model/P/E");
    s.execute(&Command::PasteElements {
        diagram: e.clone(),
        source: Some(d()),
        elements: vec![pasted("A", 10, 10), pasted("B", 300, 10)],
        as_new: false,
        include_connectors: true,
    })
    .unwrap();
    let shown = s.query().diagram(&e).unwrap();
    assert_eq!(shown.objects.len(), 2);
    assert_eq!(shown.links.len(), 1, "the association appears");
    assert_eq!(bounds(&s, &e, "A"), (10, 10, 120, 70), "the copied size");
    let again = s.execute(&Command::PasteElements {
        diagram: e.clone(),
        source: Some(d()),
        elements: vec![pasted("A", 0, 0)],
        as_new: false,
        include_connectors: true,
    });
    assert!(
        again.is_err(),
        "FR-DGM-272: an element shows once per diagram"
    );
    s.undo().unwrap();
    assert_eq!(s.query().diagram(&e).unwrap().objects.len(), 0);
}

/// FR-DGM-391, FR-DGM-394: pasting as new copies the elements with their
/// features and the connector between them, under new names.
#[test]
fn paste_as_new_copies_elements_and_connectors() {
    let mut s = fixture();
    let mut a = pasted("A", 50, 300);
    a.name = Some("A2".into());
    let outcome = s
        .execute(&Command::PasteElements {
            diagram: d(),
            source: Some(d()),
            elements: vec![a, pasted("B", 250, 300)],
            as_new: true,
            include_connectors: true,
        })
        .unwrap();
    assert_eq!(outcome.created.len(), 2);
    let shown = s.query().diagram(&d()).unwrap();
    assert_eq!(shown.objects.len(), 5);
    assert_eq!(
        shown.links.len(),
        2,
        "the copied association joins the copies"
    );
    let copy = s.query().element(&Ref::parse("Model/P/A2")).unwrap();
    assert_eq!(copy.attributes.len(), 1, "features come along");
    assert_eq!(bounds(&s, &d(), "A2"), (50, 300, 120, 70));
    s.undo().unwrap();
    assert_eq!(s.query().diagram(&d()).unwrap().objects.len(), 3);
    assert!(s.query().element(&Ref::parse("Model/P/A2")).is_err());
}

/// FR-DGM-369: the middle element moves so that both gaps are equal.
#[test]
fn space_evenly_moves_the_middle_element() {
    let mut s = fixture();
    let all = ["A", "B", "C"].map(|n| Ref::parse(&format!("Model/P/{n}")));
    s.execute(&Command::SpaceEvenly {
        diagram: d(),
        elements: all.to_vec(),
        horizontal: true,
    })
    .unwrap();
    // A 0..120, C 400..520: gaps of (520 - 360) / 2 = 80.
    assert_eq!(bounds(&s, &d(), "B"), (200, 0, 120, 70));
    s.execute(&Command::MoveDiagramObject {
        diagram: d(),
        element: Ref::parse("Model/P/B"),
        x: Some(260),
        y: None,
        width: None,
        height: None,
        z_order: None,
    })
    .unwrap();
    s.execute(&Command::SpaceEvenly {
        diagram: d(),
        elements: all.to_vec(),
        horizontal: true,
    })
    .unwrap();
    assert_eq!(bounds(&s, &d(), "B").0, 200);
    assert!(
        s.execute(&Command::SpaceEvenly {
            diagram: d(),
            elements: all[..2].to_vec(),
            horizontal: true,
        })
        .is_err(),
        "two elements cannot be spaced"
    );
}

/// FR-DGM-361: autosize returns an element to the size its type and
/// content need, keeping its corner.
#[test]
fn autosize_fits_the_content() {
    let mut s = fixture();
    s.execute(&Command::MoveDiagramObject {
        diagram: d(),
        element: Ref::parse("Model/P/A"),
        x: None,
        y: None,
        width: Some(400),
        height: Some(300),
        z_order: None,
    })
    .unwrap();
    s.execute(&Command::Autosize {
        diagram: d(),
        elements: vec![Ref::parse("Model/P/A")],
    })
    .unwrap();
    let (left, top, width, height) = bounds(&s, &d(), "A");
    assert_eq!((left, top), (0, 0));
    assert!(width < 400 && height < 300, "{width} x {height}");
    s.undo().unwrap();
    assert_eq!(bounds(&s, &d(), "A"), (0, 0, 400, 300));
}

/// FR-DGM-402: a copy in the same package is named `- Copy`, then
/// `- Copy1`, and keeps the features.
#[test]
fn duplicate_names_copies_and_keeps_features() {
    let mut s = fixture();
    let copy = |s: &mut Session| {
        s.execute(&Command::DuplicateElement {
            element: Ref::parse("Model/P/A"),
            owner: Ref::parse("Model/P"),
            local: None,
        })
        .unwrap()
        .created[0]
            .name
            .clone()
    };
    assert_eq!(copy(&mut s), "A - Copy");
    assert_eq!(copy(&mut s), "A - Copy1");
    let first = s.query().element(&Ref::parse("Model/P/A - Copy")).unwrap();
    assert_eq!(first.attributes.len(), 1);
    s.undo().unwrap();
    s.undo().unwrap();
    assert!(s.query().element(&Ref::parse("Model/P/A - Copy")).is_err());
}
