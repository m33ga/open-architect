//! Content sized placement, automatic layout, diagram copies and display
//! options (FR-MCP-061, FR-MCP-062, FR-MCP-065, FR-MCP-067).

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::sync::Arc;

use oa_app::{Command, DiagramDetails, ObjectDetails, Ref, Session};
use oa_render::Renderer;
use oa_text::FontDb;

fn commands(json: &str) -> Vec<Command> {
    serde_json::from_str(json).unwrap()
}

fn measured_session() -> Session {
    let mut s = Session::in_memory().unwrap();
    s.set_renderer(Some(Arc::new(Renderer::new(FontDb::bundled()))));
    s
}

/// A package with a small class hierarchy, an association and a note,
/// all placed on one class diagram without coordinates.
fn shop(s: &mut Session) -> DiagramDetails {
    let batch = commands(
        r#"[
        {"op": "create_package", "parent": "Model", "name": "Shop", "as": "p"},
        {"op": "create_element", "owner": "$p", "type": "Class", "name": "Payment",
         "is_abstract": true, "as": "payment",
         "attributes": [{"name": "amount", "type": "Money"}, {"name": "paidAt", "type": "DateTime"}],
         "operations": [{"name": "authorize", "return_type": "Boolean"}]},
        {"op": "create_element", "owner": "$p", "type": "Class", "name": "CardPayment", "as": "card",
         "attributes": [{"name": "cardNumberWithAVeryLongName", "type": "String"}]},
        {"op": "create_element", "owner": "$p", "type": "Class", "name": "CashPayment", "as": "cash"},
        {"op": "create_element", "owner": "$p", "type": "Class", "name": "Order", "as": "order"},
        {"op": "create_element", "owner": "$p", "type": "Note", "name": "",
         "notes": "Payments are immutable.", "as": "note"},
        {"op": "create_connector", "type": "Generalization", "source": "$card", "target": "$payment"},
        {"op": "create_connector", "type": "Generalization", "source": "$cash", "target": "$payment"},
        {"op": "create_connector", "type": "Association", "source": "$order", "target": "$payment",
         "target_end": {"multiplicity": "0..*", "role": "payments"}},
        {"op": "create_connector", "type": "NoteLink", "source": "$note", "target": "$payment"},
        {"op": "create_diagram", "owner": "$p", "type": "Logical", "name": "Payments", "as": "d"},
        {"op": "add_to_diagram", "diagram": "$d", "elements": [
            {"element": "$payment"}, {"element": "$card"}, {"element": "$cash"},
            {"element": "$order"}, {"element": "$note"}]}
    ]"#,
    );
    s.execute_batch("shop", &batch).unwrap();
    s.query()
        .diagram(&Ref::parse("Model/Shop/Payments"))
        .unwrap()
}

fn object<'a>(d: &'a DiagramDetails, name: &str) -> &'a ObjectDetails {
    d.objects.iter().find(|o| o.element.name == name).unwrap()
}

fn overlap(a: &ObjectDetails, b: &ObjectDetails) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// FR-MCP-062: an omitted size is the type's default enlarged to fit the
/// content; nothing overlaps.
#[test]
fn fr_mcp_062_placement_sizes_objects_to_their_content() {
    let mut s = measured_session();
    let d = shop(&mut s);
    let payment = object(&d, "Payment");
    assert!(payment.height > 70, "{payment:?}");
    let card = object(&d, "CardPayment");
    assert!(
        card.width > 90,
        "the long attribute widens the class: {card:?}"
    );
    let cash = object(&d, "CashPayment");
    assert_eq!(
        (cash.width, cash.height),
        (90, 70),
        "an empty class keeps its default"
    );
    for (i, a) in d.objects.iter().enumerate() {
        for b in &d.objects[i + 1..] {
            assert!(!overlap(a, b), "{a:?} overlaps {b:?}");
        }
    }
    // Without a renderer the type default applies.
    let mut plain = Session::in_memory().unwrap();
    let d = shop(&mut plain);
    let payment = object(&d, "Payment");
    assert_eq!((payment.width, payment.height), (90, 70));
}

