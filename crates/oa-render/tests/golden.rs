//! Golden SVG tests (D-12): every shape, every connector marker, every line
//! style and every visual profile, rendered with the bundled fonts only so
//! that the files are identical on every machine.
//!
//! The expected files live in `tests/golden/` at the workspace root. Run
//! with `UPDATE_GOLDEN=1` to rewrite them after an intended change, then
//! review the diff:
//!
//! ```text
//! UPDATE_GOLDEN=1 cargo test -p oa-render --test golden
//! ```

use std::path::PathBuf;

use oa_geom::Point;
use oa_layout::{LabelSlot, LineStyle};
use oa_notation::{
    Compartment, CompartmentKind, ConnectorKind, Direction, ElementContent, ElementKind, Feature,
    ProfileId, Visibility,
};
use oa_render::{
    ConnectorEnd, DiagramScene, Renderer, SceneConnector, SceneElement, SvgOptions, SvgText, to_svg,
};
use oa_text::FontDb;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

fn renderer() -> Renderer {
    Renderer::new(FontDb::bundled())
}

/// Compares `actual` with the golden file, or rewrites it when
/// `UPDATE_GOLDEN` is set. Returns a failure message instead of panicking
/// so that one run reports every mismatch.
fn check(name: &str, actual: &str) -> Option<String> {
    let path = golden_dir().join(format!("{name}.svg"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(golden_dir()).expect("create tests/golden");
        std::fs::write(&path, actual).expect("write golden file");
        return None;
    }
    match std::fs::read_to_string(&path) {
        Ok(expected) if expected.replace("\r\n", "\n") == actual => None,
        Ok(_) => Some(format!(
            "{name}: output differs from {}; rerun with UPDATE_GOLDEN=1 and review the diff",
            path.display()
        )),
        Err(e) => Some(format!(
            "{name}: cannot read {} ({e}); run with UPDATE_GOLDEN=1",
            path.display()
        )),
    }
}

fn assert_all(failures: Vec<Option<String>>) {
    let failures: Vec<String> = failures.into_iter().flatten().collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn svg(scene: &DiagramScene) -> String {
    let list = renderer().render(scene, None).expect("scene renders");
    to_svg(&list, &SvgOptions::default())
}

fn features(kind: CompartmentKind, items: &[(Option<Visibility>, &str)]) -> Compartment {
    Compartment::new(
        kind,
        items.iter().map(|(v, t)| Feature::new(*v, *t)).collect(),
    )
}

/// A representative element of each kind.
#[expect(clippy::too_many_lines, reason = "one arm per element kind")]
fn sample(kind: ElementKind) -> ElementContent {
    let mut el = ElementContent::new(kind, kind.name().replace('_', " "));
    let attrs = features(
        CompartmentKind::Attributes,
        &[
            (Some(Visibility::Private), "id: int"),
            (Some(Visibility::Protected), "name: String"),
        ],
    );
    let ops = features(
        CompartmentKind::Operations,
        &[(Some(Visibility::Public), "getName(): String")],
    );
    match kind {
        ElementKind::Class => {
            el.name = "Customer".into();
            el.compartments = vec![attrs, ops];
        }
        ElementKind::Interface => {
            el.name = "Repository".into();
            el.is_abstract = true;
            el.compartments = vec![ops];
        }
        ElementKind::Enumeration => {
            el.name = "Colour".into();
            el.compartments = vec![features(
                CompartmentKind::Literals,
                &[(None, "Red"), (None, "Green"), (None, "Blue")],
            )];
        }
        ElementKind::DataType | ElementKind::Signal => el.compartments = vec![attrs],
        ElementKind::Object => {
            el.name = "alice".into();
            el.classifier = Some("Customer".into());
        }
        ElementKind::Package => {
            el.name = "Domain".into();
            el.compartments = vec![features(
                CompartmentKind::Contents,
                &[
                    (Some(Visibility::Public), "Customer"),
                    (Some(Visibility::Public), "Order"),
                ],
            )];
        }
        ElementKind::Note => el.notes = "A note explains the diagram in a few words.".into(),
        ElementKind::Constraint => el.notes = "amount > 0".into(),
        ElementKind::Text => el.notes = "Free text".into(),
        ElementKind::UseCase => {
            el.name = "Place Order".into();
            el.compartments = vec![features(
                CompartmentKind::ExtensionPoints,
                &[(None, "payment")],
            )];
        }
        ElementKind::Actor => el.name = "Customer".into(),
        ElementKind::Component => el.name = "Billing".into(),
        ElementKind::Artifact => el.name = "billing.jar".into(),
        ElementKind::DeploymentSpecification => {
            el.name = "web.xml".into();
            el.is_abstract = true;
        }
        ElementKind::Requirement => el.name = "REQ-001 Secure login".into(),
        ElementKind::Node | ElementKind::Device | ElementKind::ExecutionEnvironment => {
            el.name = "Server".into();
            el.compartments = vec![features(CompartmentKind::Tags, &[(None, "os = Linux")])];
        }
        ElementKind::Boundary => el.name = "Shop".into(),
        ElementKind::PrimitiveType => el.name = "Money".into(),
        ElementKind::Placeholder => {
            el.name = "Ship Order".into();
            el.keyword = Some("Action".into());
        }
        ElementKind::Part => {
            el.name = "engine".into();
            el.classifier = Some("Engine".into());
        }
        ElementKind::Port
        | ElementKind::Pin
        | ElementKind::ProvidedInterface
        | ElementKind::RequiredInterface
        | ElementKind::ExpansionNode => {
            el.name = "p".into();
            el.side = Some(oa_notation::Side::Bottom);
        }
        ElementKind::Collaboration => el.name = "Observer".into(),
        ElementKind::CollaborationUse => {
            el.name = "sync".into();
            el.classifier = Some("Observer".into());
        }
        ElementKind::AnalysisBoundary => el.name = "Order Screen".into(),
        ElementKind::AnalysisControl => el.name = "Checkout".into(),
        ElementKind::AnalysisEntity => el.name = "Order".into(),
        ElementKind::NaryAssociation | ElementKind::Gate | ElementKind::MessageEndpoint => {
            el.name = String::new();
        }
        ElementKind::InformationItem => el.name = "Invoice".into(),
        ElementKind::Action => {
            el.name = "Ship Order".into();
            el.composite = true;
        }
        ElementKind::Activity => el.name = "Process Order".into(),
        ElementKind::SendSignal => el.name = "Notify".into(),
        ElementKind::AcceptEvent => el.name = "Payment Received".into(),
        ElementKind::AcceptTime => el.name = "Every hour".into(),
        ElementKind::ObjectNode => {
            el.name = "order".into();
            el.classifier = Some("Order".into());
        }
        ElementKind::DataStore => el.name = "Orders".into(),
        ElementKind::CentralBuffer => el.name = "Queue".into(),
        ElementKind::Initial
        | ElementKind::FinalNode
        | ElementKind::FlowFinal
        | ElementKind::Decision
        | ElementKind::ForkJoin
        | ElementKind::Junction
        | ElementKind::ShallowHistory
        | ElementKind::DeepHistory
        | ElementKind::EntryPoint
        | ElementKind::ExitPoint
        | ElementKind::Terminate
        | ElementKind::Synch => {}
        ElementKind::Partition => el.name = "Warehouse".into(),
        ElementKind::ActivityRegion => {
            el.name = "Picking".into();
            el.keyword = Some("iterative".into());
        }
        ElementKind::State => {
            el.name = "Checking".into();
            el.compartments = vec![features(
                CompartmentKind::Behaviors,
                &[(None, "entry / validate"), (None, "do / check stock")],
            )];
        }
        ElementKind::Lifeline => {
            el.name = "cart".into();
            el.classifier = Some("Cart".into());
        }
        ElementKind::CombinedFragment => {
            el.name = "valid".into();
            el.keyword = Some("alt".into());
            el.regions = vec![
                oa_notation::Region::new("stock > 0"),
                oa_notation::Region::new("else"),
            ];
        }
        ElementKind::InteractionUse => el.name = "Authenticate".into(),
        ElementKind::Continuation => el.name = "Ready".into(),
        ElementKind::Timeline => {
            el.name = "Door".into();
            el.timeline = Some(oa_notation::Timeline {
                states: vec!["Open".into(), "Closed".into()],
                transitions: vec![
                    oa_notation::TimelineTransition {
                        time: 0.0,
                        state: "Open".into(),
                        ..oa_notation::TimelineTransition::default()
                    },
                    oa_notation::TimelineTransition {
                        time: 40.0,
                        state: "Closed".into(),
                        event: "close".into(),
                        ..oa_notation::TimelineTransition::default()
                    },
                ],
                ruler: true,
                ..oa_notation::Timeline::default()
            });
        }
        ElementKind::DiagramFrame => {
            el.name = "Checkout".into();
            el.keyword = Some("sd".into());
        }
    }
    el
}

fn class(name: &str) -> ElementContent {
    ElementContent::new(ElementKind::Class, name)
}

/// FR-VIS-148, FR-VIS-149 and the shape requirements of sections 5.9 to
/// 5.13: one golden file per element kind.
#[test]
fn every_shape() {
    let mut failures = Vec::new();
    for kind in ElementKind::ALL {
        let mut scene = DiagramScene {
            profile: Some(ProfileId::GroupStyle),
            ..DiagramScene::default()
        };
        let mut el = SceneElement::new("e", 20.0, 20.0, sample(kind));
        if kind == ElementKind::Boundary {
            el = el.sized(200.0, 120.0);
        }
        scene.elements.push(el);
        failures.push(check(&format!("shape-{}", kind.name()), &svg(&scene)));
    }
    let mut circle = sample(ElementKind::Interface);
    circle.circle_notation = true;
    // Interface names are upright; the ball fills the box above a 14 px
    // name band (FR-VIS-165).
    circle.is_abstract = false;
    let mut scene = DiagramScene::default();
    scene
        .elements
        .push(SceneElement::new("e", 20.0, 20.0, circle).sized(40.0, 40.0));
    failures.push(check("shape-interface-circle", &svg(&scene)));
    assert_all(failures);
}

/// FR-VIS-242 to FR-VIS-253 and FR-VIS-255: one golden file per connector
/// kind, with roles, multiplicities and constraints in all label slots.
#[test]
fn every_connector_marker() {
    let mut failures = Vec::new();
    for kind in ConnectorKind::ALL {
        let mut scene = DiagramScene {
            profile: Some(ProfileId::Classic),
            ..DiagramScene::default()
        };
        scene
            .elements
            .push(SceneElement::new("a", 20.0, 20.0, class("Source")));
        scene
            .elements
            .push(SceneElement::new("b", 300.0, 20.0, class("Target")));
        let mut c = SceneConnector::new(kind, "a", "b");
        if matches!(
            kind,
            ConnectorKind::Association | ConnectorKind::Aggregation | ConnectorKind::Composition
        ) {
            c.name = "owns".into();
            c.direction = if kind == ConnectorKind::Association {
                Direction::SourceToTarget
            } else {
                Direction::Unspecified
            };
            c.source_end = ConnectorEnd {
                role: "+part".into(),
                multiplicity: "0..*".into(),
                constraint: "ordered".into(),
                ..ConnectorEnd::default()
            };
            c.target_end = ConnectorEnd {
                role: "+whole".into(),
                multiplicity: "1".into(),
                ..ConnectorEnd::default()
            };
        }
        if kind == ConnectorKind::InformationFlow {
            c.conveyed = vec!["Invoice".into()];
        }
        scene.connectors.push(c);
        failures.push(check(&format!("connector-{}", kind.name()), &svg(&scene)));
    }
    assert_all(failures);
}

/// FR-VIS-220 to FR-VIS-232 and FR-VIS-241: one golden file per line style.
#[test]
fn every_line_style() {
    let mut failures = Vec::new();
    for style in LineStyle::ALL {
        let mut scene = DiagramScene {
            profile: Some(ProfileId::Flat),
            ..DiagramScene::default()
        };
        scene
            .elements
            .push(SceneElement::new("a", 20.0, 20.0, class("Child")));
        scene
            .elements
            .push(SceneElement::new("b", 260.0, 200.0, class("Parent")));
        let mut c = SceneConnector::new(ConnectorKind::Generalization, "a", "b");
        c.style = style;
        if matches!(
            style,
            LineStyle::CustomLine | LineStyle::OrthogonalSquare | LineStyle::OrthogonalRounded
        ) {
            c.waypoints = vec![Point::new(180.0, 55.0), Point::new(180.0, 150.0)];
        }
        c.labels.insert(LabelSlot::MiddleTop, style.name().into());
        scene.connectors.push(c);
        failures.push(check(&format!("line-style-{}", style.name()), &svg(&scene)));
    }
    let mut scene = DiagramScene::default();
    scene
        .elements
        .push(SceneElement::new("a", 20.0, 20.0, class("Node")));
    let mut c = SceneConnector::new(ConnectorKind::Association, "a", "a");
    c.source_end.role = "+parent".into();
    c.target_end.role = "+child".into();
    scene.connectors.push(c);
    failures.push(check("line-style-self-loop", &svg(&scene)));
    assert_all(failures);
}

fn profile_scene() -> DiagramScene {
    let mut scene = DiagramScene {
        name: "Profiles".into(),
        kind: Some("class".into()),
        ..DiagramScene::default()
    };
    scene.options.frame = true;
    let mut order = class("Order");
    order.compartments = vec![
        features(
            CompartmentKind::Attributes,
            &[
                (Some(Visibility::Private), "number: int"),
                (Some(Visibility::Private), "total: Money"),
            ],
        ),
        features(
            CompartmentKind::Operations,
            &[(Some(Visibility::Public), "close(): void")],
        ),
    ];
    scene
        .elements
        .push(SceneElement::new("order", 20.0, 40.0, order));
    scene
        .elements
        .push(SceneElement::new("line", 280.0, 40.0, class("OrderLine")));
    scene.elements.push(SceneElement::new(
        "pkg",
        20.0,
        200.0,
        sample(ElementKind::Package),
    ));
    scene.elements.push(
        SceneElement::new("note", 280.0, 200.0, sample(ElementKind::Note)).sized(140.0, 60.0),
    );
    let mut comp = SceneConnector::new(ConnectorKind::Composition, "line", "order");
    comp.source_end.multiplicity = "1..*".into();
    comp.target_end.multiplicity = "1".into();
    scene.connectors.push(comp);
    scene
        .connectors
        .push(SceneConnector::new(ConnectorKind::NoteLink, "note", "line"));
    scene
}

/// FR-VIS-076, FR-VIS-093: the same model under each visual profile.
#[test]
fn every_profile() {
    let r = renderer();
    let scene = profile_scene();
    let mut failures = Vec::new();
    for profile in ProfileId::ALL {
        let list = r.render(&scene, Some(profile)).expect("renders");
        let svg = to_svg(&list, &SvgOptions::default());
        failures.push(check(
            &format!("profile-{}", profile.code().to_ascii_lowercase()),
            &svg,
        ));
    }
    let list = r
        .render(&scene, Some(ProfileId::GroupStyle))
        .expect("renders");
    let outlines = to_svg(
        &list,
        &SvgOptions {
            text: SvgText::Outlines,
        },
    );
    failures.push(check("profile-vp-b-outlines", &outlines));
    assert_all(failures);
}

/// The UML diagram families of milestone M5 (sequence, activity, state
/// machine, composite structure, communication, interaction overview):
/// one golden file per scene of `tests/fidelity/uml/`, which mirror public
/// baseline screenshots (docs/decisions/0006-uml-coverage.md).
#[test]
fn every_uml_scene() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fidelity/uml");
    let mut scenes: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("read tests/fidelity/uml")
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    scenes.sort();
    assert!(scenes.len() >= 6, "expected the six UML family scenes");
    let mut failures = Vec::new();
    for path in &scenes {
        let text = std::fs::read_to_string(path).expect("read scene");
        let scene = DiagramScene::from_json(&text).expect("scene parses");
        let stem = path.file_stem().expect("file stem").to_string_lossy();
        failures.push(check(&format!("scene-{stem}"), &svg(&scene)));
    }
    assert_all(failures);
}

/// A framed diagram's owner drawn as the frame (`SF=1`): the title tab with
/// the diagram kind and name, the regions with bracketed names below it,
/// and no export frame even when one is asked for.
#[test]
fn owner_frame() {
    let mut scene = DiagramScene {
        name: "Lifecycle".into(),
        kind: Some("stm".into()),
        ..DiagramScene::default()
    };
    scene.options.frame = true;
    let mut owner = ElementContent::new(ElementKind::State, "Lifecycle");
    owner.keyword = Some("stm".into());
    owner.frames_diagram = true;
    owner.regions = vec![
        oa_notation::Region {
            label: "Upper".into(),
            size: Some(80.0),
        },
        oa_notation::Region {
            label: "Lower".into(),
            size: None,
        },
    ];
    scene
        .elements
        .push(SceneElement::new("owner", 20.0, 20.0, owner).sized(300.0, 200.0));
    scene.elements.push(
        SceneElement::new(
            "idle",
            80.0,
            60.0,
            ElementContent::new(ElementKind::State, "Idle"),
        )
        .sized(90.0, 40.0),
    );
    let list = renderer()
        .render(&scene, Some(ProfileId::Standard))
        .expect("renders");
    assert_all(vec![check(
        "owner-frame",
        &to_svg(&list, &SvgOptions::default()),
    )]);
}

/// Activity nodes in Enterprise Architect's look: send and accept
/// pentagons, a Fork bar 6 px thick whatever its bounds, a Decision named
/// above, an Activity with its name at the top and a vertical lane.
#[test]
fn ea_activity_nodes() {
    let mut scene = DiagramScene {
        name: "Nodes".into(),
        kind: Some("act".into()),
        ..DiagramScene::default()
    };
    let named = |kind: ElementKind, name: &str| ElementContent::new(kind, name);
    let mut lane = named(ElementKind::Partition, "Lane");
    lane.vertical = true;
    for (id, x, y, w, h, content) in [
        (
            "send",
            20.0,
            20.0,
            100.0,
            40.0,
            named(ElementKind::SendSignal, "Sig"),
        ),
        (
            "accept",
            140.0,
            20.0,
            100.0,
            40.0,
            named(ElementKind::AcceptEvent, "Acc"),
        ),
        (
            "fork",
            20.0,
            90.0,
            100.0,
            10.0,
            named(ElementKind::ForkJoin, ""),
        ),
        (
            "decision",
            160.0,
            90.0,
            40.0,
            40.0,
            named(ElementKind::Decision, "ok?"),
        ),
        (
            "activity",
            20.0,
            150.0,
            120.0,
            70.0,
            named(ElementKind::Activity, "Act"),
        ),
        ("lane", 260.0, 20.0, 150.0, 200.0, lane),
    ] {
        scene
            .elements
            .push(SceneElement::new(id, x, y, content).sized(w, h));
    }
    let list = renderer()
        .render(&scene, Some(ProfileId::Standard))
        .expect("renders");
    assert_all(vec![check(
        "ea-activity-nodes",
        &to_svg(&list, &SvgOptions::default()),
    )]);
}
