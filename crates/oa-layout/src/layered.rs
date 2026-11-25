//! Layered automatic layout (the classic "Layout Diagram" and the Digraph
//! layout, FR-DGM-626, FR-DGM-637, FR-DGM-638; MCP `diagram_layout`,
//! FR-MCP-065).
//!
//! The algorithm is the Sugiyama method on plain geometry:
//!
//! 1. Connected components are laid out one by one and packed side by side;
//!    nodes without edges go into a grid after them.
//! 2. Cycles of layered edges are broken by reversing edges (depth first
//!    search or the greedy heuristic of Eades, Lin and Smyth).
//! 3. Nodes are assigned to layers: longest path from the sources, longest
//!    path from the sinks, or longest path followed by a link length
//!    minimisation that moves each node to the layer closest to the median
//!    of its neighbours ("optimal link length").
//! 4. Edges spanning several layers get dummy nodes, one per crossed layer;
//!    their centres become the bend points of the edge.
//! 5. Crossings are reduced by barycentre sweeps followed by adjacent swaps,
//!    keeping the best order found.
//! 6. Positions across the layers come from an isotonic regression that
//!    pulls every node toward its neighbours in the adjacent layers while
//!    keeping the minimum spacing, so parents end up centred over their
//!    children and long edges stay straight.
//!
//! Edges are given from their "upper" end to their "lower" end: the upper
//! end goes toward layer 0, which lies on the side named by
//! [`LayoutDirection`]. A caller that wants generalization arrows to point
//! up passes the general element as the upper end with
//! [`LayoutDirection::Up`].

use std::collections::BTreeSet;

use oa_geom::{Point, Rect};
use serde::{Deserialize, Serialize};

/// The side of the diagram layer 0 is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutDirection {
    /// Layer 0 at the top: edges point up from their lower to their upper
    /// end.
    #[default]
    Up,
    /// Layer 0 at the bottom.
    Down,
    /// Layer 0 on the left.
    Left,
    /// Layer 0 on the right.
    Right,
}

impl LayoutDirection {
    /// `true` when layers are rows (Up, Down).
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }
}

/// How cycles of layered edges are broken (FR-DGM-638 "Cycle Remove").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CycleRemoval {
    /// Reverse the back edges of a depth first search.
    #[default]
    DepthFirst,
    /// The greedy heuristic of Eades, Lin and Smyth.
    Greedy,
}

/// How nodes are assigned to layers (FR-DGM-638 "Layering").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layering {
    /// Longest path measured from the sinks: sinks share the last layer.
    LongestPathSink,
    /// Longest path measured from the sources: sources share layer 0.
    LongestPathSource,
    /// Longest path, then every node moves to the feasible layer that
    /// shortens its edges most.
    #[default]
    OptimalLinkLength,
}

/// Options of the layered layout (FR-DGM-638).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayeredOptions {
    /// Where layer 0 lies.
    pub direction: LayoutDirection,
    /// Free space between two layers.
    pub layer_spacing: f64,
    /// Free space between two nodes of one layer.
    pub column_spacing: f64,
    /// Crossing reduction sweeps.
    pub iterations: usize,
    /// Cycle removal method.
    pub cycle_removal: CycleRemoval,
    /// Layer assignment method.
    pub layering: Layering,
    /// Top left corner of the laid out drawing.
    pub origin: Point,
}

impl Default for LayeredOptions {
    fn default() -> Self {
        Self {
            direction: LayoutDirection::Up,
            layer_spacing: 70.0,
            column_spacing: 50.0,
            iterations: 8,
            cycle_removal: CycleRemoval::DepthFirst,
            layering: Layering::OptimalLinkLength,
            origin: Point::new(40.0, 40.0),
        }
    }
}

/// How an edge constrains the layers of its ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRank {
    /// The upper end lies in an earlier layer than the lower end.
    #[default]
    Layered,
    /// The ends prefer the same layer; used for notes attached to an
    /// element. Only a node with no layered edge follows such an edge.
    Flexible,
}

/// A node to place: its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutNode {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// An edge between two nodes, from its upper to its lower end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutEdge {
    /// Index of the end placed toward layer 0.
    pub upper: usize,
    /// Index of the other end.
    pub lower: usize,
    /// How the edge constrains the layers.
    pub rank: EdgeRank,
}

/// The result of [`layered`].
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutResult {
    /// Bounds of every node, in input order.
    pub nodes: Vec<Rect>,
    /// Bend points of every edge, in input order, from the upper to the
    /// lower end. Empty for edges between adjacent layers.
    pub bends: Vec<Vec<Point>>,
    /// Layer of every node.
    pub layers: Vec<usize>,
    /// Edge crossings between adjacent layers in the final order.
    pub crossings: usize,
}

/// Breadth given to the dummy nodes of long edges.
const DUMMY_BREADTH: f64 = 0.0;
/// Space kept next to a dummy node.
const DUMMY_GAP: f64 = 20.0;

#[expect(clippy::cast_precision_loss, reason = "node counts are small")]
fn float(n: usize) -> f64 {
    n as f64
}

/// The representative of `x` in a union-find forest.
fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

/// One node of the layered graph of a component: a real node or a dummy.
#[derive(Debug, Clone)]
struct Vertex {
    /// Index of the real node; `None` for a dummy.
    real: Option<usize>,
    /// Extent across the layers.
    breadth: f64,
    /// Extent along the layering axis.
    depth: f64,
    layer: usize,
}

/// An edge of the layered graph between adjacent layers or within one
/// layer, from the earlier to the later layer.
#[derive(Debug, Clone, Copy)]
struct Link {
    a: usize,
    b: usize,
}

