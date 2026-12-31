//! Diagrams, diagram objects and diagram links (SRS 12.4 without layout and
//! rendering).

use std::collections::{BTreeSet, HashMap};

use oa_model::codec::{
    DiagramRect, Edge, LineStyle, LinkGeometry, LinkPath, LinkStyle, ObjectStyle,
};
use oa_model::{
    ConnectorId, ConnectorType, ConstraintOwner, Diagram, DiagramId, DiagramLink, DiagramLinkId,
    DiagramObject, ElementId, Guid, PackageId, StereotypeOwner, TagOwner,
};

use super::Exec;
use crate::command::{Command, DiagramPatch, Placement};
use crate::error::{AppError, AppResult};
use crate::refs::{Owner, Ref};
use crate::scene::Projector;

/// Gap kept between automatically placed objects.
const GAP: i64 = 40;

/// The side of `from` facing `to`.
pub(crate) fn edge_towards(from: DiagramRect, to: DiagramRect) -> Edge {
    let (fx, fy) = (
        i64::midpoint(from.left, from.right),
        i64::midpoint(from.top, from.bottom),
    );
    let (tx, ty) = (
        i64::midpoint(to.left, to.right),
        i64::midpoint(to.top, to.bottom),
    );
    let (dx, dy) = (tx - fx, ty - fy);
    if dx.abs() >= dy.abs() {
        if dx >= 0 { Edge::Right } else { Edge::Left }
    } else if dy >= 0 {
        Edge::Bottom
    } else {
        Edge::Top
    }
}

/// The first grid position, scanning rows left to right, where a
/// `width` x `height` box does not overlap `taken` (FR-MCP-062).
fn free_position(taken: &[DiagramRect], width: i64, height: i64, page_width: i64) -> (i64, i64) {
    let row_width = page_width.max(width + 2 * GAP);
    let mut y = GAP;
    loop {
        let mut x = GAP;
        while x + width <= row_width - GAP || x == GAP {
            let candidate =
                DiagramRect::from_xywh(x - GAP / 2, y - GAP / 2, width + GAP, height + GAP);
            if !taken.iter().any(|r| r.intersects(candidate)) {
                return (x, y);
            }
            x += GAP / 2;
        }
        y += GAP / 2;
    }
}

/// The automatic sizes, in whole pixels, of placements of `d` (stored
/// or not), or `None` when the session has no renderer to measure with.
pub(crate) fn auto_sizes(
    x: &Exec<'_>,
    d: &Diagram,
    objects: &[DiagramObject],
) -> AppResult<Option<Vec<(i64, i64)>>> {
    let Some(renderer) = x.renderer else {
        return Ok(None);
    };
    let scene = Projector::new(x.model(), x.notation).measurement_scene(d, objects)?;
    #[expect(clippy::cast_possible_truncation, reason = "whole pixel sizes")]
    let sizes = renderer
        .auto_sizes(&scene, None)
        .iter()
        .map(|(_, size)| (size.width.ceil() as i64, size.height.ceil() as i64))
        .collect();
    Ok(Some(sizes))
}

pub(super) fn object_of(
    x: &Exec<'_>,
    diagram: DiagramId,
    element: ElementId,
) -> AppResult<DiagramObject> {
    x.model()
        .diagram_objects(diagram)?
        .into_iter()
        .find(|o| o.element == element)
        .ok_or_else(|| AppError::NotFound(format!("element {element} on diagram {diagram}")))
}

