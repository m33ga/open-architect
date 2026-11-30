//! Live mode tools (FR-MCP-031, FR-MCP-075): what the user sees in the
//! desktop application. They are always listed, so the tool list does not
//! depend on the host; in headless mode they say what to use instead.

#![allow(
    clippy::needless_pass_by_value,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oa_app::Ref;

use super::project::NoArgs;
use super::{Effect, ToolDef, call};
use crate::error::ToolResult;
use crate::host::{Host, Selection};
use crate::views::ItemView;

fn selection_get(host: &mut Host<'_>, _: NoArgs) -> ToolResult<(Selection, Vec<ContentBlock>)> {
    let selection = host.live()?.selection()?;
    Ok((selection, Vec::new()))
}

/// Arguments of `diagram_open`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OpenArgs {
    /// The diagram to bring to the front: GUID or path.
    pub diagram: String,
    /// Elements or connectors on it to select (GUIDs or paths).
    #[serde(default)]
    pub select: Vec<String>,
}

/// The diagram brought to the front.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct OpenedView {
    /// The diagram.
    pub diagram: ItemView,
    /// GUIDs of the items selected.
    pub selected: Vec<String>,
}

fn diagram_open(host: &mut Host<'_>, a: OpenArgs) -> ToolResult<(OpenedView, Vec<ContentBlock>)> {
    // Say first that headless mode cannot show anything.
    host.live()?;
    let (diagram, elements, connectors) = {
        let q = host.query()?;
        let details = q.diagram(&Ref::parse(&a.diagram))?;
        let resolver = q.resolver();
        let (mut elements, mut connectors) = (Vec::new(), Vec::new());
        for item in &a.select {
            match resolver.item(&Ref::parse(item))? {
                oa_app::Item::Element(e) => elements.push(e.guid.to_string()),
                oa_app::Item::Connector(c) => connectors.push(c.guid.to_string()),
                _ => {
                    return Err(crate::ToolError::new(format!(
                        "{item} is not an element or connector; select only those"
                    )));
                }
            }
        }
        (ItemView::from(&details.summary), elements, connectors)
    };
    host.live()?
        .open_diagram(&diagram.id, &elements, &connectors)?;
    let selected = elements.into_iter().chain(connectors).collect();
    Ok((OpenedView { diagram, selected }, Vec::new()))
}

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        call(
            "selection_get",
            "Get selection",
            Effect::Read,
            true,
            "Returns the diagram open in front in the Open Architect window and the elements \
             and connectors the user has selected, so `this class` or `these` can be resolved. \
             Live mode only (the server hosted by the running application).",
            selection_get,
        ),
        call(
            "diagram_open",
            "Open diagram in the window",
            Effect::Read,
            true,
            "Brings a diagram to the front in the Open Architect window and selects the given \
             elements or connectors, so the user can follow the work. Changes nothing in the \
             model. Live mode only.",
            diagram_open,
        ),
    ]
}