/// FR-MCP-065, FR-DGM-626: generalization trees go upward, notes sit
/// beside their element, links are re-routed, one undo restores it all.
#[test]
fn fr_mcp_065_layout_builds_a_tidy_tree_and_undoes_in_one_step() {
    let mut s = measured_session();
    let before = shop(&mut s);
    s.execute(&Command::LayoutDiagram {
        diagram: Ref::parse("Model/Shop/Payments"),
        elements: Vec::new(),
        options: oa_app::LayoutSpec::default(),
    })
    .unwrap();
    let d = s
        .query()
        .diagram(&Ref::parse("Model/Shop/Payments"))
        .unwrap();
    let (payment, card, cash, order, note) = (
        object(&d, "Payment"),
        object(&d, "CardPayment"),
        object(&d, "CashPayment"),
        object(&d, "Order"),
        d.objects
            .iter()
            .find(|o| o.element.item_type == "Note")
            .unwrap(),
    );
    for child in [card, cash] {
        assert!(
            child.y >= payment.y + payment.height + 40,
            "{child:?} below {payment:?}"
        );
    }
    assert!(
        order.y + order.height < payment.y,
        "the association source is above"
    );
    assert_eq!(
        note.y, payment.y,
        "the note shares the layer of its element"
    );
    let centre = |o: &ObjectDetails| o.x + o.width / 2;
    let children = i64::midpoint(centre(card), centre(cash));
    assert!(
        (centre(payment) - children).abs() <= 2,
        "the parent is centred"
    );
    for (i, a) in d.objects.iter().enumerate() {
        for b in &d.objects[i + 1..] {
            assert!(!overlap(a, b), "{a:?} overlaps {b:?}");
        }
        assert!(a.x >= 30 && a.y >= 30, "{a:?}");
    }
    let generalizations: Vec<_> = d
        .links
        .iter()
        .filter(|l| l.connector_type == "Generalization")
        .collect();
    assert_eq!(generalizations.len(), 2);
    let link = s
        .model()
        .diagram_links(s.model().find_diagram(&d.summary.guid).unwrap().unwrap().id)
        .unwrap();
    assert!(
        link.iter().filter(|l| l.style.tree() == Some("V")).count() == 2,
        "generalizations take the vertical tree style"
    );
    assert_eq!(s.undo_names()[0], "Layout diagram");
    s.undo().unwrap();
    let restored = s
        .query()
        .diagram(&Ref::parse("Model/Shop/Payments"))
        .unwrap();
    assert_eq!(restored.objects, before.objects);
}

/// FR-MCP-065: a selection keeps its corner and leaves the rest alone.
#[test]
fn fr_mcp_065_layout_of_a_selection() {
    let mut s = measured_session();
    let before = shop(&mut s);
    let corner = {
        let a = object(&before, "CardPayment");
        let b = object(&before, "CashPayment");
        (a.x.min(b.x), a.y.min(b.y))
    };
    s.execute(&Command::LayoutDiagram {
        diagram: Ref::parse("Model/Shop/Payments"),
        elements: vec![
            Ref::parse("Model/Shop/CardPayment"),
            Ref::parse("Model/Shop/CashPayment"),
        ],
        options: oa_app::LayoutSpec::default(),
    })
    .unwrap();
    let after = s
        .query()
        .diagram(&Ref::parse("Model/Shop/Payments"))
        .unwrap();
    assert_eq!(object(&after, "Payment"), object(&before, "Payment"));
    let a = object(&after, "CardPayment");
    let b = object(&after, "CashPayment");
    assert_eq!((a.x.min(b.x), a.y.min(b.y)), corner);
    let error = s
        .execute(&Command::LayoutDiagram {
            diagram: Ref::parse("Model/Shop/Payments"),
            elements: vec![Ref::parse("Model")],
            options: oa_app::LayoutSpec::default(),
        })
        .unwrap_err();
    assert!(error.to_string().contains("model root"), "{error}");
}

