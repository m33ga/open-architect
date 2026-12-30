//! The comparison report: `report.json` and `report.html`.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{Value, json};

/// One compared diagram, as the report lists it.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    /// `Diagram_ID`.
    pub(crate) id: i64,
    /// GUID.
    pub(crate) guid: String,
    /// Browser path.
    pub(crate) path: String,
    /// Enterprise Architect's diagram type.
    pub(crate) diagram_type: String,
    /// Directory of the diagram's images, relative to the report.
    pub(crate) dir: String,
    /// The comparison numbers, or why there are none.
    pub(crate) outcome: Outcome,
}

/// What comparing one diagram gave.
#[derive(Debug, Clone)]
pub(crate) enum Outcome {
    /// The numbers (see `diff::Comparison::to_json`) and the badness.
    Compared(Value, f64),
    /// Open Architect could not export the diagram.
    Failed(String),
}

impl Entry {
    fn badness(&self) -> f64 {
        match &self.outcome {
            Outcome::Compared(_, badness) => *badness,
            Outcome::Failed(_) => f64::INFINITY,
        }
    }

    fn to_json(&self) -> Value {
        let mut value = json!({
            "id": self.id,
            "guid": self.guid,
            "path": self.path,
            "type": self.diagram_type,
            "images": {
                "ea": format!("{}/ea.png", self.dir),
                "oa": format!("{}/oa.png", self.dir),
                "sideBySide": format!("{}/side.png", self.dir),
                "difference": format!("{}/diff.png", self.dir),
                "overlay": format!("{}/overlay.png", self.dir),
            },
        });
        match &self.outcome {
            Outcome::Compared(numbers, _) => value["comparison"] = numbers.clone(),
            Outcome::Failed(message) => value["error"] = json!(message),
        }
        value
    }
}

/// Sorts the entries worst first and writes `report.json` and
/// `report.html` into `out`.
pub(crate) fn write(
    out: &Path,
    title: &str,
    settings: &Value,
    entries: &mut [Entry],
) -> Result<()> {
    entries.sort_by(|a, b| b.badness().total_cmp(&a.badness()).then(a.id.cmp(&b.id)));
    let report = json!({
        "project": title,
        "exportSettings": settings,
        "summary": summary(entries),
        "diagrams": entries.iter().map(Entry::to_json).collect::<Vec<_>>(),
    });
    let json_file = out.join("report.json");
    std::fs::write(&json_file, serde_json::to_string_pretty(&report)?)
        .with_context(|| format!("writing {}", json_file.display()))?;
    let html_file = out.join("report.html");
    std::fs::write(
        &html_file,
        html(title, settings, &report["summary"], entries),
    )
    .with_context(|| format!("writing {}", html_file.display()))?;
    Ok(())
}

