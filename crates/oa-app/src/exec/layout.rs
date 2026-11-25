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
use oa_notation::ElementCategory;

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

    // Elements nested inside a placed owner move with it (FR-DGM-357).
    let mut owner_of: HashMap<usize, usize> = HashMap::new();
    for (i, e) in elements.iter().enumerate() {
        if let Some(&p) = e.parent.and_then(|p| index_of.get(&p))
            && contains(objects[p].rect, objects[i].rect)
        {
            owner_of.insert(i, p);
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
    if let Some(measured) = measured {
        for (i, (w, h)) in measured.into_iter().enumerate() {
            // Nested elements keep their size: their owner fixes the room.
            if !owner_of.contains_key(&i) {
                sizes[i] = (sizes[i].0.max(w), sizes[i].1.max(h));
            }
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
    let links = x.model().diagram_links(d.id)?;
    let meta = x.notation.metamodel();
    let mut laid = Vec::new();
    let mut edges = Vec::new();
    for (l, link) in links.iter().enumerate() {
        if link.hidden {
            continue;
        }
        let c = x.model().connector(link.connector)?;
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
            ConnectorType::Generalization | ConnectorType::Realisation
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

    // A selection keeps its top left corner; a whole diagram starts at the
    // margin.
    let origin = if chosen.is_some() {
        let left = nodes_of.iter().map(|&i| objects[i].rect.left).min();
        let top = nodes_of.iter().map(|&i| objects[i].rect.top).min();
        Point::new(px(left.unwrap_or(0)), px(top.unwrap_or(0)))
    } else {
        Point::new(ORIGIN, ORIGIN)
    };
    let layered_options = options(spec, origin)?;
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
    for i in 0..objects.len() {
        if owner_of.contains_key(&i)
            && let Some(&(dx, dy)) = delta.get(&top(i))
        {
            let o = objects[i].rect;
            rects[i] = DiagramRect::from_xywh(o.left + dx, o.top + dy, o.width(), o.height());
        }
    }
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
