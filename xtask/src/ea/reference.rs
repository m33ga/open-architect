//! `cargo xtask ea reference`: one of every construct, built once by
//! Enterprise Architect's automation interface and once by Open
//! Architect's MCP server from the same specification
//! (`xtask/ea/reference.json`), then compared table by table, row by row
//! and column by column.
//!
//! Also compares a project created by `open-architect new` with
//! Enterprise Architect's base project (schema, seed rows and options).

use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};

use super::mcp::McpClient;
use super::rows::{self, Snapshot};
use super::{Ea, write_json};
use crate::workspace_root;

/// The tables of the model, compared in the construct report; the rest is
/// the project baseline.
pub(crate) const MODEL_TABLES: &[&str] = &[
    "t_package",
    "t_object",
    "t_attribute",
    "t_operation",
    "t_operationparams",
    "t_connector",
    "t_diagram",
    "t_diagramobjects",
    "t_diagramlinks",
    "t_objectproperties",
    "t_attributetag",
    "t_operationtag",
    "t_connectortag",
    "t_objectconstraint",
    "t_connectorconstraint",
    "t_attributeconstraints",
    "t_xref",
    "t_taggedvalue",
];

fn s<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Copies the listed keys of `from` into a new argument object.
fn pick(from: &Value, keys: &[&str]) -> Map<String, Value> {
    let mut m = Map::new();
    for k in keys {
        if let Some(v) = from.get(*k) {
            m.insert((*k).to_owned(), v.clone());
        }
    }
    m
}

/// The GUID of the first created item of `kind` in a tool result.
fn created_id(result: &Value, kind: &str) -> Option<String> {
    match result {
        Value::Object(m) => {
            if m.get("kind").and_then(Value::as_str) == Some(kind)
                && let Some(id) = m.get("id").and_then(Value::as_str)
            {
                return Some(id.to_owned());
            }
            m.values().find_map(|v| created_id(v, kind))
        }
        Value::Array(a) => a.iter().find_map(|v| created_id(v, kind)),
        _ => None,
    }
}

/// Builds the reference constructs of `spec` in `project` through the MCP
/// server of `cli`.
pub(crate) fn build_with_open_architect(cli: &Path, spec: &Value, project: &Path) -> Result<()> {
    if project.exists() {
        std::fs::remove_file(project)?;
    }
    let mut oa = McpClient::start(cli, project)?;
    let package = s(spec, "package").context("spec: package")?;
    oa.call(
        "package_create",
        &json!({ "parent": "Model", "name": package }),
    )?;
    let root = format!("Model/{package}");
    for d in list(spec, "diagrams") {
        let name = s(d, "name").context("diagram name")?;
        let mut b = DiagramBuilder {
            oa: &mut oa,
            root: &root,
            spec: d,
            diagram: format!("{root}/{name}"),
        };
        b.oa.call(
            "diagram_create",
            &json!({ "owner": root, "type": s(d, "type"), "name": name }),
        )
        .with_context(|| format!("diagram {name}"))?;
        b.packages()?;
        b.elements()?;
        let connectors = b.connectors()?;
        b.messages()?;
        b.notes()?;
        b.links(&connectors)?;
        b.appearance()?;
    }
    oa.close()
}

/// A connector the builder created: source and target names as the spec
/// gives them, and the GUID Open Architect assigned.
type Created = (String, String, Option<String>);

/// Builds one diagram of the spec.
struct DiagramBuilder<'a> {
    oa: &'a mut McpClient,
    root: &'a str,
    spec: &'a Value,
    diagram: String,
}

