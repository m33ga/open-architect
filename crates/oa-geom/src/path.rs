//! Vector paths made of lines, quadratic and cubic curves.
//!
//! Elliptical arcs are converted to cubic curves when they are added, so
//! every back end only has to understand four segment kinds. The conversion
//! uses at most 90 degrees per cubic, which keeps the radial error below
//! 0.03 percent of the radius.

use serde::{Deserialize, Serialize};

use crate::{Affine, Point, Rect};

/// One element of a [`Path`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PathEl {
    /// Starts a new sub-path at the point.
    #[serde(rename = "M")]
    MoveTo(Point),
    /// A straight line to the point.
    #[serde(rename = "L")]
    LineTo(Point),
    /// A quadratic curve with one control point.
    #[serde(rename = "Q")]
    QuadTo(Point, Point),
    /// A cubic curve with two control points.
    #[serde(rename = "C")]
    CubicTo(Point, Point, Point),
    /// Closes the current sub-path with a line back to its start.
    #[serde(rename = "Z")]
    Close,
}

/// A sequence of sub-paths.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(transparent)]
#[must_use]
pub struct Path {
    elements: Vec<PathEl>,
}

/// Magic constant for a quarter circle drawn with one cubic.
const KAPPA_QUARTER: f64 = 0.552_284_749_830_793_4;