/// Per diagram type: how many diagrams, how many have the right size,
/// how many are identical, and the mean of the main ratios.
pub(crate) fn summary(entries: &[Entry]) -> Value {
    let mut types: Vec<String> = entries.iter().map(|e| e.diagram_type.clone()).collect();
    types.sort();
    types.dedup();
    let mut rows = Vec::new();
    for t in types
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("all"))
    {
        let group: Vec<&Entry> = entries
            .iter()
            .filter(|e| t == "all" || e.diagram_type == t)
            .collect();
        let compared: Vec<&Value> = group
            .iter()
            .filter_map(|e| match &e.outcome {
                Outcome::Compared(v, _) => Some(v),
                Outcome::Failed(_) => None,
            })
            .collect();
        let count = |f: &dyn Fn(&Value) -> bool| compared.iter().filter(|v| f(v)).count();
        #[expect(clippy::cast_precision_loss, reason = "a handful of diagrams")]
        let mean = |key: &dyn Fn(&Value) -> f64| {
            compared.iter().map(|v| key(v)).sum::<f64>() / compared.len().max(1) as f64
        };
        // The scale Enterprise Architect drew at, across and down.
        let scales: Vec<f64> = compared
            .iter()
            .flat_map(|v| {
                let s = &v["geometry"]["ea"]["scale"];
                [s[0].as_f64(), s[1].as_f64()]
            })
            .flatten()
            .collect();
        let ea_scale = (!scales.is_empty()).then(|| {
            [
                scales.iter().copied().fold(f64::INFINITY, f64::min),
                scales.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ]
        });
        rows.push(json!({
            "type": t,
            "eaScale": ea_scale,
            "diagrams": group.len(),
            "failed": group.len() - compared.len(),
            "sameSize": count(&|v| v["size"]["equal"].as_bool() == Some(true)),
            "shifted": count(&|v| v["alignment"]["shifted"].as_bool() == Some(true)),
            "identical": count(&|v| {
                v["size"]["equal"].as_bool() == Some(true)
                    && v["shape"]["mismatches"].as_u64() == Some(0)
                    && v["colour"]["mismatches"].as_u64() == Some(0)
            }),
            "meanExact": round(mean(&|v| v["exact"].as_f64().unwrap_or(0.0))),
            "meanWithinTolerance": round(mean(&|v| v["withinTolerance"].as_f64().unwrap_or(0.0))),
            "meanNeighbourhood": round(mean(&|v| v["neighbourhood"].as_f64().unwrap_or(0.0))),
            "meanColourDelta": round(mean(&|v| v["colour"]["meanDelta"].as_f64().unwrap_or(0.0))),
            "meanShapeRegions": round(mean(&|v| v["shape"]["regions"].as_f64().unwrap_or(0.0))),
        }));
    }
    Value::Array(rows)
}

fn round(v: f64) -> f64 {
    (v * 1e4).round() / 1e4
}

/// Escapes text for HTML.
pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const STYLE: &str = "body{font:14px system-ui,sans-serif;margin:24px;color:#222}\
table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:4px 8px;vertical-align:top;text-align:left}\
th{background:#f4f4f4}td.n{text-align:right;font-variant-numeric:tabular-nums}\
img{max-width:320px;max-height:240px;border:1px solid #ddd;display:block}\
.bad{color:#b00020;font-weight:600}.path{max-width:260px;word-break:break-word}";

/// The summary table as HTML rows.
pub(crate) fn summary_table(summary: &Value) -> String {
    let mut html = String::from(
        "<table><tr><th>Type</th><th>Diagrams</th><th>Failed</th><th>Same size</th>\
         <th>Shifted</th><th>Identical</th><th>Exact</th><th>Within tolerance</th>\
         <th>Neighbourhood</th><th>Colour delta</th><th>Shape regions</th></tr>",
    );
    for row in summary.as_array().into_iter().flatten() {
        let _ = write!(
            html,
            "<tr><td>{}</td><td class=n>{}</td><td class=n>{}</td><td class=n>{}</td>\
             <td class=n>{}</td><td class=n>{}</td><td class=n>{:.4}</td><td class=n>{:.4}</td>\
             <td class=n>{:.4}</td><td class=n>{:.2}</td><td class=n>{:.1}</td></tr>",
            escape(row["type"].as_str().unwrap_or_default()),
            row["diagrams"],
            row["failed"],
            row["sameSize"],
            row["shifted"],
            row["identical"],
            row["meanExact"].as_f64().unwrap_or(0.0),
            row["meanWithinTolerance"].as_f64().unwrap_or(0.0),
            row["meanNeighbourhood"].as_f64().unwrap_or(0.0),
            row["meanColourDelta"].as_f64().unwrap_or(0.0),
            row["meanShapeRegions"].as_f64().unwrap_or(0.0),
        );
    }
    html.push_str("</table>");
    html
}

