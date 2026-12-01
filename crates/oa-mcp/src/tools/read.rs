//! Reading tools (SRS 12.2): the package tree, element, connector and
//! diagram details, search, relationships, the metamodel, validation and
//! the change history.

#![allow(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oa_app::{Ref, Resolver, SearchKind, SearchQuery, Traverse, TreeNode};
use oa_model::ConnectorType;
use oa_notation::{ElementCategory, EndRule, Metamodel, NotationRegistry};

use super::args::{ConnectorKindName, DiagramTypeName, ElementTypeName};
use super::project::NoArgs;
use super::{Ctx, Effect, ToolDef, call, query};
use crate::error::{ToolError, ToolResult};
use crate::host::Host;
use crate::paging::Page;
use crate::views::{ConnectorView, DiagramView, ElementView, ItemView};

type Reply<T> = ToolResult<(T, Vec<ContentBlock>)>;

fn reply<T>(view: T) -> Reply<T> {
    Ok((view, Vec::new()))
}

/// A reference to one item.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ItemArgs {
    /// The item: GUID (`{...}`) or browser path (`Model/Package/Name`).
    pub item: String,
}

/// Arguments of `package_list`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageListArgs {
    /// Package or element to list; every model root when omitted.
    #[serde(default)]
    pub package: Option<String>,
    /// Levels to descend (default 1).
    #[serde(default)]
    pub depth: Option<usize>,
    /// Page size (default 100).
    #[serde(default)]
    pub limit: Option<usize>,
    /// `next_cursor` of the previous page.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// One entry of the package tree.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct TreeItem {
    /// `package`, `element` or `diagram`.
    pub kind: String,
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Element or diagram type; `Package` for packages.
    #[serde(rename = "type")]
    pub item_type: String,
    /// First stereotype.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stereotype: String,
    /// Depth below the listed package (0 for the package itself).
    pub depth: usize,
    /// GUID of the containing entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Number of direct children, listed or not.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub children: usize,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde skip predicate")]
fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A page of the package tree.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct TreeView {
    /// Entries in browser order (packages, diagrams, elements).
    pub items: Vec<TreeItem>,
    /// Cursor of the next page, absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

fn flatten(node: &TreeNode, depth: usize, parent: Option<&str>, out: &mut Vec<TreeItem>) {
    let id = node.guid.to_string();
    out.push(TreeItem {
        kind: node.kind.to_owned(),
        id: id.clone(),
        name: node.name.clone(),
        item_type: node.item_type.clone(),
        stereotype: node.stereotype.clone(),
        depth,
        parent: parent.map(str::to_owned),
        children: node.child_count,
    });
    for child in &node.children {
        flatten(child, depth + 1, Some(&id), out);
    }
}

fn package_list(cx: &Ctx<'_>, args: PackageListArgs) -> Reply<TreeView> {
    let page = Page::of(args.cursor.as_deref(), args.limit)?;
    let depth = args.depth.unwrap_or(1);
    if depth > 20 {
        return Err(ToolError::new("depth must be at most 20"));
    }
    let start = args.package.as_deref().map(Ref::parse);
    let tree = cx.q()?.package_tree(start.as_ref(), depth)?;
    let mut items = Vec::new();
    for node in &tree {
        flatten(node, 0, None, &mut items);
    }
    let (items, next_cursor) = page.apply(items);
    reply(TreeView { items, next_cursor })
}

fn element_get(cx: &Ctx<'_>, args: ItemArgs) -> Reply<ElementView> {
    let details = cx.q()?.element(&Ref::parse(&args.item))?;
    reply(ElementView::from(&details))
}

fn connector_get(cx: &Ctx<'_>, args: ItemArgs) -> Reply<ConnectorView> {
    let details = cx.q()?.connector(&Ref::parse(&args.item))?;
    reply(ConnectorView::from(&details))
}

fn diagram_get(cx: &Ctx<'_>, args: ItemArgs) -> Reply<DiagramView> {
    let details = cx.q()?.diagram(&Ref::parse(&args.item))?;
    reply(DiagramView::from(&details))
}

/// Arguments of `diagram_list`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DiagramListArgs {
    /// Only diagrams inside this package (at any depth); the whole model
    /// when omitted.
    #[serde(default)]
    pub package: Option<String>,
    /// Only diagrams of this type.
    #[serde(default, rename = "type")]
    pub diagram_type: Option<DiagramTypeName>,
    /// Page size (default 100).
    #[serde(default)]
    pub limit: Option<usize>,
    /// `next_cursor` of the previous page.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// A page of diagrams.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct DiagramListView {
    /// Diagrams in browser order.
    pub diagrams: Vec<ItemView>,
    /// Cursor of the next page, absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

fn diagram_list(cx: &Ctx<'_>, args: DiagramListArgs) -> Reply<DiagramListView> {
    let page = Page::of(args.cursor.as_deref(), args.limit)?;
    let session = cx.q()?;
    let wanted = args
        .diagram_type
        .as_ref()
        .map(|t| t.resolve(session.notation()))
        .transpose()?;
    let scope = match &args.package {
        Some(p) => {
            let resolver = Resolver::new(session.model(), None);
            let package = resolver.package(&Ref::parse(p))?;
            Some(format!("{}/", resolver.package_path(package.id)?))
        }
        None => None,
    };
    let all: Vec<ItemView> = session
        .diagrams()?
        .iter()
        .filter(|d| wanted.as_ref().is_none_or(|t| d.item_type == t.as_str()))
        .filter(|d| scope.as_ref().is_none_or(|s| d.path.starts_with(s)))
        .map(Into::into)
        .collect();
    let (diagrams, next_cursor) = page.apply(all);
    reply(DiagramListView {
        diagrams,
        next_cursor,
    })
}

/// Item kinds a search can return.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum KindArg {
    /// Packages.
    Package,
    /// Elements.
    Element,
    /// Diagrams.
    Diagram,
    /// Connectors.
    Connector,
    /// Attributes.
    Attribute,
    /// Operations.
    Operation,
}

impl KindArg {
    const fn kind(self) -> SearchKind {
        match self {
            Self::Package => SearchKind::Package,
            Self::Element => SearchKind::Element,
            Self::Diagram => SearchKind::Diagram,
            Self::Connector => SearchKind::Connector,
            Self::Attribute => SearchKind::Attribute,
            Self::Operation => SearchKind::Operation,
        }
    }
}

/// Arguments of `model_search`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SearchArgs {
    /// Text found in names, aliases and notes, case insensitive; empty
    /// matches everything the filters allow.
    #[serde(default)]
    pub query: String,
    /// Kinds of item to return; all kinds when omitted.
    #[serde(default)]
    pub kinds: Vec<KindArg>,
    /// Only elements of this type.
    #[serde(default)]
    pub element_type: Option<ElementTypeName>,
    /// Only items with this stereotype.
    #[serde(default)]
    pub stereotype: Option<String>,
    /// Only items inside this package or below it.
    #[serde(default)]
    pub package: Option<String>,
    /// Only elements with this tagged value name...
    #[serde(default)]
    pub tag: Option<String>,
    /// ...and, when given, this value.
    #[serde(default)]
    pub tag_value: Option<String>,
    /// Only elements with this status.
    #[serde(default)]
    pub status: Option<String>,
    /// Only items modified at or after this time (`YYYY-MM-DD HH:MM:SS`).
    #[serde(default)]
    pub modified_since: Option<String>,
    /// Page size (default 100).
    #[serde(default)]
    pub limit: Option<usize>,
    /// `next_cursor` of the previous page.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// One search hit.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct HitView {
    /// Kind of item.
    pub kind: String,
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Element, connector or diagram type.
    #[serde(rename = "type", default, skip_serializing_if = "String::is_empty")]
    pub item_type: String,
    /// First stereotype.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stereotype: String,
    /// Path of the package holding the item.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub package: String,
}

