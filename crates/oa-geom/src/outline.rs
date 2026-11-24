//! The visible outline of a shape, used to attach connector ends
//! (FR-VIS-268: rectangle edges, the ellipse curve, the diamond edge).

use serde::{Deserialize, Serialize};

use crate::intersect::{line_ellipse_params, sort_along};
use crate::{Path, Point, Rect, segment_intersection};

/// A closed outline that connectors attach to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outline {
    /// An axis aligned rectangle.
    Rect(Rect),
    /// A rectangle with circular corners of the given radius.
    RoundedRect {
        /// Bounds.
        rect: Rect,
        /// Corner radius.
        radius: f64,
    },
    /// The ellipse inscribed in the rectangle.
    Ellipse(Rect),
    /// A closed polygon.
    Polygon(Vec<Point>),
}

impl Outline {
    /// The bounding rectangle.
    pub fn bounds(&self) -> Rect {
        match self {
            Self::Rect(r) | Self::RoundedRect { rect: r, .. } | Self::Ellipse(r) => *r,
            Self::Polygon(points) => Rect::bounding(points.iter().copied()).unwrap_or_default(),
        }
    }

    /// The centre of the bounds.
    pub fn center(&self) -> Point {
        self.bounds().center()
    }

    /// The outline as a closed path.
    pub fn to_path(&self) -> Path {
        let mut p = Path::new();
        match self {
            Self::Rect(r) => p.rect(*r),
            Self::RoundedRect { rect, radius } => p.rounded_rect(*rect, *radius),
            Self::Ellipse(r) => p.ellipse(*r),
            Self::Polygon(points) => p.polygon(points),
        };
        p
    }

    /// Every point where the segment `a..b` crosses the outline, ordered by
    /// distance from `a`.
    pub fn intersect_segment(&self, a: Point, b: Point) -> Vec<Point> {
        let mut hits = match self {
            Self::Rect(r) => crate::segment_rect_intersection(a, b, *r),
            Self::Ellipse(r) => line_ellipse_params(a, b, *r)
                .into_iter()
                .filter(|t| (-1e-9..=1.0 + 1e-9).contains(t))
                .map(|t| a.lerp(b, t))
                .collect(),
            Self::RoundedRect { .. } | Self::Polygon(_) => {
                let mut hits = Vec::new();
                for (points, closed) in self.to_path().flatten(0.05) {
                    let closing = closed
                        .then(|| Some((*points.last()?, *points.first()?)))
                        .flatten();
                    let edges = points.windows(2).map(|w| (w[0], w[1])).chain(closing);
                    for (e1, e2) in edges {
                        if let Some(p) = segment_intersection(a, b, e1, e2) {
                            hits.push(p);
                        }
                    }
                }
                hits
            }
        };
        sort_along(a, &mut hits);
        hits.dedup_by(|p, q| p.distance_to(*q) < 1e-6);
        hits
    }

    /// The point where a line leaving `inside` towards `toward` crosses the
    /// outline. When `toward` lies inside the outline the ray is extended
    /// beyond it. Falls back to `inside` when the direction is undefined.
    pub fn boundary_toward(&self, inside: Point, toward: Point) -> Point {
        let dir = (toward - inside).normalize();
        if dir == Point::ORIGIN {
            return inside;
        }
        let b = self.bounds();
        let reach = b.width() + b.height() + inside.distance_to(b.center()) + 1.0;
        let far = inside + dir * reach;
        self.intersect_segment(inside, far)
            .last()
            .copied()
            .unwrap_or(inside)
    }