/// Makes the links of a connector match the diagrams: a link on every
/// diagram showing both ends (FR-MCP-063), no link where an end is missing,
/// and placement references that point at the current ends.
pub(crate) fn sync_links(x: &mut Exec<'_>, connector: ConnectorId) -> AppResult<()> {
    let c = x.model().connector(connector)?;
    let source_diagrams: BTreeSet<DiagramId> = x
        .model()
        .diagrams_showing(c.source.element)?
        .into_iter()
        .collect();
    let target_diagrams: BTreeSet<DiagramId> = x
        .model()
        .diagrams_showing(c.target.element)?
        .into_iter()
        .collect();
    for diagram in source_diagrams.union(&target_diagrams) {
        let objects = x.model().diagram_objects(*diagram)?;
        let source = objects.iter().find(|o| o.element == c.source.element);
        let target = objects.iter().find(|o| o.element == c.target.element);
        let links: Vec<DiagramLink> = x
            .model()
            .diagram_links(*diagram)?
            .into_iter()
            .filter(|l| l.connector == connector)
            .collect();
        // A diagram bound Message has no link on any other diagram. On its
        // own diagram a sequence Message has none either (research section
        // 9.1), and a communication Message has one, `Mode=1`, with its
        // position beside the link it is drawn along
        // (`docs/research/sequence-storage.md`).
        let own_message =
            c.connector_type == ConnectorType::Collaboration && c.diagram == Some(*diagram);
        let bound_elsewhere = c.diagram.is_some_and(|d| d != *diagram)
            || (c.diagram.is_some()
                && super::sequence::is_message_type(&c.connector_type)
                && !own_message);
        match (source, target) {
            (Some(s), Some(t)) if !bound_elsewhere => {
                let (sd, td) = (
                    s.style.duid().unwrap_or_default(),
                    t.style.duid().unwrap_or_default(),
                );
                if links.is_empty() {
                    let (geometry, style) = if own_message {
                        let mut style = LinkStyle::new(sd, td);
                        style.0.set("Mode", "1");
                        (
                            LinkGeometry::parse(&c.default_geometry).with_label_slots(),
                            style,
                        )
                    } else {
                        let mut style = LinkStyle::new(sd, td);
                        if c.route_style == LineStyle::Direct.code() {
                            // The link takes its connector's direct line,
                            // which Enterprise Architect writes as
                            // `Mode=1` (an interrupt flow).
                            style.set_line_style(LineStyle::Direct);
                        }
                        (LinkGeometry::new(edge_towards(s.rect, t.rect)), style)
                    };
                    x.w.insert_diagram_link(&DiagramLink {
                        id: DiagramLinkId(0),
                        diagram: *diagram,
                        connector,
                        geometry,
                        style,
                        path: LinkPath::default(),
                        hidden: false,
                    })?;
                } else {
                    for mut link in links {
                        if link.style.source_duid() != Some(sd)
                            || link.style.target_duid() != Some(td)
                        {
                            link.style.0.set("SOID", sd);
                            link.style.0.set("EOID", td);
                            x.w.update_diagram_link(&link)?;
                        }
                    }
                }
            }
            _ => {
                for link in links {
                    x.w.delete_diagram_link(link.id)?;
                }
            }
        }
    }
    Ok(())
}

fn place(x: &mut Exec<'_>, diagram: &Diagram, placement: &Placement) -> AppResult<ElementId> {
    let element = x.resolver().element(&placement.element)?;
    let objects = x.model().diagram_objects(diagram.id)?;
    if objects.iter().any(|o| o.element == element.id) {
        return Err(AppError::invalid(format!(
            "{} is already on diagram {}",
            element.name, diagram.name
        )));
    }
    // Table VIS-T4 sizes are whole pixels.
    let size = x.notation.type_default_size(element.element_type.as_str());
    #[expect(clippy::cast_possible_truncation, reason = "whole pixel sizes")]
    let (default_width, default_height) = (size.width.round() as i64, size.height.round() as i64);
    let mut width = placement.width.unwrap_or(default_width).max(1);
    let mut height = placement.height.unwrap_or(default_height).max(1);
    // FR-MCP-062: an omitted size is the type's default enlarged to fit the
    // visible content.
    if placement.width.is_none() || placement.height.is_none() {
        let probe = DiagramObject::new(
            diagram.id,
            element.id,
            DiagramRect::from_xywh(0, 0, width, height),
        );
        if let Some(sizes) = auto_sizes(x, diagram, std::slice::from_ref(&probe))?
            && let Some(&(w, h)) = sizes.first()
        {
            if placement.width.is_none() {
                width = width.max(w);
            }
            if placement.height.is_none() {
                height = height.max(h);
            }
        }
    }
    if placement.height.is_none()
        && let Some(least) = partitioned_height(x, &element)?
    {
        height = height.max(least);
    }
    let rect = if let Some(rect) =
        super::sequence::placement_rect(x, diagram, &element, placement, (width, height))?
    {
        rect
    } else if let Some(rect) = super::timing::placement_rect(x, diagram, &element, placement)? {
        rect
    } else if let Some(rect) =
        super::containers::placement_rect(x, diagram, placement, (width, height))?
    {
        rect
    } else {
        let (left, top) = if let (Some(left), Some(top)) = (placement.x, placement.y) {
            (left, top)
        } else {
            let taken: Vec<DiagramRect> = objects.iter().map(|o| o.rect).collect();
            let (fx, fy) = free_position(&taken, width, height, diagram.page_width.max(800));
            (placement.x.unwrap_or(fx), placement.y.unwrap_or(fy))
        };
        DiagramRect::from_xywh(left, top, width, height)
    };
    let objects = x.model().diagram_objects(diagram.id)?;
    let mut object = DiagramObject::new(diagram.id, element.id, rect);
    if element.element_type == oa_model::ElementType::ActivityPartition {
        // Enterprise Architect marks a partition as a place other elements
        // dock in.
        object.style = ObjectStyle::parse(&format!("Dockable=on;{}", object.style.0));
    }
    // On a sequence diagram a ref or continuation goes in front of
    // everything: the baseline draws it opaque over the lifelines it
    // covers (`interactionocc.png`; the Interaction Occurrence page's
    // "Fill Opacity": at the default 100% what is behind it is hidden).
    let in_front = diagram.diagram_type.as_str() == "Sequence"
        && matches!(
            super::sequence::role(x, &element),
            super::sequence::Role::Use | super::sequence::Role::Continuation
        );
    let parent = element
        .parent
        .and_then(|p| objects.iter().find(|o| o.element == p));
    object.z_order = if in_front {
        front_z_order(&objects)
    } else {
        new_z_order(&objects, rect, parent)
    };
    for o in objects.iter().filter(|o| o.z_order >= object.z_order) {
        let mut back = o.clone();
        back.z_order += 1;
        x.w.update_diagram_object(&back)?;
    }
    x.w.insert_diagram_object(&object)?;
    super::sequence::share_height(x, &element, rect.height())?;
    Ok(element.id)
}