/// Lays out `nodes` connected by `edges` in layers (see the module
/// documentation). Self loops are ignored; edges with an index out of
/// range are ignored.
pub fn layered(
    nodes: &[LayoutNode],
    edges: &[LayoutEdge],
    options: &LayeredOptions,
) -> LayoutResult {
    let n = nodes.len();
    let valid: Vec<bool> = edges
        .iter()
        .map(|e| e.upper < n && e.lower < n && e.upper != e.lower)
        .collect();
    let mut result = LayoutResult {
        nodes: vec![Rect::default(); n],
        bends: vec![Vec::new(); edges.len()],
        layers: vec![0; n],
        crossings: 0,
    };
    if n == 0 {
        return result;
    }
    let vertical = options.direction.is_vertical();
    // Breadth runs across the layers, depth along them.
    let extent = |node: &LayoutNode| {
        if vertical {
            (node.width.max(1.0), node.height.max(1.0))
        } else {
            (node.height.max(1.0), node.width.max(1.0))
        }
    };

    // Components over every valid edge.
    let mut parent: Vec<usize> = (0..n).collect();
    for (e, ok) in edges.iter().zip(&valid) {
        if *ok {
            let (a, b) = (find(&mut parent, e.upper), find(&mut parent, e.lower));
            if a != b {
                parent[a.max(b)] = a.min(b);
            }
        }
    }
    let mut components: Vec<Vec<usize>> = Vec::new();
    let mut component_of = vec![usize::MAX; n];
    let mut isolated = Vec::new();
    let mut has_edge = vec![false; n];
    for (e, ok) in edges.iter().zip(&valid) {
        if *ok {
            has_edge[e.upper] = true;
            has_edge[e.lower] = true;
        }
    }
    for (v, &connected) in has_edge.iter().enumerate() {
        if !connected {
            isolated.push(v);
            continue;
        }
        let root = find(&mut parent, v);
        if component_of[root] == usize::MAX {
            component_of[root] = components.len();
            components.push(Vec::new());
        }
        let c = component_of[root];
        components[c].push(v);
    }

    // Lay out each component in its own frame: across from 0, along from 0.
    let mut offset_across = 0.0;
    for members in &components {
        let local = layout_component(nodes, edges, &valid, members, options, &extent);
        let (min_across, max_across) = local.across_bounds();
        let shift = offset_across - min_across;
        for (v, (across, along)) in &local.positions {
            let (breadth, depth) = extent(&nodes[*v]);
            result.layers[*v] = local.layers[v];
            result.nodes[*v] = Rect::new(across + shift - breadth / 2.0, *along, breadth, depth);
        }
        for (edge, points) in &local.bends {
            result.bends[*edge] = points
                .iter()
                .map(|&(c, a)| Point::new(c + shift, a))
                .collect();
        }
        result.crossings += local.crossings;
        offset_across += max_across - min_across + 2.0 * options.column_spacing;
    }

    // Nodes without edges: a grid beside the components, as square as the
    // count allows.
    if !isolated.is_empty() {
        let mut columns = 1;
        while columns * columns < isolated.len() {
            columns += 1;
        }
        let mut row_along = 0.0;
        for row in isolated.chunks(columns) {
            let mut across = offset_across;
            let mut depth_max: f64 = 0.0;
            for &v in row {
                let (breadth, depth) = extent(&nodes[v]);
                result.nodes[v] = Rect::new(across, row_along, breadth, depth);
                across += breadth + options.column_spacing;
                depth_max = depth_max.max(depth);
            }
            row_along += depth_max + options.layer_spacing;
        }
    }

    finish(&mut result, nodes, options);
    straighten(&mut result, edges, &valid);
    result
}

/// Clearance kept between a straightened edge and other nodes.
const CLEARANCE: f64 = 8.0;

/// `true` when the segment `a`-`b` passes through `r` (Liang-Barsky).
fn crosses(a: Point, b: Point, r: Rect) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let mut t0: f64 = 0.0;
    let mut t1: f64 = 1.0;
    for (p, q) in [
        (-dx, a.x - r.left()),
        (dx, r.right() - a.x),
        (-dy, a.y - r.top()),
        (dy, r.bottom() - a.y),
    ] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return false;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
        if t0 > t1 {
            return false;
        }
    }
    true
}

/// Drops the bend points of long edges that a straight line of sight
/// makes unnecessary: from each kept point, the edge goes to the farthest
/// later point it can reach without passing through another node. Long
/// edges then run straight where nothing is in the way instead of
/// following every dummy position.
fn straighten(result: &mut LayoutResult, edges: &[LayoutEdge], valid: &[bool]) {
    for (i, edge) in edges.iter().enumerate() {
        if !valid[i] || result.bends[i].is_empty() {
            continue;
        }
        let (from, to) = (edge.upper, edge.lower);
        let obstacles: Vec<Rect> = result
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, _)| *n != from && *n != to)
            .map(|(_, r)| r.inflate(CLEARANCE))
            .collect();
        let mut points = vec![result.nodes[from].center()];
        points.extend(result.bends[i].iter().copied());
        points.push(result.nodes[to].center());
        let clear = |a: Point, b: Point| obstacles.iter().all(|r| !crosses(a, b, *r));
        let mut kept = Vec::new();
        let mut at = 0;
        while at < points.len() - 1 {
            let mut next = at + 1;
            for j in (at + 1..points.len()).rev() {
                if clear(points[at], points[j]) {
                    next = j;
                    break;
                }
            }
            if next < points.len() - 1 {
                kept.push(points[next]);
            }
            at = next;
        }
        result.bends[i] = kept;
    }
}

/// Positions of one component in its own frame: node centre across the
/// layers and node start along them.
struct ComponentLayout {
    positions: Vec<(usize, (f64, f64))>,
    layers: std::collections::HashMap<usize, usize>,
    bends: Vec<(usize, Vec<(f64, f64)>)>,
    breadths: std::collections::HashMap<usize, f64>,
    crossings: usize,
}

impl ComponentLayout {
    fn across_bounds(&self) -> (f64, f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for (v, (across, _)) in &self.positions {
            let half = self.breadths[v] / 2.0;
            lo = lo.min(across - half);
            hi = hi.max(across + half);
        }
        for (_, points) in &self.bends {
            for &(c, _) in points {
                lo = lo.min(c);
                hi = hi.max(c);
            }
        }
        if lo > hi { (0.0, 0.0) } else { (lo, hi) }
    }
}

