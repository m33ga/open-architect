//! Code mode (decision 0009): the agent discovers a typed JavaScript API
//! with `code_search` and submits one script with `code_run` that performs
//! many model operations in a single call.
//!
//! - The API is generated from the tool table: every reading tool and every
//!   tool that translates into commands is a function `oa.<tool>(args)`
//!   with the tool's own input schema, so the script API and the tools
//!   cannot drift apart.
//! - The script runs in an embedded `QuickJS` interpreter (`rquickjs`) on a
//!   thread of its own, with only the ECMAScript language and the `oa` and
//!   `console` objects: no file system, network, process, clock, timers or
//!   modules. Memory, stack, time, operation count and output are limited.
//! - Every operation runs on the project thread inside one open
//!   transaction ([`oa_app::Session::transaction`]): reads see earlier
//!   writes, and the whole script is one undo step, or nothing when it
//!   fails. A dry run rolls back even a successful script.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use oa_app::{AppError, Transaction};

use crate::config::AccessLevel;
use crate::error::{ToolError, ToolResult};
use crate::host::{Host, STEP_PREFIX};
use crate::tools::{Ctx, Effect, Registry, ScriptUse, ToolDef, call, registry};
use crate::views::CreatedView;

/// The name of the tool that runs scripts.
pub const RUN: &str = "code_run";
/// The name of the tool that searches the script API.
pub const SEARCH: &str = "code_search";

/// Limits of one script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Wall clock time for the whole script, operations included.
    pub time: Duration,
    /// Heap of the interpreter.
    pub memory: usize,
    /// Interpreter stack (deep recursion fails cleanly).
    pub stack: usize,
    /// Model operations (`oa.*` calls).
    pub operations: usize,
    /// Characters of console output kept.
    pub output: usize,
    /// Characters of the returned value kept.
    pub result: usize,
}

impl Limits {
    /// The limits of `code_run`.
    pub const DEFAULT: Self = Self {
        time: Duration::from_secs(30),
        memory: 64 * 1024 * 1024,
        stack: 512 * 1024,
        operations: 10_000,
        output: 20_000,
        result: 50_000,
    };

    /// The longest time a caller may ask for.
    pub const MAX_TIME: Duration = Duration::from_secs(120);
}

thread_local! {
    static CANCEL: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Runs `work` with `flag` as the cancellation flag of scripts started by
/// it on this thread (MCP `notifications/cancelled`).
pub fn with_cancel<R>(flag: Option<Arc<AtomicBool>>, work: impl FnOnce() -> R) -> R {
    CANCEL.with(|c| *c.borrow_mut() = flag);
    let result = work();
    CANCEL.with(|c| *c.borrow_mut() = None);
    result
}

fn cancel_flag() -> Arc<AtomicBool> {
    CANCEL.with(|c| c.borrow().clone()).unwrap_or_default()
}

// ---------------------------------------------------------------- the API

fn ts_type(schema: &Value, indent: usize) -> String {
    if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        let names: Vec<String> = values.iter().map(Value::to_string).collect();
        return if names.len() > 16 {
            "string".to_owned()
        } else {
            names.join(" | ")
        };
    }
    if let Some(constant) = schema.get("const") {
        return constant.to_string();
    }
    for key in ["anyOf", "oneOf"] {
        if let Some(list) = schema.get(key).and_then(Value::as_array) {
            let consts: Option<Vec<String>> = list
                .iter()
                .map(|a| a.get("const").map(Value::to_string))
                .collect();
            if let Some(consts) = consts {
                return if consts.len() > 16 {
                    "string".to_owned()
                } else {
                    consts.join(" | ")
                };
            }
            let parts: Vec<String> = list
                .iter()
                .filter(|a| a.get("type") != Some(&Value::from("null")))
                .map(|a| ts_type(a, indent))
                .collect();
            return parts.join(" | ");
        }
    }
    let kinds: Vec<&str> = match schema.get("type") {
        Some(Value::String(t)) => vec![t.as_str()],
        Some(Value::Array(ts)) => ts
            .iter()
            .filter_map(Value::as_str)
            .filter(|t| *t != "null")
            .collect(),
        _ => vec![],
    };
    let one = |kind: &str| -> String {
        match kind {
            "string" => "string".to_owned(),
            "integer" | "number" => "number".to_owned(),
            "boolean" => "boolean".to_owned(),
            "array" => {
                let item = schema
                    .get("items")
                    .map_or_else(|| "unknown".to_owned(), |i| ts_type(i, indent));
                if item.contains(' ') && !item.starts_with('{') {
                    format!("({item})[]")
                } else {
                    format!("{item}[]")
                }
            }
            "object" => ts_object(schema, indent),
            _ => "unknown".to_owned(),
        }
    };
    match kinds.as_slice() {
        [] => "unknown".to_owned(),
        list => list.iter().map(|k| one(k)).collect::<Vec<_>>().join(" | "),
    }
}

