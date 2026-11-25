//! The tool reference in `docs/mcp.md` is generated from the registry and
//! checked here, so the documentation cannot drift from the tools
//! (NFR-148). Regenerate with `UPDATE_DOCS=1`.

use std::path::Path;

const START: &str = "<!-- tool reference: generated, do not edit -->\n";
const END: &str = "<!-- end of tool reference -->";

#[test]
fn tool_reference_matches_the_tools() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/mcp.md");
    let doc = std::fs::read_to_string(&path).expect("docs/mcp.md exists");
    let begin = doc.find(START).expect("the reference start marker") + START.len();
    let end = doc.find(END).expect("the reference end marker");
    let generated = format!("\n{}", oa_mcp::tools::reference_markdown());
    if std::env::var_os("UPDATE_DOCS").is_some() {
        let updated = format!("{}{generated}{}", &doc[..begin], &doc[end..]);
        std::fs::write(&path, updated).unwrap();
        return;
    }
    assert!(
        doc[begin..end] == generated,
        "the tool reference in docs/mcp.md is stale; rerun with UPDATE_DOCS=1"
    );
    for tool in oa_mcp::tools::registry().tools() {
        assert!(doc.contains(&format!("`{}`", tool.name)), "{}", tool.name);
    }
}
