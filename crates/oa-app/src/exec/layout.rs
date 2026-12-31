//! Automatic layout of a diagram (FR-DGM-626, FR-DGM-637, FR-MCP-065).
//!
//! The placed elements become the nodes and the shown connectors the edges
//! of the layered layout of `oa-layout`. Which end of a connector goes
//! toward layer 0 follows the reading direction of class diagrams:
//!
//! - Generalization and Realization: the general element or the realized
//!   interface, so inheritance trees grow downward from their roots and the
//!   arrows point up;
//! - a connector with an aggregation kind at one end: the whole;
//! - a Note Link: no layer constraint, the note sits beside its element;
//! - any other connector: the source.
//!
//! Elements nested in another placed element move with it. Afterwards the
//! routes of the laid out connectors are reset: attach points and moved
//! labels are cleared (hidden labels stay hidden), a general element with
//! several specializations in the next layer gets them in the tree style
//! (one shared bus), and edges that cross layers bend through the free
//! space the layout reserved for them.

use std::collections::{HashMap, HashSet};

use oa_geom::Point;
use oa_layout::{EdgeRank, LayeredOptions, LayoutEdge, LayoutNode, layered};
use oa_model::codec::{
    DiagramPoint, DiagramRect, LabelBox, LabelSlot, LineStyle, LinkGeometry, LinkPath,
};
use oa_model::{Aggregation, ConnectorType, DiagramObject, ElementId};
use oa_notation::{ElementCategory, ElementKind};

use super::Exec;
use super::diagrams::{auto_sizes, edge_towards};
use crate::command::LayoutSpec;
use crate::error::{AppError, AppResult};
use crate::refs::Ref;

/// `true` when `inner` lies within `outer`.
const fn contains(outer: DiagramRect, inner: DiagramRect) -> bool {
    inner.left >= outer.left
        && inner.top >= outer.top
        && inner.right <= outer.right
        && inner.bottom <= outer.bottom
}

/// Top left corner of a whole diagram layout.
const ORIGIN: f64 = 30.0;

#[expect(clippy::cast_precision_loss, reason = "diagram coordinates are small")]
fn px(v: i64) -> f64 {
    v as f64
}

#[expect(clippy::cast_possible_truncation, reason = "whole pixel coordinates")]
fn whole(v: f64) -> i64 {
    v.round() as i64
}

fn options(spec: &LayoutSpec, origin: Point) -> AppResult<LayeredOptions> {
    let defaults = LayeredOptions::default();
    let spacing = |v: Option<i64>, default: f64, what: &str| -> AppResult<f64> {
        match v {
            None => Ok(default),
            Some(v) if (0..=1000).contains(&v) => Ok(px(v)),
            Some(_) => Err(AppError::invalid(format!(
                "{what} must be between 0 and 1000 pixels"
            ))),
        }
    };
    let iterations = spec.iterations.unwrap_or(defaults.iterations);
    if !(1..=100).contains(&iterations) {
        return Err(AppError::invalid("iterations must be between 1 and 100"));
    }
    Ok(LayeredOptions {
        direction: spec.direction.unwrap_or_default(),
        layer_spacing: spacing(spec.layer_spacing, defaults.layer_spacing, "layer_spacing")?,
        column_spacing: spacing(
            spec.column_spacing,
            defaults.column_spacing,
            "column_spacing",
        )?,
        iterations,
        cycle_removal: spec.cycle_removal.unwrap_or_default(),
        layering: spec.layering.unwrap_or_default(),
        origin,
    })
}

/// Width of the name band of a horizontal swimlane (FR-VIS-186: one line
/// plus 6 px, rounded up).
const LANE_BAND: i64 = 24;

/// Distance between the parallel lines of connectors that join the same
/// two elements [inferred].
const PARALLEL_SPACING: f64 = 30.0;

