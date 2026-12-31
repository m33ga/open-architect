//! Diagram editing commands and editor queries: z-order, alignment,
//! display options, connector appearance, package order, the Browser
//! tree, the diagram index, default names and connection checks. Every
//! command is undone and redone.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use oa_app::{
    Arrangement, Command, DiagramOptionsPatch, ElementSpec, EndSpec, LinkAppearance, NodeKind,
    ParameterDisplay, Placement, Ref, Session, ZOrder,
};
use oa_model::codec::Colorref;
use oa_model::{ConnectorType, DiagramType, ElementType};

/// A model with package `Model/P`, classes A, B, C on diagram `D` at
/// (0,0), (200,0), (400,100), an association A-B and an attribute on A.
fn fixture() -> Session {
    let mut s = Session::in_memory().unwrap();
    let place = |name: &str, x: i64, y: i64| Placement {
        element: Ref::parse(&format!("Model/P/{name}")),
        x: Some(x),
        y: Some(y),
        width: None,
        height: None,
        inside: None,
        operand: None,
        covers: Vec::new(),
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
            Command::CreateDiagram {
                owner: Ref::parse("Model/P"),
                diagram_type: DiagramType::Logical,
                name: "D".into(),
                notes: String::new(),
                local: None,
            },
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

fn diagram() -> Ref {
    Ref::parse("Model/P/D")
}

/// Names of the placed elements, front first.
fn front_to_back(s: &Session) -> Vec<String> {
    let mut objects = s.query().diagram(&diagram()).unwrap().objects;
    objects.sort_by_key(|o| o.z_order);
    objects.into_iter().map(|o| o.element.name).collect()
}

fn rect_of(s: &Session, name: &str) -> (i64, i64, i64, i64) {
    let d = s.query().diagram(&diagram()).unwrap();
    let o = d.objects.iter().find(|o| o.element.name == name).unwrap();
    (o.x, o.y, o.width, o.height)
}

/// Runs a command, then checks that undo restores and redo repeats it.
fn round_trip<T: PartialEq + std::fmt::Debug>(
    s: &mut Session,
    command: &Command,
    read: impl Fn(&Session) -> T,
) -> (T, T) {
    let before = read(s);
    s.execute(command).unwrap();
    let after = read(s);
    assert_ne!(before, after, "{command:?} changed nothing");
    s.undo().unwrap();
    assert_eq!(read(s), before, "undo of {command:?}");
    s.redo().unwrap();
    assert_eq!(read(s), after, "redo of {command:?}");
    (before, after)
}

/// FR-DGM-381, FR-DGM-382: z-order commands renumber the placements; one
/// undo step each.
#[test]
fn fr_dgm_382_z_order_commands() {
    let mut s = fixture();
    // AddToDiagram stacks later placements in front of earlier ones, as
    // Enterprise Architect does.
    let start = front_to_back(&s);
    assert_eq!(start, ["C", "B", "A"]);
    let a = Ref::parse("Model/P/A");
    let (_, after) = round_trip(
        &mut s,
        &Command::SetZOrder {
            diagram: diagram(),
            elements: vec![a.clone()],
            order: ZOrder::BringToTop,
        },
        front_to_back,
    );
    assert_eq!(after[0], "A");
    s.execute(&Command::SetZOrder {
        diagram: diagram(),
        elements: vec![a.clone()],
        order: ZOrder::SendToBottom,
    })
    .unwrap();
    assert_eq!(front_to_back(&s).last().map(String::as_str), Some("A"));
    s.execute(&Command::SetZOrder {
        diagram: diagram(),
        elements: vec![a],
        order: ZOrder::BringForward,
    })
    .unwrap();
    assert_eq!(front_to_back(&s)[1], "A");
    assert_eq!(s.undo_names()[0], "Bring forward");
}

/// New placements stack as in Enterprise Architect: in front of
/// everything, except that an element placed over others goes behind the
/// ones it contains.
#[test]
fn new_placements_stack_as_enterprise_architect_stacks_them() {
    let mut s = fixture();
    let element = |kind: ElementType, name: &str| Command::CreateElement {
        owner: Ref::parse("Model/P"),
        spec: ElementSpec::new(kind, name),
        local: None,
    };
    let place = |name: &str, x: i64, y: i64, size: Option<(i64, i64)>| Placement {
        element: Ref::parse(&format!("Model/P/{name}")),
        x: Some(x),
        y: Some(y),
        width: size.map(|s| s.0),
        height: size.map(|s| s.1),
        inside: None,
        operand: None,
        covers: Vec::new(),
    };
    s.execute_batch(
        "stack",
        &[
            element(ElementType::Boundary, "Zone"),
            element(ElementType::Class, "Late"),
            Command::AddToDiagram {
                diagram: diagram(),
                elements: vec![
                    place("Zone", -20, -20, Some((380, 140))),
                    place("Late", 600, 0, None),
                ],
            },
        ],
    )
    .unwrap();
    assert_eq!(front_to_back(&s), ["Late", "C", "B", "A", "Zone"]);
}

/// FR-DGM-367, FR-DGM-363: alignment and size matching follow the context
/// element, which itself does not move.
#[test]
fn fr_dgm_367_align_and_same_size() {
    let mut s = fixture();
    let command = Command::ArrangeObjects {
        diagram: diagram(),
        elements: vec![Ref::parse("Model/P/A"), Ref::parse("Model/P/C")],
        context: Ref::parse("Model/P/C"),
        arrangement: Arrangement::AlignTop,
    };
    round_trip(&mut s, &command, |s| rect_of(s, "A"));
    assert_eq!(rect_of(&s, "A").1, 100);
    assert_eq!(rect_of(&s, "C").1, 100);
    s.execute(&Command::MoveDiagramObject {
        diagram: diagram(),
        element: Ref::parse("Model/P/C"),
        x: None,
        y: None,
        width: Some(150),
        height: Some(90),
        z_order: None,
    })
    .unwrap();
    s.execute(&Command::ArrangeObjects {
        diagram: diagram(),
        elements: vec![Ref::parse("Model/P/A")],
        context: Ref::parse("Model/P/C"),
        arrangement: Arrangement::SameSize,
    })
    .unwrap();
    let a = rect_of(&s, "A");
    assert_eq!((a.2, a.3), (150, 90));
    let error = s
        .execute(&Command::ArrangeObjects {
            diagram: diagram(),
            elements: vec![Ref::parse("Model/P")],
            context: Ref::parse("Model/P/C"),
            arrangement: Arrangement::SameSize,
        })
        .unwrap_err();
    assert!(error.to_string().contains("not on diagram"), "{error}");
}

/// FR-DGM-106, FR-DGM-115: display options are stored, read back and
/// change the projection.
#[test]
fn fr_dgm_106_display_options() {
    let mut s = fixture();
    let options = s.query().diagram_display_options(&diagram()).unwrap();
    assert!(options.show_attributes);
    assert_eq!(options.parameters, ParameterDisplay::TypeOnly);
    let command = Command::SetDiagramOptions {
        diagram: diagram(),
        options: DiagramOptionsPatch {
            show_attributes: Some(false),
            parameters: Some(ParameterDisplay::FullDetails),
            show_private: Some(false),
            ..DiagramOptionsPatch::default()
        },
    };
    round_trip(&mut s, &command, |s| {
        s.query().diagram_display_options(&diagram()).unwrap()
    });
    let options = s.query().diagram_display_options(&diagram()).unwrap();
    assert!(!options.show_attributes);
    assert!(!options.show_private);
    assert_eq!(options.parameters, ParameterDisplay::FullDetails);
    let scene = s.query().diagram_scene(&diagram()).unwrap().scene;
    assert!(!scene.options.shapes.show_attributes);
}

/// FR-DGM-521: connector colour and width on one diagram.
#[test]
fn fr_dgm_521_link_appearance() {
    let mut s = fixture();
    let connector = s
        .query()
        .element(&Ref::parse("Model/P/A"))
        .unwrap()
        .connectors[0]
        .guid
        .clone();
    let command = Command::SetLinkAppearance {
        diagram: diagram(),
        connector: Ref::Guid(connector),
        appearance: LinkAppearance {
            color: Some(Colorref::from_rgb(200, 0, 0)),
            width: Some(3),
        },
    };
    round_trip(&mut s, &command, |s| {
        s.query()
            .diagram_scene(&diagram())
            .unwrap()
            .scene
            .connectors[0]
            .appearance
            .clone()
    });
    let scene = s.query().diagram_scene(&diagram()).unwrap().scene;
    assert_eq!(scene.connectors[0].appearance.width, Some(3.0));
    let Command::SetLinkAppearance {
        diagram, connector, ..
    } = command
    else {
        unreachable!()
    };
    let error = s
        .execute(&Command::SetLinkAppearance {
            diagram,
            connector,
            appearance: LinkAppearance {
                color: None,
                width: Some(9),
            },
        })
        .unwrap_err();
    assert!(error.to_string().contains("1 to 5"), "{error}");
}

/// FR-UI-1387, FR-REPO-208: packages are reordered among their siblings.
#[test]
fn fr_ui_1387_package_reorder() {
    let mut s = fixture();
    s.execute(&Command::CreatePackage {
        parent: Ref::parse("Model"),
        name: "Q".into(),
        notes: String::new(),
        local: None,
    })
    .unwrap();
    let names = |s: &Session| -> Vec<String> {
        let root = s.query().browser_children(None).unwrap()[0].guid.clone();
        s.query()
            .browser_children(Some(&Ref::Guid(root)))
            .unwrap()
            .into_iter()
            .map(|n| n.name)
            .collect()
    };
    let command = Command::ReorderPackage {
        package: Ref::parse("Model/Q"),
        position: 0,
    };
    let (_, after) = round_trip(&mut s, &command, names);
    assert_eq!(after, vec!["Q".to_owned(), "P".to_owned()]);
}

/// FR-UI-1377, FR-UI-1382, FR-UI-1383: Browser children with features,
/// ancestors and the name filter.
#[test]
fn fr_ui_1377_browser_tree_and_filter() {
    let s = fixture();
    let q = s.query();
    let roots = q.browser_children(None).unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].kind, NodeKind::Package);
    let p = q
        .browser_children(Some(&Ref::Guid(roots[0].guid.clone())))
        .unwrap();
    assert_eq!(p[0].name, "P");
    let content = q
        .browser_children(Some(&Ref::Guid(p[0].guid.clone())))
        .unwrap();
    let kinds: Vec<(NodeKind, &str)> = content.iter().map(|n| (n.kind, n.name.as_str())).collect();
    assert_eq!(
        kinds,
        vec![
            (NodeKind::Diagram, "D"),
            (NodeKind::Element, "A"),
            (NodeKind::Element, "B"),
            (NodeKind::Element, "C"),
        ]
    );
    assert_eq!(content[1].child_count, 1);
    let a = q
        .browser_children(Some(&Ref::Guid(content[1].guid.clone())))
        .unwrap();
    assert_eq!(a[0].kind, NodeKind::Attribute);
    assert_eq!(a[0].name, "id");
    let ancestors = q.browser_ancestors(&Ref::Guid(a[0].guid.clone())).unwrap();
    assert_eq!(
        ancestors,
        vec![
            roots[0].guid.clone(),
            p[0].guid.clone(),
            content[1].guid.clone()
        ]
    );
    let hits = q.browser_filter("i", 50).unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].node.name, "id");
    assert_eq!(hits[0].ancestors, ancestors);
    assert_eq!(q.browser_filter("  ", 50).unwrap(), Vec::new());
}

