//! Diagrams, diagram objects and diagram links (SRS 12.4 without layout and
//! rendering).

use std::collections::BTreeSet;

use oa_model::codec::{DiagramRect, Edge, LineStyle, LinkGeometry, LinkPath, LinkStyle};
use oa_model::{
    ConnectorId, Diagram, DiagramId, DiagramLink, DiagramLinkId, DiagramObject, ElementId,
};

use super::Exec;
use crate::command::{Command, Placement};
use crate::error::{AppError, AppResult};
use crate::refs::Owner;

/// Gap kept between automatically placed objects.
const GAP: i64 = 40;

/// The side of `from` facing `to`.
fn edge_towards(from: DiagramRect, to: DiagramRect) -> Edge {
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

fn object_of(x: &Exec<'_>, diagram: DiagramId, element: ElementId) -> AppResult<DiagramObject> {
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
        let bound_elsewhere = c.diagram.is_some_and(|d| d != *diagram);
        match (source, target) {
            (Some(s), Some(t)) if !bound_elsewhere => {
                let (sd, td) = (
                    s.style.duid().unwrap_or_default(),
                    t.style.duid().unwrap_or_default(),
                );
                if links.is_empty() {
                    x.w.insert_diagram_link(&DiagramLink {
                        id: DiagramLinkId(0),
                        diagram: *diagram,
                        connector,
                        geometry: LinkGeometry::new(edge_towards(s.rect, t.rect)),
                        style: LinkStyle::new(sd, td),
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
    let width = placement.width.unwrap_or(default_width).max(1);
    let height = placement.height.unwrap_or(default_height).max(1);
    let (left, top) = if let (Some(left), Some(top)) = (placement.x, placement.y) {
        (left, top)
    } else {
        let taken: Vec<DiagramRect> = objects.iter().map(|o| o.rect).collect();
        let (fx, fy) = free_position(&taken, width, height, diagram.page_width.max(800));
        (placement.x.unwrap_or(fx), placement.y.unwrap_or(fy))
    };
    let mut object = DiagramObject::new(
        diagram.id,
        element.id,
        DiagramRect::from_xywh(left, top, width, height),
    );
    object.z_order = objects.iter().map(|o| o.z_order).max().unwrap_or(0) + 1;
    x.w.insert_diagram_object(&object)?;
    Ok(element.id)
}

/// Sets the line style of a link. EA stores the tree and lateral styles as
/// a custom line (`Mode=3`) with `TREE=V|H|LV|LH`, which the projection
/// reads before `Mode`, so `TREE` is written for those styles and removed
/// for every other one (docs/decisions/0003).
fn set_line_style(link: &mut DiagramLink, style: LineStyle) {
    let tree = match style {
        LineStyle::TreeVertical => Some("V"),
        LineStyle::TreeHorizontal => Some("H"),
        LineStyle::LateralVertical => Some("LV"),
        LineStyle::LateralHorizontal => Some("LH"),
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
            Ok(x.w.update_diagram(&d)?)
        }
        Command::MoveDiagram { diagram, owner } => {
            let mut d = x.resolver().diagram(diagram)?;
            let owner = x.resolver().owner(owner)?;
            d.package = owner.package();
            d.parent = owner.element();
            d.position = None;
            if let Owner::Package(p) = &owner {
                d.position = Some(
                    x.model()
                        .package_diagrams(p.id)?
                        .iter()
                        .filter_map(|s| s.position)
                        .max()
                        .map_or(0, |m| m + 1),
                );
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
        _ => Err(AppError::invalid("command routed to the wrong executor")),
    }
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
