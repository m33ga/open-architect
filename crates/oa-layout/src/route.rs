//! Connector routing for every line style.

use oa_geom::{Outline, Path, Point, Rect};

use crate::LineStyle;

/// Corner radius of [`LineStyle::OrthogonalRounded`] (FR-VIS-232, provisional).
pub const ROUNDED_RADIUS: f64 = 10.0;

/// Minimum overlap of two elements on one axis for a straight orthogonal
/// connector.
const MIN_OVERLAP: f64 = 10.0;

/// Distance of a tree bus from the target edge.
const TREE_BUS_OFFSET: f64 = 20.0;

/// Size of the loop drawn for a connector from an element to itself.
const SELF_LOOP_REACH: f64 = 25.0;

/// The input of [`route`].
#[derive(Debug, Clone)]
pub struct RouteRequest<'a> {
    /// Outline of the source element.
    pub source: &'a Outline,
    /// Outline of the target element.
    pub target: &'a Outline,
    /// Routing style.
    pub style: LineStyle,
    /// User line points (Custom Line and orthogonal styles; a tree or
    /// lateral bus position for the tree styles).
    pub waypoints: &'a [Point],
    /// Perpendicular offset used to spread several connectors between the
    /// same two elements (FR-VIS-273).
    pub offset: f64,
    /// `true` when source and target are the same element.
    pub self_loop: bool,
    /// Point inside or on the source outline the line starts from instead
    /// of the centre (a stored attach point); used by the Direct, Custom
    /// Line and Bezier styles.
    pub source_anchor: Option<Point>,
    /// Point inside or on the target outline the line ends at instead of
    /// the centre.
    pub target_anchor: Option<Point>,
}

impl<'a> RouteRequest<'a> {
    /// A request without waypoints or offset.
    pub fn new(source: &'a Outline, target: &'a Outline, style: LineStyle) -> Self {
        Self {
            source,
            target,
            style,
            waypoints: &[],
            offset: 0.0,
            self_loop: false,
            source_anchor: None,
            target_anchor: None,
        }
    }

    /// The point the line leaves the source from.
    fn source_point(&self) -> Point {
        self.source_anchor.unwrap_or_else(|| self.source.center())
    }

    /// The point the line enters the target toward.
    fn target_point(&self) -> Point {
        self.target_anchor.unwrap_or_else(|| self.target.center())
    }
}

/// A routed connector.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// The polyline vertices from the source attach point to the target
    /// attach point. For a Bezier route these are the start and end points.
    pub points: Vec<Point>,
    /// The geometry to stroke.
    pub path: Path,
    /// Unit vector of the line direction arriving at the source end, pointing
    /// into the source element.
    pub source_direction: Point,
    /// Unit vector of the line direction arriving at the target end, pointing
    /// into the target element.
    pub target_direction: Point,
    /// `true` for a loop from an element to itself (FR-VIS-241).
    pub self_loop: bool,
}

impl Route {
    pub(crate) fn polyline(points: Vec<Point>) -> Self {
        let mut path = Path::new();
        path.polyline(&points);
        Self::with_path(points, path)
    }

    fn with_path(points: Vec<Point>, path: Path) -> Self {
        let n = points.len();
        let (source_direction, target_direction) = if n >= 2 {
            (
                (points[0] - points[1]).normalize(),
                (points[n - 1] - points[n - 2]).normalize(),
            )
        } else {
            (Point::new(-1.0, 0.0), Point::new(1.0, 0.0))
        };
        Self {
            points,
            path,
            source_direction,
            target_direction,
            self_loop: false,
        }
    }

    /// The source attach point.
    pub fn start(&self) -> Point {
        self.points.first().copied().unwrap_or_default()
    }

    /// The target attach point.
    pub fn end(&self) -> Point {
        self.points.last().copied().unwrap_or_default()
    }

