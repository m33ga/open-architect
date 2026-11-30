//! The tool registry (SRS 12.1 to 12.4).
//!
//! Every tool has a name, a title, a description written for the model, the
//! annotations of FR-MCP-011 and JSON Schemas for its input and structured
//! output, generated from the Rust types the handler reads and writes, so
//! the schemas cannot drift from the code.
//!
//! Tools come in two forms. A *call* runs on the host thread and returns
//! its output. A *write* only translates its arguments into `oa-app`
//! commands (decision D-04); the registry executes them as one undo step,
//! and `model_apply` concatenates the translations of several writes into
//! one atomic batch (FR-MCP-048).

mod args;
mod diagram;
mod live;
mod model;
mod project;
mod read;

pub use model::BATCH_TOOLS;

use std::sync::Arc;

use rmcp::model::{ContentBlock, JsonObject};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use oa_app::{Command, Queries};
use oa_notation::NotationRegistry;

use crate::error::{ToolError, ToolResult};
use crate::host::Host;
use crate::views::ChangeView;

/// What a tool does to the model (FR-MCP-011 annotations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Reads only.
    Read,
    /// Adds or changes items; nothing is deleted.
    Write,
    /// May delete model items or remove them from diagrams.
    Destructive,
}

/// The output of a tool call.
#[derive(Debug, Clone)]
pub struct Output {
    /// The structured result, an object matching the output schema.
    pub structured: Value,
    /// Extra content blocks (images) shown after the text.
    pub extra: Vec<ContentBlock>,
    /// Model items the call created or changed, for the activity log;
    /// not sent to the client.
    pub affected: Vec<crate::activity::ActivityItem>,
}

impl Output {
    /// An output from a serializable view.
    ///
    /// # Errors
    ///
    /// Fails only when the view cannot be serialized.
    pub fn of(view: &impl Serialize) -> ToolResult<Self> {
        Ok(Self {
            structured: serde_json::to_value(view)
                .map_err(|e| ToolError::new(format!("cannot encode the result: {e}")))?,
            extra: Vec::new(),
            affected: Vec::new(),
        })
    }
}

/// The commands a write tool stands for.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Undo step name.
    pub step: String,
    /// The commands, run atomically.
    pub commands: Vec<Command>,
}

/// What reading tools and write translations see: queries over the
/// model, in a session or inside an open transaction (code mode), and the
/// notation.
pub struct Ctx<'a> {
    query: Option<Queries<'a>>,
    notation: &'a NotationRegistry,
}

fn builtin_notation() -> &'static NotationRegistry {
    static BUILTIN: std::sync::OnceLock<NotationRegistry> = std::sync::OnceLock::new();
    BUILTIN.get_or_init(NotationRegistry::builtin)
}

impl<'a> Ctx<'a> {
    /// The context of the host's open project; without one, only the
    /// built-in notation.
    pub fn of(host: &'a Host<'_>) -> Self {
        match host.session() {
            Ok(session) => Self {
                notation: session.notation(),
                query: Some(session.query()),
            },
            Err(_) => Self {
                query: None,
                notation: builtin_notation(),
            },
        }
    }

    /// A context over `query`.
    pub fn over(query: Queries<'a>) -> Self {
        Self {
            notation: query.notation(),
            query: Some(query),
        }
    }

    /// The queries.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn q(&self) -> ToolResult<&Queries<'a>> {
        self.query.as_ref().ok_or_else(crate::host::no_project)
    }

    /// The notation.
    pub fn notation(&self) -> &'a NotationRegistry {
        self.notation
    }
}