impl DiagramBuilder<'_> {
    fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.root)
    }

    /// The model path of a spec element: embedded children (ports, pins,
    /// parameters, ...) live under their owner.
    fn element_path(&self, n: &str) -> String {
        list(self.spec, "embedded")
            .iter()
            .find(|e| s(e, "n") == Some(n))
            .and_then(|e| s(e, "owner"))
            .map_or_else(|| self.path(n), |o| format!("{}/{n}", self.path(o)))
    }

    fn ends(&self, item: &Value, args: &mut Map<String, Value>) {
        args.insert(
            "source".into(),
            json!(self.element_path(s(item, "s").unwrap_or(""))),
        );
        args.insert(
            "target".into(),
            json!(self.element_path(s(item, "d").unwrap_or(""))),
        );
    }

    fn packages(&mut self) -> Result<()> {
        let mut placements = Vec::new();
        for p in list(self.spec, "packages") {
            let n = s(p, "n").context("package name")?;
            self.oa
                .call("package_create", &json!({ "parent": self.root, "name": n }))?;
            placements.push(json!({
                "element": self.path(n), "x": p["x"], "y": p["y"], "width": p["w"], "height": p["h"]
            }));
        }
        if !placements.is_empty() {
            self.oa.call(
                "diagram_add_elements",
                &json!({ "diagram": self.diagram, "elements": placements }),
            )?;
        }
        Ok(())
    }

    fn elements(&mut self) -> Result<()> {
        let mut moves = Vec::new();
        let top = list(self.spec, "elements").iter().map(|e| (e, None));
        let embedded = list(self.spec, "embedded")
            .iter()
            .map(|e| (e, s(e, "owner").map(|o| self.path(o))));
        let items: Vec<(&Value, Option<String>)> = top.chain(embedded).collect();
        for (e, owner) in items {
            let n = s(e, "n").context("element name")?;
            let mut args = pick(
                e,
                &[
                    "alias",
                    "notes",
                    "status",
                    "stereotypes",
                    "is_abstract",
                    "attributes",
                    "operations",
                    "tags",
                    "operator",
                    "operands",
                    "states",
                    "transitions",
                ],
            );
            args.insert(
                "owner".into(),
                json!(owner.clone().unwrap_or_else(|| self.root.to_owned())),
            );
            args.insert("type".into(), json!(s(e, "t")));
            args.insert("name".into(), json!(n));
            args.insert("diagram".into(), json!(self.diagram));
            if let Some(c) = s(e, "classifier") {
                args.insert("classifier".into(), json!(self.path(c)));
            }
            self.oa
                .call("element_create", &Value::Object(args))
                .with_context(|| format!("element {n}"))?;
            let item = owner.map_or_else(|| self.path(n), |o| format!("{o}/{n}"));
            moves.push(json!({
                "element": item, "x": e["x"], "y": e["y"], "width": e["w"], "height": e["h"]
            }));
        }
        if !moves.is_empty() {
            self.oa.call(
                "diagram_move_objects",
                &json!({ "diagram": self.diagram, "objects": moves }),
            )?;
        }
        Ok(())
    }

    fn connectors(&mut self) -> Result<Vec<Created>> {
        let mut created = Vec::new();
        for c in list(self.spec, "connectors") {
            let mut args = pick(
                c,
                &[
                    "name",
                    "stereotypes",
                    "source_end",
                    "target_end",
                    "guard",
                    "direction",
                ],
            );
            args.insert("type".into(), json!(s(c, "t")));
            self.ends(c, &mut args);
            let made = self
                .oa
                .call("connector_create", &Value::Object(args))
                .with_context(|| format!("connector {:?} -> {:?}", s(c, "s"), s(c, "d")))?;
            created.push((
                s(c, "s").unwrap_or("").to_owned(),
                s(c, "d").unwrap_or("").to_owned(),
                created_id(&made, "connector"),
            ));
        }
        Ok(created)
    }

    fn messages(&mut self) -> Result<()> {
        for m in list(self.spec, "messages") {
            let mut args = pick(m, &["name", "kind", "arguments", "return_value"]);
            args.insert("type".into(), json!("Message"));
            self.ends(m, &mut args);
            args.insert("diagram".into(), json!(self.diagram));
            if let Some(f) = s(m, "fragment") {
                args.insert("fragment".into(), json!(self.path(f)));
            }
            self.oa
                .call("connector_create", &Value::Object(args))
                .with_context(|| format!("message {:?}", s(m, "name")))?;
        }
        Ok(())
    }

    fn notes(&mut self) -> Result<()> {
        for n in list(self.spec, "notes") {
            let mut args = pick(n, &["text", "kind"]);
            args.insert("diagram".into(), json!(self.diagram));
            args.insert("owner".into(), json!(self.root));
            for (from, to) in [("x", "x"), ("y", "y"), ("w", "width"), ("h", "height")] {
                if let Some(v) = n.get(from) {
                    args.insert(to.into(), v.clone());
                }
            }
            let attach: Vec<String> = list(n, "attach_to")
                .iter()
                .filter_map(Value::as_str)
                .map(|e| self.element_path(e))
                .collect();
            if !attach.is_empty() {
                args.insert("attach_to".into(), json!(attach));
            }
            self.oa.call("diagram_add_note", &Value::Object(args))?;
        }
        Ok(())
    }

    fn links(&mut self, created: &[Created]) -> Result<()> {
        for l in list(self.spec, "links") {
            let ends: Vec<&str> = list(l, "connector")
                .iter()
                .filter_map(Value::as_str)
                .collect();
            let guid = created
                .iter()
                .find(|(a, b, _)| {
                    ends.first() == Some(&a.as_str()) && ends.get(1) == Some(&b.as_str())
                })
                .and_then(|(_, _, g)| g.clone())
                .context("link: unknown connector")?;
            let mut args = pick(l, &["line_style", "hidden", "waypoints", "labels_hidden"]);
            args.insert("diagram".into(), json!(self.diagram));
            args.insert("connector".into(), json!(guid));
            self.oa.call("diagram_set_link", &Value::Object(args))?;
        }
        Ok(())
    }

    fn appearance(&mut self) -> Result<()> {
        let appearance: Vec<Value> = list(self.spec, "appearance")
            .iter()
            .map(|a| {
                let mut o = pick(
                    a,
                    &[
                        "fill",
                        "line_color",
                        "line_width",
                        "font_color",
                        "bold",
                        "italic",
                    ],
                );
                o.insert(
                    "element".into(),
                    json!(self.path(s(a, "element").unwrap_or(""))),
                );
                Value::Object(o)
            })
            .collect();
        if !appearance.is_empty() {
            self.oa.call(
                "diagram_set_appearance",
                &json!({ "diagram": self.diagram, "objects": appearance }),
            )?;
        }
        Ok(())
    }
}