/// The height Enterprise Architect gives an element with stacked
/// partitions when it draws it: its name compartment (21 px on a State, 34
/// px on a Loop or Conditional Node) and at least 40 px per region or
/// section (observed in its renders and in what it saves,
/// `docs/research/sequence-storage.md`). `None` for other elements.
fn partitioned_height(x: &Exec<'_>, element: &oa_model::Element) -> AppResult<Option<i64>> {
    let header = match element.element_type.as_str() {
        "State" | "StateMachine" => 21,
        "LoopNode" | "ConditionalNode" => 34,
        _ => return Ok(None),
    };
    let parts = oa_repo::partitions(&x.model().cross_references(&element.guid)?);
    if parts.is_empty() {
        return Ok(None);
    }
    #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
    let regions: i64 = parts
        .iter()
        .map(|p| p.size.unwrap_or(0.0).max(MIN_REGION).round() as i64)
        .sum();
    Ok(Some(header + regions))
}

/// Where a new placement at `rect` goes in the z-order of `objects`
/// (`Sequence`, 1-based, lowest in front); what is there from that place
/// back moves back one.
///
/// Enterprise Architect puts a new placement in front of everything: in
/// its example model the later of two placements on a diagram is in front
/// in 62 270 of 84 847 pairs. There are two exceptions:
/// - an element whose parent is on the diagram (a Port, Pin, Parameter,
///   Entry or Exit Point, exposed interface or Part) goes directly in
///   front of its parent, where Enterprise Architect puts an embedded
///   element when it saves the diagram;
/// - an element placed over others (a boundary, partition or package)
///   goes behind the ones it contains, as in 1 104 of 1 230 pairs.
pub(crate) fn new_z_order(
    objects: &[DiagramObject],
    rect: DiagramRect,
    parent: Option<&DiagramObject>,
) -> i64 {
    if let Some(parent) = parent {
        return parent.z_order.max(1);
    }
    objects
        .iter()
        .filter(|o| o.rect != rect && super::containers::inside_rect(rect, o.rect))
        .map(|o| o.z_order + 1)
        .max()
        .unwrap_or_else(|| front_z_order(objects))
}

/// The place in front of everything: 1, or less where a project stores
/// lower values.
fn front_z_order(objects: &[DiagramObject]) -> i64 {
    objects.iter().map(|o| o.z_order).min().unwrap_or(1).min(1)
}

/// Least height of a region or section.
const MIN_REGION: f64 = 40.0;

