//! End to end tests of the `open-architect` executable.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use oa_app::{AttributeSpec, Command as Cmd, ElementSpec, EndSpec, Placement, Ref, Session};
use oa_model::{ConnectorType, DiagramType, ElementType};
use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_open-architect"))
        .args(args)
        .output()
        .expect("the open-architect executable runs")
}

fn scenes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fidelity/scenes")
}

fn out_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-export");
    std::fs::create_dir_all(&dir).expect("create the output directory");
    dir
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn json(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// A project with a package, two classes, an association and a diagram.
fn sample(dir: &Path) -> PathBuf {
    let path = dir.join("shop.qea");
    let mut session = Session::create(&path).unwrap();
    let mut order = ElementSpec::new(ElementType::Class, "Order");
    order.attributes.push(AttributeSpec {
        name: "total".into(),
        type_name: "double".into(),
        ..Default::default()
    });
    order.notes = "A customer order".into();
    session
        .execute_batch(
            "Build",
            &[
                Cmd::CreatePackage {
                    parent: Ref::parse("Model"),
                    name: "Sales".into(),
                    notes: String::new(),
                    local: Some("sales".into()),
                },
                Cmd::CreateElement {
                    owner: Ref::parse("$sales"),
                    spec: order,
                    local: Some("order".into()),
                },
                Cmd::CreateElement {
                    owner: Ref::parse("$sales"),
                    spec: ElementSpec::new(ElementType::Class, "Customer"),
                    local: Some("customer".into()),
                },
                Cmd::CreateConnector {
                    connector_type: ConnectorType::Association,
                    source: Ref::parse("$order"),
                    target: Ref::parse("$customer"),
                    name: "placed by".into(),
                    stereotypes: Vec::new(),
                    direction: None,
                    source_end: EndSpec::default(),
                    target_end: EndSpec {
                        multiplicity: Some("1".into()),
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
                        Placement {
                            element: Ref::parse("$order"),
                            x: Some(100),
                            y: Some(100),
                            width: None,
                            height: None,
                            inside: None,
                            operand: None,
                            covers: Vec::new(),
                        },
                        Placement {
                            element: Ref::parse("$customer"),
                            x: None,
                            y: None,
                            width: None,
                            height: None,
                            inside: None,
                            operand: None,
                            covers: Vec::new(),
                        },
                    ],
                },
            ],
        )
        .unwrap();
    path
}

#[test]
fn version_flag_prints_the_version() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        stdout(&output).trim(),
        format!("open-architect {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn incomplete_invocations_fail_with_a_clear_message() {
    // The MCP server without a client on stdin stops with an error and
    // writes nothing to stdout.
    let output = run(&["mcp"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, Vec::<u8>::new());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("error: the MCP connection"), "{stderr}");
    // Export without a project or scene says what it needs.
    let output = run(&["export"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("project file"), "{stderr}");
    assert!(stderr.contains("--scene"), "{stderr}");
}

#[test]
fn no_arguments_prints_help_and_fails() {
    let output = run(&[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Usage: open-architect"), "{stderr}");
}

/// Every showcase scene exports to SVG, PNG and a display list, and the
/// bundled-font export is byte identical across two runs.
#[test]
fn showcase_scenes_export_in_every_format() {
    let scenes: Vec<PathBuf> = std::fs::read_dir(scenes_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    assert!(scenes.len() >= 6, "expected at least six showcase scenes");
    let out = out_dir();
    for scene in &scenes {
        let stem = scene.file_stem().unwrap().to_string_lossy().into_owned();
        for ext in ["svg", "png", "json"] {
            let target = out.join(format!("{stem}.{ext}"));
            let output = run(&[
                "export",
                "--scene",
                scene.to_str().unwrap(),
                "--fonts",
                "bundled",
                "--scale",
                "1",
                "-o",
                target.to_str().unwrap(),
            ]);
            assert!(
                output.status.success(),
                "{stem}.{ext}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(std::fs::metadata(&target).unwrap().len() > 0);
        }
        let png = std::fs::read(out.join(format!("{stem}.png"))).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }
    // Determinism through the command line.
    let first = std::fs::read(out.join("domain-model.svg")).unwrap();
    let again = out.join("domain-model-again.svg");
    let scene = scenes_dir().join("domain-model.json");
    let output = run(&[
        "export",
        "--scene",
        scene.to_str().unwrap(),
        "--fonts",
        "bundled",
        "-o",
        again.to_str().unwrap(),
    ]);
    assert!(output.status.success());
    assert_eq!(first, std::fs::read(again).unwrap());
}

#[test]
fn export_reports_bad_input() {
    let out = out_dir();
    let scene = scenes_dir().join("domain-model.json");
    let output = run(&[
        "export",
        "--scene",
        scene.to_str().unwrap(),
        "--profile",
        "VP-Z",
        "-o",
        out.join("x.svg").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("VP-Z"));
    let output = run(&[
        "export",
        "--scene",
        "does-not-exist.json",
        "-o",
        out.join("x.svg").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("does-not-exist.json"));
    let output = run(&[
        "export",
        "--scene",
        scene.to_str().unwrap(),
        "-o",
        out.join("x.bmp").to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--format"));
}

/// FR-REPO-001: `new` creates a project that `info` then reads.
#[test]
fn fr_repo_001_new_creates_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fresh.qea");
    let output = run(&["new", arg(&path)]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("with root Model"));
    assert!(path.is_file());
    let again = run(&["new", arg(&path), "--json"]);
    assert_eq!(
        again.status.code(),
        Some(1),
        "an existing file is not overwritten"
    );
    assert!(String::from_utf8_lossy(&again.stderr).contains("already exists"));

    let other = dir.path().join("other.qea");
    let created = json(&run(&["new", arg(&other), "--json"]));
    assert_eq!(created["name"], "Model");
    assert_eq!(created["stats"]["schema_version"], "1558");
}

/// FR-MCP-020: `info` reports the counts.
#[test]
fn fr_mcp_020_info_reports_counts() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let info = json(&run(&["info", arg(&path), "--json"]));
    assert_eq!(info["stats"]["elements"], 2);
    assert_eq!(info["stats"]["packages"], 2);
    assert_eq!(info["stats"]["connectors"], 1);
    assert_eq!(info["stats"]["diagrams"], 1);
    assert_eq!(info["read_only"], true);
    assert_eq!(info["format"], "qea");
    let text = stdout(&run(&["info", arg(&path)]));
    assert!(text.contains("elements: 2"), "{text}");
}

/// FR-MCP-022: `tree` prints the package tree to a depth.
#[test]
fn fr_mcp_022_tree_prints_the_package_tree() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let tree = json(&run(&["tree", arg(&path), "--json"]));
    let sales = &tree[0]["children"][0];
    assert_eq!(sales["name"], "Sales");
    let names: Vec<&str> = sales["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Overview", "Order", "Customer"]);
    let shallow = json(&run(&["tree", arg(&path), "--depth", "1", "--json"]));
    assert!(shallow[0]["children"][0].get("children").is_none());
    assert_eq!(shallow[0]["children"][0]["child_count"], 3);
    let text = stdout(&run(&["tree", arg(&path), "--from", "Model/Sales"]));
    assert!(text.starts_with("Sales [Package]"), "{text}");
    assert!(text.contains("  Order [Class]"), "{text}");
}

/// FR-MCP-023 to FR-MCP-025: `show` resolves paths and GUIDs.
#[test]
fn fr_mcp_023_show_prints_items() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let order = json(&run(&["show", arg(&path), "Model/Sales/Order", "--json"]));
    assert_eq!(order["kind"], "element");
    assert_eq!(order["type"], "Class");
    assert_eq!(order["notes"], "A customer order");
    assert_eq!(order["attributes"][0]["name"], "total");
    assert_eq!(order["connectors"][0]["other"]["name"], "Customer");

    let guid = order["guid"].as_str().unwrap().to_owned();
    let by_guid = json(&run(&["show", arg(&path), &guid, "--json"]));
    assert_eq!(by_guid["name"], "Order");
    let lower = json(&run(&["show", arg(&path), &guid.to_lowercase(), "--json"]));
    assert_eq!(
        lower["name"], "Order",
        "GUIDs match in any case (FR-REPO-145)"
    );

    let connector = order["connectors"][0]["guid"].as_str().unwrap().to_owned();
    let c = json(&run(&["show", arg(&path), &connector, "--json"]));
    assert_eq!(c["kind"], "connector");
    assert_eq!(c["target"]["multiplicity"], "1");

    let d = json(&run(&[
        "show",
        arg(&path),
        "Model/Sales/Overview",
        "--json",
    ]));
    assert_eq!(d["kind"], "diagram");
    assert_eq!(d["objects"].as_array().unwrap().len(), 2);
    assert_eq!(d["links"].as_array().unwrap().len(), 1);

    let text = stdout(&run(&["show", arg(&path), "Model/Sales/Order"]));
    assert!(text.contains("attribute total : double"), "{text}");
    let missing = run(&["show", arg(&path), "Model/Nope"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Nope"));
}

/// FR-REPO-105 to FR-REPO-109: `check` reports, `check --recover` fixes.
#[test]
fn fr_repo_106_check_reports_and_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let clean = run(&["check", arg(&path)]);
    assert!(clean.status.success());
    assert!(stdout(&clean).contains("0 finding(s)"));

    rusqlite::Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO t_attribute (Object_ID, Name) VALUES (424242, 'orphan')",
            [],
        )
        .unwrap();
    let report = run(&["check", arg(&path), "--json"]);
    assert_eq!(report.status.code(), Some(2), "findings give exit code 2");
    let value: Value = serde_json::from_slice(&report.stdout).unwrap();
    assert_eq!(value["findings"][0]["check"], "object_features");

    let recovered = run(&["check", arg(&path), "--recover"]);
    assert!(recovered.status.success(), "{}", stdout(&recovered));
    assert!(run(&["check", arg(&path)]).status.success());
}

/// Reading a file with the CLI never writes to it (NFR-024).
#[test]
fn nfr_024_inspection_commands_never_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let before = std::fs::read(&path).unwrap();
    for args in [
        vec!["info", arg(&path)],
        vec!["tree", arg(&path), "--json"],
        vec!["show", arg(&path), "Model/Sales/Order"],
        vec!["check", arg(&path)],
    ] {
        assert!(run(&args).status.success(), "{args:?}");
    }
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
