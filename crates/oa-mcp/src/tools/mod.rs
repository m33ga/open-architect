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

use oa_app::Command;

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

/// A call tool handler: arguments in, the structured view and extra
/// content blocks out.
pub(crate) type CallHandler<A, O> = fn(&mut Host, A) -> ToolResult<(O, Vec<ContentBlock>)>;

type CallFn = dyn Fn(&mut Host, Value) -> ToolResult<Output> + Send + Sync;
type WriteFn = dyn Fn(&Host, Value) -> ToolResult<Plan> + Send + Sync;

/// How a tool runs.
pub(crate) enum Runner {
    Call(Box<CallFn>),
    Write(Box<WriteFn>),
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
    let mut object = schema.as_object().cloned().unwrap_or_default();
    object.remove("$schema");
    object.remove("title");
    object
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

/// A tool that stands for commands.
pub(crate) fn write<A>(
    name: &'static str,
    title: &'static str,
    effect: Effect,
    description: &str,
    translate: fn(&Host, A) -> ToolResult<Plan>,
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
        runner: Runner::Write(Box::new(move |host, args| translate(host, parse(args)?))),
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
    /// deleting operation (FR-MCP-101).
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
    pub fn plan(&self, host: &Host, name: &str, args: Value) -> ToolResult<Plan> {
        match self.get(name).map(|t| &t.runner) {
            Some(Runner::Write(translate)) => translate(host, args),
            Some(Runner::Call(_)) => Err(ToolError::new(format!(
                "{name} cannot be used inside a batch; only tools that change the model can"
            ))),
            None => Err(unknown(name)),
        }
    }

    /// Runs a tool on the host thread. Access rules are checked by the
    /// caller.
    ///
    /// # Errors
    ///
    /// Returns the tool's error.
    pub fn run(&self, host: &mut Host, name: &str, args: Value) -> ToolResult<Output> {
        let tool = self.get(name).ok_or_else(|| unknown(name))?;
        match &tool.runner {
            Runner::Call(run) => run(host, args),
            Runner::Write(translate) => {
                let plan = translate(host, args)?;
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
pub fn diagram_image(host: &Host, diagram: &str, svg: bool) -> ToolResult<Vec<u8>> {
    let format = if svg {
        diagram::ImageFormat::Svg
    } else {
        diagram::ImageFormat::Png
    };
    Ok(diagram::render(host, diagram, format, None, None, None)?.bytes)
}

/// The shared registry of this build.
pub fn registry() -> Arc<Registry> {
    static REGISTRY: std::sync::OnceLock<Arc<Registry>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| Arc::new(Registry::new())).clone()
}