    /// The anchor of the middle labels and the direction of the line there
    /// (FR-VIS-256): the centre of the middle segment for an odd number of
    /// segments, the shared vertex for an even number. Curved routes use the
    /// curve mid-point.
    pub fn middle(&self) -> (Point, Point) {
        let pts = &self.points;
        if pts.len() < 2 {
            return (self.start(), Point::new(1.0, 0.0));
        }
        let curved = self
            .path
            .elements()
            .iter()
            .any(|el| matches!(el, oa_geom::PathEl::CubicTo(..)))
            && pts.len() == 2;
        if curved {
            return self.at_fraction(0.5);
        }
        let segments = pts.len() - 1;
        if segments % 2 == 1 {
            let i = segments / 2;
            (
                pts[i].midpoint(pts[i + 1]),
                (pts[i + 1] - pts[i]).normalize(),
            )
        } else {
            let i = segments / 2;
            (pts[i], (pts[i + 1] - pts[i - 1]).normalize())
        }
    }

    /// The point at `fraction` of the drawn length and the unit tangent
    /// there.
    pub fn at_fraction(&self, fraction: f64) -> (Point, Point) {
        let flat: Vec<Point> = self
            .path
            .flatten(0.1)
            .into_iter()
            .flat_map(|(pts, _)| pts)
            .collect();
        let total: f64 = flat.windows(2).map(|w| w[0].distance_to(w[1])).sum();
        let mut remaining = total * fraction.clamp(0.0, 1.0);
        for w in flat.windows(2) {
            let len = w[0].distance_to(w[1]);
            if remaining <= len && len > 0.0 {
                return (w[0].lerp(w[1], remaining / len), (w[1] - w[0]).normalize());
            }
            remaining -= len;
        }
        (self.end(), -self.target_direction)
    }

    /// Total drawn length.
    pub fn length(&self) -> f64 {
        self.path
            .flatten(0.1)
            .iter()
            .flat_map(|(pts, _)| pts.windows(2).map(|w| w[0].distance_to(w[1])))
            .sum()
    }
}

/// Routes a connector.
pub fn route(req: &RouteRequest<'_>) -> Route {
    if req.self_loop {
        // A stored loop follows its bend points, and its labels sit at its
        // ends like those of any other line; otherwise the default loop out
        // of the right-hand side.
        if req.waypoints.is_empty() {
            return self_loop(req.source.bounds());
        }
        return custom_line(req);
    }
    match req.style {
        LineStyle::Direct => direct(req),
        LineStyle::CustomLine => custom_line(req),
        LineStyle::AutoRouting => auto_routing(req.source, req.target),
        LineStyle::OrthogonalSquare => orthogonal(req),
        LineStyle::OrthogonalRounded => {
            let square = orthogonal(req);
            let path = rounded_path(&square.points, ROUNDED_RADIUS);
            Route::with_path(square.points, path)
        }
        LineStyle::TreeVertical => tree(req, true),
        LineStyle::TreeHorizontal => tree(req, false),
        // A stored lateral line keeps its stored bend point.
        LineStyle::LateralVertical | LineStyle::LateralHorizontal if !req.waypoints.is_empty() => {
            orthogonal(req)
        }
        LineStyle::LateralVertical => lateral(req, true),
        LineStyle::LateralHorizontal => lateral(req, false),
        LineStyle::Bezier => bezier(req),
    }
}

fn direct(req: &RouteRequest<'_>) -> Route {
    let (sc, tc) = (req.source_point(), req.target_point());
    let normal = (tc - sc).normalize().perp() * req.offset;
    let (sc, tc) = (sc + normal, tc + normal);
    let start = req.source.boundary_toward(sc, tc);
    let end = req.target.boundary_toward(tc, sc);
    Route::polyline(vec![start, end])
}

fn custom_line(req: &RouteRequest<'_>) -> Route {
    let (Some(first), Some(last)) = (req.waypoints.first(), req.waypoints.last()) else {
        return direct(req);
    };
    let start = req.source.boundary_toward(req.source_point(), *first);
    let end = req.target.boundary_toward(req.target_point(), *last);
    let mut points = vec![start];
    points.extend_from_slice(req.waypoints);
    points.push(end);
    Route::polyline(points)
}