fn ts_object(schema: &Value, indent: usize) -> String {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return "Record<string, unknown>".to_owned();
    };
    if props.is_empty() {
        return "{}".to_owned();
    }
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |r| r.iter().filter_map(Value::as_str).collect());
    let pad = "  ".repeat(indent + 1);
    let mut out = String::from("{\n");
    for (name, property) in props {
        if let Some(doc) = property.get("description").and_then(Value::as_str) {
            let doc = doc.split_whitespace().collect::<Vec<_>>().join(" ");
            let _ = writeln!(out, "{pad}/** {doc} */");
        }
        let optional = if required.contains(&name.as_str()) {
            ""
        } else {
            "?"
        };
        let key = if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            name.clone()
        } else {
            format!("\"{name}\"")
        };
        let _ = writeln!(
            out,
            "{pad}{key}{optional}: {};",
            ts_type(property, indent + 1)
        );
    }
    let _ = write!(out, "{}}}", "  ".repeat(indent));
    out
}

/// One function of the script API.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ApiFunction {
    /// The function: `oa.<name>(args)`.
    pub name: String,
    /// `read` or `write`.
    pub kind: String,
    /// What it does (the first sentence of the tool description).
    pub summary: String,
    /// The TypeScript declaration with documented arguments and result
    /// (`detail: "full"` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<String>,
}

fn first_sentence(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.find(". ") {
        Some(end) => text[..=end].to_owned(),
        None => text,
    }
}

/// The script functions, in tool order.
fn functions(registry: &Registry) -> Vec<(&ToolDef, ScriptUse)> {
    registry
        .tools()
        .iter()
        .map(|t| (t, Registry::script_use(t)))
        .filter(|(_, u)| *u != ScriptUse::No)
        .collect()
}

const WRITE_RESULT: &str = "interface WriteResult {
  /** GUID of the first item the call created, if any. */
  id?: string;
  /** Every item the call created. */
  created: { kind: string; id: string; name?: string; alias?: string }[];
}";

fn declaration(tool: &ToolDef, script: ScriptUse) -> String {
    let result = match script {
        ScriptUse::Write => "WriteResult".to_owned(),
        _ => ts_object(&Value::Object(tool.output_schema.clone()), 1),
    };
    let args = ts_object(&Value::Object(tool.input_schema.clone()), 1);
    let doc = tool
        .description
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let optional = if tool
        .input_schema
        .get("required")
        .and_then(Value::as_array)
        .is_some_and(|r| !r.is_empty())
    {
        ""
    } else {
        "?"
    };
    format!(
        "  /** {doc} */\n  {}(args{optional}: {args}): {result};",
        tool.name
    )
}

