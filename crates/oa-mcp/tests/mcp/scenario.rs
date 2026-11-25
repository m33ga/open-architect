//! End to end: a realistic class diagram built, laid out and rendered
//! through MCP calls only (FR-MCP-005, FR-MCP-065, FR-MCP-066,
//! FR-MCP-068), checked for structure and against a golden SVG.
//!
//! Set `OA_RESEARCH_DIR` to also write the PNG and SVG there for a visual
//! review; set `UPDATE_GOLDEN=1` after an intended change.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::common::{Options, start, text};

fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden")
        .join(name)
}

/// The description of an online shop domain model.
pub(crate) fn shop() -> Value {
    json!({
        "package": "Model/Shop",
        "name": "Domain model",
        "type": "Class",
        "elements": [
            {"name": "Customer", "attributes": [
                {"name": "name", "type": "String"},
                {"name": "email", "type": "String"}],
             "operations": [{"name": "placeOrder", "return_type": "Order",
                             "parameters": [{"name": "cart", "type": "Cart"}]}]},
            {"name": "Order", "attributes": [
                {"name": "number", "type": "String"},
                {"name": "placedAt", "type": "DateTime"},
                {"name": "status", "type": "OrderStatus"}],
             "operations": [{"name": "total", "return_type": "Money"},
                            {"name": "cancel"}]},
            {"name": "OrderLine", "attributes": [
                {"name": "quantity", "type": "int"},
                {"name": "price", "type": "Money"}]},
            {"name": "Product", "attributes": [
                {"name": "sku", "type": "String"},
                {"name": "title", "type": "String"},
                {"name": "price", "type": "Money"}]},
            {"name": "Payment", "is_abstract": true, "attributes": [
                {"name": "amount", "type": "Money"}],
             "operations": [{"name": "authorize", "return_type": "Boolean", "is_abstract": true}]},
            {"name": "CardPayment", "attributes": [{"name": "cardNumber", "type": "String"}]},
            {"name": "BankTransfer", "attributes": [{"name": "iban", "type": "String"}]},
            {"name": "Shippable", "type": "Interface",
             "operations": [{"name": "weight", "return_type": "Decimal"}]},
            {"name": "OrderStatus", "type": "Enumeration", "attributes": [
                {"name": "Open", "is_literal": true},
                {"name": "Paid", "is_literal": true},
                {"name": "Shipped", "is_literal": true}]}
        ],
        "connectors": [
            {"type": "Association", "source": "Customer", "target": "Order", "name": "places",
             "source_end": {"multiplicity": "1"},
             "target_end": {"multiplicity": "0..*", "role": "orders", "navigability": "navigable"}},
            {"type": "Composition", "source": "OrderLine", "target": "Order",
             "source_end": {"multiplicity": "1..*", "role": "lines"},
             "target_end": {"multiplicity": "1"}},
            {"type": "Association", "source": "OrderLine", "target": "Product",
             "target_end": {"multiplicity": "1", "navigability": "navigable"}},
            {"type": "Association", "source": "Order", "target": "Payment",
             "target_end": {"multiplicity": "0..1", "role": "payment", "navigability": "navigable"}},
            {"type": "Generalization", "source": "CardPayment", "target": "Payment"},
            {"type": "Generalization", "source": "BankTransfer", "target": "Payment"},
            {"type": "Realization", "source": "Order", "target": "Shippable"},
            {"type": "Dependency", "source": "Order", "target": "OrderStatus"}
        ],
        "notes": [{"text": "An order is paid once and never deleted.", "attach_to": ["Order"]}]
    })
}

fn overlap(a: &Value, b: &Value) -> bool {
    let n = |v: &Value, k: &str| v[k].as_i64().unwrap();
    n(a, "x") < n(b, "x") + n(b, "width")
        && n(b, "x") < n(a, "x") + n(a, "width")
        && n(a, "y") < n(b, "y") + n(b, "height")
        && n(b, "y") < n(a, "y") + n(a, "height")
}

