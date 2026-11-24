//! Intersections between segments and simple shapes.

use crate::{Point, Rect};

/// The intersection point of segments `a1..a2` and `b1..b2`, or `None` when
/// they do not cross. Parallel overlapping segments report no intersection.
pub fn segment_intersection(a1: Point, a2: Point, b1: Point, b2: Point) -> Option<Point> {
    let r = a2 - a1;
    let s = b2 - b1;
    let denom = r.cross(s);
    if denom.abs() < 1e-12 {
        return None;
    }
    let qp = b1 - a1;
    let t = qp.cross(s) / denom;
    let u = qp.cross(r) / denom;
    let eps = 1e-9;
    if (-eps..=1.0 + eps).contains(&t) && (-eps..=1.0 + eps).contains(&u) {
        Some(a1 + r * t)
    } else {
        None
    }
}

/// Every point where segment `a..b` crosses the border of `rect`, ordered by
/// distance from `a`.
pub fn segment_rect_intersection(a: Point, b: Point, rect: Rect) -> Vec<Point> {
    let [p0, p1, p2, p3] = rect.corners();
    let mut hits: Vec<Point> = [(p0, p1), (p1, p2), (p2, p3), (p3, p0)]
        .iter()
        .filter_map(|&(e1, e2)| segment_intersection(a, b, e1, e2))
        .collect();
    sort_along(a, &mut hits);
    hits
}

/// Parameters `t` where the line `a + t (b - a)` meets the ellipse inscribed
/// in `rect`, in increasing order.
#[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
pub(crate) fn line_ellipse_params(a: Point, b: Point, rect: Rect) -> Vec<f64> {
    let c = rect.center();
    let (rx, ry) = (rect.width() / 2.0, rect.height() / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return Vec::new();
    }
    let d = b - a;
    let o = a - c;
    let qa = (d.x * d.x) / (rx * rx) + (d.y * d.y) / (ry * ry);
    let qb = 2.0 * ((o.x * d.x) / (rx * rx) + (o.y * d.y) / (ry * ry));
    let qc = (o.x * o.x) / (rx * rx) + (o.y * o.y) / (ry * ry) - 1.0;
    if qa.abs() < 1e-18 {
        return Vec::new();
    }
    let disc = qb * qb - 4.0 * qa * qc;
    if disc < 0.0 {
        return Vec::new();
    }
    let sq = disc.sqrt();
    let mut ts = vec![(-qb - sq) / (2.0 * qa), (-qb + sq) / (2.0 * qa)];
    ts.sort_by(f64::total_cmp);
    ts
}

/// Sorts points by distance from `origin`.
pub(crate) fn sort_along(origin: Point, points: &mut [Point]) {
    points.sort_by(|p, q| origin.distance_to(*p).total_cmp(&origin.distance_to(*q)));
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{line_ellipse_params, segment_intersection, segment_rect_intersection};
    use crate::{Point, Rect};

    #[test]
    fn crossing_segments_meet() {
        let p = segment_intersection(
            Point::new(0.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(10.0, 0.0),
        );
        assert_eq!(p, Some(Point::new(5.0, 5.0)));
    }

    #[test]
    fn parallel_and_disjoint_segments_do_not_meet() {
        let a = Point::new(0.0, 0.0);
        let b = Point::new(10.0, 0.0);
        assert!(segment_intersection(a, b, Point::new(0.0, 1.0), Point::new(10.0, 1.0)).is_none());
        assert!(
            segment_intersection(a, b, Point::new(20.0, -1.0), Point::new(20.0, 1.0)).is_none()
        );
    }

    #[test]
    fn segment_through_rect_hits_two_sides_in_order() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        let hits = segment_rect_intersection(Point::new(-5.0, 5.0), Point::new(15.0, 5.0), r);
        assert_eq!(hits, vec![Point::new(0.0, 5.0), Point::new(10.0, 5.0)]);
    }

    #[test]
    fn line_meets_circle_twice() {
        let ts = line_ellipse_params(
            Point::new(-10.0, 0.0),
            Point::new(10.0, 0.0),
            Rect::new(-5.0, -5.0, 10.0, 10.0),
        );
        assert_eq!(ts.len(), 2);
        assert!((ts[0] - 0.25).abs() < 1e-12);
        assert!((ts[1] - 0.75).abs() < 1e-12);
    }

    proptest! {
        #[test]
        fn intersection_lies_on_both_segments(
            ax in -100.0f64..100.0, ay in -100.0f64..100.0,
            bx in -100.0f64..100.0, by in -100.0f64..100.0,
            cx in -100.0f64..100.0, cy in -100.0f64..100.0,
            dx in -100.0f64..100.0, dy in -100.0f64..100.0,
        ) {
            let (a, b, c, d) = (Point::new(ax, ay), Point::new(bx, by), Point::new(cx, cy), Point::new(dx, dy));
            if let Some(p) = segment_intersection(a, b, c, d) {
                let on = |s: Point, e: Point| {
                    (s.distance_to(p) + p.distance_to(e) - s.distance_to(e)).abs() < 1e-6
                };
                prop_assert!(on(a, b));
                prop_assert!(on(c, d));
            }
        }
    }
}
