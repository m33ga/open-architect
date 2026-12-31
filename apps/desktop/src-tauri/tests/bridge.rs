//! The desktop bridge without a window: a project session on its worker
//! thread, edits through `EditOp`, change notifications, rendering with
//! geometry and hit testing, exactly as the Tauri commands use them.

#![allow(
    clippy::unwrap_used,
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "test helpers fail the test on any error; one scenario reads as one story"
)]

use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use oa_geom::Point;
use open_architect_desktop::canvas::{CanvasHit, ConnectorEndName, Handle, View};
use open_architect_desktop::edit::{self, EditOp, ObjectBounds, PlaceOn};
use open_architect_desktop::project::{self, BridgeErrorKind, ProjectChanged, SessionActor};
use open_architect_desktop::{DiagramService, FontSelection, ViewCache};

struct Fixture {
    actor: SessionActor,
    views: Arc<ViewCache>,
    events: mpsc::Receiver<ProjectChanged>,
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Model.qea");
    let actor = SessionActor::spawn();
    let (tx, events) = mpsc::channel();
    let tx = Mutex::new(tx);
    let notify: project::Notify = Arc::new(move |e| {
        tx.lock().unwrap().send(e).unwrap();
    });
    let p = path.clone();
    actor
        .call(move |ws| project::open(ws, &p, true, false, notify))
        .unwrap()
        .unwrap();
    Fixture {
        actor,
        views: Arc::new(ViewCache::default()),
        events,
        _dir: dir,
        path,
    }
}

impl Fixture {
    fn edit(&self, op: EditOp) -> edit::EditResult {
        let views = Arc::clone(&self.views);
        let result = self
            .actor
            .call(move |ws| edit::run(ws, &views, &op))
            .unwrap()
            .unwrap();
        // The worker answers a job before it sends that job's notification.
        // An empty job returns only after the notification is out, so the
        // events a test reads next are complete.
        self.actor.call(|_| ()).unwrap();
        result
    }

    fn root(&self) -> String {
        self.actor
            .call(|ws| {
                ws.project()
                    .unwrap()
                    .session
                    .query()
                    .browser_children(None)
                    .unwrap()[0]
                    .guid
                    .to_string()
            })
            .unwrap()
    }

    /// Renders a project diagram the way `render_diagram` does and stores
    /// its view.
    fn render(&self, service: &DiagramService, diagram: &str) {
        let d = diagram.to_owned();
        let (projection, index, revision) = self
            .actor
            .call(move |ws| {
                let revision = ws.revision();
                let q = ws.project().unwrap().session.query();
                let r = oa_app::Ref::parse(&d);
                let projection = q.diagram_scene(&r).unwrap();
                let index = q.diagram_index(&r, &projection).unwrap();
                (projection, index, revision)
            })
            .unwrap();
        let (list, layout) = service
            .renderer()
            .render_with_layout(&projection.scene, None)
            .unwrap();
        self.views.store(
            diagram,
            View {
                revision,
                layout,
                index,
                projection,
                sent: Arc::new(open_architect_desktop::DisplayList::from(&list)),
                profile: None,
            },
        );
    }
}

