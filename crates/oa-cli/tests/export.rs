//! End to end export of project diagrams: a project built through the
//! command layer is exported by the `open-architect` executable and compared
//! with a golden SVG; `--all`, `diagrams` and read-only behaviour are
//! checked on the same project. With `OA_SAMPLE_QEA_DIR` set, every diagram
//! of every sample `.qea` file there is exported too.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use oa_app::{
    AttributeSpec, Command as Cmd, ElementSpec, EndSpec, OperationSpec, ParameterSpec, Placement,
    Ref, Session,
};
use oa_model::{ConnectorType, DiagramType, ElementType};
use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_open-architect"))
        .args(args)
        .output()
        .expect("the open-architect executable runs")
}

fn ok(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

fn place(element: &str, x: i64, y: i64, width: i64, height: i64) -> Placement {
    Placement {
        element: Ref::parse(element),
        x: Some(x),
        y: Some(y),
        width: Some(width),
        height: Some(height),
        inside: None,
        operand: None,
        covers: Vec::new(),
    }
}

fn attribute(name: &str, type_name: &str, multiplicity: Option<&str>) -> AttributeSpec {
    AttributeSpec {
        name: name.into(),
        type_name: type_name.into(),
        multiplicity: multiplicity.map(Into::into),
        ..Default::default()
    }
}

fn operation(name: &str, ret: &str, params: &[(&str, &str)]) -> OperationSpec {
    OperationSpec {
        name: name.into(),
        return_type: Some(ret.into()),
        parameters: params
            .iter()
            .map(|(n, t)| ParameterSpec {
                name: (*n).into(),
                type_name: (*t).into(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

fn connector(
    connector_type: ConnectorType,
    source: &str,
    target: &str,
    name: &str,
    source_end: EndSpec,
    target_end: EndSpec,
) -> Cmd {
    Cmd::CreateConnector {
        connector_type,
        source: Ref::parse(source),
        target: Ref::parse(target),
        name: name.into(),
        stereotypes: Vec::new(),
        direction: None,
        source_end,
        target_end,
        guard: String::new(),
        notes: String::new(),
        local: None,
    }
}

fn end(role: &str, multiplicity: &str) -> EndSpec {
    EndSpec {
        role: Some(role.into()),
        multiplicity: Some(multiplicity.into()),
        ..Default::default()
    }
}

/// A shop model: three classes with features, an association with roles
/// and multiplicities, a generalization, a note linked to a class and a
/// package, all on one class diagram, plus a second diagram whose path
/// collides with the first after sanitising.
#[expect(clippy::too_many_lines, reason = "one fixture batch")]
fn shop(dir: &Path) -> PathBuf {
    let path = dir.join("shop.qea");
    let mut session = Session::create(&path).unwrap();
    let mut customer = ElementSpec::new(ElementType::Class, "Customer");
    customer.attributes = vec![
        attribute("name", "String", None),
        attribute("email", "String", Some("0..1")),
    ];
    customer.operations = vec![
        operation("placeOrder", "Order", &[("items", "int")]),
        operation("getName", "String", &[]),
    ];
    let mut order = ElementSpec::new(ElementType::Class, "Order");
    order.attributes = vec![AttributeSpec {
        default: "0.0".into(),
        ..attribute("total", "double", None)
    }];
    order.operations = vec![operation(
        "addLine",
        "void",
        &[("product", "String"), ("quantity", "int")],
    )];
    let mut note = ElementSpec::new(ElementType::Note, "");
    note.notes = "Orders are immutable once placed.".into();
    let element = |owner: &str, spec: ElementSpec, local: &str| Cmd::CreateElement {
        owner: Ref::parse(owner),
        spec,
        local: Some(local.into()),
    };
    let diagram = |name: &str, local: &str| Cmd::CreateDiagram {
        owner: Ref::parse("$shop"),
        diagram_type: DiagramType::Logical,
        name: name.into(),
        notes: String::new(),
        local: Some(local.into()),
    };
    session
        .execute_batch(
            "Build",
            &[
                Cmd::CreatePackage {
                    parent: Ref::parse("Model"),
                    name: "Shop".into(),
                    notes: String::new(),
                    local: Some("shop".into()),
                },
                Cmd::CreatePackage {
                    parent: Ref::parse("$shop"),
                    name: "Billing".into(),
                    notes: String::new(),
                    local: Some("billing".into()),
                },
                element("$shop", customer, "customer"),
                element("$shop", order, "order"),
                element(
                    "$shop",
                    ElementSpec::new(ElementType::Class, "VipCustomer"),
                    "vip",
                ),
                element(
                    "$billing",
                    ElementSpec::new(ElementType::Class, "Invoice"),
                    "invoice",
                ),
                element("$shop", note, "note"),
                connector(
                    ConnectorType::Association,
                    "$customer",
                    "$order",
                    "places",
                    end("buyer", "1"),
                    end("orders", "0..*"),
                ),
                connector(
                    ConnectorType::Generalization,
                    "$vip",
                    "$customer",
                    "",
                    EndSpec::default(),
                    EndSpec::default(),
                ),
                connector(
                    ConnectorType::NoteLink,
                    "$note",
                    "$order",
                    "",
                    EndSpec::default(),
                    EndSpec::default(),
                ),
                connector(
                    ConnectorType::Dependency,
                    "$order",
                    "$invoice",
                    "",
                    EndSpec::default(),
                    EndSpec::default(),
                ),
                diagram("Overview", "d"),
                diagram("Overview?", "d2"),
                Cmd::AddToDiagram {
                    diagram: Ref::parse("$d"),
                    elements: vec![
                        place("$customer", 40, 40, 190, 110),
                        place("$order", 400, 40, 230, 90),
                        place("$vip", 60, 240, 150, 60),
                        place("$note", 400, 220, 170, 60),
                        place("$billing", 680, 40, 120, 90),
                        place("$invoice", 680, 220, 110, 60),
                    ],
                },
                Cmd::AddToDiagram {
                    diagram: Ref::parse("$d2"),
                    elements: vec![place("$order", 20, 20, 230, 90)],
                },
            ],
        )
        .unwrap();
    path
}

/// The project export of a class diagram matches its golden SVG
/// (FR-VIS-125, FR-VIS-126, FR-VIS-144, FR-VIS-255). Run with
/// `UPDATE_GOLDEN=1` after an intended change and review the diff.
#[test]
fn class_diagram_matches_the_golden_svg() {
    let dir = tempfile::tempdir().unwrap();
    let project = shop(dir.path());
    let svg = dir.path().join("overview.svg");
    let report = ok(&run(&[
        "export",
        arg(&project),
        "--diagram",
        "Model/Shop/Overview",
        "--fonts",
        "bundled",
        "--frame",
        "-o",
        arg(&svg),
    ]));
    assert!(report.contains("Model/Shop/Overview ->"), "{report}");
    assert!(!report.contains("note:"), "nothing approximated: {report}");
    // OA_REVIEW_DIR keeps a PNG of the diagram for looking at it.
    if let Some(review) = std::env::var_os("OA_REVIEW_DIR") {
        let png = Path::new(&review).join("project-class-diagram.png");
        ok(&run(&[
            "export",
            arg(&project),
            "--diagram",
            "Model/Shop/Overview",
            "--fonts",
            "bundled",
            "--frame",
            "-o",
            arg(&png),
        ]));
    }
    let actual = std::fs::read_to_string(&svg).unwrap();
    for text in [
        "Customer",
        "name: String",
        "email: String [0..1]",
        "placeOrder(int): Order",
        "addLine(String, int): void",
        "total: double = 0.0",
        "+buyer",
        "0..*",
        "places",
        "immutable",
        "(from Billing)",
        ">class Overview<",
    ] {
        assert!(actual.contains(text), "missing {text}");
    }
    let golden = golden_dir().join("project-class-diagram.svg");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&golden, &actual).unwrap();
    } else {
        let expected = std::fs::read_to_string(&golden)
            .expect("golden file present; run with UPDATE_GOLDEN=1");
        assert!(
            actual == expected,
            "project export differs from {}; rerun with UPDATE_GOLDEN=1 and review the diff",
            golden.display()
        );
    }
}

/// `--background` replaces the paper colour of the export, which the
/// Enterprise Architect reference harness uses to tell content from paper.
#[test]
fn the_paper_colour_can_be_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let project = shop(dir.path());
    let svg = dir.path().join("overview.svg");
    let export = |extra: &[&str]| {
        let mut args = vec![
            "export",
            arg(&project),
            "--diagram",
            "Model/Shop/Overview",
            "--fonts",
            "bundled",
            "-o",
            arg(&svg),
        ];
        args.extend_from_slice(extra);
        ok(&run(&args));
        std::fs::read_to_string(&svg).unwrap()
    };
    let paper = |svg: &str| {
        svg.lines()
            .find(|l| l.trim_start().starts_with("<rect width="))
            .unwrap()
            .to_owned()
    };
    assert!(paper(&export(&[])).contains("fill=\"#FFFFFF\""));
    assert!(paper(&export(&["--background", "#000000"])).contains("fill=\"#000000\""));
    assert!(
        !run(&[
            "export",
            arg(&project),
            "--diagram",
            "Model/Shop/Overview",
            "--background",
            "black",
            "-o",
            arg(&svg)
        ])
        .status
        .success()
    );
}

/// `--all` writes one file per diagram with sanitised, unique names,
/// `diagrams` lists them, a GUID selects a diagram, and the project file is
/// never written (NFR-024).
#[test]
fn all_diagrams_export_and_the_project_stays_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let project = shop(dir.path());
    let before = std::fs::read(&project).unwrap();

    let listed: Value =
        serde_json::from_str(&ok(&run(&["diagrams", arg(&project), "--json"]))).unwrap();
    let paths: Vec<&str> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["Model/Shop/Overview", "Model/Shop/Overview?"]);
    let text = ok(&run(&["diagrams", arg(&project)]));
    assert!(text.contains("Model/Shop/Overview [Logical]"), "{text}");

    let out = dir.path().join("out");
    ok(&run(&[
        "export",
        arg(&project),
        "--all",
        "--out-dir",
        arg(&out),
        "--format",
        "png",
        "--fonts",
        "bundled",
    ]));
    let mut names: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["Model__Shop__Overview.png", "Model__Shop__Overview_.png"]
    );
    for name in &names {
        let png = std::fs::read(out.join(name)).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }

    let guid = listed[0]["guid"].as_str().unwrap();
    let by_guid = dir.path().join("by-guid.svg");
    ok(&run(&[
        "export",
        arg(&project),
        "--diagram",
        guid,
        "--fonts",
        "bundled",
        "-o",
        arg(&by_guid),
    ]));
    assert!(std::fs::metadata(&by_guid).unwrap().len() > 0);

    let missing = run(&[
        "export",
        arg(&project),
        "--diagram",
        "Model/Shop/Nope",
        "-o",
        arg(&by_guid),
    ]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Nope"));
    assert_eq!(std::fs::read(&project).unwrap(), before);
}

/// Colliding sanitised names get numbered: two diagrams whose paths only
/// differ in characters a file name cannot hold.
#[test]
fn colliding_names_are_numbered() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("twins.qea");
    let mut session = Session::create(&path).unwrap();
    let diagram = |name: &str| Cmd::CreateDiagram {
        owner: Ref::parse("Model"),
        diagram_type: DiagramType::Logical,
        name: name.into(),
        notes: String::new(),
        local: None,
    };
    session
        .execute_batch("Build", &[diagram("A:B"), diagram("A?B"), diagram("a_b")])
        .unwrap();
    drop(session);
    let out = dir.path().join("out");
    ok(&run(&[
        "export",
        arg(&path),
        "--all",
        "--out-dir",
        arg(&out),
        "--fonts",
        "bundled",
    ]));
    let mut names: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["Model__A_B-2.svg", "Model__A_B.svg", "Model__a_b-3.svg"]
    );
}

/// Every diagram of every sample project renders without failing. Skipped
/// unless `OA_SAMPLE_QEA_DIR` names a directory of `.qea` files; the files
/// themselves stay outside the repository.
#[test]
fn sample_projects_export_every_diagram() {
    let Some(dir) = std::env::var_os("OA_SAMPLE_QEA_DIR") else {
        eprintln!("OA_SAMPLE_QEA_DIR is not set; skipping the sample export");
        return;
    };
    let samples: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("qea")))
        .collect();
    assert!(!samples.is_empty(), "no .qea files in {dir:?}");
    let out = tempfile::tempdir().unwrap();
    for sample in &samples {
        let before = std::fs::read(sample).unwrap();
        let target = out.path().join(sample.file_stem().unwrap());
        let report = ok(&run(&[
            "export",
            arg(sample),
            "--all",
            "--out-dir",
            arg(&target),
            "--format",
            "png",
            "--scale",
            "1",
            "--fonts",
            "bundled",
        ]));
        eprintln!("{}:\n{report}", sample.display());
        assert_eq!(std::fs::read(sample).unwrap(), before, "{sample:?} changed");
    }
}