/// The whole script API as a TypeScript declaration file, generated from
/// the tool table (`oa://code-mode/api.d.ts`).
pub fn declarations() -> String {
    let registry = registry();
    let mut out = String::from(
        "// Open Architect code mode API, generated from the MCP tool table.\n\
         // Scripts are plain JavaScript (ES2023); these types document the calls.\n\n",
    );
    out.push_str(WRITE_RESULT);
    out.push_str("\n\ndeclare const oa: {\n");
    for (tool, script) in functions(&registry) {
        out.push_str(&declaration(tool, script));
        out.push_str("\n\n");
    }
    out.push_str("};\n\n");
    out.push_str(
        "declare const console: {\n  log(...values: unknown[]): void;\n  \
         info(...values: unknown[]): void;\n  warn(...values: unknown[]): void;\n  \
         error(...values: unknown[]): void;\n};\n",
    );
    out
}

/// How much `code_search` returns per function.
#[derive(Debug, Clone, Copy, Default, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Detail {
    /// Names only.
    Names,
    /// Names and one sentence each (default).
    #[default]
    Summary,
    /// The full TypeScript declaration with every argument documented.
    Full,
}

/// Arguments of `code_search`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchArgs {
    /// Words to look for in function names and descriptions, for example
    /// `connector create` or `diagram layout`; every function when empty.
    #[serde(default)]
    pub query: String,
    /// `names`, `summary` (default) or `full` (TypeScript declarations).
    #[serde(default)]
    pub detail: Detail,
}

/// The matching functions.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct SearchView {
    /// Matching functions, best first.
    pub functions: Vec<ApiFunction>,
    /// How to call them and what a script may do.
    pub usage: String,
}

const USAGE: &str = "Call code_run with JavaScript (ES2023, synchronous). Every function is \
     `oa.<name>(args)` and returns plain objects; writes return {id, created}. `return` a \
     value to get it back; console.log output is returned too. The whole script is one \
     atomic undo step: if anything throws, nothing is changed. No files, network, clock or \
     timers. Limits: 30 s, 64 MB, 10000 operations.";

#[expect(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
fn search(_: &mut Host<'_>, a: SearchArgs) -> ToolResult<(SearchView, Vec<ContentBlock>)> {
    let registry = registry();
    let words: Vec<String> = a
        .query
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let mut scored: Vec<(usize, ApiFunction)> = Vec::new();
    for (tool, script) in functions(&registry) {
        let name = tool.name.to_lowercase();
        let text = format!("{} {}", tool.title, tool.description).to_lowercase();
        let score = words
            .iter()
            .map(|w| {
                if name.contains(w.as_str()) {
                    3
                } else {
                    usize::from(text.contains(w.as_str()))
                }
            })
            .sum::<usize>();
        if !words.is_empty() && score == 0 {
            continue;
        }
        scored.push((
            score,
            ApiFunction {
                name: tool.name.to_owned(),
                kind: match script {
                    ScriptUse::Write => "write",
                    _ => "read",
                }
                .to_owned(),
                summary: if a.detail == Detail::Names {
                    String::new()
                } else {
                    first_sentence(&tool.description)
                },
                declaration: (a.detail == Detail::Full).then(|| declaration(tool, script)),
            },
        ));
    }
    scored.sort_by_key(|x| std::cmp::Reverse(x.0));
    Ok((
        SearchView {
            functions: scored.into_iter().map(|(_, f)| f).collect(),
            usage: USAGE.to_owned(),
        },
        Vec::new(),
    ))
}

// ------------------------------------------------------------ the sandbox

/// A request from the script thread to the project thread.
struct Request {
    name: String,
    args: String,
    reply: mpsc::SyncSender<String>,
}

/// How the script ended.
struct Ended {
    /// The returned value as JSON, when the script finished.
    result: Result<String, ScriptError>,
    console: Vec<String>,
    truncated: bool,
}

