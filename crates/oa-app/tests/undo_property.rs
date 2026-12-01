//! NFR-022 and NFR-023: random command sequences, then undo of everything,
//! restore the exact stored model, and every intermediate model passes the
//! integrity check.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::collections::BTreeMap;
use std::path::Path;

use proptest::prelude::*;
use rusqlite::Connection;
use rusqlite::types::Value;

use oa_app::{
    AttributeSpec, Command, ElementPatch, ElementSpec, EndSpec, OperationSpec, ParameterSpec,
    Placement, Ref, Session,
};
use oa_model::{ConnectorType, DiagramType, ElementType, Guid};

/// Every row of every table, including `sqlite_sequence`.
fn dump(path: &Path) -> BTreeMap<String, Vec<Vec<Value>>> {
    let conn =
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    tables
        .into_iter()
        .map(|t| {
            let mut stmt = conn
                .prepare(&format!("SELECT rowid, * FROM \"{t}\" ORDER BY rowid"))
                .unwrap();
            let width = stmt.column_count();
            let rows = stmt
                .query_map([], |r| (0..width).map(|i| r.get::<_, Value>(i)).collect())
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (t, rows)
        })
        .collect()
}

/// A random operation; indices pick among the items known so far.
#[derive(Debug, Clone)]
enum Op {
    Package(usize),
    Element(usize, u8),
    Nested(usize, u8),
    Attribute(usize),
    Operation(usize),
    Connector(usize, usize, u8),
    Diagram(usize),
    Place(usize, usize),
    Tag(usize, u8),
    Stereotype(usize),
    Rename(usize, u8),
    MoveElement(usize, usize),
    MovePackage(usize, usize),
    Reorder(usize, i64),
    ReverseConnector(usize),
    DeleteElement(usize),
    DeleteConnector(usize),
    DeletePackage(usize),
    DeleteDiagram(usize),
    Undo,
    Redo,
}

fn op() -> impl Strategy<Value = Op> {
    let i = || 0usize..64;
    prop_oneof![
        i().prop_map(Op::Package),
        (i(), any::<u8>()).prop_map(|(a, b)| Op::Element(a, b)),
        (i(), any::<u8>()).prop_map(|(a, b)| Op::Nested(a, b)),
        i().prop_map(Op::Attribute),
        i().prop_map(Op::Operation),
        (i(), i(), any::<u8>()).prop_map(|(a, b, c)| Op::Connector(a, b, c)),
        i().prop_map(Op::Diagram),
        (i(), i()).prop_map(|(a, b)| Op::Place(a, b)),
        (i(), any::<u8>()).prop_map(|(a, b)| Op::Tag(a, b)),
        i().prop_map(Op::Stereotype),
        (i(), any::<u8>()).prop_map(|(a, b)| Op::Rename(a, b)),
        (i(), i()).prop_map(|(a, b)| Op::MoveElement(a, b)),
        (i(), i()).prop_map(|(a, b)| Op::MovePackage(a, b)),
        (i(), -1i64..6).prop_map(|(a, b)| Op::Reorder(a, b)),
        i().prop_map(Op::ReverseConnector),
        i().prop_map(Op::DeleteElement),
        i().prop_map(Op::DeleteConnector),
        i().prop_map(Op::DeletePackage),
        i().prop_map(Op::DeleteDiagram),
        Just(Op::Undo),
        Just(Op::Redo),
    ]
}

#[derive(Default)]
struct Known {
    packages: Vec<Guid>,
    elements: Vec<Guid>,
    connectors: Vec<Guid>,
    diagrams: Vec<Guid>,
}

fn pick(list: &[Guid], i: usize) -> Option<Ref> {
    (!list.is_empty()).then(|| Ref::Guid(list[i % list.len()].clone()))
}

const TYPES: [ElementType; 5] = [
    ElementType::Class,
    ElementType::Interface,
    ElementType::UseCase,
    ElementType::Actor,
    ElementType::Note,
];

const CONNECTORS: [ConnectorType; 5] = [
    ConnectorType::Association,
    ConnectorType::Dependency,
    ConnectorType::Generalization,
    ConnectorType::Aggregation,
    ConnectorType::Realisation,
];

