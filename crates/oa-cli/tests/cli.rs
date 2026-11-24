//! End to end tests of the `open-architect` executable.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

#[test]
fn version_flag_prints_the_version() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.trim(),
        format!("open-architect {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn placeholder_subcommands_fail_with_a_clear_message() {
    let output = run(&["mcp"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        stderr.trim(),
        "error: `open-architect mcp` is not implemented yet (planned for milestone M3)"
    );
    // Exporting from a project file stays separate from scene export.
    let output = run(&["export"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("`open-architect export` is not implemented yet"),
        "{stderr}"
    );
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