/// A call tool handler: arguments in, the structured view and extra
/// content blocks out.
pub(crate) type CallHandler<A, O> = fn(&mut Host<'_>, A) -> ToolResult<(O, Vec<ContentBlock>)>;

/// A reading tool handler; it may also run inside code mode.
pub(crate) type QueryHandler<A, O> = fn(&Ctx<'_>, A) -> ToolResult<(O, Vec<ContentBlock>)>;

type CallFn = dyn Fn(&mut Host<'_>, Value) -> ToolResult<Output> + Send + Sync;
type QueryFn = dyn Fn(&Ctx<'_>, Value) -> ToolResult<Output> + Send + Sync;
type WriteFn = dyn Fn(&Ctx<'_>, Value) -> ToolResult<Plan> + Send + Sync;

/// How a tool runs.
pub(crate) enum Runner {
    /// Needs the host: the session itself, rendering, files, history.
    Call(Box<CallFn>),
    /// Reads through queries; also available in code mode.
    Query(Box<QueryFn>),
    /// Translates into commands; also available in code mode.
    Write(Box<WriteFn>),
}

/// How a tool is offered to scripts in code mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptUse {
    /// Not available in scripts.
    No,
    /// A reading function.
    Read,
    /// A changing function.
    Write,
}

/// One tool.
pub struct ToolDef {
    /// Name (`snake_case`, as in SRS chapter 12).
    pub name: &'static str,
    /// Human readable title.
    pub title: &'static str,
    /// What the tool does and how to call it.
    pub description: String,
    /// Effect on the model.
    pub effect: Effect,
    /// Calling twice with the same arguments changes nothing more.
    pub idempotent: bool,
    /// Deleting model items needs the user's confirmation (FR-MCP-101).
    pub confirm: bool,
    /// JSON Schema of the arguments.
    pub input_schema: JsonObject,
    /// JSON Schema of the structured result.
    pub output_schema: JsonObject,
    pub(crate) runner: Runner,
}

impl ToolDef {
    /// Marks a tool that deletes model items: its calls need the user's
    /// confirmation (FR-MCP-101).
    #[must_use]
    pub(crate) fn confirming(mut self) -> Self {
        self.confirm = true;
        self
    }
}

impl std::fmt::Debug for ToolDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolDef")
            .field("name", &self.name)
            .field("effect", &self.effect)
            .finish_non_exhaustive()
    }
}

fn schema<T: JsonSchema>(deserialize: bool) -> JsonObject {
    let settings = SchemaSettings::draft2020_12().with(|s| {
        s.inline_subschemas = true;
    });
    let settings = if deserialize {
        settings.for_deserialize()
    } else {
        settings.for_serialize()
    };
    let schema = settings.into_generator().into_root_schema_for::<T>();
    let mut value = schema.to_value();
    strip_number_formats(&mut value);
    if deserialize {
        drop_null_types(&mut value);
    }
    let mut object = value.as_object().cloned().unwrap_or_default();
    object.remove("$schema");
    object.remove("title");
    object
}

/// Arguments are optional by leaving them out, so input schemas need not
/// admit `null`: `["string", "null"]` becomes `"string"`. A single `type`
/// is what clients with a narrower schema dialect (Gemini's function
/// declarations) accept; the server still reads `null` as absent.
fn drop_null_types(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(types)) = map.get("type") {
                let kept: Vec<Value> = types.iter().filter(|t| *t != "null").cloned().collect();
                if kept.len() == 1 && kept.len() < types.len() {
                    map.insert("type".to_owned(), kept[0].clone());
                }
            }
            map.values_mut().for_each(drop_null_types);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_null_types),
        _ => {}
    }
}

/// Removes the Rust integer and float `format`s schemars writes (`uint`,
/// `int64`, `double`, ...): they are not JSON Schema formats, and validators
/// such as the MCP Inspector's warn about every one of them.
fn strip_number_formats(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let numeric = map.get("format").and_then(Value::as_str).is_some_and(|f| {
                matches!(
                    f,
                    "uint"
                        | "uint8"
                        | "uint16"
                        | "uint32"
                        | "uint64"
                        | "uint128"
                        | "int"
                        | "int8"
                        | "int16"
                        | "int32"
                        | "int64"
                        | "int128"
                        | "float"
                        | "double"
                )
            });
            if numeric {
                map.remove("format");
            }
            map.values_mut().for_each(strip_number_formats);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_number_formats),
        _ => {}
    }
}