/// Compares the two reference projects and writes `reference.md` and
/// `reference.json` to `out`. Returns the number of differences.
pub(crate) fn compare(ea: &Path, oa: &Path, out: &Path, model_only: bool) -> Result<usize> {
    let left = Snapshot::read(ea)?;
    let right = Snapshot::read(oa)?;
    let filter = |t: &str| !model_only || MODEL_TABLES.contains(&t);
    let diffs = left.diff(&right, &filter);
    std::fs::create_dir_all(out)?;
    let stem = if model_only { "reference" } else { "baseline" };
    std::fs::write(
        out.join(format!("{stem}.md")),
        rows::to_markdown(&diffs, "Enterprise Architect", "Open Architect"),
    )?;
    std::fs::write(
        out.join(format!("{stem}.json")),
        serde_json::to_string_pretty(&rows::to_json(&diffs, "ea", "oa"))?,
    )?;
    Ok(diffs.len())
}

/// Runs `cargo xtask ea reference`: Enterprise Architect builds the
/// constructs of `xtask/ea/reference.json` in a copy of its base project
/// (`ea.qea`, with its log in `ea-log.json`), Open Architect builds the same
/// through its MCP server (`oa.qea`), and `reference.md`/`.json` compare
/// the two. Then a project made by `open-architect new` (`new.qea`) is
/// compared with the base project (`baseline.md`/`.json`). Everything is
/// written to `out`. With `reuse_ea`, the Enterprise Architect build of an
/// earlier run in `out` is compared again.
pub(crate) fn run(
    ea: &Ea,
    cli: &Path,
    out: &Path,
    timeout: Duration,
    reuse_ea: bool,
) -> Result<()> {
    let spec_path = workspace_root()
        .join("xtask")
        .join("ea")
        .join("reference.json");
    let spec: Value = serde_json::from_str(
        &std::fs::read_to_string(&spec_path)
            .with_context(|| format!("reading {}", spec_path.display()))?,
    )
    .with_context(|| format!("parsing {}", spec_path.display()))?;
    let base = ea.install_dir().join("EABase.qea");
    std::fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    let copy_base = |name: &str| -> Result<PathBuf> {
        let to = out.join(name);
        std::fs::copy(&base, &to)
            .with_context(|| format!("copying {} to {}", base.display(), to.display()))?;
        Ok(to)
    };

    let ea_project = out.join("ea.qea");
    let log_path = out.join("ea-log.json");
    let log = if reuse_ea {
        ensure!(
            ea_project.exists() && log_path.exists(),
            "--reuse-ea needs ea.qea and ea-log.json from an earlier run in {}",
            out.display()
        );
        serde_json::from_str(
            &std::fs::read_to_string(&log_path)
                .with_context(|| format!("reading {}", log_path.display()))?,
        )
        .with_context(|| format!("parsing {}", log_path.display()))?
    } else {
        copy_base("ea.qea")?;
        let log = ea.run(
            "reference",
            &[
                "-Project".into(),
                ea_project.clone().into_os_string(),
                "-Spec".into(),
                spec_path.into_os_string(),
            ],
            timeout,
        )?;
        write_json(&log_path, &log)?;
        log
    };
    let oa_project = out.join("oa.qea");
    build_with_open_architect(cli, &spec, &oa_project)?;
    let constructs = compare(&ea_project, &oa_project, out, true)?;

    let base_copy = copy_base("base.qea")?;
    let new = out.join("new.qea");
    if new.exists() {
        std::fs::remove_file(&new).with_context(|| format!("removing {}", new.display()))?;
    }
    let status = Process::new(cli)
        .arg("new")
        .arg(&new)
        .stdout(Stdio::null())
        .status()
        .with_context(|| format!("running {}", cli.display()))?;
    ensure!(status.success(), "open-architect new failed ({status})");
    let baseline = compare(&base_copy, &new, out, false)?;

    let count = |key: &str| log.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    println!(
        "ea reference: Enterprise Architect built {} diagrams ({} constructs skipped, {} errors; \
         see ea-log.json); {constructs} differences in the constructs (reference.md), \
         {baseline} between `open-architect new` and EABase.qea (baseline.md), in {}",
        count("diagrams"),
        count("skipped"),
        count("errors"),
        out.display()
    );
    Ok(())
}