/// Partitions of the top level become adjacent swimlanes, in the order
/// the layout gave them: horizontal lanes one above the other with one
/// width, vertical lanes side by side with one height.
fn stack_lanes(
    nodes_of: &[usize],
    kinds: &[ElementKind],
    objects: &[DiagramObject],
    rects: &mut [DiagramRect],
) {
    for vertical in [false, true] {
        let mut lanes: Vec<usize> = nodes_of
            .iter()
            .copied()
            .filter(|&i| {
                kinds[i] == ElementKind::Partition
                    && (objects[i].style.0.get_int("VPartition") == Some(1)) == vertical
            })
            .collect();
        if lanes.len() < 2 {
            continue;
        }
        if vertical {
            lanes.sort_by_key(|&i| (rects[i].left, i));
            let top = lanes.iter().map(|&i| rects[i].top).min().unwrap_or(0);
            let height = lanes.iter().map(|&i| rects[i].height()).max().unwrap_or(0);
            let mut left = lanes.iter().map(|&i| rects[i].left).min().unwrap_or(0);
            for &i in &lanes {
                let w = rects[i].width();
                rects[i] = DiagramRect::from_xywh(left, top, w, height);
                left += w;
            }
        } else {
            lanes.sort_by_key(|&i| (rects[i].top, i));
            let left = lanes.iter().map(|&i| rects[i].left).min().unwrap_or(0);
            let width = lanes.iter().map(|&i| rects[i].width()).max().unwrap_or(0);
            let mut top = lanes.iter().map(|&i| rects[i].top).min().unwrap_or(0);
            for &i in &lanes {
                let h = rects[i].height();
                rects[i] = DiagramRect::from_xywh(left, top, width, h);
                top += h;
            }
        }
    }
}

/// Puts each embedded element back on the side of its owner it was on,
/// spread evenly along that side in its previous order.
fn snap_to_borders(
    objects: &[DiagramObject],
    owner_of: &HashMap<usize, usize>,
    border: &[bool],
    prefer: &HashMap<usize, u8>,
    rects: &mut [DiagramRect],
) {
    // (owner, side) -> embedded elements with their old position along it.
    let mut sides: HashMap<(usize, u8), Vec<(i64, usize)>> = HashMap::new();
    for (i, &is_border) in border.iter().enumerate() {
        let Some(&p) = owner_of.get(&i).filter(|_| is_border) else {
            continue;
        };
        let o = objects[p].rect;
        let r = objects[i].rect;
        let (cx, cy) = (
            i64::midpoint(r.left, r.right),
            i64::midpoint(r.top, r.bottom),
        );
        let candidates = [
            ((cx - o.left).abs(), 0u8, cy),
            ((cx - o.right).abs(), 1, cy),
            ((cy - o.top).abs(), 2, cx),
            ((cy - o.bottom).abs(), 3, cx),
        ];
        let Some(&(_, mut side, along)) = candidates.iter().min_by_key(|c| c.0) else {
            continue;
        };
        if let Some(&s) = prefer.get(&i) {
            side = s;
        }
        sides.entry((p, side)).or_default().push((along, i));
    }
    for ((p, side), mut items) in sides {
        items.sort_unstable();
        let o = rects[p];
        let count = i64::try_from(items.len()).unwrap_or(1);
        for (k, &(_, i)) in items.iter().enumerate() {
            let k = i64::try_from(k).unwrap_or(0) + 1;
            let (w, h) = (rects[i].width(), rects[i].height());
            let (cx, cy) = match side {
                0 => (o.left, o.top + o.height() * k / (count + 1)),
                1 => (o.right, o.top + o.height() * k / (count + 1)),
                2 => (o.left + o.width() * k / (count + 1), o.top),
                _ => (o.left + o.width() * k / (count + 1), o.bottom),
            };
            rects[i] = DiagramRect::from_xywh(cx - w / 2, cy - h / 2, w, h);
        }
    }
}

/// What an edge of the layout stands for.
struct LaidEdge {
    link: usize,
    /// The layout's upper end is the connector's target.
    upper_is_target: bool,
    /// Generalization or Realization.
    hierarchy: bool,
    upper: usize,
    lower: usize,
}