/// The diagram index names the model items behind the scene ids.
#[test]
fn diagram_index_maps_scene_ids() {
    let s = fixture();
    let q = s.query();
    let projection = q.diagram_scene(&diagram()).unwrap();
    let index = q.diagram_index(&diagram(), &projection).unwrap();
    assert_eq!(index.objects.len(), 3);
    for el in &projection.scene.elements {
        assert!(index.object(&el.id).is_some(), "{}", el.id);
    }
    let link = index.link(&projection.scene.connectors[0].id).unwrap();
    assert_eq!(link.name, "ab");
    assert!(!link.reversed);
    let a = index.objects.iter().find(|o| o.name == "A").unwrap();
    assert_eq!(
        index.scene_id_of_element(&a.element),
        Some(a.scene_id.as_str())
    );
    assert_eq!(a.rect, [0, 0, 90, 70]);
}

/// FR-DGM-262: default names count per type within the owner.
#[test]
fn fr_dgm_262_default_names() {
    let mut s = fixture();
    let owner = Ref::parse("Model/P");
    assert_eq!(
        s.query().default_element_name(&owner, "Class").unwrap(),
        "Class1"
    );
    s.execute(&Command::CreateElement {
        owner: owner.clone(),
        spec: ElementSpec::new(ElementType::Class, "Class1"),
        local: None,
    })
    .unwrap();
    assert_eq!(
        s.query().default_element_name(&owner, "Class").unwrap(),
        "Class2"
    );
    assert_eq!(
        s.query().default_element_name(&owner, "Interface").unwrap(),
        "Interface1"
    );
}