    /// Returns `true` when `p` lies inside or on the outline (within a
    /// small tolerance).
    #[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
    pub fn contains(&self, p: Point) -> bool {
        match self {
            Self::Rect(r) => r.inflate(1e-9).contains(p),
            Self::Ellipse(r) => {
                let c = r.center();
                let (rx, ry) = (r.width() / 2.0, r.height() / 2.0);
                if rx <= 0.0 || ry <= 0.0 {
                    return false;
                }
                let (dx, dy) = ((p.x - c.x) / rx, (p.y - c.y) / ry);
                dx * dx + dy * dy <= 1.0 + 1e-9
            }
            Self::RoundedRect { .. } | Self::Polygon(_) => {
                let polys = self.to_path().flatten(0.05);
                let mut inside = false;
                for (pts, _) in &polys {
                    let n = pts.len();
                    for i in 0..n {
                        let (a, b) = (pts[i], pts[(i + 1) % n]);
                        if distance_to_segment(p, a, b) < 1e-6 {
                            return true;
                        }
                        if (a.y > p.y) != (b.y > p.y) {
                            let x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
                            if p.x < x {
                                inside = !inside;
                            }
                        }
                    }
                }
                inside
            }
        }
    }
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let len2 = ab.dot(ab);
    if len2 < 1e-18 {
        return p.distance_to(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance_to(a + ab * t)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Outline;
    use crate::{Point, Rect};

    #[test]
    fn rect_boundary_toward_right() {
        let o = Outline::Rect(Rect::new(0.0, 0.0, 90.0, 70.0));
        let p = o.boundary_toward(Point::new(45.0, 35.0), Point::new(300.0, 35.0));
        assert_eq!(p, Point::new(90.0, 35.0));
    }

    #[test]
    fn ellipse_boundary_on_diagonal() {
        let o = Outline::Ellipse(Rect::new(-10.0, -10.0, 20.0, 20.0));
        let p = o.boundary_toward(Point::ORIGIN, Point::new(100.0, 100.0));
        assert!((p.length() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn polygon_closing_edge_is_hit() {
        // The left edge is the edge that closes the polygon.
        let o = Outline::Polygon(vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
        ]);
        let p = o.boundary_toward(Point::new(5.0, 5.0), Point::new(-100.0, 5.0));
        assert!(p.distance_to(Point::new(0.0, 5.0)) < 1e-9, "{p:?}");
    }

    #[test]
    fn diamond_boundary_hits_edge() {
        let o = Outline::Polygon(vec![
            Point::new(20.0, 0.0),
            Point::new(40.0, 20.0),
            Point::new(20.0, 40.0),
            Point::new(0.0, 20.0),
        ]);
        let p = o.boundary_toward(Point::new(20.0, 20.0), Point::new(100.0, 100.0));
        assert!(p.distance_to(Point::new(30.0, 30.0)) < 1e-6);
        assert!(o.contains(Point::new(20.0, 20.0)));
        assert!(!o.contains(Point::new(1.0, 1.0)));
    }

    #[test]
    fn rounded_rect_corner_is_cut() {
        let o = Outline::RoundedRect {
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            radius: 20.0,
        };
        let p = o.boundary_toward(Point::new(50.0, 50.0), Point::new(-50.0, -50.0));
        // The diagonal meets the corner arc, not the corner itself.
        assert!(p.x > 1.0 && p.y > 1.0);
        assert!(!o.contains(Point::new(0.5, 0.5)));
    }

    proptest! {
        /// FR-VIS-268: connector ends lie on the visible outline.
        #[test]
        fn boundary_point_lies_on_outline(
            w in 10.0f64..300.0, h in 10.0f64..300.0,
            tx in -1000.0f64..1000.0, ty in -1000.0f64..1000.0,
            kind in 0u8..3,
        ) {
            let r = Rect::new(0.0, 0.0, w, h);
            let o = match kind {
                0 => Outline::Rect(r),
                1 => Outline::Ellipse(r),
                _ => Outline::RoundedRect { rect: r, radius: 8.0 },
            };
            let toward = Point::new(tx, ty);
            let p = o.boundary_toward(r.center(), toward);
            if toward.distance_to(r.center()) > 1e-3 {
                prop_assert!(o.contains(p));
                // Slightly further along the ray is outside.
                let dir = (toward - r.center()).normalize();
                prop_assert!(!o.contains(p + dir * 0.5));
            }
        }
    }
}
