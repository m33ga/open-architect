//! Every tool, error results, access levels, confirmations, batches, undo,
//! pagination and file confinement (SRS 12.2 to 12.4, 12.7).

use serde_json::{Value, json};

use oa_mcp::AccessLevel;

use crate::common::{Answer, Options, created, start};

/// Calls every tool of the registry at least once through the client, in
/// a session that reads, builds, edits and cleans up a small model.
#[tokio::test]
async fn every_tool_runs_through_the_client() {
    let f = start(Options {
        access: AccessLevel::ReadWrite,
        ..Options::default()
    })
    .await;
    // Project (FR-MCP-020, FR-MCP-021).
    let info = f.ok("project_info", json!({})).await;
    assert_eq!(info["roots"][0]["name"], "Model");
    assert_eq!(info["unsaved_changes"], false);
    f.ok("project_open", json!({"path": f.project})).await;
    assert_eq!(f.ok("project_save", json!({})).await["saved"], true);

    // Packages and elements (FR-MCP-040, FR-MCP-041).
    let p = f
        .ok("package_create", json!({"parent": "Model", "name": "Shop"}))
        .await;
    let shop = created(&p, "Shop");
    f.ok(
        "package_update",
        json!({"package": shop, "notes": "Selling things."}),
    )
    .await;
    f.ok(
        "package_create",
        json!({"parent": "Model", "name": "Archive"}),
    )
    .await;
    let order = f
        .ok(
            "element_create",
            json!({"owner": "Model/Shop", "type": "Class", "name": "Order",
                   "attributes": [
                       {"name": "id", "type": "int", "scope": "private"},
                       {"name": "placedAt", "type": "DateTime"},
                       {"name": "total", "type": "Money"}],
                   "operations": [
                       {"name": "addLine", "parameters": [
                           {"name": "product", "type": "Product"},
                           {"name": "quantity", "type": "int"}]},
                       {"name": "close", "return_type": "Boolean"}],
                   "tags": [{"name": "owner", "value": "sales"}]}),
        )
        .await;
    let order_id = created(&order, "Order");
    let customer = f
        .ok(
            "element_create",
            json!({"owner": "Model/Shop", "type": "Class", "name": "Customer"}),
        )
        .await;
    let customer_id = created(&customer, "Customer");
    f.ok(
        "element_create",
        json!({"owner": "Model/Shop", "type": "Interface", "name": "Shippable"}),
    )
    .await;
    f.ok(
        "element_update",
        json!({"element": order_id, "notes": "A customer order.", "stereotypes": ["entity"]}),
    )
    .await;
    f.ok(
        "element_change_type",
        json!({"element": "Model/Shop/Shippable", "type": "Interface"}),
    )
    .await;

    // Features (FR-MCP-043).
    let added = f
        .ok(
            "feature_add",
            json!({"owner": customer_id, "attributes": [{"name": "name", "type": "String"}],
                   "operations": [{"name": "rename", "parameters": [{"name": "to", "type": "String"}]}]}),
        )
        .await;
    let rename = created(&added, "rename");
    f.ok(
        "feature_add",
        json!({"owner": rename, "parameters": [{"name": "reason", "type": "String"}]}),
    )
    .await;
    let name_attr = created(&added, "name");
    f.ok(
        "feature_update",
        json!({"feature": name_attr, "multiplicity": "1", "scope": "public"}),
    )
    .await;
    f.ok(
        "feature_reorder",
        json!({"feature": name_attr, "position": 0}),
    )
    .await;

    // Connectors (FR-MCP-044) and tags and stereotypes (FR-MCP-046).
    let assoc = f
        .ok(
            "connector_create",
            json!({"type": "Association", "source": customer_id, "target": order_id,
                   "name": "places",
                   "source_end": {"multiplicity": "1", "role": "buyer"},
                   "target_end": {"multiplicity": "0..*", "role": "orders"}}),
        )
        .await;
    let assoc_id = assoc["created"][0]["id"].as_str().unwrap().to_owned();
    f.ok(
        "connector_update",
        json!({"connector": assoc_id, "target_end": {"navigability": "navigable"}}),
    )
    .await;
    f.ok("connector_reverse", json!({"connector": assoc_id}))
        .await;
    f.ok("connector_reverse", json!({"connector": assoc_id}))
        .await;
    let realization = f
        .ok(
            "connector_create",
            json!({"type": "Realization", "source": order_id, "target": "Model/Shop/Shippable"}),
        )
        .await;
    let realization_id = realization["created"][0]["id"].as_str().unwrap().to_owned();
    f.ok(
        "tagged_value_set",
        json!({"owner": assoc_id, "end": "target", "name": "ordered", "value": "true"}),
    )
    .await;
    f.ok(
        "tagged_value_remove",
        json!({"owner": assoc_id, "end": "target", "name": "ordered"}),
    )
    .await;
    f.ok(
        "stereotype_apply",
        json!({"owner": customer_id, "stereotype": "entity"}),
    )
    .await;
    f.ok(
        "stereotype_remove",
        json!({"owner": customer_id, "stereotype": "entity"}),
    )
    .await;

    // Reads (FR-MCP-022 to FR-MCP-029).
    let element = f.ok("element_get", json!({"item": order_id})).await;
    assert_eq!(element["attributes"].as_array().unwrap().len(), 3);
    assert_eq!(
        element["operations"][0]["parameters"][1]["name"],
        "quantity"
    );
    assert_eq!(element["stereotypes"][0], "entity");
    assert_eq!(element["tags"][0]["value"], "sales");
    let connector = f.ok("connector_get", json!({"item": assoc_id})).await;
    assert_eq!(connector["target"]["multiplicity"], "0..*");
    assert_eq!(connector["source"]["role"], "buyer");
    let tree = f
        .ok("package_list", json!({"package": "Model", "depth": 2}))
        .await;
    assert!(
        tree["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["name"] == "Order")
    );
    let hits = f
        .ok(
            "model_search",
            json!({"query": "customer order", "kinds": ["element"]}),
        )
        .await;
    assert_eq!(hits["hits"][0]["name"], "Order", "found by its notes");
    let related = f
        .ok("element_relationships", json!({"element": order_id}))
        .await;
    assert_eq!(related["related"].as_array().unwrap().len(), 2);
    let meta = f
        .ok("metamodel_describe", json!({"diagram_type": "Class"}))
        .await;
    assert!(
        meta["element_types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "Enumeration")
    );
    let meta = f
        .ok("metamodel_describe", json!({"element_type": "Actor"}))
        .await;
    assert!(
        meta["connector_types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "Association")
    );
    assert_eq!(f.ok("model_validate", json!({})).await["clean"], true);

    // Diagrams (FR-MCP-060 to FR-MCP-075).
    let d = f
        .ok(
            "diagram_create",
            json!({"owner": "Model/Shop", "type": "Class", "name": "Orders"}),
        )
        .await;
    let diagram = created(&d, "Orders");
    f.ok(
        "diagram_add_elements",
        json!({"diagram": diagram, "elements": [
            {"element": order_id}, {"element": customer_id},
            {"element": "Model/Shop/Shippable", "x": 400, "y": 40}],
            "layout": true}),
    )
    .await;
    let note = f
        .ok(
            "diagram_add_note",
            json!({"diagram": diagram, "text": "Orders are never deleted.", "attach_to": [order_id]}),
        )
        .await;
    assert!(
        note["created"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"] == "connector")
    );
    f.ok(
        "diagram_layout",
        json!({"diagram": diagram, "direction": "up", "layer_spacing": 80}),
    )
    .await;
    f.ok(
        "diagram_move_objects",
        json!({"diagram": diagram, "objects": [{"element": customer_id, "x": 600, "z": 1}]}),
    )
    .await;
    f.ok(
        "diagram_set_link",
        json!({"diagram": diagram, "connector": assoc_id, "line_style": "orthogonal_square",
               "labels_hidden": false}),
    )
    .await;
    f.ok(
        "diagram_set_appearance",
        json!({"diagram": diagram, "objects": [{"element": order_id, "fill": "#FFF2CC", "bold": true}],
               "options": {"parameter_detail": 2}}),
    )
    .await;
    f.ok(
        "diagram_update",
        json!({"diagram": diagram, "notes": "Order handling."}),
    )
    .await;
    let shown = f.ok("diagram_get", json!({"item": diagram})).await;
    assert_eq!(shown["objects"].as_array().unwrap().len(), 4);
    assert!(shown["links"].as_array().unwrap().len() >= 3);
    let list = f
        .ok(
            "diagram_list",
            json!({"package": "Model/Shop", "type": "Class"}),
        )
        .await;
    assert_eq!(list["diagrams"].as_array().unwrap().len(), 1);
    let render = f.call("diagram_render", json!({"diagram": diagram})).await;
    assert!(render.content.iter().any(|c| c.as_image().is_some()));
    let svg = f
        .call(
            "diagram_render",
            json!({"diagram": diagram, "format": "svg"}),
        )
        .await;
    assert!(crate::common::text(&svg).contains("<svg"));
    let file = f.project.parent().unwrap().join("orders.png");
    let exported = f
        .ok("diagram_export", json!({"diagram": diagram, "path": file}))
        .await;
    assert!(exported["bytes"].as_u64().unwrap() > 1000);
    assert!(file.exists());
    let copy = f
        .ok(
            "diagram_copy",
            json!({"diagram": diagram, "name": "Orders copy"}),
        )
        .await;
    let copy_id = created(&copy, "Orders copy");
    f.ok(
        "diagram_remove_objects",
        json!({"diagram": copy_id, "elements": [customer_id]}),
    )
    .await;
    f.ok(
        "diagram_build",
        json!({"package": "Model/Shop", "name": "Catalogue", "image": "none",
               "elements": [{"name": "Product", "attributes": [{"name": "sku", "type": "String"}]},
                            {"existing": order_id}],
               "connectors": [{"type": "Association", "source": "Order", "target": "Product"}]}),
    )
    .await;

    // Batches, moves, history and deletion (FR-MCP-042, FR-MCP-048 to 050).
    f.ok(
        "model_apply",
        json!({"operations": [
            {"tool": "element_create", "args": {"owner": "Model/Shop", "type": "Class",
                                                 "name": "Invoice", "as": "inv"}},
            {"tool": "connector_create", "args": {"type": "Dependency", "source": "$inv",
                                                   "target": order_id}}]}),
    )
    .await;
    f.ok(
        "element_move",
        json!({"element": "Model/Shop/Invoice", "owner": "Model/Archive"}),
    )
    .await;
    f.ok(
        "package_move",
        json!({"package": "Model/Archive", "parent": shop}),
    )
    .await;
    let history = f.ok("changes_list", json!({})).await;
    assert!(history["undo"][0].as_str().unwrap().starts_with("MCP: "));
    let undone = f.ok("undo", json!({})).await;
    assert_eq!(undone["step"], "MCP: Move package");
    f.ok("redo", json!({})).await;
    f.ok("feature_remove", json!({"features": [name_attr]}))
        .await;
    f.ok("connector_delete", json!({"item": realization_id}))
        .await;
    f.ok("diagram_delete", json!({"item": copy_id})).await;
    f.ok("element_delete", json!({"item": customer_id})).await;
    f.ok("package_delete", json!({"item": "Model/Shop/Archive"}))
        .await;
    assert_eq!(f.ok("model_validate", json!({})).await["clean"], true);

    // Live mode tools explain that they need the application.
    let live = f.err("selection_get", json!({})).await;
    assert!(live.contains("live mode"), "{live}");
    let live = f
        .err("diagram_open", json!({"diagram": "Model/Shop/Domain"}))
        .await;
    assert!(live.contains("live mode"), "{live}");
    // Code mode: search the API, run a script (decision 0009).
    let api = f.ok("code_search", json!({"query": "element"})).await;
    assert_ne!(api["functions"].as_array().unwrap().len(), 0);
    let script = f
        .ok(
            "code_run",
            json!({"code": "return oa.package_list({}).items.length;"}),
        )
        .await;
    assert!(script["result"].as_u64().unwrap() > 0);

    // project_create needs an unbound server; it is covered below.
    let called = f.called.lock().unwrap().clone();
    let missing: Vec<&str> = oa_mcp::tools::registry()
        .tools()
        .iter()
        .map(|t| t.name)
        .filter(|n| !called.contains(*n) && *n != "project_create")
        .collect();
    assert!(missing.is_empty(), "tools not exercised: {missing:?}");
}

/// FR-MCP-012, FR-MCP-045: invalid input and rule violations are tool
/// results with `isError` and a message saying how to fix the call.
#[tokio::test]
async fn fr_mcp_012_errors_are_actionable_tool_results() {
    let f = start(Options::default()).await;
    f.ok(
        "model_apply",
        json!({"operations": [
            {"tool": "element_create", "args": {"owner": "Model", "type": "Class", "name": "Order"}},
            {"tool": "element_create", "args": {"owner": "Model", "type": "UseCase", "name": "Buy"}}]}),
    )
    .await;
    let rule = f
        .err(
            "connector_create",
            json!({"type": "Generalization", "source": "Model/Buy", "target": "Model/Order"}),
        )
        .await;
    assert!(rule.contains("cannot join UseCase to Class"), "{rule}");
    let missing = f
        .err(
            "connector_create",
            json!({"type": "Association", "source": "Model/Order"}),
        )
        .await;
    assert!(missing.contains("missing field `target`"), "{missing}");
    let unknown = f
        .err("element_get", json!({"item": "Model/Order", "depth": 3}))
        .await;
    assert!(unknown.contains("unknown field `depth`"), "{unknown}");
    let kind = f
        .err(
            "element_create",
            json!({"owner": "Model", "type": "Klass", "name": "X"}),
        )
        .await;
    assert!(kind.contains("unknown element type `Klass`"), "{kind}");
    let path = f.err("element_get", json!({"item": "Model/Nothing"})).await;
    assert!(
        path.contains("model_search"),
        "the message says how to find items: {path}"
    );
    let wrong = f.err("connector_get", json!({"item": "Model/Order"})).await;
    assert!(
        wrong.contains("is a element, but a connector is required"),
        "{wrong}"
    );
    // An unknown tool is a protocol error, not a tool result.
    let params = rmcp::model::CallToolRequestParams::new("no_such_tool");
    let r = f.client.call_tool(params).await;
    assert!(r.is_err() || r.unwrap().is_error == Some(true));
}

/// FR-MCP-100: in read only mode every write tool returns an error and
/// the model is unchanged.
#[tokio::test]
async fn fr_mcp_100_read_only_refuses_every_write() {
    let f = start(Options {
        access: AccessLevel::ReadOnly,
        ..Options::default()
    })
    .await;
    let before = f.counts().await;
    for t in oa_mcp::tools::registry().tools() {
        if t.effect == oa_mcp::tools::Effect::Read {
            continue;
        }
        // A script may still read; its writes are refused inside.
        let args = if t.name == "code_run" {
            json!({"code": "oa.package_create({parent: 'Model', name: 'X'});"})
        } else {
            json!({})
        };
        let message = f.err(t.name, args).await;
        assert!(message.contains("read only"), "{}: {message}", t.name);
    }
    assert_eq!(f.counts().await, before);
    let info = f.ok("project_info", json!({})).await;
    assert_eq!(info["access"], "read-only");
    assert_eq!(info["read_only"], true);
}

/// FR-MCP-048: a failing operation leaves the model unchanged and names
/// its position.
#[tokio::test]
async fn fr_mcp_048_batches_are_atomic() {
    let f = start(Options::default()).await;
    let before = f.counts().await;
    let mut operations: Vec<Value> = (0..20)
        .map(|i| {
            json!({"tool": "element_create",
                   "args": {"owner": "Model", "type": "Class", "name": format!("C{i}"), "as": format!("c{i}")}})
        })
        .collect();
    for i in 0..24 {
        operations.push(json!({"tool": "connector_create",
            "args": {"type": "Association", "source": format!("$c{}", i % 20), "target": format!("$c{}", (i + 1) % 20)}}));
    }
    operations.push(json!({"tool": "connector_create",
        "args": {"type": "Association", "source": "$c0", "target": "$missing"}}));
    let error = f
        .err("model_apply", json!({"operations": operations.clone()}))
        .await;
    assert!(error.contains("operation 44"), "{error}");
    assert!(error.contains("alias $missing"), "{error}");
    assert_eq!(f.counts().await, before, "nothing was applied");
    operations.pop();
    let done = f
        .ok(
            "model_apply",
            json!({"operations": operations, "name": "Twenty classes"}),
        )
        .await;
    assert_eq!(done["created"].as_array().unwrap().len(), 44);
    assert_eq!(done["step"], "MCP: Twenty classes");
    let counts = f.counts().await;
    assert_eq!(
        counts["elements"].as_i64(),
        before["elements"].as_i64().map(|n| n + 20)
    );
    // FR-MCP-049: one undo reverts the whole batch.
    f.ok("undo", json!({})).await;
    assert_eq!(f.counts().await, before);
    let bad = f
        .err(
            "model_apply",
            json!({"operations": [{"tool": "project_info", "args": {}}]}),
        )
        .await;
    assert!(bad.contains("project_info"), "{bad}");
}

/// FR-MCP-049: a whole `diagram_build` is one undo step.
#[tokio::test]
async fn fr_mcp_049_one_call_is_one_undo_step() {
    let f = start(Options::default()).await;
    let before = f.counts().await;
    f.ok(
        "diagram_build",
        json!({"package": "Model", "name": "D", "image": "none",
               "elements": [{"name": "A"}, {"name": "B"}, {"name": "C"}],
               "connectors": [{"type": "Generalization", "source": "B", "target": "A"},
                              {"type": "Generalization", "source": "C", "target": "A"}]}),
    )
    .await;
    assert_ne!(f.counts().await, before);
    let undone = f.ok("undo", json!({})).await;
    assert_eq!(undone["step"], "MCP: Build diagram D");
    assert_eq!(f.counts().await, before);
    let nothing = f.ok("undo", json!({})).await;
    assert_eq!(nothing.get("step"), None, "nothing left to undo");
}

/// FR-MCP-101: deletions need the user's confirmation; without
/// elicitation the call must carry `confirm: true`.
#[tokio::test]
async fn fr_mcp_101_deletion_needs_confirmation_without_elicitation() {
    let f = start(Options::default()).await;
    f.ok(
        "element_create",
        json!({"owner": "Model", "type": "Class", "name": "Doomed"}),
    )
    .await;
    let refused = f
        .err("element_delete", json!({"item": "Model/Doomed"}))
        .await;
    assert!(refused.contains("\"confirm\": true"), "{refused}");
    let batch = f
        .err(
            "model_apply",
            json!({"operations": [{"tool": "element_delete", "args": {"item": "Model/Doomed"}}]}),
        )
        .await;
    assert!(batch.contains("confirmation"), "{batch}");
    f.ok("element_get", json!({"item": "Model/Doomed"})).await;
    f.ok(
        "element_delete",
        json!({"item": "Model/Doomed", "confirm": true}),
    )
    .await;
    f.err("element_get", json!({"item": "Model/Doomed"})).await;
}

/// FR-MCP-101: a client with elicitation asks the user; a decline changes
/// nothing, even when the model passed `confirm: true`.
#[tokio::test]
async fn fr_mcp_101_deletion_is_confirmed_through_elicitation() {
    for (answer, deleted) in [(Answer::Accept, true), (Answer::Decline, false)] {
        let f = start(Options {
            answer,
            ..Options::default()
        })
        .await;
        f.ok(
            "element_create",
            json!({"owner": "Model", "type": "Class", "name": "Doomed"}),
        )
        .await;
        let result = f
            .call(
                "element_delete",
                json!({"item": "Model/Doomed", "confirm": true}),
            )
            .await;
        assert_eq!(result.is_error, Some(!deleted), "{answer:?}");
        assert_eq!(f.asked.lock().unwrap().len(), 1, "the user was asked");
        let still = f.call("element_get", json!({"item": "Model/Doomed"})).await;
        assert_eq!(still.is_error, Some(deleted));
    }
}

/// FR-MCP-013: lists are paginated by 100 with an opaque cursor and take a
/// limit.
#[tokio::test]
async fn fr_mcp_013_lists_are_paginated() {
    let f = start(Options::default()).await;
    let operations: Vec<Value> = (0..250)
        .map(|i| {
            json!({"tool": "element_create",
                   "args": {"owner": "Model", "type": "Class", "name": format!("E{i:03}")}})
        })
        .collect();
    f.ok("model_apply", json!({"operations": operations})).await;
    let mut seen = 0;
    let mut cursor = Value::Null;
    let mut pages = 0;
    loop {
        let page = f
            .ok(
                "package_list",
                json!({"package": "Model", "cursor": cursor}),
            )
            .await;
        let items = page["items"].as_array().unwrap().len();
        assert!(items <= 100);
        seen += items;
        pages += 1;
        match page.get("next_cursor") {
            Some(next) => cursor = next.clone(),
            None => break,
        }
    }
    assert_eq!(seen, 251, "the package and its 250 elements");
    assert_eq!(pages, 3);
    let small = f
        .ok("model_search", json!({"query": "E0", "limit": 7}))
        .await;
    assert_eq!(small["hits"].as_array().unwrap().len(), 7);
    assert!(small["next_cursor"].is_string());
    let bad = f
        .err("package_list", json!({"cursor": "not-a-cursor"}))
        .await;
    assert!(bad.contains("next_cursor"), "{bad}");
}

/// FR-MCP-102: files are written only inside the project directory and
/// the allowed directories.
#[tokio::test]
async fn fr_mcp_102_file_access_is_confined() {
    let f = start(Options {
        allow_dir: true,
        ..Options::default()
    })
    .await;
    f.ok(
        "diagram_build",
        json!({"package": "Model", "name": "D", "image": "none", "elements": [{"name": "A"}]}),
    )
    .await;
    let outside = f.dir.path().join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    let refused = f
        .err(
            "diagram_export",
            json!({"diagram": "Model/D", "path": outside.join("d.png")}),
        )
        .await;
    assert!(refused.contains("outside the directories"), "{refused}");
    let sneaky = f
        .project
        .parent()
        .unwrap()
        .join("..")
        .join("elsewhere")
        .join("d.svg");
    f.err(
        "diagram_export",
        json!({"diagram": "Model/D", "path": sneaky}),
    )
    .await;
    assert!(!outside.join("d.png").exists() && !outside.join("d.svg").exists());
    f.ok(
        "diagram_export",
        json!({"diagram": "Model/D", "path": f.allowed.join("d.svg")}),
    )
    .await;
    assert!(f.allowed.join("d.svg").exists());
    let format = f
        .err(
            "diagram_export",
            json!({"diagram": "Model/D", "path": f.allowed.join("d.exe")}),
        )
        .await;
    assert!(format.contains(".png or .svg"), "{format}");
    // A bound server opens no other project.
    let other = f.allowed.join("other.qea");
    let bound = f.err("project_create", json!({"path": other})).await;
    assert!(bound.contains("bound to"), "{bound}");
    assert!(!other.exists());
}

/// FR-MCP-005, FR-MCP-021: a server without a project creates, fills and
/// reopens one inside an allowed directory, with no window.
#[tokio::test]
async fn fr_mcp_021_unbound_server_creates_and_reopens_projects() {
    let f = start(Options {
        bound: false,
        allow_dir: true,
        ..Options::default()
    })
    .await;
    let none = f.err("project_info", json!({})).await;
    assert!(none.contains("project_create"), "{none}");
    let outside = f.dir.path().join("x.qea");
    f.err("project_create", json!({"path": outside})).await;
    let path = f.allowed.join("new.qea");
    f.ok("project_create", json!({"path": path})).await;
    f.ok(
        "diagram_build",
        json!({"package": "Model", "name": "D", "image": "none", "elements": [{"name": "A"}]}),
    )
    .await;
    f.ok("project_save", json!({})).await;
    f.ok("project_open", json!({"path": path})).await;
    let info = f.ok("project_info", json!({})).await;
    assert_eq!(info["counts"]["diagrams"], 1);
    f.ok(
        "diagram_export",
        json!({"diagram": "Model/D", "path": f.allowed.join("d.png")}),
    )
    .await;
    assert!(f.allowed.join("d.png").exists());
}

/// FR-MCP-029: the class diagram toolbox and its connection rules.
#[tokio::test]
async fn fr_mcp_029_metamodel_describes_class_diagrams() {
    let f = start(Options::default()).await;
    let all = f.ok("metamodel_describe", json!({})).await;
    assert!(
        all["diagram_types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["name"] == "Class")
    );
    let class = f
        .ok("metamodel_describe", json!({"diagram_type": "Class"}))
        .await;
    let elements: Vec<&str> = class["element_types"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    for e in ["Class", "Interface", "Enumeration", "DataType", "Note"] {
        assert!(elements.contains(&e), "{e}");
    }
    let generalization = class["connector_types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Generalization")
        .unwrap();
    assert!(
        generalization["examples"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e == "Class -> Class"),
        "{generalization}"
    );
    assert!(generalization["rule"].as_str().unwrap().contains("general"));
}

/// FR-MCP-066: the PNG is limited to 4096 pixels on its longer side and a
/// region renders only what it covers.
#[tokio::test]
async fn fr_mcp_066_render_limits_and_regions() {
    let f = start(Options::default()).await;
    f.ok(
        "diagram_build",
        json!({"package": "Model", "name": "D", "image": "none",
               "elements": [{"name": "A"}, {"name": "B"}, {"name": "C"}],
               "connectors": [{"type": "Generalization", "source": "B", "target": "A"},
                              {"type": "Generalization", "source": "C", "target": "A"}]}),
    )
    .await;
    let full = f.ok("diagram_render", json!({"diagram": "Model/D"})).await;
    let big = f
        .ok("diagram_render", json!({"diagram": "Model/D", "scale": 4}))
        .await;
    assert!(big["width"].as_u64().unwrap() <= 4096);
    assert!(big["width"].as_u64() > full["width"].as_u64());
    let shown = f.ok("diagram_get", json!({"item": "Model/D"})).await;
    let a = shown["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == "A")
        .unwrap();
    let region = f
        .ok(
            "diagram_render",
            json!({"diagram": "Model/D", "region": {"x": a["x"], "y": a["y"], "width": 10, "height": 10}}),
        )
        .await;
    assert!(region["width"].as_u64() < full["width"].as_u64());
    f.err("diagram_render", json!({"diagram": "Model/D", "scale": 9}))
        .await;
    f.err(
        "diagram_render",
        json!({"diagram": "Model/D", "profile": "VP-Z"}),
    )
    .await;
}

/// FR-UML-195: over MCP, `before` and `after` insert a Message between
/// others and move one, and deleting one pulls the rest up, as editing a
/// sequence diagram does in Enterprise Architect.
#[tokio::test]
async fn fr_uml_195_messages_are_inserted_moved_and_deleted_in_place() {
    let f = start(Options::default()).await;
    f.ok(
        "diagram_build",
        json!({"package": "Model", "name": "D", "type": "Sequence", "image": "none",
               "elements": [{"name": "a", "type": "Sequence"}, {"name": "b", "type": "Sequence"}],
               "connectors": [{"type": "Message", "source": "a", "target": "b", "name": "m0"},
                              {"type": "Message", "source": "a", "target": "b", "name": "m1"}]}),
    )
    .await;
    let messages = |shown: &Value| -> Vec<(String, i64, String)> {
        shown["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["name"].as_str().unwrap().to_owned(),
                    m["y"].as_i64().unwrap(),
                    m["connector"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    let before = messages(&f.ok("diagram_get", json!({"item": "Model/D"})).await);
    let (y0, y1) = (before[0].1, before[1].1);
    f.ok(
        "connector_create",
        json!({"type": "Message", "source": "Model/a", "target": "Model/b", "name": "x",
               "diagram": "Model/D", "before": before[1].2}),
    )
    .await;
    let now = messages(&f.ok("diagram_get", json!({"item": "Model/D"})).await);
    let names: Vec<&str> = now.iter().map(|m| m.0.as_str()).collect();
    assert_eq!(names, ["m0", "x", "m1"]);
    assert_eq!((now[1].1, now[2].1), (y1, y1 + (y1 - y0)));
    f.ok(
        "connector_update",
        json!({"connector": now[0].2, "after": now[2].2}),
    )
    .await;
    let moved = messages(&f.ok("diagram_get", json!({"item": "Model/D"})).await);
    let names: Vec<&str> = moved.iter().map(|m| m.0.as_str()).collect();
    assert_eq!(names, ["x", "m1", "m0"]);
    f.ok(
        "connector_delete",
        json!({"item": moved[0].2, "confirm": true}),
    )
    .await;
    let left = messages(&f.ok("diagram_get", json!({"item": "Model/D"})).await);
    assert_eq!(
        left.iter().map(|m| m.1).collect::<Vec<_>>(),
        [y0, y1],
        "{left:?}"
    );
}