/// FR-UML-356: an editor can ask whether a connection is legal before
/// creating it.
#[test]
fn fr_uml_356_connection_check_without_changes() {
    let mut s = fixture();
    s.execute(&Command::CreateElement {
        owner: Ref::parse("Model/P"),
        spec: ElementSpec::new(ElementType::UseCase, "U"),
        local: None,
    })
    .unwrap();
    let steps = s.undo_names().len();
    let a = Ref::parse("Model/P/A");
    assert!(
        s.check_connection(
            &ConnectorType::Association,
            "",
            &a,
            &Ref::parse("Model/P/B")
        )
        .is_ok()
    );
    let refused = s
        .check_connection(
            &ConnectorType::Generalization,
            "",
            &a,
            &Ref::parse("Model/P/U"),
        )
        .unwrap_err();
    assert!(refused.to_string().contains("Generalization"), "{refused}");
    let own = s
        .check_connection(&ConnectorType::Generalization, "", &a, &a)
        .unwrap_err();
    assert!(own.to_string().contains("itself"), "{own}");
    assert_eq!(s.undo_names().len(), steps);
}

/// FR-DGM-504, FR-DGM-508: line styles switch both ways, including from a
/// tree style back to a direct line.
#[test]
fn fr_dgm_504_line_styles_switch_both_ways() {
    use oa_model::codec::LineStyle as Stored;
    let mut s = fixture();
    let connector = Ref::Guid(
        s.query()
            .element(&Ref::parse("Model/P/A"))
            .unwrap()
            .connectors[0]
            .guid
            .clone(),
    );
    let style = |s: &Session| {
        s.query()
            .diagram_scene(&diagram())
            .unwrap()
            .scene
            .connectors[0]
            .style
    };
    let set = |s: &mut Session, line_style: Stored| {
        s.execute(&Command::SetDiagramLink {
            diagram: diagram(),
            connector: connector.clone(),
            hidden: None,
            line_style: Some(line_style),
            waypoints: None,
            labels_hidden: None,
        })
        .unwrap();
    };
    // The diagram details report the style that was set, as MCP clients
    // read it back.
    let reported = |s: &Session| s.query().diagram(&diagram()).unwrap().links[0].line_style;
    set(&mut s, Stored::TreeVertical);
    assert_eq!(style(&s), oa_layout::LineStyle::TreeVertical);
    assert_eq!(reported(&s), Some(Stored::TreeVertical.code()));
    set(&mut s, Stored::Direct);
    assert_eq!(style(&s), oa_layout::LineStyle::Direct);
    assert_eq!(reported(&s), Some(Stored::Direct.code()));
    set(&mut s, Stored::LateralHorizontal);
    assert_eq!(style(&s), oa_layout::LineStyle::LateralHorizontal);
    assert_eq!(reported(&s), Some(Stored::LateralHorizontal.code()));
    s.undo().unwrap();
    assert_eq!(style(&s), oa_layout::LineStyle::Direct);
    // The orthogonal styles are stored as Enterprise Architect 17.2 keeps
    // them on a line without bends: a custom line with TREE=OS or TREE=OR.
    let stored = |s: &Session| {
        let d = s.query().diagram(&diagram()).unwrap();
        let id = s.model().find_diagram(&d.summary.guid).unwrap().unwrap().id;
        s.model().diagram_links(id).unwrap()[0].style.0.to_string()
    };
    for (line, drawn, tree) in [
        (
            Stored::OrthogonalSquare,
            oa_layout::LineStyle::OrthogonalSquare,
            "OS",
        ),
        (
            Stored::OrthogonalRounded,
            oa_layout::LineStyle::OrthogonalRounded,
            "OR",
        ),
    ] {
        set(&mut s, line);
        assert_eq!(style(&s), drawn);
        assert_eq!(reported(&s), Some(line.code()));
        let text = stored(&s);
        assert!(text.starts_with("Mode=3;"), "{text}");
        assert!(text.contains(&format!("TREE={tree};")), "{text}");
    }
}