#[derive(Debug, Clone)]
struct ScriptError {
    message: String,
    line: Option<u32>,
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

const FILE: &str = "script.js";

/// The prelude: the `oa` object, `console`, deterministic `Math.random`,
/// and nothing else. It runs before the script in the same context.
fn prelude(names: &[(String, bool)]) -> String {
    let mut out = String::from(
        "(() => {\n\
         const call = globalThis.__oa_call; delete globalThis.__oa_call;\n\
         const out = globalThis.__oa_print; delete globalThis.__oa_print;\n\
         delete globalThis.queueMicrotask;\n\
         const op = (name) => (args) => {\n\
           const reply = JSON.parse(call(name, JSON.stringify(args === undefined ? {} : args)));\n\
           if (reply.error !== undefined) { const e = new Error(reply.error); e.name = 'OaError'; throw e; }\n\
           return reply.ok;\n\
         };\n\
         const oa = {};\n",
    );
    for (name, _) in names {
        let _ = writeln!(out, "oa[{name:?}] = op({name:?});");
    }
    out.push_str(
        "Object.freeze(oa);\n\
         Object.defineProperty(globalThis, 'oa', { value: oa, enumerable: true });\n\
         const show = (v) => typeof v === 'string' ? v : (() => { try { return JSON.stringify(v); } catch (_) { return String(v); } })();\n\
         const print = (level) => (...values) => out(level, values.map(show).join(' '));\n\
         globalThis.console = Object.freeze({ log: print('log'), info: print('info'), warn: print('warn'), error: print('error'), debug: print('log') });\n\
         let seed = 0x2545F491;\n\
         Math.random = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 4294967296; };\n\
         })();\n",
    );
    out
}

fn line_of(stack: &str) -> Option<u32> {
    let at = stack.find(&format!("{FILE}:"))? + FILE.len() + 1;
    let digits: String = stack[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// Runs `code` in a fresh interpreter on the calling thread. Every `oa.*`
/// call is sent through `requests`; the interpreter is dropped before this
/// returns, which closes the channel.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the sender must be dropped here"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the sandbox set up in one place, read top to bottom"
)]
fn interpret(
    code: &str,
    names: &[(String, bool)],
    requests: mpsc::SyncSender<Request>,
    limits: Limits,
    deadline: Instant,
    cancel: Arc<AtomicBool>,
) -> Ended {
    use rquickjs::context::intrinsic::{Eval, Json, MapSet, RegExp, RegExpCompiler};
    use rquickjs::{Context, Ctx, Function, Runtime};

    let console = std::rc::Rc::new(RefCell::new((Vec::<String>::new(), 0usize, false)));
    let fail = |message: String| Ended {
        result: Err(ScriptError {
            message,
            line: None,
        }),
        console: Vec::new(),
        truncated: false,
    };
    let Ok(runtime) = Runtime::new() else {
        return fail("the script interpreter could not start".to_owned());
    };
    runtime.set_memory_limit(limits.memory);
    runtime.set_max_stack_size(limits.stack);
    {
        let cancel = cancel.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || {
            Instant::now() > deadline || cancel.load(Ordering::Relaxed)
        })));
    }
    // The language only: no Date (clock), Promise (jobs), WeakRef (garbage
    // collector timing) or Performance.
    let Ok(context) = Context::builder()
        .with::<(Eval, RegExpCompiler, RegExp, Json, MapSet)>()
        .build(&runtime)
    else {
        return fail("the script interpreter could not start".to_owned());
    };
    let operations = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let result = context.with(|ctx: Ctx<'_>| -> Result<String, ScriptError> {
        let setup = |ctx: &Ctx<'_>| -> rquickjs::Result<()> {
            let globals = ctx.globals();
            let sender = requests.clone();
            let count = operations.clone();
            let max = limits.operations;
            globals.set(
                "__oa_call",
                Function::new(ctx.clone(), move |name: String, args: String| -> String {
                    count.set(count.get() + 1);
                    if count.get() > max {
                        return json!({"error": format!(
                            "the script made more than {max} model operations; split the work \
                             into several scripts"
                        )})
                        .to_string();
                    }
                    let (reply, answer) = mpsc::sync_channel(1);
                    if sender.send(Request { name, args, reply }).is_err() {
                        return json!({"error": "the project is no longer available"}).to_string();
                    }
                    answer.recv().unwrap_or_else(|_| {
                        json!({"error": "the script ran out of time"}).to_string()
                    })
                })?,
            )?;
            let sink = console.clone();
            let max_output = limits.output;
            globals.set(
                "__oa_print",
                Function::new(ctx.clone(), move |level: String, text: String| {
                    let mut sink = sink.borrow_mut();
                    let line = if level == "log" {
                        text
                    } else {
                        format!("[{level}] {text}")
                    };
                    if sink.1 + line.len() > max_output {
                        sink.2 = true;
                        return;
                    }
                    sink.1 += line.len() + 1;
                    sink.0.push(line);
                })?,
            )?;
            let mut options = rquickjs::context::EvalOptions::default();
            options.filename = Some("prelude.js".to_owned());
            options.strict = true;
            ctx.eval_with_options::<(), _>(prelude(names), options)?;
            Ok(())
        };
        let error_of = |ctx: &Ctx<'_>, e: rquickjs::Error| -> ScriptError {
            if !matches!(e, rquickjs::Error::Exception) {
                return ScriptError {
                    message: e.to_string(),
                    line: None,
                };
            }
            let thrown = ctx.catch();
            if let Some(object) = thrown.as_object() {
                let name: String = object.get("name").unwrap_or_default();
                let message: String = object.get("message").unwrap_or_default();
                let stack: String = object.get("stack").unwrap_or_default();
                let message = if name.is_empty() || name == "OaError" {
                    message
                } else {
                    format!("{name}: {message}")
                };
                return ScriptError {
                    line: line_of(&stack),
                    message,
                };
            }
            let text = thrown
                .as_string()
                .and_then(|s| s.to_string().ok())
                .unwrap_or_else(|| format!("{thrown:?}"));
            ScriptError {
                message: format!("uncaught {text}"),
                line: None,
            }
        };
        setup(&ctx).map_err(|e| error_of(&ctx, e))?;
        // The script is the body of a function on the first line, so its
        // line numbers are the lines the agent wrote and `return` works.
        let source = format!(
            "JSON.stringify((function () {{ \"use strict\"; {code}\n}})() ?? null) ?? \"null\""
        );
        let mut options = rquickjs::context::EvalOptions::default();
        options.filename = Some(FILE.to_owned());
        options.strict = true;
        ctx.eval_with_options::<String, _>(source, options)
            .map_err(|e| error_of(&ctx, e))
    });
    let result = result.map_err(|mut e| {
        if cancel.load(Ordering::Relaxed) {
            "the client cancelled the call".clone_into(&mut e.message);
        } else if Instant::now() > deadline {
            e.message = format!(
                "the script ran longer than {} seconds",
                limits.time.as_secs()
            );
        } else if e.message.contains("out of memory") {
            e.message = format!(
                "the script used more than {} MB of memory",
                limits.memory / (1024 * 1024)
            );
        } else if e.message.contains("stack overflow") || e.message.contains("call stack size") {
            "the script recursed too deeply (stack overflow)".clone_into(&mut e.message);
        }
        e
    });
    drop(context);
    drop(runtime);
    drop(requests);
    let console = console.borrow();
    Ended {
        result,
        console: console.0.clone(),
        truncated: console.2,
    }
}

