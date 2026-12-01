//! The command line reference in `docs/cli.md` is generated from the
//! command line definition, so it cannot drift from the code (NFR-148).
//! Regenerate it with `UPDATE_DOCS=1 cargo test -p oa-cli --test docs`.

#![allow(clippy::unwrap_used, reason = "a failure fails the test")]

use std::fmt::Write as _;
use std::path::Path;

use clap::CommandFactory;
use oa_cli::Cli;

/// The reference: the overview, then one section per subcommand with its
/// help text as `open-architect help <subcommand>` prints it.
fn reference_markdown() -> String {
    let mut cli = Cli::command().term_width(100).max_term_width(100);
    cli.build();
    let mut out = String::new();
    let mut top = cli.clone();
    writeln!(
        out,
        "```text\n{}```\n",
        plain(&top.render_help().to_string())
    )
    .unwrap();
    for sub in cli.get_subcommands().filter(|s| s.get_name() != "help") {
        let name = sub.get_name();
        writeln!(out, "### `open-architect {name}`\n").unwrap();
        let mut sub = sub.clone().bin_name(format!("open-architect {name}"));
        writeln!(
            out,
            "```text\n{}```\n",
            plain(&sub.render_long_help().to_string())
        )
        .unwrap();
    }
    out
}

/// The help text with trailing spaces removed and a final newline.
fn plain(help: &str) -> String {
    let mut text: String = help
        .replace("\r\n", "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    text = text.trim_end().to_owned();
    text.push('\n');
    text
}

#[test]
fn cli_reference_matches_the_command_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli.md");
    let text = std::fs::read_to_string(&path)
        .expect("docs/cli.md exists")
        .replace("\r\n", "\n");
    let what = "command reference";
    let start = format!("<!-- {what}: generated, do not edit -->\n");
    let end = format!("<!-- end of {what} -->");
    let begin = text.find(&start).expect("the start marker") + start.len();
    let finish = text.find(&end).expect("the end marker");
    let generated = format!("\n{}", reference_markdown());
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(
            &path,
            format!("{}{generated}{}", &text[..begin], &text[finish..]),
        )
        .unwrap();
        return;
    }
    assert!(
        text[begin..finish] == generated,
        "the {what} in docs/cli.md is stale; rerun with UPDATE_DOCS=1 cargo test -p oa-cli --test docs"
    );
}
