//! Every UML diagram type built through MCP the way an agent builds it
//! (`diagrams.json`: one `diagram_build` description per type), checked
//! for the structure Enterprise Architect would store and draw, and
//! against a golden SVG of the result (`tests/golden/mcp-<type>.svg`).
//!
//! Set `OA_RESEARCH_DIR` to also write the PNGs there for a visual review;
//! set `UPDATE_GOLDEN=1` after an intended change.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::common::{Fixture, Options, start, text};

fn descriptions() -> Value {
    serde_json::from_str(include_str!("diagrams.json")).unwrap()
}

/// Builds the description of `kind` in package `Model/A`; returns the
/// diagram as `diagram_get` shows it.
async fn build(f: &Fixture, kind: &str) -> Value {
    let mut args = descriptions()[kind].clone();
    args["package"] = json!("Model/A");
    args["image"] = json!("none");
    let result = f.call("diagram_build", args).await;
    assert_eq!(result.is_error, Some(false), "{kind}: {}", text(&result));
    let id = result.structured_content.unwrap()["diagram"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    f.ok("diagram_get", json!({"item": id})).await
}

/// Compares the SVG rendering with its golden file (and writes the PNG to
/// `OA_RESEARCH_DIR`).
pub(crate) async fn golden(f: &Fixture, diagram: &Value, name: &str) {
    let id = diagram["id"].as_str().unwrap();
    let svg_result = f
        .call("diagram_render", json!({"diagram": id, "format": "svg"}))
        .await;
    let svg = svg_result
        .content
        .iter()
        .filter_map(|c| c.as_text())
        .map(|t| t.text.clone())
        .find(|t| t.starts_with("<svg") || t.starts_with("<?xml"))
        .expect("an SVG text block");
    if let Some(dir) = std::env::var_os("OA_RESEARCH_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let png = f.call("diagram_render", json!({"diagram": id})).await;
        let data = &png.content.iter().find_map(|c| c.as_image()).unwrap().data;
        std::fs::write(
            dir.join(format!("mcp-{name}.png")),
            oa_render::base64_decode(data).unwrap(),
        )
        .unwrap();
    }
    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden")
        .join(format!("mcp-{name}.svg"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&golden, &svg).unwrap();
    } else {
        let expected = std::fs::read_to_string(&golden)
            .unwrap_or_else(|_| panic!("{} present; run with UPDATE_GOLDEN=1", golden.display()));
        assert!(
            svg == expected.replace("\r\n", "\n"),
            "the {name} diagram differs from {}; rerun with UPDATE_GOLDEN=1 and review the diff",
            golden.display()
        );
    }
}

async fn fixture() -> Fixture {
    let f = start(Options::default()).await;
    f.ok("package_create", json!({"parent": "Model", "name": "A"}))
        .await;
    f
}

fn object<'a>(d: &'a Value, name: &str) -> &'a Value {
    d["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == name)
        .unwrap_or_else(|| panic!("{name} is on the diagram: {d}"))
}

fn n(o: &Value, k: &str) -> i64 {
    o[k].as_i64().unwrap()
}

fn right(o: &Value) -> i64 {
    n(o, "x") + n(o, "width")
}

fn bottom(o: &Value) -> i64 {
    n(o, "y") + n(o, "height")
}

fn inside(outer: &Value, inner: &Value) -> bool {
    n(inner, "x") >= n(outer, "x")
        && n(inner, "y") >= n(outer, "y")
        && right(inner) <= right(outer)
        && bottom(inner) <= bottom(outer)
}

/// The element of an object, by `element_get`.
async fn element(f: &Fixture, o: &Value) -> Value {
    f.ok("element_get", json!({"item": o["element"]})).await
}

#[tokio::test]
async fn class_diagram() {
    let f = fixture().await;
    let d = build(&f, "class").await;
    // Untyped attributes of an Enumeration are its literals, drawn by name
    // only (not `Placed: int`).
    let status = element(&f, object(&d, "Status")).await;
    for a in status["attributes"].as_array().unwrap() {
        assert_eq!(a["is_literal"], true, "{a}");
        assert!(a["type"].as_str().unwrap_or("").is_empty(), "{a}");
    }
    let order = element(&f, object(&d, "Order")).await;
    assert_eq!(order["attributes"][0]["type"], "int");
    golden(&f, &d, "class").await;
}