/// A page of search hits.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct SearchView {
    /// Hits.
    pub hits: Vec<HitView>,
    /// Cursor of the next page, absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

fn model_search(cx: &Ctx<'_>, args: SearchArgs) -> Reply<SearchView> {
    let page = Page::of(args.cursor.as_deref(), args.limit)?;
    let session = cx.q()?;
    let resolver = Resolver::new(session.model(), None);
    let package = args
        .package
        .as_deref()
        .map(|p| resolver.package(&Ref::parse(p)).map(|p| p.id))
        .transpose()?;
    let query = SearchQuery {
        text: args.query,
        kinds: args.kinds.iter().map(|k| k.kind()).collect(),
        element_type: args
            .element_type
            .map(|t| t.resolve().map(|t| t.as_str().to_owned()))
            .transpose()?,
        stereotype: args.stereotype,
        package,
        tag: args.tag.map(|t| (t, args.tag_value)),
        status: args.status,
        modified_since: args.modified_since,
        limit: page.offset + page.limit + 1,
    };
    let mut hits = Vec::new();
    for h in session.search(&query)? {
        let kind = serde_json::to_value(h.kind)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        hits.push(HitView {
            kind,
            id: h.guid.to_string(),
            name: h.name,
            item_type: h.item_type,
            stereotype: h.stereotype,
            package: h
                .package
                .map(|p| resolver.package_path(p))
                .transpose()?
                .unwrap_or_default(),
        });
    }
    let (hits, next_cursor) = page.apply(hits);
    reply(SearchView { hits, next_cursor })
}

/// Which way relationships are followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum TraverseArg {
    /// From source to target.
    Outgoing,
    /// From target to source.
    Incoming,
    /// Both ways (default).
    #[default]
    Both,
}

/// Arguments of `element_relationships`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RelationshipArgs {
    /// The element to start from.
    pub element: String,
    /// Connector hops to follow, 1 to 5 (default 1).
    #[serde(default)]
    pub hops: Option<usize>,
    /// Only these connector kinds; all when omitted.
    #[serde(default)]
    pub connector_types: Vec<ConnectorKindName>,
    /// Direction to follow.
    #[serde(default)]
    pub direction: TraverseArg,
    /// Page size (default 100).
    #[serde(default)]
    pub limit: Option<usize>,
    /// `next_cursor` of the previous page.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// An element reached through relationships.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct RelatedView {
    /// The element.
    pub element: ItemView,
    /// Hops from the start.
    pub depth: usize,
    /// The connector of the last hop.
    pub via: String,
    /// Its type.
    pub via_type: String,
    /// `outgoing` or `incoming`, seen from the previous element.
    pub direction: String,
}

/// A page of related elements.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct RelationshipsView {
    /// Related elements, nearest first.
    pub related: Vec<RelatedView>,
    /// Cursor of the next page, absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

fn element_relationships(cx: &Ctx<'_>, args: RelationshipArgs) -> Reply<RelationshipsView> {
    let page = Page::of(args.cursor.as_deref(), args.limit)?;
    let types: Vec<ConnectorType> = args
        .connector_types
        .iter()
        .map(|t| t.resolve().map(|s| s.connector_type))
        .collect::<ToolResult<_>>()?;
    let traverse = match args.direction {
        TraverseArg::Outgoing => Traverse::Outgoing,
        TraverseArg::Incoming => Traverse::Incoming,
        TraverseArg::Both => Traverse::Both,
    };
    let related = cx.q()?.relationships(
        &Ref::parse(&args.element),
        args.hops.unwrap_or(1),
        &types,
        traverse,
    )?;
    let all = related
        .iter()
        .map(|r| RelatedView {
            element: (&r.element).into(),
            depth: r.depth,
            via: r.via.to_string(),
            via_type: r.via_type.clone(),
            direction: r.direction.to_owned(),
        })
        .collect();
    let (related, next_cursor) = page.apply(all);
    reply(RelationshipsView {
        related,
        next_cursor,
    })
}