/// The line style of a link as [`set_line_style`] stores it: the `Mode`,
/// refined by `TREE` for the styles stored as Mode 3.
pub(crate) fn stored_line_style(link: &DiagramLink) -> Option<LineStyle> {
    link.style
        .tree()
        .and_then(tree_style)
        .or_else(|| link.style.line_style())
}

/// The line style a link's `TREE` key names, if any.
fn tree_style(tree: &str) -> Option<LineStyle> {
    match tree {
        "V" => Some(LineStyle::TreeVertical),
        "H" => Some(LineStyle::TreeHorizontal),
        "LV" => Some(LineStyle::LateralVertical),
        "LH" => Some(LineStyle::LateralHorizontal),
        "OS" => Some(LineStyle::OrthogonalSquare),
        "OR" => Some(LineStyle::OrthogonalRounded),
        _ => None,
    }
}

/// Sets the line style of a link. EA stores the tree, lateral and
/// orthogonal styles as a custom line (`Mode=3`) with
/// `TREE=V|H|LV|LH|OS|OR`, which the projection reads before `Mode`, so
/// `TREE` is written for those styles and removed for every other one
/// (docs/decisions/0003). It keeps `Mode=8` only for a line with bends
/// and never writes `Mode=9` (research section 14.1).
fn set_line_style(link: &mut DiagramLink, style: LineStyle) {
    let tree = match style {
        LineStyle::TreeVertical => Some("V"),
        LineStyle::TreeHorizontal => Some("H"),
        LineStyle::LateralVertical => Some("LV"),
        LineStyle::LateralHorizontal => Some("LH"),
        LineStyle::OrthogonalSquare => Some("OS"),
        LineStyle::OrthogonalRounded => Some("OR"),
        _ => None,
    };
    if let Some(t) = tree {
        link.style.set_line_style(LineStyle::Custom);
        link.style.0.set("TREE", t);
    } else {
        link.style.set_line_style(style);
        link.style.0.remove("TREE");
    }
}

