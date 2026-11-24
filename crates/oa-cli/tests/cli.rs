//! End to end tests of the `open-architect` executable.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_open-architect"))
        .args(args)
        .output()
        .expect("the open-architect executable runs")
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
    for (subcommand, milestone) in [("mcp", "M3"), ("export", "M2")] {
        let output = run(&[subcommand]);
        assert_eq!(output.status.code(), Some(1), "exit code of {subcommand}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            stderr.trim(),
            format!(
                "error: `open-architect {subcommand}` is not implemented yet \
                 (planned for milestone {milestone})"
            )
        );
    }
}

#[test]
fn no_arguments_prints_help_and_fails() {
    let output = run(&[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Usage: open-architect"), "{stderr}");
}
