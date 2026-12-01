//! The evaluation suite's scorer against scripted reference solutions
//! (FR-MCP-092): a correct solution scores 1, an empty project less.

use serde_json::json;

use oa_mcp::eval::{score, tasks};
use oa_mcp::{AccessLevel, ActivityLog, Fonts, OaServer, ServerConfig};

#[tokio::test]
async fn fr_mcp_092_scorer_rates_reference_solutions() {
    let dir = tempfile::tempdir().unwrap();
    let server = OaServer::start(
        ServerConfig {
            project: Some(dir.path().join("eval.qea")),
            create: true,
            access: AccessLevel::ReadWrite,
            fonts: Fonts::Bundled,
            ..ServerConfig::default()
        },
        ActivityLog::new(false),
    )
    .unwrap();
    let all = tasks().unwrap();
    let shapes = all.iter().find(|t| t.id == "shapes").unwrap().clone();
    let empty = {
        let task = shapes.clone();
        server
            .host()
            .unwrap()
            .run(move |h| score(h.session().unwrap(), &task))
            .await
            .unwrap()
    };
    assert!(empty.score < 0.01, "{empty:?}");
    // The reference solution: one diagram_build call.
    server
        .call(
            "diagram_build",
            json!({"package": "Model", "name": "Shapes", "image": "none",
                   "elements": [
                       {"name": "Shape", "is_abstract": true,
                        "operations": [{"name": "area", "return_type": "double"},
                                       {"name": "perimeter", "return_type": "double"}]},
                       {"name": "Circle"}, {"name": "Rectangle"}, {"name": "Triangle"},
                       {"name": "Square"}],
                   "connectors": [
                       {"type": "Generalization", "source": "Circle", "target": "Shape"},
                       {"type": "Generalization", "source": "Rectangle", "target": "Shape"},
                       {"type": "Generalization", "source": "Triangle", "target": "Shape"},
                       {"type": "Generalization", "source": "Square", "target": "Rectangle"}]}),
        )
        .await
        .unwrap();
    let task = shapes.clone();
    let solved = server
        .host()
        .unwrap()
        .run(move |h| score(h.session().unwrap(), &task))
        .await
        .unwrap();
    assert!((solved.score - 1.0).abs() < f64::EPSILON, "{solved:?}");
    // A partial solution scores in between.
    let composition = all
        .iter()
        .find(|t| t.id == "order-composition")
        .unwrap()
        .clone();
    server
        .call(
            "diagram_build",
            json!({"package": "Model", "name": "Orders", "image": "none",
                   "elements": [{"name": "Order"}, {"name": "OrderLine"}, {"name": "Product"}],
                   "connectors": [{"type": "Aggregation", "source": "OrderLine", "target": "Order"}]}),
        )
        .await
        .unwrap();
    let partial = server
        .host()
        .unwrap()
        .run(move |h| score(h.session().unwrap(), &composition))
        .await
        .unwrap();
    assert!(partial.score > 0.0 && partial.score < 1.0, "{partial:?}");
}