#[tokio::test]
async fn object_diagram() {
    let f = fixture().await;
    let d = build(&f, "object").await;
    let order = element(&f, object(&d, "order1")).await;
    assert_eq!(order["classifier"]["name"], "Order", "{order}");
    golden(&f, &d, "object").await;
}

#[tokio::test]
async fn package_diagram() {
    let f = fixture().await;
    let d = build(&f, "package").await;
    for name in ["Domain", "Web", "Persistence"] {
        assert_eq!(object(&d, name)["type"], "Package");
    }
    let listed = f
        .ok("package_list", json!({"package": "Model/A"}))
        .await
        .to_string();
    assert!(listed.contains("Persistence"), "{listed}");
    golden(&f, &d, "package").await;
}

#[tokio::test]
async fn component_diagram() {
    let f = fixture().await;
    let d = build(&f, "component").await;
    assert_eq!(d["links"].as_array().unwrap().len(), 2);
    golden(&f, &d, "component").await;
}

#[tokio::test]
async fn composite_structure_diagram() {
    let f = fixture().await;
    let d = build(&f, "composite-structure").await;
    let car = object(&d, "Car");
    for part in ["engine", "wheels"] {
        assert!(inside(car, object(&d, part)), "{part} inside Car");
        assert_eq!(object(&d, part)["parent"], car["element"]);
    }
    // The Port sits on Car's border.
    let port = object(&d, "p");
    let cx = n(port, "x") + n(port, "width") / 2;
    assert!(
        (cx - n(car, "x")).abs() <= 1 || (cx - right(car)).abs() <= 1,
        "{port} on {car}"
    );
    golden(&f, &d, "composite-structure").await;
}

#[tokio::test]
async fn deployment_diagram() {
    let f = fixture().await;
    let d = build(&f, "deployment").await;
    assert_eq!(object(&d, "Db")["type"], "Device");
    golden(&f, &d, "deployment").await;
}

#[tokio::test]
async fn use_case_diagram() {
    let f = fixture().await;
    let d = build(&f, "use-case").await;
    let atm = object(&d, "ATM");
    for uc in ["Withdraw", "Authenticate"] {
        assert!(inside(atm, object(&d, uc)), "{uc} inside the boundary");
    }
    for actor in ["Customer", "Bank"] {
        assert!(!inside(atm, object(&d, actor)), "{actor} outside");
    }
    golden(&f, &d, "use-case").await;
}

#[tokio::test]
async fn activity_diagram() {
    let f = fixture().await;
    let d = build(&f, "activity").await;
    let (customer, shop) = (object(&d, "Customer"), object(&d, "Shop"));
    // Swimlanes are adjacent and equally wide.
    assert_eq!(bottom(customer), n(shop, "y"));
    assert_eq!(n(customer, "width"), n(shop, "width"));
    for (lane, nodes) in [
        (customer, &["start", "Place order"][..]),
        (shop, &["Receive", "ok?", "Ship", "Reject", "m", "end"][..]),
    ] {
        for node in nodes {
            assert!(inside(lane, object(&d, node)), "{node} in its lane");
        }
    }
    // Initial and final are pseudostates of their kind, the pin is on its
    // Action's border.
    let start_node = element(&f, object(&d, "start")).await;
    assert_eq!(start_node["type"], "StateNode");
    let action = object(&d, "Place order");
    let pin = object(&d, "order");
    let cx = n(pin, "x") + n(pin, "width") / 2;
    assert!(
        (cx - right(action)).abs() <= 1,
        "the output pin sits on the right edge"
    );
    golden(&f, &d, "activity").await;
}

#[tokio::test]
async fn state_machine_diagram() {
    let f = fixture().await;
    let d = build(&f, "state-machine").await;
    let busy = object(&d, "Busy");
    for sub in ["Working", "Paused"] {
        assert!(inside(busy, object(&d, sub)), "{sub} inside Busy");
    }
    golden(&f, &d, "state-machine").await;
}