impl Path {
    /// An empty path.
    pub const fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }

    /// The path elements in order.
    pub fn elements(&self) -> &[PathEl] {
        &self.elements
    }

    /// Returns `true` when the path has no elements.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// The current point, if any.
    pub fn current_point(&self) -> Option<Point> {
        let mut start = None;
        let mut current = None;
        for el in &self.elements {
            match *el {
                PathEl::MoveTo(p) => {
                    start = Some(p);
                    current = Some(p);
                }
                PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CubicTo(_, _, p) => {
                    current = Some(p);
                }
                PathEl::Close => current = start,
            }
        }
        current
    }

    /// Starts a new sub-path.
    pub fn move_to(&mut self, p: Point) -> &mut Self {
        self.elements.push(PathEl::MoveTo(p));
        self
    }

    /// Adds a line. Starts a sub-path at `p` when there is no current point.
    pub fn line_to(&mut self, p: Point) -> &mut Self {
        if self.current_point().is_none() {
            return self.move_to(p);
        }
        self.elements.push(PathEl::LineTo(p));
        self
    }

    /// Adds a quadratic curve.
    pub fn quad_to(&mut self, c: Point, p: Point) -> &mut Self {
        self.elements.push(PathEl::QuadTo(c, p));
        self
    }

    /// Adds a cubic curve.
    pub fn cubic_to(&mut self, c1: Point, c2: Point, p: Point) -> &mut Self {
        self.elements.push(PathEl::CubicTo(c1, c2, p));
        self
    }

    /// Closes the current sub-path.
    pub fn close(&mut self) -> &mut Self {
        self.elements.push(PathEl::Close);
        self
    }

    /// Adds an elliptical arc around `center` with radii `rx`, `ry`, from
    /// `start` sweeping by `sweep` radians (positive is clockwise on screen).
    /// The arc is connected to the current point with a line, or starts a
    /// sub-path when there is none.
    pub fn arc(&mut self, center: Point, rx: f64, ry: f64, start: f64, sweep: f64) -> &mut Self {
        let at = |angle: f64| Point::new(center.x + rx * angle.cos(), center.y + ry * angle.sin());
        let first = at(start);
        if self.current_point().is_some() {
            self.line_to(first);
        } else {
            self.move_to(first);
        }
        if sweep.abs() < 1e-12 {
            return self;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "segment count is a small positive number"
        )]
        let segments = (sweep.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0) as usize;
        #[expect(clippy::cast_precision_loss, reason = "segment count is small")]
        let step = sweep / segments as f64;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let mut a0 = start;
        for _ in 0..segments {
            let a1 = a0 + step;
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();
            let p0 = Point::new(center.x + rx * c0, center.y + ry * s0);
            let p1 = Point::new(center.x + rx * c1, center.y + ry * s1);
            let ctrl1 = Point::new(p0.x - k * rx * s0, p0.y + k * ry * c0);
            let ctrl2 = Point::new(p1.x + k * rx * s1, p1.y - k * ry * c1);
            self.cubic_to(ctrl1, ctrl2, p1);
            a0 = a1;
        }
        self
    }

    /// Adds a closed rectangle sub-path, clockwise from the top left.
    #[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
    pub fn rect(&mut self, r: Rect) -> &mut Self {
        let [a, b, c, d] = r.corners();
        self.move_to(a).line_to(b).line_to(c).line_to(d).close()
    }

    /// Adds a closed rounded rectangle sub-path. The radius is clamped to
    /// half the shorter side.
    #[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
    pub fn rounded_rect(&mut self, r: Rect, radius: f64) -> &mut Self {
        let radius = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
        if radius <= 0.0 {
            return self.rect(r);
        }
        let k = radius * (1.0 - KAPPA_QUARTER);
        let (l, t, rt, b) = (r.left(), r.top(), r.right(), r.bottom());
        self.move_to(Point::new(l + radius, t))
            .line_to(Point::new(rt - radius, t))
            .cubic_to(
                Point::new(rt - k, t),
                Point::new(rt, t + k),
                Point::new(rt, t + radius),
            )
            .line_to(Point::new(rt, b - radius))
            .cubic_to(
                Point::new(rt, b - k),
                Point::new(rt - k, b),
                Point::new(rt - radius, b),
            )
            .line_to(Point::new(l + radius, b))
            .cubic_to(
                Point::new(l + k, b),
                Point::new(l, b - k),
                Point::new(l, b - radius),
            )
            .line_to(Point::new(l, t + radius))
            .cubic_to(
                Point::new(l, t + k),
                Point::new(l + k, t),
                Point::new(l + radius, t),
            )
            .close()
    }

    /// Adds a closed ellipse inscribed in `r`, starting at the right-most
    /// point and running clockwise on screen.
    pub fn ellipse(&mut self, r: Rect) -> &mut Self {
        let c = r.center();
        let (rx, ry) = (r.width() / 2.0, r.height() / 2.0);
        let (kx, ky) = (rx * KAPPA_QUARTER, ry * KAPPA_QUARTER);
        self.move_to(Point::new(c.x + rx, c.y))
            .cubic_to(
                Point::new(c.x + rx, c.y + ky),
                Point::new(c.x + kx, c.y + ry),
                Point::new(c.x, c.y + ry),
            )
            .cubic_to(
                Point::new(c.x - kx, c.y + ry),
                Point::new(c.x - rx, c.y + ky),
                Point::new(c.x - rx, c.y),
            )
            .cubic_to(
                Point::new(c.x - rx, c.y - ky),
                Point::new(c.x - kx, c.y - ry),
                Point::new(c.x, c.y - ry),
            )
            .cubic_to(
                Point::new(c.x + kx, c.y - ry),
                Point::new(c.x + rx, c.y - ky),
                Point::new(c.x + rx, c.y),
            )
            .close()
    }

    /// Adds a closed polygon through the points.
    pub fn polygon(&mut self, points: &[Point]) -> &mut Self {
        self.polyline(points);
        if points.len() > 1 {
            self.close();
        }
        self
    }

    /// Adds an open polyline through the points as a new sub-path.
    pub fn polyline(&mut self, points: &[Point]) -> &mut Self {
        if let Some((first, rest)) = points.split_first() {
            self.move_to(*first);
            for p in rest {
                self.elements.push(PathEl::LineTo(*p));
            }
        }
        self
    }

    /// Appends every element of `other`.
    pub fn extend(&mut self, other: &Self) -> &mut Self {
        self.elements.extend_from_slice(&other.elements);
        self
    }

    /// A copy of the path with every point transformed.
    pub fn transform(&self, t: Affine) -> Self {
        let map = |p: Point| t.apply(p);
        Self {
            elements: self
                .elements
                .iter()
                .map(|el| match *el {
                    PathEl::MoveTo(p) => PathEl::MoveTo(map(p)),
                    PathEl::LineTo(p) => PathEl::LineTo(map(p)),
                    PathEl::QuadTo(c, p) => PathEl::QuadTo(map(c), map(p)),
                    PathEl::CubicTo(c1, c2, p) => PathEl::CubicTo(map(c1), map(c2), map(p)),
                    PathEl::Close => PathEl::Close,
                })
                .collect(),
        }
    }

    /// The path approximated by polylines, one per sub-path, with the flag
    /// telling whether the sub-path is closed. `tolerance` bounds the
    /// distance between a curve and its approximation.
    pub fn flatten(&self, tolerance: f64) -> Vec<(Vec<Point>, bool)> {
        let tolerance = tolerance.max(1e-4);
        let mut out: Vec<(Vec<Point>, bool)> = Vec::new();
        let mut current: Vec<Point> = Vec::new();
        let flush = |current: &mut Vec<Point>, out: &mut Vec<(Vec<Point>, bool)>, closed| {
            if !current.is_empty() {
                out.push((std::mem::take(current), closed));
            }
        };
        for el in &self.elements {
            match *el {
                PathEl::MoveTo(p) => {
                    flush(&mut current, &mut out, false);
                    current.push(p);
                }
                PathEl::LineTo(p) => current.push(p),
                PathEl::QuadTo(c, p) => {
                    let p0 = current.last().copied().unwrap_or(c);
                    let c1 = p0.lerp(c, 2.0 / 3.0);
                    let c2 = p.lerp(c, 2.0 / 3.0);
                    flatten_cubic(p0, c1, c2, p, tolerance, &mut current);
                }
                PathEl::CubicTo(c1, c2, p) => {
                    let p0 = current.last().copied().unwrap_or(c1);
                    flatten_cubic(p0, c1, c2, p, tolerance, &mut current);
                }
                PathEl::Close => {
                    let start = current.first().copied();
                    flush(&mut current, &mut out, true);
                    if let Some(s) = start {
                        current.push(s);
                    }
                }
            }
        }
        if current.len() > 1 {
            flush(&mut current, &mut out, false);
        }
        out
    }

    /// The exact-to-tolerance bounding box of the path, or `None` when empty.
    pub fn bounds(&self) -> Option<Rect> {
        Rect::bounding(
            self.flatten(0.01)
                .into_iter()
                .flat_map(|(points, _)| points.into_iter()),
        )
    }
}