// --------------------------------------------------------------- code_run

/// Arguments of `code_run`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunArgs {
    /// JavaScript (ES2023, synchronous) using `oa.<function>(args)`; see
    /// `code_search` for the functions. `return` a value to get it back.
    pub code: String,
    /// Name of the undo step (`Script` when omitted).
    #[serde(default)]
    pub name: Option<String>,
    /// Run everything, then roll back: nothing is saved, the result shows
    /// what would happen.
    #[serde(default)]
    pub dry_run: bool,
    /// Set to true only after the user agreed to the deletions the script
    /// makes; needed when the server confirms deletions.
    #[serde(default)]
    pub confirm: bool,
    /// Time limit in seconds, 1 to 120 (default 30).
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

/// The result of a script.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct RunView {
    /// The value the script returned (`null` when it returned nothing).
    pub result: Value,
    /// Console output, one entry per call.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub console: Vec<String>,
    /// The undo step of the change; absent for a dry run or a script that
    /// changed nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// `true` when nothing was saved because `dry_run` was set.
    pub dry_run: bool,
    /// Items created (at most 100 listed).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<CreatedView>,
    /// Number of items created.
    pub created_count: usize,
    /// Number of stored rows changed.
    pub changes: usize,
    /// Model operations the script made.
    pub operations: usize,
    /// Notes about truncated output.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// One model operation of the script, on the project thread.