#[tokio::test]
async fn sequence_diagram() {
    let f = fixture().await;
    let d = build(&f, "sequence").await;
    // Messages are bound to the diagram, in order, below each other, and
    // are not drawn as links.
    let messages = d["messages"].as_array().unwrap();
    let kinds: Vec<&str> = messages
        .iter()
        .map(|m| m["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "synchronous",
            "synchronous",
            "reply",
            "synchronous",
            "delete",
            "asynchronous",
            "create",
            "reply"
        ]
    );
    let ys: Vec<i64> = messages.iter().map(|m| m["y"].as_i64().unwrap()).collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "{ys:?}");
    assert!(
        d["links"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["type"] == "NoteLink"),
        "{d}"
    );
    // Lifelines side by side, heads at one height, stems below the last
    // message; the created one starts at its create message.
    let lanes = ["Shopper", "web", "Stock", "Payment", "Receipt"];
    for pair in lanes.windows(2) {
        assert!(
            right(object(&d, pair[0])) < n(object(&d, pair[1]), "x"),
            "{pair:?}"
        );
    }
    let last = *ys.last().unwrap();
    for lane in &lanes[..4] {
        assert_eq!(n(object(&d, lane), "y"), n(object(&d, "Shopper"), "y"));
        assert!(bottom(object(&d, lane)) > last, "{lane} reaches the end");
    }
    // The created lifeline is stored with its head at the top margin, as
    // Enterprise Architect stores it; it is drawn centred on its message.
    let receipt = object(&d, "Receipt");
    assert_eq!(n(receipt, "y"), n(object(&d, "Shopper"), "y"));
    assert!(bottom(receipt) > last);
    // The fragments hold their messages: alt the second to fifth, loop the
    // sixth.
    let alt = object(&d, "available");
    assert!(ys[1..5].iter().all(|&y| y > n(alt, "y") && y < bottom(alt)));
    assert!(ys[5] > bottom(alt) && ys[0] < n(alt, "y"));
    let retry = object(&d, "retry");
    assert!(ys[5] > n(retry, "y") && ys[5] < bottom(retry));
    let fragment = element(&f, alt).await;
    assert_eq!(fragment["type"], "InteractionFragment");
    // The ref comes after the first message.
    let reference = object(&d, "Authenticate");
    assert!(n(reference, "y") > ys[0] && bottom(reference) < n(alt, "y"));
    // It covers the lifelines there are at its height, not Receipt,
    // which is created below it, and is drawn in front of them.
    assert!(
        right(reference) < n(receipt, "x"),
        "{reference} spans {receipt}"
    );
    for lane in lanes {
        assert!(n(reference, "z") < n(object(&d, lane), "z"), "{lane}");
    }
    golden(&f, &d, "sequence").await;
}