/// Arguments of `metamodel_describe`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MetamodelArgs {
    /// Describe the element and connector types of this diagram type.
    #[serde(default)]
    pub diagram_type: Option<DiagramTypeName>,
    /// Describe this element type and what may connect to it.
    #[serde(default)]
    pub element_type: Option<ElementTypeName>,
}

/// A diagram type.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct DiagramTypeView {
    /// The name to pass to the tools.
    pub name: String,
    /// The stored type name.
    pub stored: String,
}

/// An element type.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct ElementTypeView {
    /// Stored type name, as tools take it.
    pub name: String,
    /// `classifier`, `instance`, `activity_node`, `state_vertex`,
    /// `annotation`, `package` or `other`.
    pub category: String,
    /// `false` when the type is drawn as a labelled rectangle because its
    /// own notation is not implemented yet.
    pub native_notation: bool,
    /// Default width and height of a new diagram object.
    pub default_size: [f64; 2],
    /// For a UML name the baseline stores under another type: how it is
    /// stored (`StateNode`, subtype 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored_as: Option<String>,
    /// What the name stands for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A connector type and its connection rule.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct ConnectorTypeView {
    /// The kind to pass as `type` to `connector_create`.
    pub name: String,
    /// The rule for its ends under strict UML syntax.
    pub rule: String,
    /// Legal `source -> target` pairs among the types of this diagram.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<String>,
}

/// The metamodel description.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct MetamodelView {
    /// Every diagram type.
    pub diagram_types: Vec<DiagramTypeView>,
    /// The described diagram type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagram_type: Option<String>,
    /// Element types offered for it, or the described element type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub element_types: Vec<ElementTypeView>,
    /// Connector types offered for it, or those that may start or end at
    /// the described element type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connector_types: Vec<ConnectorTypeView>,
    /// How to read and use this description.
    pub notes: Vec<String>,
}

fn category_name(c: ElementCategory) -> &'static str {
    match c {
        ElementCategory::Classifier => "classifier",
        ElementCategory::Instance => "instance",
        ElementCategory::ActivityNode => "activity_node",
        ElementCategory::StateVertex => "state_vertex",
        ElementCategory::Annotation => "annotation",
        ElementCategory::Package => "package",
        ElementCategory::Other => "other",
    }
}

fn element_view(registry: &NotationRegistry, name: &str) -> ElementTypeView {
    let m = registry.metamodel();
    let size = registry.type_default_size(name);
    ElementTypeView {
        name: name.to_owned(),
        category: category_name(m.category(name)).to_owned(),
        native_notation: m.element_kind(name) != oa_notation::ElementKind::Placeholder,
        default_size: [size.width, size.height],
        stored_as: None,
        description: None,
    }
}

fn alias_view(registry: &NotationRegistry, a: &oa_notation::ElementAlias) -> ElementTypeView {
    let mut view = element_view(registry, a.element_type);
    a.name.clone_into(&mut view.name);
    view.native_notation = true;
    let mut stored = a.element_type.to_owned();
    if let Some(s) = a.subtype {
        stored = format!("{stored} subtype {s}");
    }
    if let Some(s) = a.stereotype {
        stored = format!("{stored} «{s}»");
    }
    view.stored_as = Some(stored);
    view.description = Some(a.description.to_owned());
    view
}

fn rule_text(m: &Metamodel, connector: &str, stereotype: &str) -> String {
    m.rule_for(connector, stereotype).map_or_else(
        || "joins any two elements".to_owned(),
        |r| match &r.ends {
            EndRule::CompatibleClassifiers => format!(
                "{}: the source is the specific element and the target the general one, of \
                 the same or a compatible type",
                r.description
            ),
            _ => r.description.clone(),
        },
    )
}