/// FR-MCP-061, FR-DGM-058: shallow copies show the same elements, deep
/// copies new ones with their features and connectors.
#[test]
fn fr_mcp_061_shallow_and_deep_diagram_copies() {
    let mut s = measured_session();
    let original = shop(&mut s);
    let batch = commands(
        r#"[
        {"op": "copy_diagram", "diagram": "Model/Shop/Payments", "name": "Shallow"},
        {"op": "copy_diagram", "diagram": "Model/Shop/Payments", "name": "Deep", "deep": true}
    ]"#,
    );
    s.execute_batch("copies", &batch).unwrap();
    let shallow = s
        .query()
        .diagram(&Ref::parse("Model/Shop/Shallow"))
        .unwrap();
    let deep = s.query().diagram(&Ref::parse("Model/Shop/Deep")).unwrap();
    let guids = |d: &DiagramDetails| {
        let mut v: Vec<_> = d.objects.iter().map(|o| o.element.guid.clone()).collect();
        v.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        v
    };
    assert_eq!(guids(&shallow), guids(&original));
    assert_eq!(shallow.links.len(), original.links.len());
    assert!(guids(&deep).iter().all(|g| !guids(&original).contains(g)));
    assert_eq!(
        deep.links.len(),
        original.links.len(),
        "connectors are copied"
    );
    let geometry = |d: &DiagramDetails| {
        let mut v: Vec<_> = d
            .objects
            .iter()
            .map(|o| (o.element.name.clone(), o.x, o.y, o.width, o.height))
            .collect();
        v.sort();
        v
    };
    assert_eq!(
        geometry(&deep),
        geometry(&original),
        "the layout is reproduced"
    );
    let copied = deep
        .objects
        .iter()
        .find(|o| o.element.name == "Payment")
        .unwrap();
    let details = s
        .query()
        .element(&Ref::Guid(copied.element.guid.clone()))
        .unwrap();
    assert_eq!(details.attributes.len(), 2);
    assert_eq!(details.operations.len(), 1);
    // Moving an object on the copy leaves the original alone. The deep
    // copy created a second Order in the package, so paths are ambiguous.
    s.execute(&Command::MoveDiagramObject {
        diagram: Ref::parse("Model/Shop/Shallow"),
        element: Ref::Guid(object(&original, "Order").element.guid.clone()),
        x: Some(999),
        y: None,
        width: None,
        height: None,
        z_order: None,
    })
    .unwrap();
    let again = s
        .query()
        .diagram(&Ref::parse("Model/Shop/Payments"))
        .unwrap();
    assert_eq!(object(&again, "Order"), object(&original, "Order"));
}

/// FR-MCP-067: diagram display options and connector label visibility.
#[test]
fn fr_mcp_067_display_options() {
    let mut s = measured_session();
    shop(&mut s);
    let batch = commands(
        r#"[
        {"op": "update_diagram", "diagram": "Model/Shop/Payments",
         "show_attributes": false, "show_tags": true, "parameter_detail": 2,
         "suppress_connector_labels": true}
    ]"#,
    );
    s.execute_batch("options", &batch).unwrap();
    let d = s
        .model()
        .find_diagram(
            &s.query()
                .diagram(&Ref::parse("Model/Shop/Payments"))
                .unwrap()
                .summary
                .guid,
        )
        .unwrap()
        .unwrap();
    assert_eq!(d.options.get("HideAtts"), Some("1"));
    assert_eq!(d.options.get("ShowTags"), Some("1"));
    assert_eq!(d.options.get("OpParams"), Some("2"));
    assert_eq!(d.style_ex.get("SuppConnectorLabels"), Some("1"));
    let scene = s
        .query()
        .diagram_scene(&Ref::parse("Model/Shop/Payments"))
        .unwrap()
        .scene;
    assert!(!scene.options.shapes.show_attributes);
    assert!(scene.options.suppress_connector_labels);
    let bad = commands(
        r#"[{"op": "update_diagram", "diagram": "Model/Shop/Payments", "parameter_detail": 7}]"#,
    );
    assert!(s.execute_batch("bad", &bad).is_err());
}