/// FR-UI-001, FR-DGM-001, FR-DGM-248, FR-DGM-488, FR-DGM-047: a new
/// project gets a package, a class diagram, two classes and an
/// association; every step is one undoable change with a notification.
#[test]
fn builds_a_class_diagram_through_edits() {
    let f = fixture();
    let service = DiagramService::new(FontSelection::Bundled);
    let package = f.edit(EditOp::CreatePackage {
        parent: f.root(),
        name: "Shop".into(),
    });
    assert_eq!(package.step, "Create package Shop");
    let package = package.created[0].guid.clone();
    let diagram = f.edit(EditOp::CreateDiagram {
        owner: package.clone(),
        diagram_type: "Logical".into(),
        name: "Orders".into(),
    });
    let diagram = diagram.created[0].guid.clone();
    let place = |x, y| {
        Some(PlaceOn {
            diagram: diagram.clone(),
            x,
            y,
            width: None,
            height: None,
        })
    };
    let a = f.edit(EditOp::CreateElement {
        owner: package.clone(),
        element_type: "Class".into(),
        subtype: None,
        stereotype: None,
        name: None,
        place: place(40, 40),
    });
    assert_eq!(a.created[0].name, "Class1");
    let b = f.edit(EditOp::CreateElement {
        owner: package.clone(),
        element_type: "Class".into(),
        subtype: None,
        stereotype: None,
        name: None,
        place: place(300, 40),
    });
    assert_eq!(b.created[0].name, "Class2");
    let (a, b) = (a.created[0].guid.clone(), b.created[0].guid.clone());
    let link = f.edit(EditOp::CreateConnector {
        connector_type: "Association".into(),
        stereotype: None,
        aggregation: None,
        directed: false,
        source: a.clone(),
        target: b.clone(),
        diagram: Some(diagram.clone()),
        waypoints: Vec::new(),
        at_y: None,
    });
    let connector = link.created[0].guid.clone();
    let events: Vec<ProjectChanged> = f.events.try_iter().collect();
    assert_eq!(events.len(), 5);
    assert!(events.iter().all(|e| e.origin == "execute"));
    assert_eq!(events[4].history.undo[0], "Create Association");

    f.render(&service, &diagram);
    // FR-DGM-325: the classes and the line are hit where they are drawn.
    let hit = f
        .views
        .with(&diagram, |v| v.hit(Point::new(60.0, 60.0), 1.0, &[]))
        .unwrap();
    assert_eq!(
        hit,
        Some(CanvasHit::Element {
            element: a.clone(),
            package: None
        })
    );
    let line = f
        .views
        .with(&diagram, |v| {
            v.selection(std::slice::from_ref(&connector), 1.0)
        })
        .unwrap();
    assert_eq!(line.connectors.len(), 1);
    let ends = &line.connectors[0].points;
    let middle = Point::new(
        f64::midpoint(ends[0][0], ends[ends.len() - 1][0]),
        f64::midpoint(ends[0][1], ends[ends.len() - 1][1]),
    );
    assert!(matches!(
        f.views.with(&diagram, |v| v.hit(middle, 1.0, &[])).unwrap(),
        Some(CanvasHit::Connector { .. })
    ));
    // A selected element offers its handles.
    let selection = f
        .views
        .with(&diagram, |v| v.selection(std::slice::from_ref(&a), 1.0))
        .unwrap();
    let corner = selection.elements[0].handles[4].rect;
    let at = Point::new(corner.x + 4.0, corner.y + 4.0);
    assert_eq!(
        f.views
            .with(&diagram, |v| v.hit(at, 1.0, std::slice::from_ref(&a)))
            .unwrap(),
        Some(CanvasHit::Handle {
            element: a.clone(),
            handle: Handle::BottomRight
        })
    );

    // FR-DGM-347: a move is one step; undo and redo restore it.
    let moved = f.edit(EditOp::MoveObjects {
        diagram: diagram.clone(),
        objects: vec![ObjectBounds {
            element: a.clone(),
            x: 40,
            y: 200,
            w: 120,
            h: 80,
        }],
        name: "Move Class1".into(),
    });
    assert_eq!(moved.step, "Move Class1");
    let rect = |f: &Fixture| {
        let d = diagram.clone();
        let a = a.clone();
        f.actor
            .call(move |ws| {
                let q = ws.project().unwrap().session.query();
                let o = q
                    .diagram(&oa_app::Ref::parse(&d))
                    .unwrap()
                    .objects
                    .into_iter()
                    .find(|o| o.element.guid.to_string() == a)
                    .unwrap();
                (o.x, o.y, o.width, o.height)
            })
            .unwrap()
    };
    assert_eq!(rect(&f), (40, 200, 120, 80));
    assert_eq!(
        f.actor
            .call(|ws| project::undo_redo(ws, false))
            .unwrap()
            .unwrap(),
        Some("Move Class1".into())
    );
    assert_eq!(rect(&f), (40, 40, 90, 70));
    f.actor
        .call(|ws| project::undo_redo(ws, true))
        .unwrap()
        .unwrap();
    assert_eq!(rect(&f), (40, 200, 120, 80));

    // FR-DGM-539: the drawn target end moves to another element.
    let c = f.edit(EditOp::CreateElement {
        owner: package,
        element_type: "Class".into(),
        subtype: None,
        stereotype: None,
        name: Some("Third".into()),
        place: place(300, 300),
    });
    let c = c.created[0].guid.clone();
    f.render(&service, &diagram);
    f.edit(EditOp::Reattach {
        diagram: diagram.clone(),
        connector: connector.clone(),
        end: ConnectorEndName::Target,
        element: c.clone(),
    });
    let target = f
        .actor
        .call(move |ws| {
            let q = ws.project().unwrap().session.query();
            q.connector(&oa_app::Ref::parse(&connector))
                .unwrap()
                .target
                .element
                .guid
                .to_string()
        })
        .unwrap();
    assert_eq!(target, c);
    assert!(f.path.exists());
}