#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one match arm per command"
)]
pub(super) fn run(x: &mut Exec<'_>, command: &Command) -> AppResult<()> {
    match command {
        Command::CreateDiagram {
            owner,
            diagram_type,
            name,
            notes,
            local,
        } => {
            if name.trim().is_empty() {
                return Err(AppError::invalid("a diagram needs a non-empty name"));
            }
            let owner = x.resolver().owner(owner)?;
            let mut d = Diagram::new(diagram_type.clone(), name.clone(), owner.package());
            d.parent = owner.element();
            d.notes.clone_from(notes);
            d.author.clone_from(&x.options.author);
            if d.diagram_type.as_str() == "Timing" {
                crate::timing::set_default_axis(&mut d);
            }
            x.w.insert_diagram(&d)?;
            x.created(local.as_ref(), "diagram", &d.guid, name)
        }
        Command::UpdateDiagram { diagram, patch } => {
            let mut d = x.resolver().diagram(diagram)?;
            if let Some(name) = &patch.name {
                if name.trim().is_empty() {
                    return Err(AppError::invalid("a diagram needs a non-empty name"));
                }
                d.name.clone_from(name);
            }
            if let Some(v) = &patch.notes {
                d.notes.clone_from(v);
            }
            if let Some(v) = patch.scale {
                if !(10..=400).contains(&v) {
                    return Err(AppError::invalid(
                        "scale must be between 10 and 400 percent",
                    ));
                }
                d.scale = v;
            }
            if let Some(v) = &patch.orientation {
                if v != "P" && v != "L" {
                    return Err(AppError::invalid(
                        "orientation is P (portrait) or L (landscape)",
                    ));
                }
                d.orientation.clone_from(v);
            }
            if let Some(v) = patch.locked {
                d.locked = v;
            }
            if let Some(v) = patch.show_details {
                d.show_details = v;
            }
            display_options(&mut d, patch)?;
            Ok(x.w.update_diagram(&d)?)
        }
        Command::MoveDiagram { diagram, owner } => {
            let mut d = x.resolver().diagram(diagram)?;
            let owner = x.resolver().owner(owner)?;
            d.package = owner.package();
            d.parent = owner.element();
            d.position = None;
            if let Owner::Package(p) = &owner {
                d.position = Some(oa_model::next_position(
                    x.model()
                        .package_diagrams(p.id)?
                        .iter()
                        .filter_map(|s| s.position),
                ));
            }
            Ok(x.w.update_diagram(&d)?)
        }
        Command::DeleteDiagram { diagram } => {
            let d = x.resolver().diagram(diagram)?;
            Ok(x.w.delete_diagram(d.id)?)
        }
        Command::AddToDiagram { diagram, elements } => {
            let d = x.resolver().diagram(diagram)?;
            let mut placed = Vec::new();
            for placement in elements {
                placed.push(place(x, &d, placement)?);
            }
            let mut connectors = BTreeSet::new();
            for element in placed {
                for c in x.model().element_connectors(element)? {
                    connectors.insert(c.id);
                }
            }
            for connector in connectors {
                sync_links(x, connector)?;
            }
            Ok(())
        }
        Command::MoveDiagramObject {
            diagram,
            element,
            x: left,
            y: top,
            width,
            height,
            z_order,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let e = x.resolver().element(element)?;
            let mut o = object_of(x, d.id, e.id)?;
            let w = width.unwrap_or(o.rect.width()).max(1);
            let h = height.unwrap_or(o.rect.height()).max(1);
            o.rect = DiagramRect::from_xywh(
                left.unwrap_or(o.rect.left),
                top.unwrap_or(o.rect.top),
                w,
                h,
            );
            if let Some(z) = z_order {
                o.z_order = *z;
            }
            Ok(x.w.update_diagram_object(&o)?)
        }
        Command::RemoveFromDiagram { diagram, elements } => {
            let d = x.resolver().diagram(diagram)?;
            for r in elements {
                let e = x.resolver().element(r)?;
                let o = object_of(x, d.id, e.id)?;
                x.w.delete_diagram_object(o.id)?;
                for c in x.model().element_connectors(e.id)? {
                    for link in x.model().diagram_links(d.id)? {
                        if link.connector == c.id {
                            x.w.delete_diagram_link(link.id)?;
                        }
                    }
                }
            }
            Ok(())
        }
        Command::SetDiagramLink {
            diagram,
            connector,
            hidden,
            line_style,
            waypoints,
            labels_hidden,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let c = x.resolver().connector(connector)?;
            let find = |x: &Exec<'_>| -> AppResult<Option<DiagramLink>> {
                Ok(x.model()
                    .diagram_links(d.id)?
                    .into_iter()
                    .find(|l| l.connector == c.id))
            };
            if find(x)?.is_none() {
                sync_links(x, c.id)?;
            }
            let mut link = find(x)?.ok_or_else(|| {
                AppError::invalid(format!(
                    "the connector cannot be shown on {}: both of its ends must be on the diagram",
                    d.name
                ))
            })?;
            if let Some(h) = hidden {
                link.hidden = *h;
            }
            if let Some(style) = line_style {
                set_line_style(&mut link, *style);
            }
            if let Some(points) = waypoints {
                link.path = LinkPath::from_waypoints(points);
            }
            if let Some(hidden) = labels_hidden {
                link.style.0.set("Hidden", if *hidden { "1" } else { "0" });
            }
            Ok(x.w.update_diagram_link(&link)?)
        }
        Command::SetAppearance {
            diagram,
            element,
            appearance,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let e = x.resolver().element(element)?;
            let mut o = object_of(x, d.id, e.id)?;
            o.style.set_appearance(appearance);
            Ok(x.w.update_diagram_object(&o)?)
        }
        Command::CopyDiagram {
            diagram,
            owner,
            name,
            deep,
            local,
        } => copy_diagram(
            x,
            diagram,
            owner.as_ref(),
            name.as_deref(),
            *deep,
            local.as_ref(),
        ),
        _ => Err(AppError::invalid("command routed to the wrong executor")),
    }
}