/// Reads tool arguments into `A`, naming the bad argument on failure.
pub(crate) fn parse<A: DeserializeOwned>(args: Value) -> ToolResult<A> {
    let args = if args.is_null() {
        Value::Object(serde_json::Map::new())
    } else {
        args
    };
    serde_json::from_value(args).map_err(|e| {
        ToolError::new(format!(
            "invalid arguments: {e}. Check the tool's input schema for the expected names and \
             values"
        ))
    })
}

/// A tool that runs on the host thread.
pub(crate) fn call<A, O>(
    name: &'static str,
    title: &'static str,
    effect: Effect,
    idempotent: bool,
    description: &str,
    run: CallHandler<A, O>,
) -> ToolDef
where
    A: DeserializeOwned + JsonSchema + 'static,
    O: Serialize + JsonSchema + 'static,
{
    ToolDef {
        name,
        title,
        description: description.to_owned(),
        effect,
        idempotent,
        confirm: false,
        input_schema: schema::<A>(true),
        output_schema: schema::<O>(false),
        runner: Runner::Call(Box::new(move |host, args| {
            let (view, extra) = run(host, parse(args)?)?;
            let mut out = Output::of(&view)?;
            out.extra = extra;
            Ok(out)
        })),
    }
}

/// A reading tool; it runs on the host thread and inside code mode.
pub(crate) fn query<A, O>(
    name: &'static str,
    title: &'static str,
    effect: Effect,
    idempotent: bool,
    description: &str,
    run: QueryHandler<A, O>,
) -> ToolDef
where
    A: DeserializeOwned + JsonSchema + 'static,
    O: Serialize + JsonSchema + 'static,
{
    let mut def = call::<A, O>(name, title, effect, idempotent, description, |_, _| {
        Err(ToolError::new("unreachable"))
    });
    def.runner = Runner::Query(Box::new(move |cx, args| {
        let (view, extra) = run(cx, parse(args)?)?;
        let mut out = Output::of(&view)?;
        out.extra = extra;
        Ok(out)
    }));
    def
}

