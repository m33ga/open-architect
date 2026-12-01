//! The generated parts of the documentation, checked here so they cannot
//! drift from the code (NFR-148): the tool reference and the code mode
//! function table in `docs/mcp.md`, the client configurations in
//! `docs/agents.md` and the diagram type table in `docs/diagrams.md`.
//! Regenerate with `UPDATE_DOCS=1`.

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

/// The diagram type table of `docs/diagrams.md`: what `metamodel_describe`
/// offers per diagram type, and which types have their own Toolbox pages
/// in the desktop application.
fn diagram_types_markdown() -> String {
    use std::fmt::Write as _;
    let registry = oa_notation::NotationRegistry::builtin();
    let m = registry.metamodel();
    let toolboxes = registry.toolboxes();
    let mut types: Vec<_> = m.diagram_types().iter().collect();
    types.sort_by(|a, b| a.label.cmp(&b.label));
    let mut out = String::from(
        "| Diagram type | Elements | Relationships | Toolbox pages in the app |\n\
         |--------------|----------|---------------|--------------------------|\n",
    );
    for d in types {
        let toolbox = m.toolbox(&d.name).cloned().unwrap_or_default();
        let elements: Vec<String> = toolbox
            .elements
            .iter()
            .map(|e| {
                if m.element_kind(e) == oa_notation::ElementKind::Placeholder {
                    format!("{e} (placeholder)")
                } else {
                    e.clone()
                }
            })
            .collect();
        let mut connectors: Vec<String> = Vec::new();
        for entry in &toolbox.connectors {
            let name = match entry.split_once(':').unwrap_or((entry, "")) {
                ("UseCase", "include") => "Include",
                ("UseCase", "extend") => "Extend",
                ("Abstraction", "trace") => "Trace",
                ("Realisation", _) => "Realization",
                (stored, _) => stored,
            };
            if !connectors.iter().any(|c| c == name) {
                connectors.push(name.to_owned());
            }
        }
        let pages: Vec<&str> = toolboxes
            .for_diagram(&d.name)
            .iter()
            .filter(|p| !p.id.starts_with("common."))
            .map(|p| p.name.as_str())
            .collect();
        let pages = if pages.is_empty() {
            "common pages only".to_owned()
        } else {
            pages.join(", ")
        };
        writeln!(
            out,
            "| {} | {} | {} | {pages} |",
            d.label,
            elements.join(", "),
            connectors.join(", ")
        )
        .unwrap();
    }
    out
}

#[test]
fn diagram_type_table_matches_the_metamodel() {
    check("diagrams.md", "diagram types", &diagram_types_markdown());
}