/// Where the operations of a script run.
enum Target<'a, 't> {
    /// Inside the script's transaction.
    Tx(&'a mut Transaction<'t>),
    /// Directly on a project agents may only read.
    ReadOnly(&'a oa_app::Session),
}

impl Target<'_, '_> {
    fn ctx(&self) -> Ctx<'_> {
        match self {
            Self::Tx(tx) => Ctx::over(tx.query()),
            Self::ReadOnly(session) => Ctx::over(session.query()),
        }
    }
}

fn operate(
    target: &mut Target<'_, '_>,
    registry: &Registry,
    access: AccessLevel,
    confirmed: bool,
    request: &Request,
) -> ToolResult<Value> {
    let tool = registry.get(&request.name).ok_or_else(|| {
        ToolError::new("no such function; code_search lists the functions there are")
    })?;
    let args: Value = serde_json::from_str(&request.args)
        .map_err(|e| ToolError::new(format!("arguments are not JSON: {e}")))?;
    let args = if args.is_null() {
        Value::Object(Map::new())
    } else {
        args
    };
    match Registry::script_use(tool) {
        ScriptUse::No => Err(ToolError::new(
            "not available in scripts; call the tool directly",
        )),
        ScriptUse::Read => {
            let out = registry.read(&target.ctx(), tool.name, args)?;
            Ok(out.structured)
        }
        ScriptUse::Write => {
            let read_only = || {
                ToolError::new(
                    "this changes the model, but agents may only read this project (read only \
                     access); scripts may only read",
                )
            };
            let Target::Tx(tx) = target else {
                return Err(read_only());
            };
            if access.is_read_only() {
                return Err(read_only());
            }
            if tool.confirm && access == AccessLevel::ConfirmDestructive && !confirmed {
                return Err(ToolError::new(
                    "this deletes model items and needs the user's confirmation. Ask the user, \
                     and only if they agree run the script again with \"confirm\": true",
                ));
            }
            let plan = registry.plan(&Ctx::over(tx.query()), tool.name, args)?;
            let created = tx.execute(&plan.commands)?;
            let created: Vec<CreatedView> = created.iter().map(CreatedView::from).collect();
            Ok(json!({
                "id": created.first().map(|c| c.id.clone()),
                "created": created,
            }))
        }
    }
}