/// A tool that stands for commands.
pub(crate) fn write<A>(
    name: &'static str,
    title: &'static str,
    effect: Effect,
    description: &str,
    translate: fn(&Ctx<'_>, A) -> ToolResult<Plan>,
) -> ToolDef
where
    A: DeserializeOwned + JsonSchema + 'static,
{
    ToolDef {
        name,
        title,
        description: description.to_owned(),
        effect,
        idempotent: false,
        confirm: false,
        input_schema: schema::<A>(true),
        output_schema: schema::<ChangeView>(false),
        runner: Runner::Write(Box::new(move |cx, args| translate(cx, parse(args)?))),
    }
}

/// The registry of every tool.
pub struct Registry {
    tools: Vec<ToolDef>,
}

impl Registry {
    /// Every tool of this build, in the order clients list them.
    pub fn new() -> Self {
        let mut tools = Vec::new();
        tools.extend(project::tools());
        tools.extend(read::tools());
        tools.extend(model::tools());
        tools.extend(diagram::tools());
        tools.extend(live::tools());
        tools.extend(crate::code::tools());
        Self { tools }
    }

    /// The tools.
    pub fn tools(&self) -> &[ToolDef] {
        &self.tools
    }

    /// A tool by name.
    pub fn get(&self, name: &str) -> Option<&ToolDef> {
        self.tools.iter().find(|t| t.name == name)
    }

    /// `true` when a call deletes model items and so needs the user's
    /// confirmation: a deleting tool, or a `model_apply` batch with a
    /// deleting operation (FR-MCP-101). A code mode script is confirmed
    /// when it deletes, at the moment it does (see `crate::code`).
    pub fn needs_confirmation(&self, name: &str, args: &Value) -> bool {
        if name == "model_apply" {
            return args
                .get("operations")
                .and_then(Value::as_array)
                .is_some_and(|ops| {
                    ops.iter().any(|op| {
                        op.get("tool")
                            .and_then(Value::as_str)
                            .and_then(|t| self.get(t))
                            .is_some_and(|t| t.confirm)
                    })
                });
        }
        self.get(name).is_some_and(|t| t.confirm)
    }

    /// Translates a write tool call into its plan.
    ///
    /// # Errors
    ///
    /// Fails for unknown or non write tools and bad arguments.
    pub fn plan(&self, cx: &Ctx<'_>, name: &str, args: Value) -> ToolResult<Plan> {
        match self.get(name).map(|t| &t.runner) {
            Some(Runner::Write(translate)) => translate(cx, args),
            Some(_) => Err(ToolError::new(format!(
                "{name} cannot be used inside a batch; only tools that change the model can"
            ))),
            None => Err(unknown(name)),
        }
    }

    /// Runs a reading tool over `cx`.
    ///
    /// # Errors
    ///
    /// Fails for unknown or non reading tools and returns the tool's error.
    pub fn read(&self, cx: &Ctx<'_>, name: &str, args: Value) -> ToolResult<Output> {
        match self.get(name).map(|t| &t.runner) {
            Some(Runner::Query(run)) => run(cx, args),
            Some(_) => Err(ToolError::new(format!("{name} is not a reading tool"))),
            None => Err(unknown(name)),
        }
    }

    /// How `tool` is offered to scripts.
    pub fn script_use(tool: &ToolDef) -> ScriptUse {
        match tool.runner {
            Runner::Query(_) => ScriptUse::Read,
            Runner::Write(_) => ScriptUse::Write,
            Runner::Call(_) => ScriptUse::No,
        }
    }

    /// Runs a tool on the host thread. Access rules are checked by the
    /// caller.
    ///
    /// # Errors
    ///
    /// Returns the tool's error.
    pub fn run(&self, host: &mut Host<'_>, name: &str, args: Value) -> ToolResult<Output> {
        let tool = self.get(name).ok_or_else(|| unknown(name))?;
        if tool.effect == Effect::Read {
            return Self::dispatch(host, tool, args);
        }
        // Collect what the call changes, for the activity log.
        let changes = Arc::new(std::sync::Mutex::new(Vec::new()));
        let subscription = host.session_mut().ok().map(|s| {
            let changes = changes.clone();
            s.subscribe(move |event| {
                if let Ok(mut c) = changes.lock() {
                    c.extend(event.changes.iter().map(|m| m.item.clone()));
                }
            })
        });
        let mut result = Self::dispatch(host, tool, args);
        if let (Some(id), Ok(session)) = (subscription, host.session_mut()) {
            session.unsubscribe(id);
        }
        if let (Ok(out), Ok(session), Ok(changes)) = (&mut result, host.session(), changes.lock()) {
            out.affected = crate::views::affected(session.model(), &changes);
        }
        result
    }

    fn dispatch(host: &mut Host<'_>, tool: &ToolDef, args: Value) -> ToolResult<Output> {
        match &tool.runner {
            Runner::Call(run) => run(host, args),
            Runner::Query(run) => run(&Ctx::of(host), args),
            Runner::Write(translate) => {
                let plan = translate(&Ctx::of(host), args)?;
                let outcome = host.execute(&plan.step, &plan.commands)?;
                Output::of(&ChangeView::from(&outcome))
            }
        }
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

fn unknown(name: &str) -> ToolError {
    ToolError::new(format!(
        "there is no tool named {name}; list the tools to see the available ones"
    ))
}

fn schema_type(property: &Value) -> String {
    let values: Option<Vec<Value>> = property
        .get("enum")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| {
            // Documented enumerations are `oneOf` constants.
            let alternatives = property.get("oneOf")?.as_array()?;
            alternatives
                .iter()
                .map(|a| a.get("const").cloned())
                .collect::<Option<Vec<Value>>>()
        });
    if let Some(values) = values {
        let names: Vec<&str> = values.iter().filter_map(Value::as_str).collect();
        return if names.len() > 16 {
            "string (one of the metamodel types)".to_owned()
        } else {
            names
                .iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(" \\| ")
        };
    }
    let kind = match property.get("type") {
        Some(Value::String(t)) => t.clone(),
        Some(Value::Array(ts)) => ts
            .iter()
            .filter_map(Value::as_str)
            .filter(|t| *t != "null")
            .collect::<Vec<_>>()
            .join(" or "),
        _ => {
            // An optional value: the alternatives other than null.
            let alternatives = property
                .get("anyOf")
                .or_else(|| property.get("oneOf"))
                .and_then(Value::as_array);
            return alternatives.map_or_else(
                || "any".to_owned(),
                |list| {
                    list.iter()
                        .filter(|a| a.get("type") != Some(&Value::from("null")))
                        .map(schema_type)
                        .collect::<Vec<_>>()
                        .join(" or ")
                },
            );
        }
    };
    if kind == "array"
        && let Some(items) = property.get("items")
    {
        return format!("array of {}", schema_type(items));
    }
    kind
}

fn first_sentence(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.find(". ") {
        Some(end) => text[..=end].to_owned(),
        None => text,
    }
}

/// The tool reference of `docs/mcp.md`, generated from the registry so
/// that the documentation cannot drift from the tools.
pub fn reference_markdown() -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for t in registry().tools() {
        let effect = match t.effect {
            Effect::Read => "reads",
            Effect::Write => "changes the model",
            Effect::Destructive => "may delete",
        };
        let confirm = if t.confirm {
            ", asks for confirmation"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "### `{}`: {}
",
            t.name, t.title
        );
        let _ = writeln!(
            out,
            "{} ({effect}{confirm})
",
            t.description
        );
        let properties = t.input_schema.get("properties").and_then(Value::as_object);
        let required: Vec<&str> = t
            .input_schema
            .get("required")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |r| r.iter().filter_map(Value::as_str).collect());
        match properties {
            Some(props) if !props.is_empty() => {
                let _ = writeln!(out, "| Argument | Type | Description |");
                let _ = writeln!(out, "|----------|------|-------------|");
                for (name, property) in props {
                    let marker = if required.contains(&name.as_str()) {
                        " (required)"
                    } else {
                        ""
                    };
                    let description = property
                        .get("description")
                        .and_then(Value::as_str)
                        .map_or_else(String::new, first_sentence)
                        .replace('|', "\\|");
                    let _ = writeln!(
                        out,
                        "| `{name}`{marker} | {} | {description} |",
                        schema_type(property)
                    );
                }
                out.push('\n');
            }
            _ => out.push_str("No arguments.\n\n"),
        }
    }
    out
}

/// A diagram rendered as PNG (or SVG text) bytes, for resources.
///
/// # Errors
///
/// Fails when the diagram does not exist or cannot be rendered.
pub fn diagram_image(host: &Host<'_>, diagram: &str, svg: bool) -> ToolResult<Vec<u8>> {
    let format = if svg {
        diagram::ImageFormat::Svg
    } else {
        diagram::ImageFormat::Png
    };
    Ok(diagram::render(
        &host.query()?,
        host.renderer(),
        diagram,
        format,
        None,
        None,
        None,
    )?
    .bytes)
}

/// The shared registry of this build.
pub fn registry() -> Arc<Registry> {
    static REGISTRY: std::sync::OnceLock<Arc<Registry>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| Arc::new(Registry::new())).clone()
}
