//! Code mode (decision 0009): the script API, the sandbox, its limits and
//! the atomic undo step.

use serde_json::{Value, json};

use oa_mcp::AccessLevel;

use crate::common::{Options, start};

/// A 200 element model with connectors, built and laid out in one call,
/// is one undo step.
#[tokio::test]
async fn code_mode_builds_a_200_element_model_in_one_call() {
    let f = start(Options::default()).await;
    let before = f.ok("project_info", json!({})).await["undo_steps"].clone();
    let out = f
        .ok(
            "code_run",
            json!({"name": "Build the catalogue", "code": r#"
const pkg = oa.package_create({parent: "Model", name: "Catalogue"}).id;
const d = oa.diagram_create({owner: pkg, type: "Class", name: "All"}).id;
const ids = [];
for (let i = 0; i < 200; i++) {
  ids.push(oa.element_create({owner: pkg, type: "Class", name: `C${i}`,
    attributes: [{name: "id", type: "int"}], diagram: i < 40 ? d : undefined}).id);
}
for (let i = 1; i < 40; i++) {
  oa.connector_create({type: "Association", source: ids[i], target: ids[i - 1]});
}
oa.diagram_layout({diagram: d});
const found = oa.model_search({query: "C19", kinds: ["element"]});
console.log("made", ids.length);
return {count: ids.length, found: found.hits.length};
"#}),
        )
        .await;
    assert_eq!(out["result"]["count"], 200, "{out}");
    assert!(
        out["result"]["found"].as_u64().unwrap() >= 1,
        "reads see writes: {out}"
    );
    assert_eq!(out["console"][0], "made 200");
    assert_eq!(out["step"], "MCP: Build the catalogue");
    assert_eq!(out["created_count"].as_u64().unwrap(), 200 + 2 + 200 + 39);
    assert!(out["created"].as_array().unwrap().len() <= 100);
    let counts = f.counts().await;
    assert_eq!(counts["elements"], 200);
    assert_eq!(counts["connectors"], 39);
    let info = f.ok("project_info", json!({})).await;
    assert_eq!(
        info["undo_steps"].as_u64().unwrap(),
        before.as_u64().unwrap() + 1,
        "one undo step"
    );
    let undone = f.ok("undo", json!({})).await;
    assert_eq!(undone["step"], "MCP: Build the catalogue");
    assert_eq!(f.counts().await["elements"], 0);
}

/// A failing script changes nothing, even when it caught the failure, and
/// the error names the script line.
#[tokio::test]
async fn code_mode_is_atomic_and_reports_lines() {
    let f = start(Options::default()).await;
    let error = f
        .err(
            "code_run",
            json!({"code": "oa.package_create({parent: 'Model', name: 'A'});\n\
                             console.log('before');\n\
                             oa.element_create({owner: 'Model/A', type: 'Class', name: 'X'});\n\
                             oa.element_create({owner: 'Model/Missing', type: 'Class', name: 'Y'});\n"}),
        )
        .await;
    assert!(error.starts_with("line 4: "), "{error}");
    assert!(error.contains("oa.element_create"), "{error}");
    assert!(error.contains("Nothing was changed"), "{error}");
    assert!(error.contains("before"), "console output is kept: {error}");
    assert_eq!(f.counts().await["elements"], 0);
    // A caught failure still fails the script.
    let caught = f
        .err(
            "code_run",
            json!({"code": "oa.package_create({parent: 'Model', name: 'B'});\n\
                             try { oa.element_create({owner: 'nowhere', type: 'Class', name: 'Z'}); } catch (e) {}\n\
                             return 1;"}),
        )
        .await;
    assert!(caught.contains("even if the script catches"), "{caught}");
    assert_eq!(f.counts().await["packages"], 1, "only the model root");
    // A syntax error has a line too.
    let syntax = f
        .err("code_run", json!({"code": "let a = 1;\nlet = = 2;"}))
        .await;
    assert!(syntax.starts_with("line 2: SyntaxError"), "{syntax}");
    // A thrown value from the script itself.
    let thrown = f
        .err(
            "code_run",
            json!({"code": "\n\nthrow new TypeError('mine');"}),
        )
        .await;
    assert!(thrown.starts_with("line 3: TypeError: mine"), "{thrown}");
}

/// A dry run executes everything and saves nothing.
#[tokio::test]
async fn code_mode_dry_run_saves_nothing() {
    let f = start(Options::default()).await;
    let out = f
        .ok(
            "code_run",
            json!({"dry_run": true, "code": "const p = oa.package_create({parent: 'Model', name: 'Try'}).id;\n\
                                             oa.element_create({owner: p, type: 'Class', name: 'T'});\n\
                                             return oa.package_list({package: p}).items.length;"}),
        )
        .await;
    assert_eq!(out["dry_run"], true);
    assert_eq!(out["result"], 2, "the package and its class: {out}");
    assert_eq!(out["created_count"], 2);
    assert!(out.get("step").is_none());
    assert_eq!(f.counts().await["elements"], 0);
    assert_eq!(f.ok("project_info", json!({})).await["undo_steps"], 0);
}

/// The sandbox offers the language and the `oa` API only: no clock,
/// timers, modules, file system, network or process.
#[tokio::test]
async fn code_mode_sandbox_has_no_ambient_authority() {
    let f = start(Options::default()).await;
    let out = f
        .ok(
            "code_run",
            json!({"code": r#"
const g = globalThis;
return {
  names: Object.getOwnPropertyNames(g).filter(n => !/^[A-Z]/.test(n) && !["globalThis", "oa", "console", "NaN", "Infinity", "undefined", "eval", "isNaN", "isFinite", "parseInt", "parseFloat", "decodeURI", "decodeURIComponent", "encodeURI", "encodeURIComponent", "escape", "unescape"].includes(n)),
  date: typeof Date, promise: typeof Promise, timers: typeof setTimeout,
  require: typeof require, process: typeof process, fetch: typeof fetch,
  std: typeof std, os: typeof os, performance: typeof performance, weak: typeof WeakRef,
  random: [Math.random(), Math.random()],
  frozen: Object.isFrozen(oa)
};"#}),
        )
        .await;
    let r = &out["result"];
    assert_eq!(r["names"], json!([]), "unexpected globals: {r}");
    for key in [
        "date",
        "promise",
        "timers",
        "require",
        "process",
        "fetch",
        "std",
        "os",
        "performance",
        "weak",
    ] {
        assert_eq!(r[key], "undefined", "{key}: {r}");
    }
    assert_eq!(r["frozen"], true);
    // Math.random is deterministic: the same script gives the same numbers.
    let again = f
        .ok(
            "code_run",
            json!({"code": "return [Math.random(), Math.random()];"}),
        )
        .await;
    assert_eq!(again["result"], r["random"]);
    // The native bridge is gone from the global object.
    let bridge = f
        .ok(
            "code_run",
            json!({"code": "return [typeof __oa_call, typeof __oa_print];"}),
        )
        .await;
    assert_eq!(bridge["result"], json!(["undefined", "undefined"]));
    // Tools that touch files, the session or the window are not offered.
    let offered = f
        .ok(
            "code_run",
            json!({"code": "return typeof oa.diagram_export + typeof oa.project_open + typeof oa.undo;"}),
        )
        .await;
    assert_eq!(offered["result"], "undefinedundefinedundefined");
}

/// Time, memory, stack, operation count and output are limited, and each
/// limit fails cleanly with nothing changed.
#[tokio::test]
async fn code_mode_limits() {
    let f = start(Options::default()).await;
    let started = std::time::Instant::now();
    let slow = f
        .err(
            "code_run",
            json!({"timeout_seconds": 1, "code": "oa.package_create({parent: 'Model', name: 'L'});\nwhile (true) {}"}),
        )
        .await;
    assert!(slow.contains("longer than 1 seconds"), "{slow}");
    assert!(started.elapsed().as_secs() < 10, "stopped promptly");
    assert_eq!(f.counts().await["packages"], 1);
    let memory = f
        .err(
            "code_run",
            json!({"code": "const a = []; for (;;) a.push('x'.repeat(1 << 20) + a.length);"}),
        )
        .await;
    assert!(memory.contains("MB of memory"), "{memory}");
    let deep = f
        .err(
            "code_run",
            json!({"code": "const f = (n) => f(n + 1) + 1; f(0);"}),
        )
        .await;
    assert!(deep.contains("stack overflow"), "{deep}");
    let many = f
        .err(
            "code_run",
            json!({"code": "for (let i = 0; i < 10001; i++) oa.metamodel_describe({});"}),
        )
        .await;
    assert!(many.contains("more than 10000 model operations"), "{many}");
    let loud = f
        .ok(
            "code_run",
            json!({"code": "for (let i = 0; i < 5000; i++) console.log('line ' + i); return 'x'.repeat(60000);"}),
        )
        .await;
    assert!(loud["console"].as_array().unwrap().len() < 5000);
    assert_eq!(
        loud["notes"].as_array().unwrap().len(),
        2,
        "{}",
        loud["notes"]
    );
    let bad = f
        .err("code_run", json!({"code": "1", "timeout_seconds": 999}))
        .await;
    assert!(bad.contains("between 1 and 120"), "{bad}");
}

/// Deletions in a script need the user's confirmation under the default
/// access level; a read only server runs scripts that only read.
#[tokio::test]
async fn code_mode_respects_access_levels() {
    let f = start(Options::default()).await;
    f.ok(
        "code_run",
        json!({"code": "oa.package_create({parent: 'Model', name: 'Gone'});"}),
    )
    .await;
    let refused = f
        .err(
            "code_run",
            json!({"code": "oa.package_delete({item: 'Model/Gone'});"}),
        )
        .await;
    assert!(refused.contains("confirm"), "{refused}");
    assert_eq!(f.counts().await["packages"], 2);
    f.ok(
        "code_run",
        json!({"confirm": true, "code": "oa.package_delete({item: 'Model/Gone'});"}),
    )
    .await;
    assert_eq!(f.counts().await["packages"], 1);

    let ro = start(Options {
        access: AccessLevel::ReadOnly,
        ..Options::default()
    })
    .await;
    let read = ro
        .ok(
            "code_run",
            json!({"code": "return oa.package_list({}).items.length;"}),
        )
        .await;
    assert_eq!(read["result"], 1);
    let write = ro
        .err(
            "code_run",
            json!({"code": "oa.package_create({parent: 'Model', name: 'No'});"}),
        )
        .await;
    assert!(write.contains("read only"), "{write}");
}

/// The API is searchable with progressive detail and generated from the
/// tool table, also as a resource.
#[tokio::test]
async fn code_mode_api_is_searchable() {
    let f = start(Options::default()).await;
    let names = f
        .ok(
            "code_search",
            json!({"query": "connector", "detail": "names"}),
        )
        .await;
    let list: Vec<&str> = names["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(list.contains(&"connector_create"), "{list:?}");
    assert!(
        names["functions"][0]
            .get("summary")
            .is_none_or(Value::is_null)
            || names["functions"][0]["summary"] == ""
    );
    let full = f
        .ok(
            "code_search",
            json!({"query": "element create", "detail": "full"}),
        )
        .await;
    assert_eq!(full["functions"][0]["name"], "element_create");
    let declaration = full["functions"][0]["declaration"].as_str().unwrap();
    assert!(
        declaration.contains("element_create(args: {"),
        "{declaration}"
    );
    assert!(declaration.contains("owner: string;"), "{declaration}");
    assert!(full["usage"].as_str().unwrap().contains("atomic"));
    let all = f.ok("code_search", json!({})).await;
    assert!(all["functions"].as_array().unwrap().len() > 30);
    let resource = f
        .client
        .read_resource(rmcp::model::ReadResourceRequestParams::new(
            "oa://code-mode/api.d.ts",
        ))
        .await
        .unwrap();
    let text = match &resource.contents[0] {
        rmcp::model::ResourceContents::TextResourceContents { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    };
    assert!(text.contains("declare const oa"), "{text}");
}

/// The code mode examples in `docs/mcp.md` run as documented.
#[tokio::test]
async fn code_mode_examples_in_the_docs_run() {
    let f = start(Options::default()).await;
    f.ok(
        "code_run",
        json!({"code": "const p = oa.package_create({parent: 'Model', name: 'Domain'}).id;\n\
                         oa.element_create({owner: p, type: 'Class', name: 'Order'});\n\
                         oa.element_create({owner: p, type: 'Class', name: 'Customer',\n\
                           attributes: [{name: 'id', type: 'UUID'}]});"}),
    )
    .await;
    let doc = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/mcp.md"),
    )
    .unwrap();
    let mut examples = 0;
    for block in doc.split("```js\n").skip(1) {
        let code = block.split("```").next().unwrap();
        let out = f.ok("code_run", json!({"code": code})).await;
        assert!(
            !out["result"].is_null() || out["changes"].as_u64() > Some(0),
            "{code}"
        );
        examples += 1;
    }
    assert!(examples >= 2, "the docs have code mode examples");
    let order = f
        .ok("element_get", json!({"item": "Model/Domain/Order"}))
        .await;
    assert_eq!(
        order["attributes"][0]["name"], "id",
        "the first example added the id"
    );
}