#[expect(clippy::too_many_lines, reason = "the phases of one algorithm")]
fn layout_component(
    nodes: &[LayoutNode],
    edges: &[LayoutEdge],
    valid: &[bool],
    members: &[usize],
    options: &LayeredOptions,
    extent: &dyn Fn(&LayoutNode) -> (f64, f64),
) -> ComponentLayout {
    let m = members.len();
    let mut local = std::collections::HashMap::new();
    for (i, &v) in members.iter().enumerate() {
        local.insert(v, i);
    }
    // Edges of this component in local indices, with their input index.
    let mut layered_edges: Vec<(usize, usize, usize)> = Vec::new();
    let mut flexible_edges: Vec<(usize, usize, usize)> = Vec::new();
    for (index, (e, ok)) in edges.iter().zip(valid).enumerate() {
        if !*ok {
            continue;
        }
        let (Some(&a), Some(&b)) = (local.get(&e.upper), local.get(&e.lower)) else {
            continue;
        };
        match e.rank {
            EdgeRank::Layered => layered_edges.push((a, b, index)),
            EdgeRank::Flexible => flexible_edges.push((a, b, index)),
        }
    }

    // 1. Cycle removal on the layered edges.
    let reversed = match options.cycle_removal {
        CycleRemoval::DepthFirst => dfs_back_edges(m, &layered_edges),
        CycleRemoval::Greedy => greedy_back_edges(m, &layered_edges),
    };
    let dag: Vec<(usize, usize)> = layered_edges
        .iter()
        .zip(&reversed)
        .map(|(&(a, b, _), &r)| if r { (b, a) } else { (a, b) })
        .collect();

    // 2. Layering. Nodes with only flexible edges take the layer of the
    //    partner they reach first.
    let mut layer = assign_layers(m, &dag, options.layering);
    let mut placed = vec![false; m];
    let mut queue = std::collections::VecDeque::new();
    for &(a, b) in &dag {
        for v in [a, b] {
            if !placed[v] {
                placed[v] = true;
                queue.push_back(v);
            }
        }
    }
    while let Some(v) = queue.pop_front() {
        for &(a, b, _) in &flexible_edges {
            let other = if a == v {
                b
            } else if b == v {
                a
            } else {
                continue;
            };
            if !placed[other] {
                placed[other] = true;
                layer[other] = layer[v];
                queue.push_back(other);
            }
        }
    }
    let min_layer = layer.iter().copied().min().unwrap_or(0);
    for l in &mut layer {
        *l -= min_layer;
    }

    // 3. Vertices with dummies and links between adjacent layers.
    let mut vertices: Vec<Vertex> = members
        .iter()
        .map(|&v| {
            let (breadth, depth) = extent(&nodes[v]);
            Vertex {
                real: Some(v),
                breadth,
                depth,
                layer: 0,
            }
        })
        .collect();
    for (i, vertex) in vertices.iter_mut().enumerate() {
        vertex.layer = layer[i];
    }
    let mut links: Vec<Link> = Vec::new();
    let mut same_layer: Vec<Link> = Vec::new();
    // For every input edge: its chain of vertices from the earlier to the
    // later layer, and whether that runs from its lower to its upper end.
    let mut chains: Vec<(usize, Vec<usize>, bool)> = Vec::new();
    let all_edges = layered_edges
        .iter()
        .zip(&reversed)
        .map(|(&(a, b, index), &r)| (a, b, index, r))
        .chain(
            flexible_edges
                .iter()
                .map(|&(a, b, index)| (a, b, index, false)),
        );
    for (upper, lower, index, _) in all_edges {
        let (first, last, flipped) = if layer[upper] <= layer[lower] {
            (upper, lower, false)
        } else {
            (lower, upper, true)
        };
        if layer[first] == layer[last] {
            same_layer.push(Link { a: first, b: last });
            chains.push((index, vec![first, last], flipped));
            continue;
        }
        let mut chain = vec![first];
        let mut previous = first;
        for l in layer[first] + 1..layer[last] {
            let dummy = vertices.len();
            vertices.push(Vertex {
                real: None,
                breadth: DUMMY_BREADTH,
                depth: 0.0,
                layer: l,
            });
            links.push(Link {
                a: previous,
                b: dummy,
            });
            chain.push(dummy);
            previous = dummy;
        }
        links.push(Link {
            a: previous,
            b: last,
        });
        chain.push(last);
        chains.push((index, chain, flipped));
    }
    let layer_count = vertices.iter().map(|v| v.layer).max().unwrap_or(0) + 1;

    // 4. Ordering.
    let adjacency = Adjacency::new(vertices.len(), &links, &same_layer);
    let mut order = initial_order(&vertices, &adjacency, layer_count);
    let mut best = order.clone();
    let mut best_crossings = count_crossings(&order, &links, &vertices);
    for iteration in 0..options.iterations.max(1) {
        let down = iteration % 2 == 0;
        barycentre_sweep(&mut order, &adjacency, vertices.len(), down);
        transpose(&mut order, &adjacency, vertices.len());
        let crossings = count_crossings(&order, &links, &vertices);
        if crossings < best_crossings {
            best_crossings = crossings;
            best.clone_from(&order);
        }
        if best_crossings == 0 {
            break;
        }
    }
    let order = best;

    // 5. Positions across the layers.
    let across = assign_across(&order, &links, &vertices, options);

    // 6. Positions along the layers: each layer is as deep as its deepest
    //    node; nodes align with the side facing layer 0.
    let mut layer_start = vec![0.0; layer_count];
    let mut along = 0.0;
    for (l, start) in layer_start.iter_mut().enumerate() {
        *start = along;
        let depth = order[l]
            .iter()
            .map(|&v| vertices[v].depth)
            .fold(0.0_f64, f64::max);
        along += depth + options.layer_spacing;
    }

    let mut positions = Vec::new();
    let mut layers_out = std::collections::HashMap::new();
    let mut breadths = std::collections::HashMap::new();
    for (i, vertex) in vertices.iter().enumerate() {
        if let Some(real) = vertex.real {
            positions.push((real, (across[i], layer_start[vertex.layer])));
            layers_out.insert(real, vertex.layer);
            breadths.insert(real, vertex.breadth);
        }
    }
    positions.sort_by_key(|(v, _)| *v);
    let mut bends = Vec::new();
    for (index, chain, flipped) in chains {
        if chain.len() <= 2 {
            continue;
        }
        let mut points: Vec<(f64, f64)> = chain[1..chain.len() - 1]
            .iter()
            .map(|&d| {
                let l = vertices[d].layer;
                // The middle of the gap between the layer above and this
                // one is where a long edge crosses; use the layer middle.
                let depth = order[l]
                    .iter()
                    .map(|&v| vertices[v].depth)
                    .fold(0.0_f64, f64::max);
                (across[d], layer_start[l] + depth / 2.0)
            })
            .collect();
        if flipped {
            points.reverse();
        }
        bends.push((index, points));
    }
    ComponentLayout {
        positions,
        layers: layers_out,
        bends,
        breadths,
        crossings: best_crossings,
    }
}

