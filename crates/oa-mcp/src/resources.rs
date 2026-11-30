//! Resources with the `oa://` scheme (FR-MCP-030): the project, packages,
//! elements, connectors and diagrams as JSON, and diagram images.

use rmcp::model::{Resource, ResourceContents, ResourceTemplate};

use oa_app::Ref;
use oa_model::Guid;
use oa_render::base64_encode;

use crate::error::{ToolError, ToolResult};
use crate::host::Host;
use crate::paging::Page;
use crate::tools::diagram_image;
use crate::views::{ConnectorView, DiagramView, ElementView};

/// The project resource.
pub(crate) const PROJECT_URI: &str = "oa://project";

/// The code mode API as TypeScript declarations (decision 0009).
pub(crate) const API_URI: &str = "oa://code-mode/api.d.ts";

fn api() -> Resource {
    Resource::new(API_URI, "code mode API")
        .with_description(
            "The JavaScript API of code_run as TypeScript declarations, generated from the \n             tool table.",
        )
        .with_mime_type("text/plain")
}

/// The resource templates.
pub(crate) fn templates() -> Vec<ResourceTemplate> {
    [
        (
            "oa://package/{guid}",
            "package",
            "A package with its direct contents (JSON).",
            "application/json",
        ),
        (
            "oa://element/{guid}",
            "element",
            "Every property of an element (JSON).",
            "application/json",
        ),
        (
            "oa://connector/{guid}",
            "connector",
            "A connector with both ends (JSON).",
            "application/json",
        ),
        (
            "oa://diagram/{guid}",
            "diagram",
            "A diagram with its objects and links (JSON).",
            "application/json",
        ),
        (
            "oa://diagram/{guid}/image.png",
            "diagram image",
            "The diagram rendered as PNG.",
            "image/png",
        ),
        (
            "oa://diagram/{guid}/image.svg",
            "diagram drawing",
            "The diagram rendered as SVG.",
            "image/svg+xml",
        ),
    ]
    .into_iter()
    .map(|(uri, name, description, mime)| {
        ResourceTemplate::new(uri, name)
            .with_description(description)
            .with_mime_type(mime)
    })
    .collect()
}

/// The listed resources: the project and every diagram, paginated.
///
/// # Errors
///
/// Fails for a bad cursor.
pub(crate) fn list(
    host: &Host<'_>,
    cursor: Option<&str>,
) -> ToolResult<(Vec<Resource>, Option<String>)> {
    let page = Page::of(cursor, None)?;
    let mut all = vec![api()];
    let Ok(session) = host.session() else {
        return Ok(page.apply(all));
    };
    all.extend([Resource::new(PROJECT_URI, "project")
        .with_description("Project information")
        .with_mime_type("application/json")]);
    for d in session.query().diagrams()? {
        all.push(
            Resource::new(format!("oa://diagram/{}", d.guid), d.path.clone())
                .with_description(format!("{} diagram", d.item_type))
                .with_mime_type("application/json"),
        );
    }
    Ok(page.apply(all))
}

fn json(uri: &str, value: &impl serde::Serialize) -> ToolResult<ResourceContents> {
    let text = serde_json::to_string(value)
        .map_err(|e| ToolError::new(format!("cannot encode {uri}: {e}")))?;
    Ok(ResourceContents::text(text, uri).with_mime_type("application/json"))
}

fn guid(uri: &str, text: &str) -> ToolResult<Ref> {
    Guid::parse(text)
        .map(Ref::Guid)
        .map_err(|_| ToolError::new(format!("{uri}: `{text}` is not a GUID like {{...}}")))
}

/// Reads a resource.
///
/// # Errors
///
/// Fails for unknown URIs and missing items.
pub(crate) fn read(host: &Host<'_>, uri: &str) -> ToolResult<ResourceContents> {
    if uri == API_URI {
        return Ok(
            ResourceContents::text(crate::code::declarations(), uri).with_mime_type("text/plain")
        );
    }
    let session = host.session()?;
    let q = session.query();
    if uri == PROJECT_URI {
        return json(uri, &q.project_info()?);
    }
    let rest = uri
        .strip_prefix("oa://")
        .ok_or_else(|| ToolError::new(format!("{uri} is not an oa:// resource")))?;
    let (kind, tail) = rest
        .split_once('/')
        .ok_or_else(|| ToolError::new(format!("{uri} names no item")))?;
    match kind {
        "package" => json(uri, &q.package_tree(Some(&guid(uri, tail)?), 1)?),
        "element" => json(uri, &ElementView::from(&q.element(&guid(uri, tail)?)?)),
        "connector" => json(uri, &ConnectorView::from(&q.connector(&guid(uri, tail)?)?)),
        "diagram" => match tail.split_once('/') {
            None => json(uri, &DiagramView::from(&q.diagram(&guid(uri, tail)?)?)),
            Some((id, "image.png")) => {
                let bytes = diagram_image(host, &guid(uri, id)?.to_string(), false)?;
                Ok(ResourceContents::blob(base64_encode(&bytes), uri).with_mime_type("image/png"))
            }
            Some((id, "image.svg")) => {
                let bytes = diagram_image(host, &guid(uri, id)?.to_string(), true)?;
                Ok(
                    ResourceContents::text(String::from_utf8_lossy(&bytes).into_owned(), uri)
                        .with_mime_type("image/svg+xml"),
                )
            }
            Some(_) => Err(ToolError::new(format!(
                "{uri}: a diagram offers image.png and image.svg"
            ))),
        },
        _ => Err(ToolError::new(format!(
            "{uri}: unknown resource kind `{kind}`; see the resource templates"
        ))),
    }
}
