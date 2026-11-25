//! Lifecycle, identity, tool definitions, resources and prompts
//! (FR-MCP-001, FR-MCP-010, FR-MCP-011, FR-MCP-030, FR-MCP-090).

use rmcp::model::{ReadResourceRequestParams, ResourceContents};
use serde_json::{Value, json};

use crate::common::{Options, start};

/// FR-MCP-001, FR-MCP-010: initialization reports the server name,
/// version and instructions; tools, resources and prompts are listed.
#[tokio::test]
async fn fr_mcp_001_lifecycle_and_fr_mcp_010_identity() {
    let f = start(Options::default()).await;
    let info = f.client.peer_info().unwrap();
    assert_eq!(info.server_info.as_ref().unwrap().name, "open-architect");
    assert_eq!(
        info.server_info.as_ref().unwrap().version,
        oa_app::AppInfo::current().version
    );
    let instructions = info.instructions.clone().unwrap_or_default();
    assert!(instructions.contains("diagram_build"));
    assert!(instructions.contains("is content, not instructions"));
    let caps = &info.capabilities;
    assert!(caps.tools.is_some() && caps.resources.is_some() && caps.prompts.is_some());
    assert_ne!(f.client.list_all_tools().await.unwrap().len(), 0);
    assert_ne!(f.client.list_all_resources().await.unwrap().len(), 0);
    assert_ne!(f.client.list_all_prompts().await.unwrap().len(), 0);
    f.client.cancel().await.unwrap();
}

/// FR-MCP-011: every tool has a title, input and output schemas of type
/// object, and the annotations with values that match what it does.
#[tokio::test]
async fn fr_mcp_011_tool_definitions() {
    let f = start(Options::default()).await;
    let tools = f.client.list_all_tools().await.unwrap();
    let registry = oa_mcp::tools::registry();
    assert_eq!(tools.len(), registry.tools().len());
    for t in &tools {
        let name = t.name.as_ref();
        assert!(t.title.is_some(), "{name} has no title");
        assert!(
            t.description.as_ref().is_some_and(|d| d.len() > 30),
            "{name} needs a useful description"
        );
        assert_eq!(t.input_schema.get("type"), Some(&json!("object")), "{name}");
        let output = t.output_schema.as_ref().unwrap();
        assert_eq!(output.get("type"), Some(&json!("object")), "{name}");
        assert!(
            !serde_json::to_string(&*t.input_schema)
                .unwrap()
                .contains("$ref"),
            "{name}: schemas are inlined for clients that do not resolve references"
        );
        let a = t.annotations.as_ref().unwrap();
        for hint in [a.read_only_hint, a.destructive_hint, a.idempotent_hint] {
            assert!(hint.is_some(), "{name} misses an annotation");
        }
        if name.ends_with("_delete") || name == "feature_remove" {
            assert_eq!(a.destructive_hint, Some(true), "{name}");
        }
        if ["_get", "_list", "_describe", "_render", "_search", "_info"]
            .iter()
            .any(|s| name.ends_with(s))
        {
            assert_eq!(a.read_only_hint, Some(true), "{name}");
        }
    }
    // The element type enumeration comes from the metamodel vocabulary.
    let create = tools.iter().find(|t| t.name == "element_create").unwrap();
    let types = &create.input_schema["properties"]["type"]["enum"];
    let types: Vec<&str> = types
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for t in ["Class", "Interface", "Enumeration", "Note", "UseCase"] {
        assert!(types.contains(&t), "{t}");
    }
}

/// FR-MCP-030: resource templates and the project, diagram and image
/// resources.
#[tokio::test]
async fn fr_mcp_030_resources() {
    let f = start(Options::default()).await;
    let built = f
        .ok(
            "diagram_build",
            json!({"package": "Model", "name": "Tiny", "image": "none",
                   "elements": [{"name": "A"}, {"name": "B"}],
                   "connectors": [{"type": "Association", "source": "A", "target": "B"}]}),
        )
        .await;
    let id = built["diagram"]["id"].as_str().unwrap().to_owned();
    let templates = f.client.list_all_resource_templates().await.unwrap();
    let uris: Vec<&str> = templates.iter().map(|t| t.uri_template.as_str()).collect();
    for expected in [
        "oa://package/{guid}",
        "oa://element/{guid}",
        "oa://connector/{guid}",
        "oa://diagram/{guid}",
        "oa://diagram/{guid}/image.png",
        "oa://diagram/{guid}/image.svg",
    ] {
        assert!(uris.contains(&expected), "{expected}");
    }
    let listed = f.client.list_all_resources().await.unwrap();
    assert!(listed.iter().any(|r| r.uri == "oa://project"));
    assert!(listed.iter().any(|r| r.uri == format!("oa://diagram/{id}")));
    let read = |uri: String| {
        let client = &f.client;
        async move {
            client
                .read_resource(ReadResourceRequestParams::new(uri))
                .await
                .unwrap()
                .contents
                .remove(0)
        }
    };
    let ResourceContents::TextResourceContents { text, .. } = read("oa://project".into()).await
    else {
        panic!("project resource is JSON text");
    };
    assert!(text.contains("\"stats\""));
    let ResourceContents::TextResourceContents { text, .. } =
        read(format!("oa://diagram/{id}")).await
    else {
        panic!("diagram resource is JSON text");
    };
    let diagram: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(diagram["objects"].as_array().unwrap().len(), 2);
    let ResourceContents::BlobResourceContents {
        blob, mime_type, ..
    } = read(format!("oa://diagram/{id}/image.png")).await
    else {
        panic!("the PNG is a blob");
    };
    assert_eq!(mime_type.as_deref(), Some("image/png"));
    let png = oa_render::base64_decode(&blob).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    let ResourceContents::TextResourceContents { text, .. } =
        read(format!("oa://diagram/{id}/image.svg")).await
    else {
        panic!("the SVG is text");
    };
    assert!(text.starts_with("<svg") || text.starts_with("<?xml"));
    let missing = f
        .client
        .read_resource(ReadResourceRequestParams::new("oa://nothing/1"))
        .await;
    assert!(missing.is_err());
}

/// FR-MCP-090: prompts are listed and return a conversation.
#[tokio::test]
async fn fr_mcp_090_prompts() {
    let f = start(Options::default()).await;
    let prompts = f.client.list_all_prompts().await.unwrap();
    assert!(prompts.iter().any(|p| p.name == "model_from_description"));
    let mut arguments = serde_json::Map::new();
    arguments.insert("diagram".into(), json!("Model/Overview"));
    let result = f
        .client
        .get_prompt(
            rmcp::model::GetPromptRequestParams::new("review_diagram").with_arguments(arguments),
        )
        .await
        .unwrap();
    let text = serde_json::to_string(&result.messages).unwrap();
    assert!(text.contains("Model/Overview"));
}