/// Back edges of a depth first search, visiting nodes and successors in
/// index order.
fn dfs_back_edges(n: usize, edges: &[(usize, usize, usize)]) -> Vec<bool> {
    let mut successors: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (i, &(a, b, _)) in edges.iter().enumerate() {
        successors[a].push((b, i));
    }
    // 0 unvisited, 1 on the stack, 2 done.
    let mut state = vec![0_u8; n];
    let mut reversed = vec![false; edges.len()];
    for start in 0..n {
        if state[start] != 0 {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
        state[start] = 1;
        while let Some(&mut (v, ref mut next)) = stack.last_mut() {
            if *next < successors[v].len() {
                let (w, edge) = successors[v][*next];
                *next += 1;
                match state[w] {
                    0 => {
                        state[w] = 1;
                        stack.push((w, 0));
                    }
                    1 => reversed[edge] = true,
                    _ => {}
                }
            } else {
                state[v] = 2;
                stack.pop();
            }
        }
    }
    reversed
}

/// Edges pointing backward in the greedy vertex sequence of Eades, Lin and
/// Smyth: sinks go to the end, sources to the front, otherwise the node
/// with the largest out minus in degree goes to the front.
fn greedy_back_edges(n: usize, edges: &[(usize, usize, usize)]) -> Vec<bool> {
    let mut alive = vec![true; n];
    let mut out_degree = vec![0_i64; n];
    let mut in_degree = vec![0_i64; n];
    for &(a, b, _) in edges {
        if a != b {
            out_degree[a] += 1;
            in_degree[b] += 1;
        }
    }
    let mut front = Vec::new();
    let mut back = Vec::new();
    let mut remaining = n;
    let remove = |v: usize, alive: &mut [bool], out_degree: &mut [i64], in_degree: &mut [i64]| {
        alive[v] = false;
        for &(a, b, _) in edges {
            if a == v && alive[b] {
                in_degree[b] -= 1;
            }
            if b == v && alive[a] {
                out_degree[a] -= 1;
            }
        }
    };
    while remaining > 0 {
        let mut progressed = true;
        while progressed {
            progressed = false;
            if let Some(v) = (0..n).find(|&v| alive[v] && out_degree[v] == 0) {
                back.push(v);
                remove(v, &mut alive, &mut out_degree, &mut in_degree);
                remaining -= 1;
                progressed = true;
            } else if let Some(v) = (0..n).find(|&v| alive[v] && in_degree[v] == 0) {
                front.push(v);
                remove(v, &mut alive, &mut out_degree, &mut in_degree);
                remaining -= 1;
                progressed = true;
            }
        }
        if remaining == 0 {
            break;
        }
        let v = (0..n)
            .filter(|&v| alive[v])
            .max_by_key(|&v| (out_degree[v] - in_degree[v], std::cmp::Reverse(v)))
            .unwrap_or(0);
        front.push(v);
        remove(v, &mut alive, &mut out_degree, &mut in_degree);
        remaining -= 1;
    }
    back.reverse();
    front.extend(back);
    let mut position = vec![0; n];
    for (i, &v) in front.iter().enumerate() {
        position[v] = i;
    }
    edges
        .iter()
        .map(|&(a, b, _)| position[a] > position[b])
        .collect()
}

/// Layer of every node of a directed acyclic graph.
fn assign_layers(n: usize, dag: &[(usize, usize)], method: Layering) -> Vec<usize> {
    let mut successors = vec![Vec::new(); n];
    let mut predecessors = vec![Vec::new(); n];
    for &(a, b) in dag {
        successors[a].push(b);
        predecessors[b].push(a);
    }
    let topo = topological_order(n, &successors, &predecessors);
    // Longest path from the sources.
    let mut from_source = vec![0_usize; n];
    for &v in &topo {
        for &w in &successors[v] {
            from_source[w] = from_source[w].max(from_source[v] + 1);
        }
    }
    match method {
        Layering::LongestPathSource => from_source,
        Layering::LongestPathSink => {
            let mut to_sink = vec![0_usize; n];
            for &v in topo.iter().rev() {
                for &w in &successors[v] {
                    to_sink[v] = to_sink[v].max(to_sink[w] + 1);
                }
            }
            let height = to_sink.iter().copied().max().unwrap_or(0);
            to_sink.iter().map(|h| height - h).collect()
        }
        Layering::OptimalLinkLength => {
            let mut layer: Vec<i64> = from_source
                .iter()
                .map(|&l| i64::try_from(l).unwrap_or(i64::MAX))
                .collect();
            // Move nodes to the median of their neighbours within the
            // feasible interval until nothing moves.
            for _ in 0..(4 * n).max(8) {
                let mut moved = false;
                for &v in &topo {
                    let low = predecessors[v].iter().map(|&p| layer[p] + 1).max();
                    let high = successors[v].iter().map(|&s| layer[s] - 1).min();
                    let mut wanted: Vec<i64> = predecessors[v]
                        .iter()
                        .map(|&p| layer[p] + 1)
                        .chain(successors[v].iter().map(|&s| layer[s] - 1))
                        .collect();
                    if wanted.is_empty() {
                        continue;
                    }
                    wanted.sort_unstable();
                    // Lower median: prefers layers toward 0 on ties.
                    let mut target = wanted[(wanted.len() - 1) / 2];
                    if let Some(low) = low {
                        target = target.max(low);
                    }
                    if let Some(high) = high {
                        target = target.min(high);
                    }
                    if target != layer[v] {
                        let before = cost(v, &layer, &predecessors, &successors);
                        let old = layer[v];
                        layer[v] = target;
                        if cost(v, &layer, &predecessors, &successors) < before {
                            moved = true;
                        } else {
                            layer[v] = old;
                        }
                    }
                }
                if !moved {
                    break;
                }
            }
            let min = layer.iter().copied().min().unwrap_or(0);
            layer
                .iter()
                .map(|&l| usize::try_from(l - min).unwrap_or(0))
                .collect()
        }
    }
}

fn cost(v: usize, layer: &[i64], predecessors: &[Vec<usize>], successors: &[Vec<usize>]) -> i64 {
    predecessors[v]
        .iter()
        .map(|&p| layer[v] - layer[p])
        .chain(successors[v].iter().map(|&s| layer[s] - layer[v]))
        .sum()
}

fn topological_order(
    n: usize,
    successors: &[Vec<usize>],
    predecessors: &[Vec<usize>],
) -> Vec<usize> {
    let mut indegree: Vec<usize> = predecessors.iter().map(Vec::len).collect();
    let mut ready: BTreeSet<usize> = (0..n).filter(|&v| indegree[v] == 0).collect();
    let mut out = Vec::with_capacity(n);
    while let Some(v) = ready.pop_first() {
        out.push(v);
        for &w in &successors[v] {
            indegree[w] -= 1;
            if indegree[w] == 0 {
                ready.insert(w);
            }
        }
    }
    // A cycle would leave nodes out; append them so nothing is lost.
    if out.len() < n {
        let placed: BTreeSet<usize> = out.iter().copied().collect();
        out.extend((0..n).filter(|v| !placed.contains(v)));
    }
    out
}

/// The neighbours of every vertex in the layer before (`up`) and after
/// (`down`) it, and its same layer partners.
struct Adjacency {
    up: Vec<Vec<usize>>,
    down: Vec<Vec<usize>>,
    beside: Vec<Vec<usize>>,
}

impl Adjacency {
    fn new(count: usize, links: &[Link], same_layer: &[Link]) -> Self {
        let mut adjacency = Self {
            up: vec![Vec::new(); count],
            down: vec![Vec::new(); count],
            beside: vec![Vec::new(); count],
        };
        for k in links {
            adjacency.down[k.a].push(k.b);
            adjacency.up[k.b].push(k.a);
        }
        for k in same_layer {
            adjacency.beside[k.a].push(k.b);
            adjacency.beside[k.b].push(k.a);
        }
        adjacency
    }
}

fn mean_position(neighbours: &[usize], position: &[f64]) -> Option<f64> {
    (!neighbours.is_empty())
        .then(|| neighbours.iter().map(|&n| position[n]).sum::<f64>() / float(neighbours.len()))
}

/// Layer by layer order: layer 0 in index order, then each layer by the
/// mean position of its predecessors.
#[expect(
    clippy::needless_range_loop,
    reason = "each layer reads the positions of the one before"
)]
fn initial_order(
    vertices: &[Vertex],
    adjacency: &Adjacency,
    layer_count: usize,
) -> Vec<Vec<usize>> {
    let mut order: Vec<Vec<usize>> = vec![Vec::new(); layer_count];
    for (i, v) in vertices.iter().enumerate() {
        order[v.layer].push(i);
    }
    let mut position = vec![0.0; vertices.len()];
    for l in 0..layer_count {
        if l > 0 {
            let mut keyed: Vec<(f64, usize)> = order[l]
                .iter()
                .map(|&v| {
                    let key = mean_position(&adjacency.up[v], &position).unwrap_or(f64::INFINITY);
                    (key, v)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            order[l] = keyed.into_iter().map(|(_, v)| v).collect();
        }
        for (p, &v) in order[l].iter().enumerate() {
            position[v] = float(p);
        }
    }
    order
}

fn positions(order: &[Vec<usize>], count: usize) -> Vec<f64> {
    let mut position = vec![0.0; count];
    for layer in order {
        for (p, &v) in layer.iter().enumerate() {
            position[v] = float(p);
        }
    }
    position
}

/// One barycentre sweep, downward (each layer by the layer before it) or
/// upward. Same layer partners keep a node next to them.
fn barycentre_sweep(order: &mut [Vec<usize>], adjacency: &Adjacency, count: usize, down: bool) {
    let layers: Vec<usize> = if down {
        (1..order.len()).collect()
    } else {
        (0..order.len().saturating_sub(1)).rev().collect()
    };
    let mut position = positions(order, count);
    for l in layers {
        let other = if down { l - 1 } else { l + 1 };
        let scale = float(order[l].len().max(1)) / float(order[other].len().max(1));
        let mut keyed: Vec<(f64, usize)> = order[l]
            .iter()
            .map(|&v| {
                let neighbours = if down {
                    &adjacency.up[v]
                } else {
                    &adjacency.down[v]
                };
                // Position in the neighbour layer, rescaled to this one; a
                // note goes beside its partner, anything else stays put.
                let key = mean_position(neighbours, &position).map_or_else(
                    || {
                        adjacency.beside[v]
                            .first()
                            .map_or(position[v], |&p| position[p] + 0.5)
                    },
                    |mean| mean * scale,
                );
                (key, v)
            })
            .collect();
        keyed.sort_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(position[a.1].total_cmp(&position[b.1]))
        });
        order[l] = keyed.into_iter().map(|(_, v)| v).collect();
        for (p, &v) in order[l].iter().enumerate() {
            position[v] = float(p);
        }
    }
}