/// Overlap interval of `[a0, a1]` and `[b0, b1]`, when long enough.
fn overlap(a0: f64, a1: f64, b0: f64, b1: f64) -> Option<(f64, f64)> {
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    (hi - lo >= MIN_OVERLAP).then_some((lo, hi))
}

/// FR-VIS-222, FR-VIS-223: straight when the elements overlap on one axis,
/// one bend (L) when they do not overlap on either axis.
fn auto_routing(source: &Outline, target: &Outline) -> Route {
    let (s, t) = (source.bounds(), target.bounds());
    let (sc, tc) = (s.center(), t.center());
    if let Some((lo, hi)) = overlap(s.left(), s.right(), t.left(), t.right()) {
        let x = f64::midpoint(lo, hi);
        return clipped_axis_route(
            source,
            target,
            Point::new(x, sc.y),
            Point::new(x, tc.y),
            &[],
        );
    }
    if let Some((lo, hi)) = overlap(s.top(), s.bottom(), t.top(), t.bottom()) {
        let y = f64::midpoint(lo, hi);
        return clipped_axis_route(
            source,
            target,
            Point::new(sc.x, y),
            Point::new(tc.x, y),
            &[],
        );
    }
    if s.intersects(&t) {
        return Route::polyline(vec![sc, tc]);
    }
    // L shape: horizontal out of the source, vertical into the target.
    let corner = Point::new(tc.x, sc.y);
    clipped_axis_route(source, target, sc, tc, &[corner])
}

/// Builds `[start, bends..., end]` where `start` and `end` are the points
/// where the first and last segments cross the outlines, starting from the
/// given interior points.
fn clipped_axis_route(
    source: &Outline,
    target: &Outline,
    from: Point,
    to: Point,
    bends: &[Point],
) -> Route {
    let first_toward = bends.first().copied().unwrap_or(to);
    let last_from = bends.last().copied().unwrap_or(from);
    let start = source.boundary_toward(from, first_toward);
    let end = target.boundary_toward(to, last_from);
    let mut points = vec![start];
    points.extend_from_slice(bends);
    points.push(end);
    dedup(&mut points);
    Route::polyline(points)
}

fn dedup(points: &mut Vec<Point>) {
    points.dedup_by(|a, b| a.distance_to(*b) < 1e-9);
    // Drop collinear middle vertices.
    let mut i = 1;
    while i + 1 < points.len() {
        let (a, b, c) = (points[i - 1], points[i], points[i + 1]);
        if (b - a).cross(c - b).abs() < 1e-9 && (b - a).dot(c - b) >= 0.0 {
            let _ = points.remove(i);
        } else {
            i += 1;
        }
    }
}

/// FR-VIS-231: orthogonal route through the user line points.
fn orthogonal(req: &RouteRequest<'_>) -> Route {
    if req.waypoints.is_empty() {
        return auto_routing(req.source, req.target);
    }
    let (s, t) = (req.source.bounds(), req.target.bounds());
    let mut bends: Vec<Point> = Vec::new();
    let first = req.waypoints[0];
    // Leave the source along the axis on which the first point is outside it.
    let mut from = if first.x >= s.left() && first.x <= s.right() {
        Point::new(first.x, s.center().y)
    } else {
        Point::new(s.center().x, first.y.clamp(s.top(), s.bottom()))
    };
    let mut prev = from;
    for &p in req.waypoints {
        if (p.x - prev.x).abs() > 1e-9 && (p.y - prev.y).abs() > 1e-9 {
            // Insert a corner, continuing the previous direction first.
            let corner = if bends.is_empty() {
                if (from.x - p.x).abs() < 1e-9 {
                    Point::new(p.x, prev.y)
                } else {
                    Point::new(prev.x, p.y)
                }
            } else {
                Point::new(p.x, prev.y)
            };
            bends.push(corner);
        }
        bends.push(p);
        prev = p;
    }
    let last = prev;
    let to = if last.x >= t.left() && last.x <= t.right() {
        Point::new(last.x, t.center().y)
    } else if last.y >= t.top() && last.y <= t.bottom() {
        Point::new(t.center().x, last.y)
    } else {
        bends.push(Point::new(t.center().x, last.y));
        t.center()
    };
    if bends.is_empty() {
        from = s.center();
    }
    clipped_axis_route(req.source, req.target, from, to, &bends)
}