/// Writes the display options of a diagram patch (FR-MCP-067).
fn display_options(d: &mut Diagram, patch: &DiagramPatch) -> AppResult<()> {
    let flag = |v: bool| if v { "1" } else { "0" };
    for (value, key, inverted) in [
        (patch.show_attributes, "HideAtts", true),
        (patch.show_operations, "HideOps", true),
        (patch.show_element_stereotypes, "HideEStereo", true),
        (patch.show_feature_stereotypes, "HideStereo", true),
        (patch.show_tags, "ShowTags", false),
        (patch.show_constraints, "ShowCons", false),
        (patch.use_alias, "UseAlias", false),
    ] {
        if let Some(v) = value {
            d.options.set(key, flag(v != inverted));
        }
    }
    for (value, key) in [
        (patch.show_notes, "ShowNotes"),
        (patch.suppress_connector_labels, "SuppConnectorLabels"),
    ] {
        if let Some(v) = value {
            d.style_ex.set(key, flag(v));
        }
    }
    if let Some(v) = patch.show_foreign {
        d.show_foreign = v;
    }
    if let Some(v) = patch.parameter_detail {
        if !(0..=3).contains(&v) {
            return Err(AppError::invalid(
                "parameter_detail is 0 (none), 1 (type only), 2 (full details) or 3 (name only)",
            ));
        }
        d.options.set("OpParams", v.to_string());
    }
    Ok(())
}

/// Copies the stereotypes and tagged values of one owner onto another.
pub(super) fn copy_decorations(
    x: &mut Exec<'_>,
    from: (StereotypeOwner, &TagOwner),
    to: (StereotypeOwner, &TagOwner),
) -> AppResult<()> {
    let stereotypes = x.model().stereotypes(from.0)?;
    if !stereotypes.is_empty() {
        x.w.set_stereotypes(to.0, &stereotypes)?;
    }
    for t in x.model().tagged_values(from.1)? {
        x.w.set_tagged_value(to.1, &t.name, t.text())?;
    }
    Ok(())
}

/// Copies an element with its features, tagged values, stereotypes and
/// constraints into `package`; returns the copy's id.
pub(super) fn copy_element(
    x: &mut Exec<'_>,
    id: ElementId,
    package: PackageId,
    copies: &HashMap<ElementId, ElementId>,
) -> AppResult<ElementId> {
    let mut e = x.model().element(id)?;
    e.guid = Guid::new_random();
    e.package = package;
    e.parent = None;
    e.position = None;
    e.diagram = None;
    // A copy is a new element: it is created now (FR-DGM-394).
    e.created = String::new();
    e.modified = String::new();
    let new_id = x.w.insert_element(&e)?;
    copy_decorations(
        x,
        (StereotypeOwner::Element(id), &TagOwner::Element(id)),
        (StereotypeOwner::Element(new_id), &TagOwner::Element(new_id)),
    )?;
    for mut c in x.model().constraints(ConstraintOwner::Element(id))? {
        c.owner = ConstraintOwner::Element(new_id);
        x.w.put_constraint(&c)?;
    }
    for mut a in x.model().attributes(id)? {
        let old = a.id;
        a.guid = Guid::new_random();
        a.owner = new_id;
        if let Some(classifier) = a.classifier.and_then(|c| copies.get(&c)) {
            a.classifier = Some(*classifier);
        }
        let aid = x.w.insert_attribute(&a)?;
        copy_decorations(
            x,
            (StereotypeOwner::Attribute(old), &TagOwner::Attribute(old)),
            (StereotypeOwner::Attribute(aid), &TagOwner::Attribute(aid)),
        )?;
    }
    for mut o in x.model().operations(id)? {
        let old = o.id;
        o.guid = Guid::new_random();
        o.owner = new_id;
        let oid = x.w.insert_operation(&o)?;
        for mut p in x.model().parameters(old)? {
            p.guid = Guid::new_random();
            p.operation = oid;
            x.w.insert_parameter(&p)?;
        }
        copy_decorations(
            x,
            (StereotypeOwner::Operation(old), &TagOwner::Operation(old)),
            (StereotypeOwner::Operation(oid), &TagOwner::Operation(oid)),
        )?;
    }
    Ok(new_id)
}