/// FR-UML-356: an illegal connection is refused with the rule, and the
/// model is unchanged.
#[test]
fn illegal_connections_are_refused_with_a_reason() {
    let f = fixture();
    let root = f.root();
    let actor_guid = f.edit(EditOp::CreateElement {
        owner: root.clone(),
        element_type: "Actor".into(),
        subtype: None,
        stereotype: None,
        name: None,
        place: None,
    });
    let class = f.edit(EditOp::CreateElement {
        owner: root,
        element_type: "Class".into(),
        subtype: None,
        stereotype: None,
        name: None,
        place: None,
    });
    let (a, c) = (
        actor_guid.created[0].guid.clone(),
        class.created[0].guid.clone(),
    );
    let views = Arc::clone(&f.views);
    let error = f
        .actor
        .call(move |ws| {
            edit::run(
                ws,
                &views,
                &EditOp::CreateConnector {
                    connector_type: "UseCase".into(),
                    stereotype: Some("include".into()),
                    aggregation: None,
                    directed: false,
                    source: a,
                    target: c,
                    diagram: None,
                    waypoints: Vec::new(),
                    at_y: None,
                },
            )
        })
        .unwrap()
        .unwrap_err();
    assert_eq!(error.kind, BridgeErrorKind::Invalid);
    assert!(error.message.contains("UseCase"), "{}", error.message);
    assert!(error.message.ends_with('.'), "{}", error.message);
}

/// A read-only project refuses edits with a message that says what to do.
#[test]
fn read_only_projects_refuse_edits() {
    let f = fixture();
    let path = f.path.clone();
    let notify: project::Notify = Arc::new(|_| {});
    f.actor
        .call(move |ws| project::open(ws, &path, false, true, notify))
        .unwrap()
        .unwrap();
    let views = Arc::clone(&f.views);
    let root = f.root();
    let error = f
        .actor
        .call(move |ws| {
            edit::run(
                ws,
                &views,
                &EditOp::CreatePackage {
                    parent: root,
                    name: "X".into(),
                },
            )
        })
        .unwrap()
        .unwrap_err();
    assert_eq!(error.kind, BridgeErrorKind::ReadOnly);
    assert!(error.message.contains("read only"), "{}", error.message);
}

/// FR-UI-002: a file that is not a project is refused before opening.
#[test]
fn opening_a_non_project_file_is_refused() {
    let f = fixture();
    let notify: project::Notify = Arc::new(|_| {});
    let error = f
        .actor
        .call(move |ws| {
            project::open(
                ws,
                std::path::Path::new("C:/missing/notes.txt"),
                false,
                false,
                notify,
            )
        })
        .unwrap()
        .unwrap_err();
    assert_eq!(error.kind, BridgeErrorKind::OpenFailed);
    assert!(error.message.contains(".qea"), "{}", error.message);
    // The open project stays open.
    assert!(f.actor.call(|ws| ws.is_open()).unwrap());
}