/// The toolbox entry `Type:stereotype` as a kind name for the tools.
fn kind_name(entry: &str) -> (String, String, String) {
    let (stored, stereotype) = entry.split_once(':').unwrap_or((entry, ""));
    let name = match (stored, stereotype) {
        ("UseCase", "include") => "Include".to_owned(),
        ("UseCase", "extend") => "Extend".to_owned(),
        ("Abstraction", "trace") => "Trace".to_owned(),
        ("Realisation", _) => "Realization".to_owned(),
        _ => stored.to_owned(),
    };
    (name, stored.to_owned(), stereotype.to_owned())
}

fn metamodel_describe(cx: &Ctx<'_>, args: MetamodelArgs) -> Reply<MetamodelView> {
    let registry: &NotationRegistry = cx.notation();
    let m = registry.metamodel();
    let mut view = MetamodelView {
        diagram_types: m
            .diagram_types()
            .iter()
            .map(|d| DiagramTypeView {
                name: d.label.clone(),
                stored: d.name.clone(),
            })
            .collect(),
        diagram_type: None,
        element_types: Vec::new(),
        connector_types: Vec::new(),
        notes: vec![
            "Pass a diagram_type to see its element and connector types, or an element_type \
             to see what may connect to it."
                .to_owned(),
        ],
    };
    if let Some(d) = &args.diagram_type {
        let stored = d.resolve(registry)?;
        let toolbox = m.toolbox(stored.as_str()).cloned().unwrap_or_default();
        view.diagram_type = Some(stored.to_string());
        view.element_types = toolbox
            .elements
            .iter()
            .map(|e| element_view(registry, e))
            .collect();
        // The UML names of the diagram's pseudostates, nodes and blocks.
        view.element_types.extend(
            oa_notation::aliases_for(stored.as_str(), &toolbox.elements)
                .into_iter()
                .map(|a| alias_view(registry, a)),
        );
        let semantic: Vec<&String> = toolbox
            .elements
            .iter()
            .filter(|e| m.category(e) != ElementCategory::Annotation)
            .collect();
        view.connector_types = toolbox
            .connectors
            .iter()
            .map(|entry| {
                let (name, stored, stereotype) = kind_name(entry);
                let mut examples = Vec::new();
                let ends: Vec<&String> = if stored == "NoteLink" {
                    toolbox.elements.iter().collect()
                } else {
                    semantic.clone()
                };
                'pairs: for s in &ends {
                    for t in &ends {
                        if m.check_connection(&stored, &stereotype, s, t).is_ok() {
                            examples.push(format!("{s} -> {t}"));
                            if examples.len() == 4 {
                                break 'pairs;
                            }
                        }
                    }
                }
                ConnectorTypeView {
                    rule: rule_text(m, &stored, &stereotype),
                    name,
                    examples,
                }
            })
            .collect();
        view.notes = vec![
            "Create elements with element_create or, for a whole diagram at once, \
             diagram_build; connect them with connector_create."
                .to_owned(),
            "Types outside this list may still be placed on the diagram.".to_owned(),
        ];
        if let Some(guide) = oa_notation::diagram_guide(stored.as_str()) {
            view.notes.insert(0, guide.to_owned());
        }
    }
    if let Some(e) = &args.element_type {
        let t = e.resolve()?;
        view.element_types.push(element_view(registry, t.as_str()));
        let all: Vec<String> = m.element_types().iter().map(|t| t.name.clone()).collect();
        for c in m.connector_types() {
            let legal = all.iter().any(|other| {
                m.check_connection(&c.name, "", t.as_str(), other).is_ok()
                    || m.check_connection(&c.name, "", other, t.as_str()).is_ok()
            });
            if legal && c.kind.is_some() {
                view.connector_types.push(ConnectorTypeView {
                    name: kind_name(&c.name).0,
                    rule: rule_text(m, &c.name, ""),
                    examples: Vec::new(),
                });
            }
        }
    }
    reply(view)
}