/// FR-VIS-227: tree style through a shared bus near the target.
fn tree(req: &RouteRequest<'_>, vertical: bool) -> Route {
    let (s, t) = (req.source.bounds(), req.target.bounds());
    let (sc, tc) = (s.center(), t.center());
    let (axis_s, axis_t) = if vertical { (sc.y, tc.y) } else { (sc.x, tc.x) };
    let target_below = axis_t > axis_s;
    let (s_edge, t_edge) = facing_edges(s, t, vertical, target_below);
    let bus = req.waypoints.first().map_or_else(
        || {
            let gap = (t_edge - s_edge).abs();
            let towards = if target_below { -1.0 } else { 1.0 };
            if gap > 2.0 * TREE_BUS_OFFSET {
                t_edge + towards * TREE_BUS_OFFSET
            } else {
                f64::midpoint(s_edge, t_edge)
            }
        },
        |p| if vertical { p.y } else { p.x },
    );
    let pts = if vertical {
        vec![
            Point::new(sc.x, s_edge),
            Point::new(sc.x, bus),
            Point::new(tc.x, bus),
            Point::new(tc.x, t_edge),
        ]
    } else {
        vec![
            Point::new(s_edge, sc.y),
            Point::new(bus, sc.y),
            Point::new(bus, tc.y),
            Point::new(t_edge, tc.y),
        ]
    };
    let mut pts = pts;
    dedup(&mut pts);
    Route::polyline(pts)
}

/// The coordinates of the source and target edges facing each other along
/// the main axis.
fn facing_edges(s: Rect, t: Rect, vertical: bool, target_after: bool) -> (f64, f64) {
    match (vertical, target_after) {
        (true, true) => (s.bottom(), t.top()),
        (true, false) => (s.top(), t.bottom()),
        (false, true) => (s.right(), t.left()),
        (false, false) => (s.left(), t.right()),
    }
}

/// FR-VIS-230: one bend, ends at edge mid-points.
fn lateral(req: &RouteRequest<'_>, vertical_first: bool) -> Route {
    let (s, t) = (req.source.bounds(), req.target.bounds());
    let (sc, tc) = (s.center(), t.center());
    let pts = if vertical_first {
        let down = tc.y > sc.y;
        let right = tc.x > sc.x;
        vec![
            Point::new(sc.x, if down { s.bottom() } else { s.top() }),
            Point::new(sc.x, tc.y),
            Point::new(if right { t.left() } else { t.right() }, tc.y),
        ]
    } else {
        let right = tc.x > sc.x;
        let down = tc.y > sc.y;
        vec![
            Point::new(if right { s.right() } else { s.left() }, sc.y),
            Point::new(tc.x, sc.y),
            Point::new(tc.x, if down { t.top() } else { t.bottom() }),
        ]
    };
    // When the bend would fall inside an element the single bend is not
    // possible; fall back to a straight orthogonal route.
    if s.inflate(-0.5).contains(pts[1]) || t.inflate(-0.5).contains(pts[1]) {
        return auto_routing(req.source, req.target);
    }
    let mut pts = pts;
    dedup(&mut pts);
    Route::polyline(pts)
}