#[expect(clippy::too_many_lines, reason = "one arm per random operation")]
fn command(op: &Op, k: &Known) -> Option<Command> {
    let package = |i| pick(&k.packages, i).unwrap_or_else(|| Ref::parse("Model"));
    Some(match op {
        Op::Package(i) => Command::CreatePackage {
            parent: package(*i),
            name: format!("P{i}"),
            notes: String::new(),
            local: None,
        },
        Op::Element(i, t) => Command::CreateElement {
            owner: package(*i),
            spec: ElementSpec::new(
                TYPES[usize::from(*t) % TYPES.len()].clone(),
                format!("E{t}"),
            ),
            local: None,
        },
        Op::Nested(i, t) => Command::CreateElement {
            owner: pick(&k.elements, *i)?,
            spec: ElementSpec::new(ElementType::Class, format!("N{t}")),
            local: None,
        },
        Op::Attribute(i) => Command::AddAttribute {
            owner: pick(&k.elements, *i)?,
            spec: AttributeSpec {
                name: format!("a{i}"),
                ..Default::default()
            },
            position: Some(0),
        },
        Op::Operation(i) => Command::AddOperation {
            owner: pick(&k.elements, *i)?,
            spec: OperationSpec {
                name: format!("op{i}"),
                parameters: vec![ParameterSpec {
                    name: "x".into(),
                    type_name: "int".into(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            position: None,
        },
        Op::Connector(a, b, t) => Command::CreateConnector {
            connector_type: CONNECTORS[usize::from(*t) % CONNECTORS.len()].clone(),
            source: pick(&k.elements, *a)?,
            target: pick(&k.elements, *b)?,
            name: String::new(),
            stereotypes: Vec::new(),
            direction: None,
            source_end: EndSpec::default(),
            target_end: EndSpec {
                multiplicity: Some("0..*".into()),
                ..Default::default()
            },
            guard: String::new(),
            notes: String::new(),
            local: None,
        },
        Op::Diagram(i) => Command::CreateDiagram {
            owner: package(*i),
            diagram_type: DiagramType::Logical,
            name: format!("D{i}"),
            notes: String::new(),
            local: None,
        },
        Op::Place(d, e) => Command::AddToDiagram {
            diagram: pick(&k.diagrams, *d)?,
            elements: vec![Placement {
                element: pick(&k.elements, *e)?,
                x: None,
                y: None,
                width: None,
                height: None,
                inside: None,
                operand: None,
                covers: Vec::new(),
            }],
        },
        Op::Tag(i, v) => Command::SetTaggedValue {
            owner: pick(&k.elements, *i)?,
            end: None,
            name: "t".into(),
            value: if *v > 200 {
                "x".repeat(300)
            } else {
                v.to_string()
            },
        },
        Op::Stereotype(i) => Command::ApplyStereotype {
            owner: pick(&k.elements, *i)?,
            end: None,
            stereotype: "Profile::thing".into(),
        },
        Op::Rename(i, v) => Command::UpdateElement {
            element: pick(&k.elements, *i)?,
            patch: ElementPatch {
                name: Some(format!("R{v}")),
                notes: Some(format!("notes {v}")),
                ..Default::default()
            },
        },
        Op::MoveElement(e, o) => Command::MoveElement {
            element: pick(&k.elements, *e)?,
            owner: if o % 2 == 0 {
                package(*o)
            } else {
                pick(&k.elements, *o)?
            },
        },
        Op::MovePackage(p, q) => Command::MovePackage {
            package: pick(&k.packages, *p)?,
            parent: package(*q),
        },
        Op::Reorder(e, position) => Command::ReorderElement {
            element: pick(&k.elements, *e)?,
            position: *position,
        },
        Op::ReverseConnector(i) => Command::ReverseConnector {
            connector: pick(&k.connectors, *i)?,
        },
        Op::DeleteElement(i) => Command::DeleteElement {
            element: pick(&k.elements, *i)?,
        },
        Op::DeleteConnector(i) => Command::DeleteConnector {
            connector: pick(&k.connectors, *i)?,
        },
        Op::DeletePackage(i) => Command::DeletePackage {
            package: pick(&k.packages, *i)?,
        },
        Op::DeleteDiagram(i) => Command::DeleteDiagram {
            diagram: pick(&k.diagrams, *i)?,
        },
        Op::Undo | Op::Redo => return None,
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    /// NFR-022, NFR-023.
    #[test]
    fn nfr_022_random_commands_then_undo_all_restore_the_model(ops in proptest::collection::vec(op(), 1..40)) {
        let dir = tempfile::tempdir().unwrap();
        // A shared (.qeax) file lets the test read it while the session is open.
        let path = dir.path().join("model.qeax");
        let mut session = Session::create(&path).unwrap();
        let start = dump(&path);
        let mut known = Known::default();
        let mut applied = 0;
        for op in &ops {
            match op {
                Op::Undo => { session.undo().unwrap(); }
                Op::Redo => { session.redo().unwrap(); }
                other => {
                    let Some(command) = command(other, &known) else { continue };
                    if let Ok(outcome) = session.execute(&command) {
                        applied += 1;
                        for item in outcome.created {
                            match item.kind.as_str() {
                                "package" => known.packages.push(item.guid),
                                "element" => known.elements.push(item.guid),
                                "connector" => known.connectors.push(item.guid),
                                "diagram" => known.diagrams.push(item.guid),
                                _ => {}
                            }
                        }
                    }
                }
            }
            let report = session.check_integrity().unwrap();
            prop_assert!(report.is_clean(), "after {:?}: {}", op, report.to_log());
        }
        // Random undo operations may leave steps to redo; the newest state
        // is the one with all of them applied.
        while session.redo().unwrap().is_some() {}
        prop_assert!(session.check_integrity().unwrap().is_clean());
        let end = dump(&path);
        let mut undone = 0;
        while session.undo().unwrap().is_some() {
            undone += 1;
        }
        prop_assert!(undone <= applied);
        prop_assert_eq!(dump(&path), start, "undo of everything restores every row");
        prop_assert!(session.check_integrity().unwrap().is_clean());
        while session.redo().unwrap().is_some() {}
        prop_assert_eq!(dump(&path), end, "redo of everything restores the end state");
    }
}