#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "the steps of one command; x, d, c, s, t as in the other executors"
)]
pub(super) fn run(
    x: &mut Exec<'_>,
    diagram: &Ref,
    selection: &[Ref],
    spec: &LayoutSpec,
) -> AppResult<()> {
    let d = x.resolver().diagram(diagram)?;
    if d.diagram_type.as_str() == "Sequence" {
        // Sequence diagrams are laid out by their own rules: lifelines side
        // by side, messages top down (FR-UML-181).
        return super::sequence::layout(x, &d);
    }
    if d.diagram_type.as_str() == "Timing" {
        // Timing lifelines are stacked bands sharing the time axis.
        return super::timing::layout(x, &d);
    }
    let objects = x.model().diagram_objects(d.id)?;
    if objects.is_empty() {
        return Ok(());
    }
    let index_of: HashMap<ElementId, usize> = objects
        .iter()
        .enumerate()
        .map(|(i, o)| (o.element, i))
        .collect();
    let elements: Vec<oa_model::Element> = objects
        .iter()
        .map(|o| x.model().element(o.element))
        .collect::<Result<_, _>>()?;

    // Elements inside a placed container move with it (FR-DGM-357): an
    // element on its owner's border (a Port, a Pin), and an element lying
    // inside its model owner or inside a System Boundary, Partition,
    // region or fragment. The smallest container is the owner.
    let n = objects.len();
    let kinds: Vec<ElementKind> = elements
        .iter()
        .map(|e| super::containers::kind_of(x, e))
        .collect();
    let border: Vec<bool> = kinds
        .iter()
        .map(|&k| super::containers::on_border(k))
        .collect();
    let area = |i: usize| objects[i].rect.width() * objects[i].rect.height();
    let mut owner_of: HashMap<usize, usize> = HashMap::new();
    for (i, e) in elements.iter().enumerate() {
        if border[i] {
            if let Some(&p) = e.parent.and_then(|p| index_of.get(&p)) {
                owner_of.insert(i, p);
            }
            continue;
        }
        let mut best: Option<usize> = None;
        for p in 0..n {
            if p == i || border[p] || objects[p].rect == objects[i].rect {
                continue;
            }
            let model_parent = e.parent == Some(elements[p].id);
            if (model_parent || super::containers::visual_container(kinds[p]))
                && contains(objects[p].rect, objects[i].rect)
                && best.is_none_or(|b| area(p) < area(b))
            {
                best = Some(p);
            }
        }
        if let Some(b) = best {
            owner_of.insert(i, b);
        }
    }
    let top = |mut i: usize| {
        let mut guard = 0;
        while let Some(&p) = owner_of.get(&i) {
            i = p;
            guard += 1;
            if guard > objects.len() {
                break;
            }
        }
        i
    };

    let chosen: Option<HashSet<usize>> = if selection.is_empty() {
        None
    } else {
        let mut set = HashSet::new();
        for r in selection {
            let e = x.resolver().element(r)?;
            let Some(&i) = index_of.get(&e.id) else {
                return Err(AppError::invalid(format!(
                    "{} is not on diagram {}; lay out only elements shown on it",
                    e.name, d.name
                )));
            };
            set.insert(top(i));
        }
        Some(set)
    };
    let nodes_of: Vec<usize> = (0..objects.len())
        .filter(|i| !owner_of.contains_key(i))
        .filter(|i| chosen.as_ref().is_none_or(|set| set.contains(i)))
        .collect();
    if nodes_of.is_empty() {
        return Ok(());
    }
    let node_index: HashMap<usize, usize> =
        nodes_of.iter().enumerate().map(|(n, &i)| (i, n)).collect();

    // Sizes: the stored size, enlarged to fit the content.
    let fit = spec.fit_to_content.unwrap_or(true);
    let measured = if fit {
        auto_sizes(x, &d, &objects)?
    } else {
        None
    };
    let mut sizes: Vec<(i64, i64)> = objects
        .iter()
        .map(|o| (o.rect.width().max(1), o.rect.height().max(1)))
        .collect();
    let entire = chosen.is_none();
    // The size a container would have empty: its fitted size, not the
    // stored one, which held the content before.
    let empty_sizes: Vec<(i64, i64)> = match &measured {
        Some(m) => m.clone(),
        None => objects
            .iter()
            .map(|o| {
                let s = x.notation.type_default_size(
                    x.model()
                        .element(o.element)
                        .map_or_else(|_| String::new(), |e| e.element_type.to_string())
                        .as_str(),
                );
                (whole(s.width).max(1), whole(s.height).max(1))
            })
            .collect(),
    };
    if let Some(measured) = measured {
        for (i, (w, h)) in measured.into_iter().enumerate() {
            // Nested elements keep their size when only a selection moves:
            // their owner fixes the room.
            if !owner_of.contains_key(&i) || (entire && !border[i]) {
                sizes[i] = (sizes[i].0.max(w), sizes[i].1.max(h));
            }
        }
    }

    // Containers, innermost first: their content is laid out on its own
    // and the container sized around it (whole diagram layouts only).
    let links = x.model().diagram_links(d.id)?;
    let mut offsets: HashMap<usize, (i64, i64)> = HashMap::new();
    if entire {
        let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
        for (&i, &p) in &owner_of {
            if !border[i] {
                children.entry(p).or_default().push(i);
            }
        }
        let depth = |mut i: usize| {
            let mut k = 0;
            while let Some(&p) = owner_of.get(&i) {
                i = p;
                k += 1;
                if k > n {
                    break;
                }
            }
            k
        };
        let mut order: Vec<usize> = children.keys().copied().collect();
        order.sort_by_key(|&c| (std::cmp::Reverse(depth(c)), c));
        for c in order {
            let mut inner_nodes = children[&c].clone();
            inner_nodes.sort_unstable();
            let kid_index: HashMap<usize, usize> = inner_nodes
                .iter()
                .enumerate()
                .map(|(k, &i)| (i, k))
                .collect();
            // The direct child of `c` an element lies in, if any.
            let under = |mut i: usize| {
                let mut guard = 0;
                loop {
                    if let Some(&k) = kid_index.get(&i) {
                        return Some(k);
                    }
                    i = *owner_of.get(&i)?;
                    guard += 1;
                    if guard > n {
                        return None;
                    }
                }
            };
            let mut inner = Vec::new();
            for link in &links {
                if link.hidden {
                    continue;
                }
                let con = x.model().connector(link.connector)?;
                let (Some(&s), Some(&t)) = (
                    index_of.get(&con.source.element),
                    index_of.get(&con.target.element),
                ) else {
                    continue;
                };
                let (Some(s), Some(t)) = (under(s), under(t)) else {
                    continue;
                };
                if s == t {
                    continue;
                }
                let upper_is_target = matches!(
                    con.connector_type,
                    ConnectorType::Generalization
                        | ConnectorType::Realisation
                        | ConnectorType::Extension
                ) || !matches!(con.target.aggregation, Aggregation::None);
                let rank = if con.connector_type == ConnectorType::NoteLink {
                    EdgeRank::Flexible
                } else {
                    EdgeRank::Layered
                };
                let (upper, lower) = if upper_is_target { (t, s) } else { (s, t) };
                inner.push(LayoutEdge { upper, lower, rank });
            }
            let lane = kinds[c] == ElementKind::Partition && elements[c].subtype != 1;
            let mut inner_options = options(spec, Point::new(0.0, 0.0))?;
            if lane {
                // Horizontal swimlanes read left to right.
                inner_options.direction = oa_layout::LayoutDirection::Left;
            }
            let nodes: Vec<LayoutNode> = inner_nodes
                .iter()
                .map(|&i| LayoutNode {
                    width: px(sizes[i].0),
                    height: px(sizes[i].1),
                })
                .collect();
            let laid_out = layered(&nodes, &inner, &inner_options);
            let min_x = laid_out
                .nodes
                .iter()
                .map(oa_geom::Rect::left)
                .fold(f64::MAX, f64::min);
            let min_y = laid_out
                .nodes
                .iter()
                .map(oa_geom::Rect::top)
                .fold(f64::MAX, f64::min);
            let (left_pad, top_pad) = if lane {
                (super::containers::PAD + LANE_BAND, super::containers::PAD)
            } else {
                (super::containers::PAD, super::containers::HEADER)
            };
            let mut right = 0;
            let mut bottom = 0;
            for (k, &i) in inner_nodes.iter().enumerate() {
                let r = laid_out.nodes[k];
                let ox = whole(r.left() - min_x) + left_pad;
                let oy = whole(r.top() - min_y) + top_pad;
                offsets.insert(i, (ox, oy));
                right = right.max(ox + sizes[i].0);
                bottom = bottom.max(oy + sizes[i].1);
            }
            sizes[c] = (
                empty_sizes[c].0.max(right + super::containers::PAD),
                empty_sizes[c].1.max(bottom + super::containers::PAD),
            );
        }
    }
    let nodes: Vec<LayoutNode> = nodes_of
        .iter()
        .map(|&i| LayoutNode {
            width: px(sizes[i].0),
            height: px(sizes[i].1),
        })
        .collect();

    // Edges from the shown connectors between laid out elements.
    let meta = x.notation.metamodel();
    let mut laid: Vec<LaidEdge> = Vec::new();
    let mut edges = Vec::new();
    for (l, link) in links.iter().enumerate() {
        if link.hidden {
            continue;
        }
        let c = x.model().connector(link.connector)?;
        // A communication Message is drawn along its link, not laid out.
        if super::sequence::is_message_type(&c.connector_type) {
            continue;
        }
        let (Some(&s), Some(&t)) = (
            index_of.get(&c.source.element),
            index_of.get(&c.target.element),
        ) else {
            continue;
        };
        let (Some(&s), Some(&t)) = (node_index.get(&top(s)), node_index.get(&top(t))) else {
            continue;
        };
        if s == t {
            continue;
        }
        let aggregate = |a: Aggregation| !matches!(a, Aggregation::None);
        let hierarchy = matches!(
            c.connector_type,
            ConnectorType::Generalization | ConnectorType::Realisation | ConnectorType::Extension
        );
        let (upper_is_target, rank) = if hierarchy {
            (true, EdgeRank::Layered)
        } else if c.connector_type == ConnectorType::NoteLink {
            let source_is_note = meta.category(elements[nodes_of[s]].element_type.as_str())
                == ElementCategory::Annotation;
            (!source_is_note, EdgeRank::Flexible)
        } else if aggregate(c.target.aggregation) {
            (true, EdgeRank::Layered)
        } else {
            // The aggregate source, or the source of any other connector.
            (false, EdgeRank::Layered)
        };
        let (upper, lower) = if upper_is_target { (t, s) } else { (s, t) };
        edges.push(LayoutEdge { upper, lower, rank });
        laid.push(LaidEdge {
            link: l,
            upper_is_target,
            hierarchy,
            upper,
            lower,
        });
    }

    // Communication Messages bound to the diagram join their ends like
    // links (they have no link of their own when no link joins the ends).
    let mut seen = HashSet::new();
    for e in &elements {
        for c in x.model().element_connectors(e.id)? {
            if c.diagram != Some(d.id)
                || c.connector_type != ConnectorType::Collaboration
                || !seen.insert(c.id)
            {
                continue;
            }
            let (Some(&s), Some(&t)) = (
                index_of.get(&c.source.element),
                index_of.get(&c.target.element),
            ) else {
                continue;
            };
            let (Some(&s), Some(&t)) = (node_index.get(&top(s)), node_index.get(&top(t))) else {
                continue;
            };
            if s != t
                && !edges.iter().any(|e: &LayoutEdge| {
                    (e.upper == s && e.lower == t) || (e.upper == t && e.lower == s)
                })
            {
                edges.push(LayoutEdge {
                    upper: s,
                    lower: t,
                    rank: EdgeRank::Layered,
                });
            }
        }
    }

    // A selection keeps its top left corner; a whole diagram starts at the
    // margin.
    let origin = if chosen.is_some() {
        let left = nodes_of.iter().map(|&i| objects[i].rect.left).min();
        let top = nodes_of.iter().map(|&i| objects[i].rect.top).min();
        Point::new(px(left.unwrap_or(0)), px(top.unwrap_or(0)))
    } else {
        Point::new(ORIGIN, ORIGIN)
    };
    let mut layered_options = options(spec, origin)?;
    if spec.direction.is_none() && d.diagram_type.as_str() == "Use Case" {
        // Use case diagrams read left to right: the primary actors on the
        // left of the system boundary, secondary ones on its right.
        layered_options.direction = oa_layout::LayoutDirection::Left;
    }
    let vertical = layered_options.direction.is_vertical();
    let result = layered(&nodes, &edges, &layered_options);

    // Move the laid out elements and, with them, what they own.
    let mut delta: HashMap<usize, (i64, i64)> = HashMap::new();
    let mut rects: Vec<DiagramRect> = objects.iter().map(|o| o.rect).collect();
    for (n, &i) in nodes_of.iter().enumerate() {
        let r = result.nodes[n];
        let rect = DiagramRect::from_xywh(whole(r.left()), whole(r.top()), sizes[i].0, sizes[i].1);
        delta.insert(
            i,
            (
                rect.left - objects[i].rect.left,
                rect.top - objects[i].rect.top,
            ),
        );
        rects[i] = rect;
    }
    if entire {
        stack_lanes(&nodes_of, &kinds, &objects, &mut rects);
        // Content follows its container, outermost first.
        let mut nested: Vec<usize> = offsets.keys().copied().collect();
        let depth = |mut i: usize| {
            let mut k = 0;
            while let Some(&p) = owner_of.get(&i) {
                i = p;
                k += 1;
                if k > n {
                    break;
                }
            }
            k
        };
        nested.sort_by_key(|&i| (depth(i), i));
        for i in nested {
            if let (Some(&p), Some(&(ox, oy))) = (owner_of.get(&i), offsets.get(&i)) {
                let base = rects[p];
                rects[i] =
                    DiagramRect::from_xywh(base.left + ox, base.top + oy, sizes[i].0, sizes[i].1);
            }
        }
    } else {
        for i in 0..objects.len() {
            if owner_of.contains_key(&i)
                && !border[i]
                && let Some(&(dx, dy)) = delta.get(&top(i))
            {
                let o = objects[i].rect;
                rects[i] = DiagramRect::from_xywh(o.left + dx, o.top + dy, o.width(), o.height());
            }
        }
    }
    // Embedded elements stay on the side of their owner they were on,
    // spread evenly along it; after a whole layout, Pins and parameters
    // go to the side their flows leave or enter by.
    let mut prefer: HashMap<usize, u8> = HashMap::new();
    if entire {
        for i in 0..n {
            if !border[i] || kinds[i] == ElementKind::Port {
                continue;
            }
            let Some(&p) = owner_of.get(&i) else {
                continue;
            };
            let (mut outgoing, mut incoming) = (0, 0);
            for link in &links {
                let c = x.model().connector(link.connector)?;
                if c.source.element == elements[i].id {
                    outgoing += 1;
                } else if c.target.element == elements[i].id {
                    incoming += 1;
                }
            }
            let horizontal = owner_of.get(&p).is_some_and(|&lane| {
                kinds[lane] == ElementKind::Partition && elements[lane].subtype != 1
            }) || !vertical;
            let side = match (outgoing > 0, incoming > 0, horizontal) {
                (true, false, true) => 1,
                (false, true, true) => 0,
                (true, false, false) => 3,
                (false, true, false) => 2,
                _ => continue,
            };
            prefer.insert(i, side);
        }
    }
    snap_to_borders(&objects, &owner_of, &border, &prefer, &mut rects);
    for (i, object) in objects.iter().enumerate() {
        if rects[i] != object.rect {
            let mut moved: DiagramObject = object.clone();
            moved.rect = rects[i];
            x.w.update_diagram_object(&moved)?;
        }
    }

    // Generalizations and realizations between adjacent layers share a
    // tree bus when a general element has several of them; a single one is
    // a straight line.
    let tree_candidate = |i: usize, e: &LaidEdge| {
        e.hierarchy
            && e.upper_is_target
            && result.bends[i].is_empty()
            && result.layers[e.lower] == result.layers[e.upper] + 1
    };
    let mut tree_children: HashMap<usize, usize> = HashMap::new();
    for (i, e) in laid.iter().enumerate() {
        if tree_candidate(i, e) {
            *tree_children.entry(e.upper).or_default() += 1;
        }
    }

    // Links inside containers, and links to embedded elements, lose their
    // stored route: the layout moved their ends.
    let laid_links: HashSet<usize> = laid.iter().map(|e| e.link).collect();
    for (l, link) in links.iter().enumerate() {
        if laid_links.contains(&l) || link.hidden {
            continue;
        }
        let c = x.model().connector(link.connector)?;
        let (Some(&s), Some(&t)) = (
            index_of.get(&c.source.element),
            index_of.get(&c.target.element),
        ) else {
            continue;
        };
        if super::sequence::is_message_type(&c.connector_type) {
            super::sequence::point_message(x, c, link, edge_towards(rects[s], rects[t]))?;
            continue;
        }
        if rects[s] == objects[s].rect && rects[t] == objects[t].rect {
            continue;
        }
        if chosen.is_some() && !(owner_of.contains_key(&s) || owner_of.contains_key(&t)) {
            continue;
        }
        let mut reset = link.clone();
        reset.geometry = LinkGeometry::new(edge_towards(rects[s], rects[t]));
        reset.style.set_line_style(LineStyle::Custom);
        reset.style.0.remove("TREE");
        reset.path = LinkPath::default();
        if reset != *link {
            x.w.update_diagram_link(&reset)?;
        }
    }

    // Connectors joining the same two elements would draw on top of each
    // other: they get parallel lines, spread across the line between the
    // elements' centres.
    let mut pairs: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (laid_index, edge) in laid.iter().enumerate() {
        let c = x.model().connector(links[edge.link].connector)?;
        if let (Some(&s), Some(&t)) = (
            index_of.get(&c.source.element),
            index_of.get(&c.target.element),
        ) && s != t
        {
            pairs
                .entry((s.min(t), s.max(t)))
                .or_default()
                .push(laid_index);
        }
    }
    let mut spread: HashMap<usize, (i64, i64)> = HashMap::new();
    for (&(a, b), group) in &pairs {
        if group.len() < 2 {
            continue;
        }
        let (ra, rb) = (rects[a], rects[b]);
        let dx = px(i64::midpoint(rb.left, rb.right) - i64::midpoint(ra.left, ra.right));
        let dy = px(i64::midpoint(rb.top, rb.bottom) - i64::midpoint(ra.top, ra.bottom));
        let length = dx.hypot(dy).max(1.0);
        // The unit normal of the line between the centres, y down.
        let (nx, ny) = (-dy / length, dx / length);
        #[expect(clippy::cast_precision_loss, reason = "few connectors")]
        let middle = (group.len() - 1) as f64 / 2.0;
        for (k, &laid_index) in group.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "few connectors")]
            let off = (k as f64 - middle) * PARALLEL_SPACING;
            // Stored attach offsets are y up.
            spread.insert(laid_index, (whole(nx * off), whole(-ny * off)));
        }
    }

    // Reset the routes of the laid out connectors.
    for (laid_index, edge) in laid.iter().enumerate() {
        let mut link = links[edge.link].clone();
        let c = x.model().connector(link.connector)?;
        let (Some(&s), Some(&t)) = (
            index_of.get(&c.source.element),
            index_of.get(&c.target.element),
        ) else {
            continue;
        };
        let mut geometry = LinkGeometry::new(edge_towards(rects[s], rects[t]));
        for slot in LabelSlot::ALL {
            if links[edge.link]
                .geometry
                .label(slot)
                .is_some_and(|label| label.hidden())
            {
                let mut hidden = LabelBox::parse("");
                hidden.set_hidden(true);
                geometry.set_label(slot, Some(&hidden));
            }
        }
        if let Some(&offset) = spread.get(&laid_index) {
            geometry.set_offsets(offset, offset);
        }
        link.geometry = geometry;
        let mut bends: Vec<DiagramPoint> = result.bends[laid_index]
            .iter()
            .map(|p| DiagramPoint {
                x: whole(p.x),
                y: whole(p.y),
            })
            .collect();
        if edge.upper_is_target {
            // Bends run from the upper end; the path runs from the source.
            bends.reverse();
        }
        link.style.set_line_style(LineStyle::Custom);
        if tree_candidate(laid_index, edge) && tree_children[&edge.upper] >= 2 {
            link.style.0.set("TREE", if vertical { "V" } else { "H" });
        } else {
            link.style.0.remove("TREE");
        }
        link.path = LinkPath::from_waypoints(&bends);
        x.w.update_diagram_link(&link)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{options, whole};
    use crate::command::LayoutSpec;
    use oa_geom::Point;

    #[test]
    fn options_are_checked() {
        let origin = Point::new(0.0, 0.0);
        assert!(options(&LayoutSpec::default(), origin).is_ok());
        let bad = LayoutSpec {
            layer_spacing: Some(-5),
            ..LayoutSpec::default()
        };
        assert!(
            options(&bad, origin)
                .unwrap_err()
                .to_string()
                .contains("layer_spacing")
        );
        let bad = LayoutSpec {
            iterations: Some(0),
            ..LayoutSpec::default()
        };
        assert!(options(&bad, origin).is_err());
        assert_eq!(whole(2.5), 3);
    }

    #[test]
    fn direction_defaults_to_up() {
        let o = options(&LayoutSpec::default(), Point::new(0.0, 0.0)).unwrap();
        assert_eq!(o.direction, oa_layout::LayoutDirection::Up);
    }
}