/// FR-MCP-061, FR-DGM-058: copies a diagram with its layout. A deep copy
/// also copies the elements shown (not packages) and the connectors
/// between them into the copy's package.
fn copy_diagram(
    x: &mut Exec<'_>,
    diagram: &Ref,
    owner: Option<&Ref>,
    name: Option<&str>,
    deep: bool,
    local: Option<&String>,
) -> AppResult<()> {
    let original = x.resolver().diagram(diagram)?;
    let mut copy = original.clone();
    copy.guid = Guid::new_random();
    copy.position = None;
    if let Some(owner) = owner {
        let owner = x.resolver().owner(owner)?;
        copy.package = owner.package();
        copy.parent = owner.element();
    }
    if let Some(name) = name {
        if name.trim().is_empty() {
            return Err(AppError::invalid("a diagram needs a non-empty name"));
        }
        name.clone_into(&mut copy.name);
    }
    let copy_id = x.w.insert_diagram(&copy)?;
    let objects = x.model().diagram_objects(original.id)?;
    let links = x.model().diagram_links(original.id)?;
    // Each shown element and what the copy shows instead: a copy of it
    // (deep) or the element itself (shallow, and packages always).
    let mut map: HashMap<ElementId, ElementId> = HashMap::new();
    for o in &objects {
        if map.contains_key(&o.element) {
            continue;
        }
        let e = x.model().element(o.element)?;
        let target = if deep && e.twin_package().is_none() {
            copy_element(x, e.id, copy.package, &map)?
        } else {
            e.id
        };
        map.insert(e.id, target);
    }
    if deep {
        // Nested elements stay nested in the copy of their owner.
        for o in &objects {
            let e = x.model().element(o.element)?;
            if let (Some(parent), Some(&new_id)) = (e.parent, map.get(&e.id))
                && let Some(&new_parent) = map.get(&parent)
                && new_parent != parent
            {
                let mut moved = x.model().element(new_id)?;
                moved.parent = Some(new_parent);
                x.w.update_element(&moved)?;
            }
        }
    }
    let mut duids: HashMap<String, String> = HashMap::new();
    for o in &objects {
        let mut placed = o.clone();
        placed.diagram = copy_id;
        placed.element = map[&o.element];
        let fresh = oa_model::new_duid();
        if let Some(old) = o.style.duid() {
            duids.insert(old.to_owned(), fresh.clone());
        }
        let mut style = ObjectStyle(o.style.0.clone());
        style.0.set("DUID", fresh);
        placed.style = style;
        x.w.insert_diagram_object(&placed)?;
    }
    for link in &links {
        let c = x.model().connector(link.connector)?;
        let (Some(&s), Some(&t)) = (map.get(&c.source.element), map.get(&c.target.element)) else {
            continue;
        };
        let connector = if s == c.source.element && t == c.target.element {
            c.id
        } else {
            let mut copied = c.clone();
            copied.guid = Guid::new_random();
            copied.source.element = s;
            copied.target.element = t;
            copied.diagram = c.diagram.map(|_| copy_id);
            let id = x.w.insert_connector(&copied)?;
            copy_decorations(
                x,
                (StereotypeOwner::Connector(c.id), &TagOwner::Connector(c.id)),
                (StereotypeOwner::Connector(id), &TagOwner::Connector(id)),
            )?;
            id
        };
        let mut shown = link.clone();
        shown.diagram = copy_id;
        shown.connector = connector;
        for key in ["SOID", "EOID"] {
            if let Some(new) = shown
                .style
                .0
                .get(key)
                .and_then(|old| duids.get(old))
                .cloned()
            {
                shown.style.0.set(key, new);
            }
        }
        x.w.insert_diagram_link(&shown)?;
    }
    x.created(local, "diagram", &copy.guid, &copy.name)
}

#[cfg(test)]
mod tests {
    use oa_model::codec::{DiagramRect, Edge};

    use super::{edge_towards, free_position};

    /// FR-MCP-062: automatic positions never overlap.
    #[test]
    fn free_positions_do_not_overlap() {
        let mut taken: Vec<DiagramRect> = Vec::new();
        for _ in 0..30 {
            let (x, y) = free_position(&taken, 120, 70, 800);
            let rect = DiagramRect::from_xywh(x, y, 120, 70);
            assert!(taken.iter().all(|r| !r.intersects(rect)));
            assert!(rect.right <= 800);
            taken.push(rect);
        }
    }

    #[test]
    fn edges_face_the_other_end() {
        let a = DiagramRect::from_xywh(0, 0, 100, 50);
        assert_eq!(
            edge_towards(a, DiagramRect::from_xywh(300, 0, 100, 50)),
            Edge::Right
        );
        assert_eq!(
            edge_towards(a, DiagramRect::from_xywh(0, 300, 100, 50)),
            Edge::Bottom
        );
        assert_eq!(
            edge_towards(a, DiagramRect::from_xywh(0, -300, 100, 50)),
            Edge::Top
        );
        assert_eq!(
            edge_towards(a, DiagramRect::from_xywh(-300, 0, 100, 50)),
            Edge::Left
        );
    }
}