/// The numbers cell of a compared diagram.
fn numbers_cell(v: &Value) -> String {
    let size = if v["size"]["equal"].as_bool() == Some(true) {
        format!("{} x {}", v["size"]["ea"][0], v["size"]["ea"][1])
    } else {
        format!(
            "<span class=bad>EA {} x {}, OA {} x {}</span>",
            v["size"]["ea"][0], v["size"]["ea"][1], v["size"]["oa"][0], v["size"]["oa"][1]
        )
    };
    let shift = if v["alignment"]["shifted"].as_bool() == Some(true) {
        format!(
            "<br><span class=bad>shifted by {}, {}</span>",
            v["alignment"]["offset"][0], v["alignment"]["offset"][1]
        )
    } else {
        String::new()
    };
    let region = &v["shape"]["largestRegion"];
    let geometry = &v["geometry"];
    let scale = |side: &str| {
        let s = &geometry[side]["scale"];
        if s.is_array() {
            format!(
                "{:.3} x {:.3}",
                s[0].as_f64().unwrap_or(0.0),
                s[1].as_f64().unwrap_or(0.0)
            )
        } else {
            "-".to_owned()
        }
    };
    format!(
        "size {size}{shift}<br>scale: EA {}, OA {}<br>margins: EA {}, OA {}<br>exact {:.4}<br>within tolerance {:.4}<br>\
             neighbourhood {:.4}<br>colour: mean {:.2}, max {}, {} px<br>\
             shape: {} px, {} regions, largest {} px at {}",
        scale("ea"),
        scale("oa"),
        geometry["ea"]["margins"],
        geometry["oa"]["margins"],
        v["exact"].as_f64().unwrap_or(0.0),
        v["withinTolerance"].as_f64().unwrap_or(0.0),
        v["neighbourhood"].as_f64().unwrap_or(0.0),
        v["colour"]["meanDelta"].as_f64().unwrap_or(0.0),
        v["colour"]["maxDelta"],
        v["colour"]["mismatches"],
        v["shape"]["mismatches"],
        v["shape"]["regions"],
        region["pixels"],
        region["bounds"],
    )
}

fn html(title: &str, settings: &Value, summary: &Value, entries: &[Entry]) -> String {
    let mut html = format!(
        "<!DOCTYPE html><html lang=en><meta charset=utf-8><title>{t}: Enterprise Architect \
         against Open Architect</title><style>{STYLE}</style><h1>{t}</h1>\
         <p>Enterprise Architect's images (scale {scale} percent, frame {frame}) against \
         Open Architect's (scale {oa}). Worst diagrams first. Difference image: shape mismatches \
         red, colour mismatches blue. Overlay: only in Enterprise Architect red, only in Open \
         Architect cyan.</p>",
        t = escape(title),
        scale = settings["scalePercent"],
        frame = if settings["frame"].as_bool() == Some(true) {
            "on"
        } else {
            "off"
        },
        oa = settings["openArchitectScale"],
    );
    html.push_str(&summary_table(summary));
    html.push_str(
        "<h2>Diagrams</h2><table><tr><th>Diagram</th><th>Numbers</th><th>Enterprise \
         Architect</th><th>Open Architect</th><th>Difference</th><th>Overlay</th></tr>",
    );
    for e in entries {
        let numbers = match &e.outcome {
            Outcome::Failed(message) => {
                format!(
                    "<span class=bad>Open Architect failed: {}</span>",
                    escape(message)
                )
            }
            Outcome::Compared(v, _) => numbers_cell(v),
        };
        let img = |name: &str| {
            format!(
                "<td><a href=\"{d}/{name}\"><img loading=lazy src=\"{d}/{name}\" alt=\"\"></a></td>",
                d = escape(&e.dir)
            )
        };
        let _ = write!(
            html,
            "<tr><td class=path><b>{}</b><br>{}<br>{}</td><td>{numbers}</td>{}{}{}{}</tr>",
            escape(&e.path),
            escape(&e.diagram_type),
            escape(&e.guid),
            img("ea.png"),
            img("oa.png"),
            img("diff.png"),
            img("overlay.png"),
        );
    }
    html.push_str("</table></html>\n");
    html
}