/// FR-VIS-226: a cubic curve leaving and entering along the dominant axis.
fn bezier(req: &RouteRequest<'_>) -> Route {
    let (sc, tc) = (req.source_point(), req.target_point());
    let start = req.source.boundary_toward(sc, tc);
    let end = req.target.boundary_toward(tc, sc);
    let d = end - start;
    let (c1, c2) = if d.x.abs() >= d.y.abs() {
        (
            Point::new(start.x + d.x / 2.0, start.y),
            Point::new(end.x - d.x / 2.0, end.y),
        )
    } else {
        (
            Point::new(start.x, start.y + d.y / 2.0),
            Point::new(end.x, end.y - d.y / 2.0),
        )
    };
    let mut path = Path::new();
    path.move_to(start).cubic_to(c1, c2, end);
    let mut r = Route::with_path(vec![start, end], path);
    r.source_direction = (start - c1).normalize();
    r.target_direction = (end - c2).normalize();
    if r.source_direction == Point::ORIGIN {
        r.source_direction = (start - end).normalize();
    }
    if r.target_direction == Point::ORIGIN {
        r.target_direction = (end - start).normalize();
    }
    r
}

/// FR-VIS-241: a loop out of the right-hand side of the element.
fn self_loop(b: Rect) -> Route {
    let x0 = b.right();
    let x1 = x0 + SELF_LOOP_REACH;
    let y0 = b.top() + b.height() * 0.2;
    let y1 = b.top() + b.height() * 0.8;
    let mut r = Route::polyline(vec![
        Point::new(x0, y0),
        Point::new(x1, y0),
        Point::new(x1, y1),
        Point::new(x0, y1),
    ]);
    r.self_loop = true;
    r
}

/// A polyline path with every corner replaced by a circular arc of
/// `radius`, reduced when a segment is shorter than twice the radius
/// (FR-VIS-232).
#[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
fn rounded_path(points: &[Point], radius: f64) -> Path {
    let mut path = Path::new();
    let Some(first) = points.first() else {
        return path;
    };
    path.move_to(*first);
    for i in 1..points.len() {
        let p = points[i];
        if i + 1 == points.len() {
            path.line_to(p);
            break;
        }
        let (a, c) = (points[i - 1], points[i + 1]);
        let r = radius
            .min(a.distance_to(p) / 2.0)
            .min(p.distance_to(c) / 2.0);
        let d_in = (p - a).normalize();
        let d_out = (c - p).normalize();
        let entry = p - d_in * r;
        let exit = p + d_out * r;
        path.line_to(entry);
        // Quarter circle approximation for a right-angle bend.
        let k = r * 0.552_284_749_830_793_4;
        path.cubic_to(entry + d_in * k, exit - d_out * k, exit);
    }
    path
}

#[cfg(test)]
mod tests {
    use oa_geom::{Outline, Point, Rect};
    use proptest::prelude::*;

    use super::{RouteRequest, route};
    use crate::LineStyle;

    fn rect(x: f64, y: f64) -> Outline {
        Outline::Rect(Rect::new(x, y, 90.0, 70.0))
    }

    fn is_orthogonal(points: &[Point]) -> bool {
        points
            .windows(2)
            .all(|w| (w[0].x - w[1].x).abs() < 1e-6 || (w[0].y - w[1].y).abs() < 1e-6)
    }