#[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
fn flatten_cubic(p0: Point, c1: Point, c2: Point, p3: Point, tol: f64, out: &mut Vec<Point>) {
    let polygon = p0.distance_to(c1) + c1.distance_to(c2) + c2.distance_to(p3);
    let chord = p0.distance_to(p3);
    let deviation = (polygon - chord).max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "bounded positive segment count"
    )]
    let n = ((deviation / tol).sqrt().ceil() as usize).clamp(1, 256);
    for i in 1..=n {
        #[expect(clippy::cast_precision_loss, reason = "n is at most 256")]
        let t = i as f64 / n as f64;
        let mt = 1.0 - t;
        let a = mt * mt * mt;
        let b = 3.0 * mt * mt * t;
        let c = 3.0 * mt * t * t;
        let d = t * t * t;
        out.push(Point::new(
            a * p0.x + b * c1.x + c * c2.x + d * p3.x,
            a * p0.y + b * c1.y + c * c2.y + d * p3.y,
        ));
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{Path, PathEl};
    use crate::{Affine, Point, Rect};

    #[test]
    fn builder_records_elements() {
        let mut p = Path::new();
        p.move_to(Point::new(0.0, 0.0))
            .line_to(Point::new(1.0, 0.0))
            .quad_to(Point::new(2.0, 0.0), Point::new(2.0, 1.0))
            .cubic_to(
                Point::new(2.0, 2.0),
                Point::new(1.0, 2.0),
                Point::new(0.0, 2.0),
            )
            .close();
        assert_eq!(p.elements().len(), 5);
        assert_eq!(p.current_point(), Some(Point::ORIGIN));
    }

    #[test]
    fn line_without_current_point_starts_a_subpath() {
        let mut p = Path::new();
        p.line_to(Point::new(3.0, 4.0));
        assert_eq!(p.elements(), &[PathEl::MoveTo(Point::new(3.0, 4.0))]);
    }

    #[test]
    fn ellipse_bounds_match_rect() {
        let r = Rect::new(10.0, 20.0, 90.0, 50.0);
        let b = Path::new().ellipse(r).bounds().unwrap();
        assert!((b.left() - 10.0).abs() < 0.01);
        assert!((b.right() - 100.0).abs() < 0.01);
        assert!((b.top() - 20.0).abs() < 0.01);
        assert!((b.bottom() - 70.0).abs() < 0.01);
    }

    #[test]
    fn rounded_rect_clamps_radius() {
        let r = Rect::new(0.0, 0.0, 10.0, 4.0);
        let b = Path::new().rounded_rect(r, 100.0).bounds().unwrap();
        assert!((b.width() - 10.0).abs() < 0.01);
        assert!((b.height() - 4.0).abs() < 0.01);
    }

    #[test]
    fn arc_quarter_circle_ends_at_expected_point() {
        let mut p = Path::new();
        p.arc(Point::ORIGIN, 10.0, 10.0, 0.0, std::f64::consts::FRAC_PI_2);
        let end = p.current_point().unwrap();
        assert!(end.distance_to(Point::new(0.0, 10.0)) < 1e-9);
        // Mid-point of the arc lies on the circle within tolerance.
        let pts = &p.flatten(0.001)[0].0;
        for q in pts {
            assert!((q.length() - 10.0).abs() < 0.01, "{q:?}");
        }
    }

    #[test]
    fn serde_uses_compact_tags() {
        let mut p = Path::new();
        p.move_to(Point::new(1.0, 2.0))
            .line_to(Point::new(3.0, 4.0))
            .close();
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, r#"[{"M":[1.0,2.0]},{"L":[3.0,4.0]},"Z"]"#);
        let back: Path = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }

    proptest! {
        #[test]
        fn transform_translates_bounds(
            x in -500.0f64..500.0, y in -500.0f64..500.0,
            w in 1.0f64..300.0, h in 1.0f64..300.0,
            dx in -50.0f64..50.0, dy in -50.0f64..50.0,
        ) {
            let mut p = Path::new();
            p.ellipse(Rect::new(x, y, w, h));
            let b0 = p.bounds().unwrap();
            let b1 = p.transform(Affine::translate(dx, dy)).bounds().unwrap();
            prop_assert!((b1.left() - b0.left() - dx).abs() < 1e-6);
            prop_assert!((b1.top() - b0.top() - dy).abs() < 1e-6);
        }

        #[test]
        fn flattened_rounded_rect_stays_inside_rect(
            w in 4.0f64..300.0, h in 4.0f64..300.0, r in 0.0f64..40.0,
        ) {
            let rect = Rect::new(0.0, 0.0, w, h);
            let mut p = Path::new();
            p.rounded_rect(rect, r);
            for (pts, closed) in p.flatten(0.05) {
                prop_assert!(closed);
                for q in pts {
                    prop_assert!(rect.inflate(1e-6).contains(q));
                }
            }
        }
    }
}