/// One finding of the validation.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct FindingView {
    /// `error` for structural damage.
    pub severity: String,
    /// The rule that found it.
    pub rule: String,
    /// The stored row (`table:key`).
    pub item: String,
    /// What is wrong.
    pub message: String,
}

/// Validation result.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct ValidationView {
    /// `true` when nothing was found.
    pub clean: bool,
    /// Findings.
    pub findings: Vec<FindingView>,
}

fn model_validate(host: &mut Host<'_>, _: NoArgs) -> Reply<ValidationView> {
    let report = host.session()?.check_integrity()?;
    let findings: Vec<FindingView> = report
        .findings
        .iter()
        .map(|f| FindingView {
            severity: "error".to_owned(),
            rule: format!("{:?}", f.check),
            item: format!("{}:{}", f.table, f.key),
            message: f.problem.clone(),
        })
        .collect();
    reply(ValidationView {
        clean: findings.is_empty(),
        findings,
    })
}

/// The change history of the session.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct HistoryView {
    /// Undoable steps, newest first.
    pub undo: Vec<String>,
    /// Redoable steps, newest first.
    pub redo: Vec<String>,
}

fn changes_list(host: &mut Host<'_>, _: NoArgs) -> Reply<HistoryView> {
    let s = host.session()?;
    reply(HistoryView {
        undo: s.undo_names(),
        redo: s.redo_names(),
    })
}

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        query(
            "package_list",
            "List package contents",
            Effect::Read,
            true,
            "Lists the packages, diagrams and elements below a package (all model roots when \
             `package` is omitted) to `depth` levels, as a flat list in browser order with \
             depth and parent. Paginated.",
            package_list,
        ),
        query(
            "element_get",
            "Get element",
            Effect::Read,
            true,
            "Returns every property of an element: type, stereotypes, notes, attributes, \
             operations with parameters, tagged values, constraints, owner, nested elements, \
             connectors with their other ends and the diagrams showing it.",
            element_get,
        ),
        query(
            "connector_get",
            "Get connector",
            Effect::Read,
            true,
            "Returns a connector: type, name, stereotypes, direction, guard and both ends \
             with role, multiplicity, aggregation and navigability.",
            connector_get,
        ),
        query(
            "diagram_list",
            "List diagrams",
            Effect::Read,
            true,
            "Lists diagrams of the whole model or of a package, optionally of one type. \
             Paginated.",
            diagram_list,
        ),
        query(
            "diagram_get",
            "Get diagram",
            Effect::Read,
            true,
            "Returns a diagram with its placed elements (x, y, width, height in pixels, y \
             downward) and shown connectors. Use diagram_render to see it.",
            diagram_get,
        ),
        query(
            "model_search",
            "Search model",
            Effect::Read,
            true,
            "Finds packages, elements, diagrams, connectors and features whose name, alias or \
             notes contain the query, with optional filters. Paginated.",
            model_search,
        ),
        query(
            "element_relationships",
            "Related elements",
            Effect::Read,
            true,
            "Lists the elements reachable from an element through connectors, up to 5 hops, \
             optionally by connector type and direction. Paginated.",
            element_relationships,
        ),
        query(
            "metamodel_describe",
            "Describe metamodel",
            Effect::Read,
            true,
            "Lists the diagram types; for a diagram type, the element and connector types it \
             offers with the rule each connector follows and legal examples; for an element \
             type, the connectors that may attach to it. Call it before building an \
             unfamiliar kind of diagram.",
            metamodel_describe,
        ),
        call(
            "model_validate",
            "Validate model",
            Effect::Read,
            true,
            "Runs the project integrity check and returns its findings (empty when the model \
             is sound).",
            model_validate,
        ),
        call(
            "changes_list",
            "List changes",
            Effect::Read,
            true,
            "Lists the undoable and redoable steps of this session, newest first.",
            changes_list,
        ),
    ]
}