/// Lifelines dropped at a point, as the Toolbox does: on a sequence
/// diagram they keep their x, line their heads up and get a stem; on a
/// timing diagram they stack below the first one, as wide as it.
#[test]
fn dropped_lifelines_take_their_diagram_layout() {
    let mut s = fixture();
    let drop = |name: &str, x: i64, y: i64| Placement {
        element: Ref::Alias(name.into()),
        x: Some(x),
        y: Some(y),
        width: None,
        height: None,
        inside: None,
        operand: None,
        covers: Vec::new(),
    };
    let mut timeline = ElementSpec::new(ElementType::parse("TimeLine"), "T2");
    timeline.timeline = Some(oa_app::TimelineSpec {
        states: vec!["on".into(), "off".into()],
        transitions: Vec::new(),
    });
    let mut first = timeline.clone();
    first.name = "T1".into();
    let mut commands = Vec::new();
    for (diagram_type, name) in [
        (DiagramType::parse("Sequence"), "S"),
        (DiagramType::parse("Timing"), "T"),
    ] {
        commands.push(Command::CreateDiagram {
            owner: Ref::parse("Model/P"),
            diagram_type,
            name: name.into(),
            notes: String::new(),
            local: None,
        });
    }
    for (spec, alias) in [
        (ElementSpec::new(ElementType::parse("Sequence"), "L1"), "l1"),
        (ElementSpec::new(ElementType::parse("Sequence"), "L2"), "l2"),
        (first, "t1"),
        (timeline, "t2"),
    ] {
        commands.push(Command::CreateElement {
            owner: Ref::parse("Model/P"),
            spec,
            local: Some(alias.into()),
        });
    }
    commands.push(Command::AddToDiagram {
        diagram: Ref::parse("Model/P/S"),
        elements: vec![drop("l1", 100, 150)],
    });
    commands.push(Command::AddToDiagram {
        diagram: Ref::parse("Model/P/S"),
        elements: vec![drop("l2", 300, 260)],
    });
    commands.push(Command::AddToDiagram {
        diagram: Ref::parse("Model/P/T"),
        elements: vec![drop("t1", 60, 40)],
    });
    commands.push(Command::AddToDiagram {
        diagram: Ref::parse("Model/P/T"),
        elements: vec![drop("t2", 400, 300)],
    });
    s.execute_batch("drop", &commands).unwrap();
    let rect = |d: &str, name: &str| {
        let d = s.query().diagram(&Ref::parse(d)).unwrap();
        let o = d.objects.iter().find(|o| o.element.name == name).unwrap();
        (o.x, o.y, o.width, o.height)
    };
    let (l1, l2) = (rect("Model/P/S", "L1"), rect("Model/P/S", "L2"));
    assert_eq!((l1.0, l2.0), (100, 300), "the x is kept");
    assert_eq!(l1.1, l2.1, "heads in line");
    assert!(l2.3 >= 200, "a stem below the head: {l2:?}");
    let (t1, t2) = (rect("Model/P/T", "T1"), rect("Model/P/T", "T2"));
    assert_eq!((t1.0, t1.1), (60, 40), "the first goes where it is dropped");
    assert_eq!(t2.0, t1.0, "stacked: {t1:?} {t2:?}");
    assert_eq!(t2.1, t1.1 + t1.3 - 1, "below the first, sharing a border");
    assert_eq!(t2.2, t1.2);
}