    #[test]
    fn fr_vis_221_direct_has_two_points_on_the_borders() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 0.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::Direct));
        assert_eq!(
            r.points,
            vec![Point::new(90.0, 35.0), Point::new(200.0, 35.0)]
        );
        assert_eq!(r.target_direction, Point::new(1.0, 0.0));
        assert_eq!(r.source_direction, Point::new(-1.0, 0.0));
    }

    /// FR-VIS-271: a stored attach point moves the line off the centres.
    #[test]
    fn fr_vis_271_direct_starts_at_stored_anchors() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 0.0));
        let mut req = RouteRequest::new(&a, &b, LineStyle::Direct);
        req.source_anchor = Some(Point::new(45.0, 20.0));
        req.target_anchor = Some(Point::new(245.0, 20.0));
        let r = route(&req);
        assert_eq!(
            r.points,
            vec![Point::new(90.0, 20.0), Point::new(200.0, 20.0)]
        );
        // An anchor already on the border is the attach point itself.
        req.source_anchor = Some(Point::new(90.0, 60.0));
        req.target_anchor = Some(Point::new(200.0, 60.0));
        assert_eq!(route(&req).start(), Point::new(90.0, 60.0));
        assert_eq!(route(&req).end(), Point::new(200.0, 60.0));
    }

    /// FR-VIS-230: a stored lateral line bends at its stored point.
    #[test]
    fn fr_vis_230_stored_lateral_keeps_its_bend() {
        let (a, b) = (rect(200.0, 200.0), rect(0.0, 0.0));
        let corner = [Point::new(45.0, 235.0)];
        let mut req = RouteRequest::new(&a, &b, LineStyle::LateralVertical);
        req.waypoints = &corner;
        let r = route(&req);
        assert!(r.points.contains(&corner[0]), "{:?}", r.points);
        assert!(is_orthogonal(&r.points));
        assert_eq!(r.start(), Point::new(200.0, 235.0));
        assert_eq!(r.end(), Point::new(45.0, 70.0));
    }

    #[test]
    fn stored_self_loop_follows_its_bend_points() {
        let a = rect(0.0, 0.0);
        let pts = [Point::new(20.0, -20.0), Point::new(60.0, -20.0)];
        let mut req = RouteRequest::new(&a, &a, LineStyle::CustomLine);
        req.self_loop = true;
        req.waypoints = &pts;
        let r = route(&req);
        assert_eq!(r.points.len(), 4);
        assert_eq!(r.points[1], pts[0]);
        assert_eq!(r.points[2], pts[1]);
        assert!((r.start().y - 0.0).abs() < 1e-9 && (r.end().y - 0.0).abs() < 1e-9);
        assert!(!r.self_loop, "stored loops label their ends normally");
    }

    #[test]
    fn fr_vis_268_direct_ends_on_ellipse() {
        let source = rect(0.0, 0.0);
        let target = Outline::Ellipse(Rect::new(200.0, 100.0, 90.0, 50.0));
        let routed = route(&RouteRequest::new(&source, &target, LineStyle::Direct));
        let center = Point::new(245.0, 125.0);
        let end = routed.end();
        let v = ((end.x - center.x) / 45.0).powi(2) + ((end.y - center.y) / 25.0).powi(2);
        assert!((v - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fr_vis_223_auto_routing_uses_one_bend_without_overlap() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 200.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::AutoRouting));
        assert_eq!(r.points.len(), 3);
        assert!(is_orthogonal(&r.points));
        assert_eq!(r.points[0], Point::new(90.0, 35.0));
        assert_eq!(r.points[2], Point::new(245.0, 200.0));
    }

    #[test]
    fn auto_routing_is_straight_with_overlap() {
        let (a, b) = (rect(0.0, 0.0), rect(40.0, 200.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::AutoRouting));
        assert_eq!(
            r.points,
            vec![Point::new(65.0, 70.0), Point::new(65.0, 200.0)]
        );
    }

    #[test]
    fn fr_vis_224_custom_line_passes_through_points() {
        let (a, b) = (rect(0.0, 0.0), rect(300.0, 0.0));
        let wps = [Point::new(150.0, -50.0), Point::new(250.0, -50.0)];
        let mut req = RouteRequest::new(&a, &b, LineStyle::CustomLine);
        req.waypoints = &wps;
        let r = route(&req);
        assert_eq!(r.points.len(), 4);
        assert_eq!(&r.points[1..3], &wps);
    }

    #[test]
    fn fr_vis_227_tree_vertical_shares_bus_level_for_same_target() {
        let parent = rect(100.0, 0.0);
        let (c1, c2) = (rect(0.0, 200.0), rect(250.0, 230.0));
        let r1 = route(&RouteRequest::new(&c1, &parent, LineStyle::TreeVertical));
        let r2 = route(&RouteRequest::new(&c2, &parent, LineStyle::TreeVertical));
        assert_eq!(r1.points.len(), 4);
        assert!(is_orthogonal(&r1.points));
        // FR-VIS-229: the bus and the end point are shared.
        assert!((r1.points[2].y - r2.points[2].y).abs() < 1e-9);
        assert_eq!(r1.end(), r2.end());
        assert_eq!(r1.end(), Point::new(145.0, 70.0));
    }

    #[test]
    fn fr_vis_230_lateral_has_one_bend() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 200.0));
        for style in [LineStyle::LateralVertical, LineStyle::LateralHorizontal] {
            let r = route(&RouteRequest::new(&a, &b, style));
            assert_eq!(r.points.len(), 3, "{style:?}");
            assert!(is_orthogonal(&r.points));
        }
    }

    #[test]
    fn fr_vis_231_orthogonal_square_forces_axis_segments() {
        let (a, b) = (rect(0.0, 0.0), rect(300.0, 150.0));
        let wps = [Point::new(180.0, 60.0)];
        let mut req = RouteRequest::new(&a, &b, LineStyle::OrthogonalSquare);
        req.waypoints = &wps;
        let r = route(&req);
        assert!(is_orthogonal(&r.points), "{:?}", r.points);
    }

    #[test]
    fn fr_vis_232_rounded_route_is_curved() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 200.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::OrthogonalRounded));
        assert!(
            r.path
                .elements()
                .iter()
                .any(|e| matches!(e, oa_geom::PathEl::CubicTo(..)))
        );
    }

    #[test]
    fn fr_vis_226_bezier_is_one_cubic() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 120.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::Bezier));
        assert_eq!(r.path.elements().len(), 2);
        let (mid, _) = r.middle();
        assert!(mid.x > 90.0 && mid.x < 200.0);
    }

    #[test]
    fn fr_vis_241_self_loop_has_three_segments() {
        let a = rect(0.0, 0.0);
        let mut req = RouteRequest::new(&a, &a, LineStyle::Direct);
        req.self_loop = true;
        let r = route(&req);
        assert_eq!(r.points.len(), 4);
        assert!(r.points.iter().all(|p| p.x >= 90.0));
    }

    #[test]
    fn fr_vis_256_middle_of_odd_and_even_segment_counts() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 200.0));
        // Two segments: the shared vertex.
        let r = route(&RouteRequest::new(&a, &b, LineStyle::AutoRouting));
        assert_eq!(r.middle().0, r.points[1]);
        // One segment: its centre.
        let d = route(&RouteRequest::new(&a, &b, LineStyle::Direct));
        assert_eq!(d.middle().0, d.points[0].midpoint(d.points[1]));
    }

    #[test]
    fn fr_vis_273_offset_spreads_parallel_connectors() {
        let (a, b) = (rect(0.0, 0.0), rect(200.0, 0.0));
        let mut req = RouteRequest::new(&a, &b, LineStyle::Direct);
        req.offset = 10.0;
        let r = route(&req);
        assert!((r.start().y - 45.0).abs() < 1e-9);
    }

    proptest! {
        /// FR-VIS-268: every routed end lies on its outline (rectangles).
        #[test]
        fn ends_lie_on_outlines(
            ax in -300.0f64..300.0, ay in -300.0f64..300.0,
            bx in -300.0f64..300.0, by in -300.0f64..300.0,
            style_index in 0usize..10,
        ) {
            let a = Rect::new(ax, ay, 90.0, 70.0);
            let b = Rect::new(bx, by, 90.0, 70.0);
            prop_assume!(!a.inflate(5.0).intersects(&b));
            let (oa, ob) = (Outline::Rect(a), Outline::Rect(b));
            let style = LineStyle::ALL[style_index];
            let r = route(&RouteRequest::new(&oa, &ob, style));
            let on_border = |rect: Rect, p: Point| {
                rect.inflate(0.01).contains(p) && !rect.inflate(-0.01).contains(p)
            };
            prop_assert!(on_border(a, r.start()), "{style:?} start {:?}", r.start());
            prop_assert!(on_border(b, r.end()), "{style:?} end {:?}", r.end());
            prop_assert!(r.points.len() >= 2);
        }
    }
}