#[expect(
    clippy::too_many_lines,
    clippy::needless_pass_by_value,
    reason = "the transaction and the script thread in one place; handlers take owned arguments"
)]
fn run(host: &mut Host<'_>, a: RunArgs) -> ToolResult<(RunView, Vec<ContentBlock>)> {
    let limits = Limits {
        time: match a.timeout_seconds {
            None => Limits::DEFAULT.time,
            Some(s) if (1..=Limits::MAX_TIME.as_secs()).contains(&s) => Duration::from_secs(s),
            Some(_) => return Err(ToolError::new("timeout_seconds must be between 1 and 120")),
        },
        ..Limits::DEFAULT
    };
    if a.code.trim().is_empty() {
        return Err(ToolError::new(
            "code is empty; pass a JavaScript script that uses oa.<function>(args)",
        ));
    }
    let access = host.config().access;
    let registry = registry();
    let names: Vec<(String, bool)> = functions(&registry)
        .iter()
        .map(|(t, u)| (t.name.to_owned(), *u == ScriptUse::Write))
        .collect();
    let step = format!("{STEP_PREFIX}{}", a.name.as_deref().unwrap_or("Script"));
    let deadline = Instant::now() + limits.time;
    let cancel = cancel_flag();
    let (requests, inbox) = mpsc::sync_channel::<Request>(0);
    let code = a.code.clone();
    let script_cancel = cancel.clone();
    let script = std::thread::Builder::new()
        .name("oa-code-mode".to_owned())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || interpret(&code, &names, requests, limits, deadline, script_cancel))
        .map_err(|e| ToolError::new(format!("cannot start the script: {e}")))?;
    let mut operations = 0usize;
    let mut first_error: Option<String> = None;
    // Serves the script's operations on this thread until it ends.
    let serve = |target: &mut Target<'_, '_>| -> Result<Ended, AppError> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now()) + Duration::from_secs(1);
            match inbox.recv_timeout(left) {
                Ok(request) => {
                    operations += 1;
                    let reply = match operate(target, &registry, access, a.confirm, &request) {
                        Ok(value) => json!({ "ok": value }).to_string(),
                        Err(e) => {
                            let text = format!("oa.{}: {e}", request.name);
                            first_error.get_or_insert_with(|| text.clone());
                            json!({ "error": text }).to_string()
                        }
                    };
                    let _ = request.reply.send(reply);
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    cancel.store(true, Ordering::Relaxed);
                    return Err(AppError::Invalid(format!(
                        "the script ran longer than {} seconds; nothing was changed",
                        limits.time.as_secs()
                    )));
                }
            }
        }
        let ended = script
            .join()
            .map_err(|_| AppError::Invalid("the script interpreter failed".to_owned()))?;
        match &ended.result {
            Ok(_) if first_error.is_some() => Err(AppError::Invalid(String::new())),
            Ok(_) => Ok(ended),
            Err(e) => Err(AppError::Invalid(failure_text(e, &ended))),
        }
    };
    let session = host.session_mut()?;
    let read_only = access.is_read_only() || session.repository().is_read_only();
    let outcome = if read_only {
        // No transaction on a project agents may only read: the script
        // reads the session directly and every write is refused.
        serve(&mut Target::ReadOnly(session)).map(|ended| {
            let outcome = oa_app::Outcome {
                step,
                created: Vec::new(),
                changes: Vec::new(),
                backup: None,
            };
            (ended, outcome)
        })
    } else {
        session.transaction(&step, !a.dry_run, |tx| serve(&mut Target::Tx(tx)))
    };
    let (ended, outcome) = outcome.map_err(|e| {
        let text = e.to_string();
        ToolError::new(match &first_error {
            // A failed operation the script caught still fails the script:
            // the operation may have written part of its change.
            Some(op) if text.is_empty() => format!(
                "{op}. Nothing was changed: the whole script is undone when any operation \
                 fails, even if the script catches the error"
            ),
            Some(op) if !text.contains(op.as_str()) => {
                format!("{text}\nThe first failed operation was {op}.")
            }
            _ => text,
        })
    })?;
    let mut notes = Vec::new();
    if ended.truncated {
        notes.push(format!(
            "console output was cut at {} characters",
            limits.output
        ));
    }
    let text = ended.result.unwrap_or_else(|_| "null".to_owned());
    let result = if text.len() > limits.result {
        notes.push(format!(
            "the returned value was {} characters and is cut; return less, for example only \
             ids and names",
            text.len()
        ));
        Value::String(text.chars().take(limits.result).collect())
    } else {
        serde_json::from_str(&text).unwrap_or(Value::Null)
    };
    let created: Vec<CreatedView> = outcome.created.iter().map(CreatedView::from).collect();
    Ok((
        RunView {
            result,
            console: ended.console,
            step: (!a.dry_run && !outcome.changes.is_empty()).then_some(outcome.step),
            dry_run: a.dry_run,
            created_count: created.len(),
            created: created.into_iter().take(100).collect(),
            changes: outcome.changes.len(),
            operations,
            notes,
        },
        Vec::new(),
    ))
}