#[tokio::test]
async fn fr_mcp_068_class_diagram_end_to_end() {
    let f = start(Options::default()).await;
    f.ok("package_create", json!({"parent": "Model", "name": "Shop"}))
        .await;
    let result = f.call("diagram_build", shop()).await;
    assert_eq!(result.is_error, Some(false), "{}", text(&result));
    let built = result.structured_content.clone().unwrap();
    let created = built["change"]["created"].as_array().unwrap();
    let count = |kind: &str| created.iter().filter(|c| c["kind"] == kind).count();
    assert_eq!(count("diagram"), 1);
    assert_eq!(count("element"), 10, "nine elements and the note");
    assert_eq!(count("attribute"), 16);
    assert_eq!(
        count("connector"),
        9,
        "eight relationships and the note link"
    );
    let image = result
        .content
        .iter()
        .find_map(|c| c.as_image())
        .expect("the result carries the image");
    assert_eq!(image.mime_type, "image/png");

    // Structure of the laid out diagram.
    let id = built["diagram"]["id"].as_str().unwrap().to_owned();
    let d = f.ok("diagram_get", json!({"item": id})).await;
    let objects = d["objects"].as_array().unwrap();
    assert_eq!(objects.len(), 10);
    assert_eq!(
        d["links"].as_array().unwrap().len(),
        9,
        "every connector is shown"
    );
    for (i, a) in objects.iter().enumerate() {
        for b in &objects[i + 1..] {
            assert!(!overlap(a, b), "{} overlaps {}", a["name"], b["name"]);
        }
    }
    let at = |name: &str| objects.iter().find(|o| o["name"] == name).unwrap();
    let bottom = |o: &Value| o["y"].as_i64().unwrap() + o["height"].as_i64().unwrap();
    for child in ["CardPayment", "BankTransfer"] {
        assert!(
            at(child)["y"].as_i64().unwrap() > bottom(at("Payment")),
            "{child} below Payment"
        );
    }
    assert!(
        at("Order")["y"].as_i64().unwrap() > bottom(at("Shippable")),
        "the interface is above"
    );
    assert!(
        at("OrderLine")["y"].as_i64().unwrap() > bottom(at("Order")),
        "the part is below the whole"
    );
    let order = f
        .ok("element_get", json!({"item": "Model/Shop/Order"}))
        .await;
    assert_eq!(order["attributes"].as_array().unwrap().len(), 3);
    let composition = order["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["type"] == "Aggregation")
        .unwrap();
    let c = f
        .ok("connector_get", json!({"item": composition["id"]}))
        .await;
    assert_eq!(c["target"]["aggregation"], "composite");
    assert_eq!(c["source"]["multiplicity"], "1..*");

    // The image, rendered by the export renderer (FR-MCP-066).
    let svg_result = f
        .call("diagram_render", json!({"diagram": id, "format": "svg"}))
        .await;
    // The first text block is the structured result; the SVG follows it.
    let svg = svg_result
        .content
        .iter()
        .filter_map(|c| c.as_text())
        .map(|t| t.text.clone())
        .find(|t| t.starts_with("<svg") || t.starts_with("<?xml"))
        .expect("an SVG text block");
    let png_result = f.call("diagram_render", json!({"diagram": id})).await;
    let png = oa_render::base64_decode(
        &png_result
            .content
            .iter()
            .find_map(|c| c.as_image())
            .unwrap()
            .data,
    )
    .unwrap();
    if let Some(dir) = std::env::var_os("OA_RESEARCH_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mcp-class-diagram.png"), &png).unwrap();
        std::fs::write(dir.join("mcp-class-diagram.svg"), &svg).unwrap();
    }
    let golden = golden("mcp-class-diagram.svg");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&golden, &svg).unwrap();
    } else {
        let expected = std::fs::read_to_string(&golden)
            .expect("golden file present; run with UPDATE_GOLDEN=1");
        assert!(
            svg == expected,
            "the rendered diagram differs from {}; rerun with UPDATE_GOLDEN=1 and review the \
             diff",
            golden.display()
        );
    }
}

/// FR-MCP-065: a 30 class diagram is laid out without overlaps.
#[tokio::test]
async fn fr_mcp_065_thirty_classes_without_overlaps() {
    let f = start(Options::default()).await;
    let mut elements = Vec::new();
    let mut connectors = Vec::new();
    for base in 0..5 {
        elements.push(json!({"name": format!("Base{base}"), "is_abstract": true,
            "attributes": [{"name": "id", "type": "int"}]}));
        for child in 0..3 {
            let name = format!("Kind{base}{child}");
            elements
                .push(json!({"name": name, "attributes": [{"name": "value", "type": "String"}]}));
            connectors.push(
                json!({"type": "Generalization", "source": name, "target": format!("Base{base}")}),
            );
        }
    }
    for service in 0..10 {
        elements.push(json!({"name": format!("Service{service}"),
            "operations": [{"name": "run", "return_type": "Boolean"}]}));
        connectors.push(
            json!({"type": "Association", "source": format!("Service{service}"),
            "target": format!("Base{}", service % 5), "target_end": {"multiplicity": "0..*"}}),
        );
        if service > 0 {
            connectors.push(
                json!({"type": "Dependency", "source": format!("Service{}", service - 1),
                "target": format!("Service{service}")}),
            );
        }
    }
    let built = f
        .ok(
            "diagram_build",
            json!({"package": "Model", "name": "Thirty", "image": "none",
            "elements": elements, "connectors": connectors}),
        )
        .await;
    let id = built["diagram"]["id"].as_str().unwrap().to_owned();
    let d = f.ok("diagram_get", json!({"item": id})).await;
    let objects = d["objects"].as_array().unwrap();
    assert_eq!(objects.len(), 30);
    for (i, a) in objects.iter().enumerate() {
        for b in &objects[i + 1..] {
            assert!(!overlap(a, b), "{} overlaps {}", a["name"], b["name"]);
        }
    }
    if let Some(dir) = std::env::var_os("OA_RESEARCH_DIR") {
        let png = f.call("diagram_render", json!({"diagram": id})).await;
        let data = &png.content.iter().find_map(|c| c.as_image()).unwrap().data;
        std::fs::write(
            PathBuf::from(dir).join("mcp-thirty-classes.png"),
            oa_render::base64_decode(data).unwrap(),
        )
        .unwrap();
    }
}