/// A ref spans just the lifelines it is said to cover, with the border
/// fragments have, in front of them.
#[tokio::test]
async fn sequence_ref_covers_its_lifelines() {
    let f = fixture().await;
    let result = f
        .call(
            "diagram_build",
            json!({
                "package": "Model/A",
                "name": "Covers",
                "type": "Sequence",
                "image": "none",
                "elements": [
                    {"name": "A", "type": "Actor"},
                    {"name": "B", "type": "Lifeline"},
                    {"name": "C", "type": "Lifeline"},
                    {"name": "D", "type": "Lifeline"},
                    {"name": "Login", "type": "InteractionUse", "after": 1, "covers": ["B", "C"]}
                ],
                "connectors": [
                    {"type": "Message", "source": "A", "target": "B", "name": "start"},
                    {"type": "Message", "source": "B", "target": "D", "name": "go"}
                ]
            }),
        )
        .await;
    assert_eq!(result.is_error, Some(false), "{}", text(&result));
    let id = result.structured_content.unwrap()["diagram"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let d = f.ok("diagram_get", json!({"item": id})).await;
    let login = object(&d, "Login");
    assert_eq!(n(login, "x"), n(object(&d, "B"), "x") - 10);
    assert_eq!(right(login), right(object(&d, "C")) + 10);
    for lane in ["A", "B", "C", "D"] {
        assert!(n(login, "z") < n(object(&d, lane), "z"), "{lane}");
    }
    // Something that is not a lifeline of the diagram cannot be covered.
    let result = f
        .call(
            "diagram_build",
            json!({
                "package": "Model/A",
                "name": "Bad covers",
                "type": "Sequence",
                "image": "none",
                "elements": [
                    {"name": "E", "type": "Lifeline"},
                    {"name": "Logout", "type": "InteractionUse", "covers": ["Logout"]}
                ]
            }),
        )
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(
        text(&result).contains("not a lifeline"),
        "{}",
        text(&result)
    );
}

#[tokio::test]
async fn communication_diagram() {
    let f = fixture().await;
    let d = build(&f, "communication").await;
    assert_eq!(d["messages"].as_array().unwrap().len(), 3);
    // The Messages ride on the Associations made between their ends
    // (FR-UML-221): ui to orders, orders to db.
    assert_eq!(d["links"].as_array().unwrap().len(), 2);
    golden(&f, &d, "communication").await;
}

#[tokio::test]
async fn interaction_overview_diagram() {
    let f = fixture().await;
    let d = build(&f, "interaction-overview").await;
    assert_eq!(object(&d, "Login")["type"], "InteractionOccurrence");
    assert_eq!(d["links"].as_array().unwrap().len(), 5);
    golden(&f, &d, "interaction-overview").await;
}

#[tokio::test]
async fn custom_diagram() {
    let f = fixture().await;
    let d = build(&f, "custom").await;
    assert_eq!(object(&d, "R1")["type"], "Requirement");
    golden(&f, &d, "custom").await;
}

#[tokio::test]
async fn profile_diagram() {
    let f = fixture().await;
    let d = build(&f, "profile").await;
    assert_eq!(d["type"], "Logical");
    // Metaclasses above the stereotypes extending them.
    assert!(bottom(object(&d, "Class")) < n(object(&d, "Entity"), "y"));
    let entity = element(&f, object(&d, "Entity")).await;
    assert_eq!(entity["stereotypes"][0], "stereotype");
    golden(&f, &d, "profile").await;
}

/// The same sequence diagram as a code mode script: lifelines, a
/// fragment and messages created one by one, then laid out.
#[tokio::test]
async fn sequence_diagram_by_script() {
    let f = fixture().await;
    let script = "\
        const d = oa.diagram_create({owner: 'Model/A', type: 'Sequence', name: 'Login'}).id;\n\
        const ids = {};\n\
        for (const [name, type] of [['User', 'Actor'], ['App', 'Lifeline'], ['Auth', 'Lifeline']]) {\n\
          ids[name] = oa.element_create({owner: 'Model/A', type, name, diagram: d}).id;\n\
        }\n\
        oa.connector_create({type: 'Message', source: ids.User, target: ids.App, name: 'login',\n\
                             arguments: 'user, password'});\n\
        const opt = oa.element_create({owner: 'Model/A', type: 'CombinedFragment', name: 'valid',\n\
                                       operator: 'opt', operands: ['password set'], diagram: d}).id;\n\
        oa.connector_create({type: 'Message', source: ids.App, target: ids.Auth, name: 'check',\n\
                             fragment: opt});\n\
        oa.connector_create({type: 'Message', source: ids.Auth, target: ids.App, name: 'token',\n\
                             kind: 'reply', fragment: opt});\n\
        oa.connector_create({type: 'Message', source: ids.App, target: ids.User, name: 'welcome',\n\
                             kind: 'reply'});\n\
        oa.diagram_layout({diagram: d});\n\
        return d;";
    let out = f
        .ok(
            "code_run",
            json!({"name": "Login sequence", "code": script}),
        )
        .await;
    let id = out["result"].as_str().unwrap().to_owned();
    let d = f.ok("diagram_get", json!({"item": id})).await;
    let messages = d["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 4);
    let ys: Vec<i64> = messages.iter().map(|m| m["y"].as_i64().unwrap()).collect();
    let opt = object(&d, "valid");
    assert!(ys[1] > n(opt, "y") && ys[2] < bottom(opt), "{ys:?} {opt}");
    assert!(ys[0] < n(opt, "y") && ys[3] > bottom(opt), "{ys:?} {opt}");
    golden(&f, &d, "sequence-script").await;
}

#[tokio::test]
async fn timing_diagram() {
    let f = fixture().await;
    let d = build(&f, "timing").await;
    // Lifelines stacked top down in the order given, one width, sharing
    // their borders, as Enterprise Architect stacks them; the ruler of the
    // lowest is drawn below its rectangle.
    let lanes = ["User", "ACSystem", "UserAccepted"];
    for pair in lanes.windows(2) {
        let (a, b) = (object(&d, pair[0]), object(&d, pair[1]));
        assert_eq!(bottom(a) - 1, n(b, "y"), "{pair:?}");
        assert_eq!(n(a, "width"), n(b, "width"));
        assert_eq!(n(a, "x"), n(b, "x"));
    }
    assert_eq!(n(object(&d, "User"), "height"), 120, "three states");
    assert_eq!(n(object(&d, "ACSystem"), "height"), 90, "two states");
    assert_eq!(n(object(&d, "UserAccepted"), "height"), 90, "a value");
    let value = element(&f, object(&d, "UserAccepted")).await;
    assert_eq!(value["type"], "TimeLine");
    // An agent reads the states and transitions back.
    let user = element(&f, object(&d, "User")).await;
    assert_eq!(
        user["timeline"]["states"],
        json!(["WaitAccess", "WaitCard", "Idle"]),
        "{user}"
    );
    assert_eq!(user["timeline"]["transitions"][0]["state"], "Idle");
    let messages = d["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(d["links"].as_array().unwrap().len(), 0);
    // A transition naming an unknown state is refused with the states.
    let bad = f
        .call(
            "element_create",
            json!({"owner": "Model/A", "type": "StateLifeline", "name": "X",
                   "states": ["on", "off"], "transitions": [{"time": 1, "state": "of"}]}),
        )
        .await;
    assert_eq!(bad.is_error, Some(true));
    assert!(text(&bad).contains("on, off"), "{}", text(&bad));
    golden(&f, &d, "timing").await;
}

/// The sequence diagram example of `docs/mcp.md`, run as printed: the
/// messages are bound to the diagram in order and draw as a sequence
/// diagram.
#[tokio::test]
async fn sequence_diagram_of_the_docs() {
    let f = fixture().await;
    let doc =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/mcp.md"))
            .unwrap();
    let code = doc
        .split("### A sequence diagram")
        .nth(1)
        .and_then(|s| s.split("```js\n").nth(1))
        .and_then(|s| s.split("```").next())
        .expect("the sequence example");
    let out = f.ok("code_run", json!({"code": code})).await;
    assert_eq!(out["result"], 5, "{out}");
    let d = f
        .ok("diagram_get", json!({"item": "Model/Checkout/Checkout"}))
        .await;
    let kinds: Vec<&str> = d["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "synchronous",
            "synchronous",
            "reply",
            "asynchronous",
            "reply"
        ]
    );
    assert_eq!(d["links"].as_array().unwrap().len(), 0, "{d}");
    let lanes = ["Customer", "Web Shop", "Payment Service", "Warehouse"];
    for pair in lanes.windows(2) {
        let (a, b) = (object(&d, pair[0]), object(&d, pair[1]));
        assert!(right(a) < n(b, "x"), "{pair:?}");
        assert_eq!(n(a, "y"), n(b, "y"), "{pair:?}");
    }
    golden(&f, &d, "sequence-docs").await;
}

/// A sequence diagram built one tool call at a time, without a layout
/// call: every message still draws, below the previous one, and a
/// created lifeline starts at its create message.
#[tokio::test]
async fn sequence_diagram_by_tool_calls() {
    let f = fixture().await;
    f.ok(
        "diagram_create",
        json!({"owner": "Model/A", "type": "Sequence", "name": "Login"}),
    )
    .await;
    for (name, kind) in [
        ("User", "Actor"),
        ("App", "Lifeline"),
        ("Auth", "Lifeline"),
        ("Session", "Lifeline"),
    ] {
        f.ok(
            "element_create",
            json!({"owner": "Model/A", "type": kind, "name": name,
                   "diagram": "Model/A/Login"}),
        )
        .await;
    }
    for (source, target, name, more) in [
        (
            "User",
            "App",
            "login",
            json!({"arguments": "user, password"}),
        ),
        ("App", "Auth", "verify", json!({})),
        ("Auth", "Auth", "hash", json!({})),
        ("Auth", "App", "ok", json!({"kind": "reply"})),
        ("App", "Session", "open", json!({"kind": "create"})),
        ("App", "User", "welcome", json!({"kind": "asynchronous"})),
        ("App", "Session", "close", json!({"kind": "delete"})),
    ] {
        let mut args = json!({"type": "Message", "source": format!("Model/A/{source}"),
                              "target": format!("Model/A/{target}"), "name": name});
        for (k, v) in more.as_object().unwrap() {
            args[k] = v.clone();
        }
        f.ok("connector_create", args).await;
    }
    let d = f.ok("diagram_get", json!({"item": "Model/A/Login"})).await;
    let messages = d["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 7);
    let ys: Vec<i64> = messages.iter().map(|m| m["y"].as_i64().unwrap()).collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "{ys:?}");
    assert_eq!(d["links"].as_array().unwrap().len(), 0, "{d}");
    let session = object(&d, "Session");
    // Stored at the top margin like the others (drawn at its message).
    assert_eq!(n(session, "y"), 50, "stored at the top margin");
    assert!(ys[4] > 50);
    golden(&f, &d, "sequence-tool-calls").await;
}

/// Literals added later to an Enumeration, one tool call at a time, are
/// literals too; a typed attribute, an attribute of a Class and an
/// operation keep their usual defaults.
#[tokio::test]
async fn feature_defaults() {
    let f = fixture().await;
    for (kind, name) in [("Enumeration", "Color"), ("Class", "Lamp")] {
        f.ok(
            "element_create",
            json!({"owner": "Model/A", "type": kind, "name": name}),
        )
        .await;
    }
    f.ok(
        "feature_add",
        json!({"owner": "Model/A/Color", "attributes": [{"name": "Red"}, {"name": "code", "type": "String"}]}),
    )
    .await;
    f.ok(
        "feature_add",
        json!({"owner": "Model/A/Lamp", "attributes": [{"name": "watts"}],
               "operations": [{"name": "toggle"}]}),
    )
    .await;
    let color = f.ok("element_get", json!({"item": "Model/A/Color"})).await;
    assert_eq!(color["attributes"][0]["is_literal"], true, "{color}");
    assert_eq!(color["attributes"][0]["type"].as_str().unwrap_or(""), "");
    assert_eq!(color["attributes"][1]["type"], "String", "{color}");
    assert_ne!(color["attributes"][1]["is_literal"], true, "{color}");
    let lamp = f.ok("element_get", json!({"item": "Model/A/Lamp"})).await;
    assert_eq!(lamp["attributes"][0]["type"], "int", "{lamp}");
    assert_eq!(lamp["operations"][0]["return_type"], "void", "{lamp}");
}

/// Transitions both ways between two states draw as two parallel lines
/// with their own labels, not on top of each other.
#[tokio::test]
async fn parallel_transitions() {
    let f = fixture().await;
    let result = f
        .call(
            "diagram_build",
            json!({"package": "Model/A", "name": "Door", "type": "State Machine", "image": "none",
                   "elements": [{"name": "Closed", "type": "State"}, {"name": "Opened", "type": "State"}],
                   "connectors": [
                       {"type": "Transition", "source": "Closed", "target": "Opened", "name": "open"},
                       {"type": "Transition", "source": "Opened", "target": "Closed", "name": "close"}]}),
        )
        .await;
    assert_eq!(result.is_error, Some(false), "{}", text(&result));
    let d = f.ok("diagram_get", json!({"item": "Model/A/Door"})).await;
    assert_eq!(d["links"].as_array().unwrap().len(), 2, "{d}");
    golden(&f, &d, "parallel-transitions").await;
}