/// Crossings among links given by the positions of their two ends.
fn crossings_between(links: &mut [(f64, f64)]) -> usize {
    // Sorted by the first end, crossings are the inversions of the second.
    links.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut count = 0;
    for (i, a) in links.iter().enumerate() {
        for b in &links[i + 1..] {
            if a.0 < b.0 && a.1 > b.1 {
                count += 1;
            }
        }
    }
    count
}

fn count_crossings(order: &[Vec<usize>], links: &[Link], vertices: &[Vertex]) -> usize {
    let position = positions(order, vertices.len());
    let mut per_layer: Vec<Vec<(f64, f64)>> = vec![Vec::new(); order.len()];
    for k in links {
        per_layer[vertices[k.a].layer].push((position[k.a], position[k.b]));
    }
    per_layer.iter_mut().map(|l| crossings_between(l)).sum()
}

/// Crossings between the links of `a` and those of `b` when `a` is left of
/// `b` in their layer.
fn pair_crossings(a: usize, b: usize, adjacency: &Adjacency, position: &[f64]) -> usize {
    let mut count = 0;
    for side in [&adjacency.up, &adjacency.down] {
        for &x in &side[a] {
            for &y in &side[b] {
                if position[x] > position[y] {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Swaps adjacent vertices while that reduces the crossings; each swap is
/// judged by the crossings of the two vertices only.
fn transpose(order: &mut [Vec<usize>], adjacency: &Adjacency, count: usize) {
    let mut position = positions(order, count);
    for _ in 0..4 {
        let mut improved = false;
        for layer in order.iter_mut() {
            for i in 0..layer.len().saturating_sub(1) {
                let (u, v) = (layer[i], layer[i + 1]);
                if pair_crossings(v, u, adjacency, &position)
                    < pair_crossings(u, v, adjacency, &position)
                {
                    layer.swap(i, i + 1);
                    position[u] = float(i + 1);
                    position[v] = float(i);
                    improved = true;
                }
            }
        }
        if !improved {
            break;
        }
    }
}

/// Weighted isotonic regression (pool adjacent violators): the
/// non-decreasing sequence closest to `target` in weighted least squares.
fn isotonic(target: &[f64], weight: &[f64]) -> Vec<f64> {
    // Blocks of (weighted sum, total weight, count).
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for (t, w) in target.iter().zip(weight) {
        blocks.push((t * w, *w, 1));
        while blocks.len() >= 2 {
            let (s2, w2, c2) = blocks[blocks.len() - 1];
            let (s1, w1, c1) = blocks[blocks.len() - 2];
            if s1 / w1 > s2 / w2 {
                blocks.pop();
                let last = blocks.len() - 1;
                blocks[last] = (s1 + s2, w1 + w2, c1 + c2);
            } else {
                break;
            }
        }
    }
    let mut out = Vec::with_capacity(target.len());
    for (s, w, c) in blocks {
        out.extend(std::iter::repeat_n(s / w, c));
    }
    out
}

/// Centres of the vertices across the layers.
fn assign_across(
    order: &[Vec<usize>],
    links: &[Link],
    vertices: &[Vertex],
    options: &LayeredOptions,
) -> Vec<f64> {
    let gap = |a: &Vertex, b: &Vertex| {
        if a.real.is_some() && b.real.is_some() {
            options.column_spacing
        } else {
            DUMMY_GAP
        }
    };
    // Offsets keeping the minimum spacing: centre(i + 1) - centre(i) >=
    // offset(i + 1) - offset(i).
    let offsets: Vec<Vec<f64>> = order
        .iter()
        .map(|layer| {
            let mut out = Vec::with_capacity(layer.len());
            let mut at = 0.0;
            for (i, &v) in layer.iter().enumerate() {
                if i > 0 {
                    let prev = &vertices[layer[i - 1]];
                    at += prev.breadth / 2.0 + gap(prev, &vertices[v]) + vertices[v].breadth / 2.0;
                }
                out.push(at);
            }
            out
        })
        .collect();
    let mut centre = vec![0.0; vertices.len()];
    for (layer, offs) in order.iter().zip(&offsets) {
        for (&v, &o) in layer.iter().zip(offs) {
            centre[v] = o;
        }
    }
    let mut neighbours: Vec<Vec<(usize, f64)>> = vec![Vec::new(); vertices.len()];
    for k in links {
        // Long edges stay straight: links between dummies weigh most.
        let weight = match (vertices[k.a].real, vertices[k.b].real) {
            (None, None) => 8.0,
            (None, Some(_)) | (Some(_), None) => 2.0,
            (Some(_), Some(_)) => 1.0,
        };
        neighbours[k.a].push((k.b, weight));
        neighbours[k.b].push((k.a, weight));
    }
    let rounds = (2 * options.iterations).max(8);
    for round in 0..rounds {
        let down = round % 2 == 0;
        let both = round + 2 >= rounds;
        let layers: Vec<usize> = if down {
            (0..order.len()).collect()
        } else {
            (0..order.len()).rev().collect()
        };
        for l in layers {
            let layer = &order[l];
            if layer.is_empty() {
                continue;
            }
            let mut target = Vec::with_capacity(layer.len());
            let mut weight = Vec::with_capacity(layer.len());
            for (i, &v) in layer.iter().enumerate() {
                let relevant: Vec<(f64, f64)> = neighbours[v]
                    .iter()
                    .filter(|(w, _)| {
                        let wl = vertices[*w].layer;
                        both || (down && wl + 1 == l) || (!down && wl == l + 1)
                    })
                    .map(|&(w, weight)| (centre[w], weight))
                    .collect();
                let (desired, w) = if relevant.is_empty() {
                    (centre[v], 0.25)
                } else {
                    let total: f64 = relevant.iter().map(|(_, w)| w).sum();
                    (
                        relevant.iter().map(|(c, w)| c * w).sum::<f64>() / total,
                        total,
                    )
                };
                target.push(desired - offsets[l][i]);
                weight.push(w);
            }
            let fitted = isotonic(&target, &weight);
            for (i, &v) in layer.iter().enumerate() {
                centre[v] = fitted[i] + offsets[l][i];
            }
        }
    }
    centre
}

/// Turns the component frame (across, along) into diagram coordinates for
/// the requested direction, rounds to whole pixels and moves the drawing
/// to the origin.
fn finish(result: &mut LayoutResult, nodes: &[LayoutNode], options: &LayeredOptions) {
    // Bounds of the abstract frame.
    let mut max_along: f64 = 0.0;
    for r in &result.nodes {
        max_along = max_along.max(r.bottom());
    }
    let map = |across: f64, along: f64| -> Point {
        match options.direction {
            LayoutDirection::Up => Point::new(across, along),
            LayoutDirection::Down => Point::new(across, max_along - along),
            LayoutDirection::Left => Point::new(along, across),
            LayoutDirection::Right => Point::new(max_along - along, across),
        }
    };
    for (i, r) in result.nodes.iter_mut().enumerate() {
        let (width, height) = (nodes[i].width.max(1.0), nodes[i].height.max(1.0));
        // In the abstract frame the rect is (across, along, breadth, depth).
        let corner_a = map(r.left(), r.top());
        let corner_b = map(r.right(), r.bottom());
        let left = corner_a.x.min(corner_b.x);
        let top = corner_a.y.min(corner_b.y);
        *r = Rect::new(left, top, width, height);
    }
    for points in &mut result.bends {
        for p in points.iter_mut() {
            *p = map(p.x, p.y);
        }
    }
    let min_x = result
        .nodes
        .iter()
        .map(Rect::left)
        .chain(result.bends.iter().flatten().map(|p| p.x))
        .fold(f64::INFINITY, f64::min);
    let min_y = result
        .nodes
        .iter()
        .map(Rect::top)
        .chain(result.bends.iter().flatten().map(|p| p.y))
        .fold(f64::INFINITY, f64::min);
    let (dx, dy) = if min_x.is_finite() && min_y.is_finite() {
        (options.origin.x - min_x, options.origin.y - min_y)
    } else {
        (0.0, 0.0)
    };
    for (r, node) in result.nodes.iter_mut().zip(nodes) {
        *r = Rect::new(
            (r.left() + dx).round(),
            (r.top() + dy).round(),
            node.width.max(1.0),
            node.height.max(1.0),
        );
    }
    for points in &mut result.bends {
        for p in points.iter_mut() {
            *p = Point::new((p.x + dx).round(), (p.y + dy).round());
        }
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::Rect;
    use proptest::prelude::*;

    use super::{
        CycleRemoval, EdgeRank, LayeredOptions, Layering, LayoutDirection, LayoutEdge, LayoutNode,
        isotonic, layered,
    };

    fn node(w: f64, h: f64) -> LayoutNode {
        LayoutNode {
            width: w,
            height: h,
        }
    }

    fn edge(upper: usize, lower: usize) -> LayoutEdge {
        LayoutEdge {
            upper,
            lower,
            rank: EdgeRank::Layered,
        }
    }

    fn overlaps(rects: &[Rect]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for i in 0..rects.len() {
            for j in i + 1..rects.len() {
                let (a, b) = (rects[i], rects[j]);
                if a.left() < b.right()
                    && b.left() < a.right()
                    && a.top() < b.bottom()
                    && b.top() < a.bottom()
                {
                    out.push((i, j));
                }
            }
        }
        out
    }

    #[test]
    fn isotonic_regression_pools_violators() {
        let fit = isotonic(&[1.0, 3.0, 2.0, 4.0], &[1.0; 4]);
        assert_eq!(fit, vec![1.0, 2.5, 2.5, 4.0]);
    }

    /// FR-DGM-626: hierarchy points toward layer 0; the general element is
    /// centred above its specialisations.
    #[test]
    fn fr_dgm_626_tree_goes_upward_and_centres_the_parent() {
        let nodes = vec![
            node(100.0, 60.0),
            node(80.0, 50.0),
            node(80.0, 50.0),
            node(80.0, 50.0),
        ];
        let edges = vec![edge(0, 1), edge(0, 2), edge(0, 3)];
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        assert_eq!(r.layers, vec![0, 1, 1, 1]);
        let parent = r.nodes[0];
        for child in &r.nodes[1..] {
            assert!(
                child.top() >= parent.bottom() + 69.0,
                "{child:?} below {parent:?}"
            );
        }
        let children_centre = f64::midpoint(r.nodes[1].center().x, r.nodes[3].center().x);
        assert!((parent.center().x - children_centre).abs() <= 1.0, "{r:?}");
        assert_eq!(overlaps(&r.nodes), vec![]);
        assert_eq!(r.nodes[0].left().min(r.nodes[1].left()), 40.0, "origin");
    }

    #[test]
    fn directions_place_layer_zero_on_their_side() {
        let nodes = vec![node(100.0, 40.0), node(100.0, 40.0)];
        let edges = vec![edge(0, 1)];
        for (direction, check) in [
            (
                LayoutDirection::Up,
                (|a: Rect, b: Rect| a.bottom() < b.top()) as fn(Rect, Rect) -> bool,
            ),
            (LayoutDirection::Down, |a, b| a.top() > b.bottom()),
            (LayoutDirection::Left, |a, b| a.right() < b.left()),
            (LayoutDirection::Right, |a, b| a.left() > b.right()),
        ] {
            let options = LayeredOptions {
                direction,
                ..LayeredOptions::default()
            };
            let r = layered(&nodes, &edges, &options);
            assert!(check(r.nodes[0], r.nodes[1]), "{direction:?}: {r:?}");
            assert_eq!(r.nodes[0].width(), 100.0, "sizes are kept");
        }
    }

    #[test]
    fn long_edges_bend_through_the_layers_they_cross() {
        // 0 -> 1 -> 2 and 0 -> 2: the long edge gets one bend point.
        let nodes = vec![node(80.0, 40.0); 3];
        let edges = vec![edge(0, 1), edge(1, 2), edge(0, 2)];
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        assert_eq!(r.layers, vec![0, 1, 2]);
        assert_eq!((r.bends[0].len(), r.bends[1].len()), (0, 0));
        assert_eq!(r.bends[2].len(), 1);
        let bend = r.bends[2][0];
        assert!(
            !r.nodes[1].contains(bend),
            "the bend avoids the middle node"
        );
    }

    #[test]
    fn cycles_are_broken_with_either_method() {
        let nodes = vec![node(60.0, 30.0); 3];
        let edges = vec![edge(0, 1), edge(1, 2), edge(2, 0)];
        for cycle_removal in [CycleRemoval::DepthFirst, CycleRemoval::Greedy] {
            let options = LayeredOptions {
                cycle_removal,
                ..LayeredOptions::default()
            };
            let r = layered(&nodes, &edges, &options);
            assert_eq!(overlaps(&r.nodes), vec![]);
            let mut layers = r.layers.clone();
            layers.sort_unstable();
            layers.dedup();
            assert!(layers.len() >= 2, "{cycle_removal:?}: {:?}", r.layers);
        }
    }

    #[test]
    fn layering_methods() {
        // 0 -> 1 -> 2 -> 3 and 4 -> 3: node 4 starts in layer 0 with the
        // source method and moves next to its successor otherwise.
        let nodes = vec![node(60.0, 30.0); 5];
        let edges = vec![edge(0, 1), edge(1, 2), edge(2, 3), edge(4, 3)];
        let run = |layering| {
            layered(
                &nodes,
                &edges,
                &LayeredOptions {
                    layering,
                    ..LayeredOptions::default()
                },
            )
            .layers
        };
        assert_eq!(run(Layering::LongestPathSource)[4], 0);
        assert_eq!(run(Layering::LongestPathSink)[4], 2);
        assert_eq!(run(Layering::OptimalLinkLength)[4], 2);
    }

    #[test]
    fn flexible_partners_share_a_layer_and_sit_side_by_side() {
        // A note (2) attached to node 1.
        let nodes = vec![node(80.0, 40.0), node(80.0, 40.0), node(120.0, 30.0)];
        let edges = vec![
            edge(0, 1),
            LayoutEdge {
                upper: 2,
                lower: 1,
                rank: EdgeRank::Flexible,
            },
        ];
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        assert_eq!(r.layers[2], r.layers[1]);
        assert_eq!(overlaps(&r.nodes), vec![]);
        assert_eq!(r.bends[1], vec![]);
    }

    #[test]
    fn long_edges_run_straight_when_nothing_is_in_the_way() {
        // 0 -> 1 -> 2 -> 3 and 0 -> 3, with node 1 and 2 narrow: the long
        // edge passes beside them and needs no bend at all...
        let nodes = vec![
            node(300.0, 40.0),
            node(20.0, 40.0),
            node(20.0, 40.0),
            node(300.0, 40.0),
        ];
        let edges = vec![edge(0, 1), edge(1, 2), edge(2, 3), edge(0, 3)];
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        assert_eq!(r.layers[3], 3);
        assert!(
            r.bends[3].len() <= 2,
            "the long edge keeps only the bends it needs: {:?}",
            r.bends[3]
        );
        // ...and never passes through another node.
        let mut path = vec![r.nodes[0].center()];
        path.extend(r.bends[3].iter().copied());
        path.push(r.nodes[3].center());
        for w in path.windows(2) {
            for n in [1, 2] {
                assert!(!super::crosses(w[0], w[1], r.nodes[n]), "{r:?}");
            }
        }
    }

    /// NFR-007: a 200 element diagram is laid out within 2 seconds (in an
    /// optimised build; a debug build gets more time).
    #[test]
    fn nfr_007_two_hundred_nodes_lay_out_quickly() {
        let nodes: Vec<LayoutNode> = (0..200)
            .map(|i| {
                node(
                    80.0 + f64::from(i % 7) * 10.0,
                    60.0 + f64::from(i % 5) * 10.0,
                )
            })
            .collect();
        // A deterministic pseudo random graph with 300 edges.
        let mut seed: u64 = 7;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            usize::try_from(seed >> 33).unwrap_or(0) % 200
        };
        let edges: Vec<LayoutEdge> = (0..300).map(|_| edge(next(), next())).collect();
        let started = std::time::Instant::now();
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        let elapsed = started.elapsed();
        let limit = if cfg!(debug_assertions) { 30.0 } else { 2.0 };
        assert!(elapsed.as_secs_f64() < limit, "{elapsed:?}");
        assert_eq!(overlaps(&r.nodes), vec![]);
    }

    #[test]
    fn segment_rectangle_crossing() {
        let r = Rect::new(10.0, 10.0, 10.0, 10.0);
        let p = oa_geom::Point::new;
        assert!(super::crosses(p(0.0, 15.0), p(30.0, 15.0), r));
        assert!(!super::crosses(p(0.0, 0.0), p(30.0, 5.0), r));
        assert!(super::crosses(p(15.0, 0.0), p(15.0, 30.0), r));
        assert!(!super::crosses(p(0.0, 0.0), p(5.0, 30.0), r));
    }

    #[test]
    fn crossings_are_removed_where_possible() {
        // Two parents with crossed children in index order.
        let nodes = vec![node(60.0, 30.0); 4];
        let edges = vec![edge(0, 3), edge(1, 2)];
        let r = layered(&nodes, &edges, &LayeredOptions::default());
        assert_eq!(r.crossings, 0);
        // A bipartite K(2,2) cannot avoid one crossing... but here the
        // components are separate, so there are none at all.
        let k22 = vec![edge(0, 2), edge(0, 3), edge(1, 2), edge(1, 3)];
        assert_eq!(
            layered(&nodes, &k22, &LayeredOptions::default()).crossings,
            1
        );
    }

    #[test]
    fn isolated_nodes_form_a_grid_and_nothing_overlaps() {
        let nodes = vec![node(90.0, 70.0); 10];
        let r = layered(&nodes, &[], &LayeredOptions::default());
        assert_eq!(overlaps(&r.nodes), vec![]);
        let mut rows: Vec<f64> = r.nodes.iter().map(Rect::top).collect();
        rows.dedup();
        assert_eq!(rows.len(), 3, "ten nodes in rows of four");
    }

    #[test]
    fn empty_and_invalid_input() {
        let r = layered(&[], &[edge(0, 1)], &LayeredOptions::default());
        assert_eq!(r.nodes, vec![]);
        let r = layered(
            &[node(10.0, 10.0)],
            &[edge(0, 0), edge(0, 7)],
            &LayeredOptions::default(),
        );
        assert_eq!(r.nodes.len(), 1);
        assert_eq!(r.bends.len(), 2);
    }

    proptest! {
        /// FR-MCP-065: whatever the graph, no two nodes overlap and every
        /// size is kept.
        #[test]
        fn fr_mcp_065_layouts_never_overlap(
            sizes in proptest::collection::vec((20.0f64..200.0, 20.0f64..150.0), 1..25),
            raw_edges in proptest::collection::vec((0usize..25, 0usize..25, any::<bool>()), 0..40),
            direction in 0usize..4,
        ) {
            let nodes: Vec<LayoutNode> = sizes.iter().map(|&(w, h)| node(w, h)).collect();
            let n = nodes.len();
            let edges: Vec<LayoutEdge> = raw_edges
                .iter()
                .map(|&(a, b, flexible)| LayoutEdge {
                    upper: a % n,
                    lower: b % n,
                    rank: if flexible { EdgeRank::Flexible } else { EdgeRank::Layered },
                })
                .collect();
            let options = LayeredOptions {
                direction: [LayoutDirection::Up, LayoutDirection::Down, LayoutDirection::Left, LayoutDirection::Right][direction],
                ..LayeredOptions::default()
            };
            let r = layered(&nodes, &edges, &options);
            prop_assert!(overlaps(&r.nodes).is_empty(), "{:?}", r.nodes);
            for (rect, node) in r.nodes.iter().zip(&nodes) {
                prop_assert!((rect.width() - node.width).abs() < 1e-9);
                prop_assert!((rect.height() - node.height).abs() < 1e-9);
                prop_assert!(rect.left() >= 40.0 - 1e-9 && rect.top() >= 40.0 - 1e-9);
            }
        }
    }
}