fn failure_text(error: &ScriptError, ended: &Ended) -> String {
    let mut text = format!("{error}. Nothing was changed.");
    if !ended.console.is_empty() {
        text.push_str("\nConsole output before the error:\n");
        for line in ended.console.iter().rev().take(20).rev() {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

/// The code mode function table of `docs/mcp.md`, generated from the tool
/// table like the API itself.
pub fn reference_markdown() -> String {
    let registry = registry();
    let mut out =
        String::from("| Function | Kind | What it does |\n|----------|------|--------------|\n");
    for (tool, script) in functions(&registry) {
        let kind = if script == ScriptUse::Write {
            "changes"
        } else {
            "reads"
        };
        let _ = writeln!(
            out,
            "| `oa.{}(args)` | {kind} | {} |",
            tool.name,
            first_sentence(&tool.description).replace('|', "\\|")
        );
    }
    let _ = writeln!(
        out,
        "\nLimits: {} s by default (up to {} s with `timeout_seconds`), {} MB of memory, {} \
         model operations, {} characters of console output and {} characters of returned value.",
        Limits::DEFAULT.time.as_secs(),
        Limits::MAX_TIME.as_secs(),
        Limits::DEFAULT.memory / (1024 * 1024),
        Limits::DEFAULT.operations,
        Limits::DEFAULT.output,
        Limits::DEFAULT.result
    );
    out
}

pub(crate) fn tools() -> Vec<ToolDef> {
    vec![
        call(
            SEARCH,
            "Search the script API",
            Effect::Read,
            true,
            "Code mode, step 1: finds functions of the JavaScript API for code_run by words \
             (`element create`, `layout`, `search`); detail `full` gives their TypeScript \
             declarations with every argument. The functions are the reading and changing \
             tools of this server, so their arguments are the same. The whole API is also \
             the resource oa://code-mode/api.d.ts.",
            search,
        ),
        call(
            RUN,
            "Run a script",
            Effect::Destructive,
            false,
            "Code mode, step 2: runs a JavaScript script that calls oa.<function>(args) many \
             times in one call: build or change dozens of elements, loop, read and decide, \
             and return only what you need. The whole script is one atomic undo step; if \
             anything throws, nothing is changed. `dry_run` rolls back even a successful \
             script. Sandboxed: no files, network, clock or timers; 30 s, 64 MB, 10000 \
             operations. Prefer it over many single tool calls.",
            run,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::{declarations, line_of, ts_type};
    use serde_json::json;

    #[test]
    fn schemas_become_typescript() {
        assert_eq!(ts_type(&json!({"type": "string"}), 0), "string");
        assert_eq!(
            ts_type(&json!({"type": "array", "items": {"type": "integer"}}), 0),
            "number[]"
        );
        assert_eq!(ts_type(&json!({"enum": ["a", "b"]}), 0), "\"a\" | \"b\"");
        assert_eq!(ts_type(&json!({"type": ["string", "null"]}), 0), "string");
        let object = ts_type(
            &json!({"type": "object", "properties": {"x": {"type": "number", "description": "X."}}, "required": ["x"]}),
            0,
        );
        assert!(
            object.contains("/** X. */") && object.contains("x: number;"),
            "{object}"
        );
    }

    #[test]
    fn the_api_names_every_script_function() {
        let d = declarations();
        for name in [
            "element_create(",
            "connector_create(",
            "model_search(",
            "diagram_layout(",
        ] {
            assert!(d.contains(name), "{name}");
        }
        assert!(
            !d.contains("project_open("),
            "call tools are not in scripts"
        );
        assert!(!d.contains("code_run("));
    }

    #[test]
    fn lines_come_from_the_script_frame() {
        assert_eq!(
            line_of("    at op (prelude.js:5:20)\n    at <anonymous> (script.js:12:3)\n"),
            Some(12)
        );
        assert_eq!(line_of("no frame"), None);
    }
}
