//! The generated parts of the documentation, checked here so they cannot
//! drift from the code (NFR-148): the tool reference and the code mode
//! function table in `docs/mcp.md`, and the client configurations in
//! `docs/agents.md`. Regenerate with `UPDATE_DOCS=1`.

use std::path::{Path, PathBuf};

fn doc(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(name)
}

/// Checks (or with `UPDATE_DOCS`, replaces) the text between the markers
/// `<!-- {what}: generated, do not edit -->` and `<!-- end of {what} -->`.
fn check(file: &str, what: &str, generated: &str) -> String {
    // Tests run in parallel and two of them update the same file.
    static FILES: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let path = doc(file);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("docs/{file} exists"))
        .replace("\r\n", "\n");
    let start = format!("<!-- {what}: generated, do not edit -->\n");
    let end = format!("<!-- end of {what} -->");
    let begin = text.find(&start).expect("the start marker") + start.len();
    let finish = text.find(&end).expect("the end marker");
    let generated = format!("\n{generated}");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        let updated = format!("{}{generated}{}", &text[..begin], &text[finish..]);
        std::fs::write(&path, &updated).unwrap();
        return updated;
    }
    assert!(
        text[begin..finish] == generated,
        "the {what} in docs/{file} is stale; rerun with UPDATE_DOCS=1"
    );
    text
}

#[test]
fn tool_reference_matches_the_tools() {
    let text = check(
        "mcp.md",
        "tool reference",
        &oa_mcp::tools::reference_markdown(),
    );
    for tool in oa_mcp::tools::registry().tools() {
        assert!(text.contains(&format!("`{}`", tool.name)), "{}", tool.name);
    }
}

#[test]
fn code_mode_reference_matches_the_api() {
    check(
        "mcp.md",
        "code mode functions",
        &oa_mcp::code::reference_markdown(),
    );
}

#[test]
fn client_configurations_match_the_connect_code() {
    let launch = oa_mcp::connect::Launch::app(PathBuf::from("open-architect"), &[]);
    check(
        "agents.md",
        "client configurations",
        &oa_mcp::connect::reference_markdown(&launch),
    );
}
