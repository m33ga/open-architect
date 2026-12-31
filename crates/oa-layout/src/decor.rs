//! Line decorations that change a routed connector's geometry: the
//! lightning shape of Interrupt Flows (FR-VIS-251) and the line jumps of
//! crossing connectors (FR-VIS-237, FR-VIS-238).

#![allow(
    clippy::many_single_char_names,
    reason = "geometry code names points and directions a, b, c, d, n"
)]

use std::f64::consts::PI;

use oa_geom::{Path, Point, segment_intersection};

/// Half length of the interrupt lightning along the line.
const ZIGZAG_HALF: f64 = 8.0;
/// Offset of the lightning corners from the line.
const ZIGZAG_HEIGHT: f64 = 7.0;
/// Radius of a line jump hoop (FR-VIS-238): 6 px in Enterprise Architect
/// 17.2's exports at 100 percent.
pub const JUMP_RADIUS: f64 = 6.0;

/// The polyline of an Interrupt Flow: the route with a lightning bolt in
/// the middle of its middle segment (`d-interruptflow.png`): straight from
/// the source, one sharp reversal, straight on to the target (FR-VIS-251).
pub fn interrupt_zigzag(points: &[Point]) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }
    // The longest segment carries the bolt, so that short stubs stay
    // straight.
    let (i, _) = points
        .windows(2)
        .enumerate()
        .map(|(i, w)| (i, w[0].distance_to(w[1])))
        .fold(
            (0, -1.0),
            |best, cur| if cur.1 > best.1 { cur } else { best },
        );
    let (a, b) = (points[i], points[i + 1]);
    let len = a.distance_to(b);
    if len < 3.0 * ZIGZAG_HALF {
        return points.to_vec();
    }
    let d = (b - a).normalize();
    let n = d.perp();
    let m = a.midpoint(b);
    let mut out = points[..=i].to_vec();
    out.push(m - d * ZIGZAG_HALF);
    out.push(m + d * (ZIGZAG_HALF * 0.25) + n * ZIGZAG_HEIGHT);
    out.push(m - d * (ZIGZAG_HALF * 0.25) - n * ZIGZAG_HEIGHT);
    out.push(m + d * ZIGZAG_HALF);
    out.extend_from_slice(&points[i + 1..]);
    out
}

/// The path of a polyline that hops over the crossings with `earlier`
/// polylines: a semicircle of `radius` bulging to the right-hand side of
/// the direction of travel, as Enterprise Architect 17.2 draws it (up on a
/// line running left, down on one running right, left on one running
/// down; FR-VIS-237, FR-VIS-238). Crossings
/// closer than two radii to a vertex or to another crossing are skipped.
pub fn jump_path(points: &[Point], earlier: &[Vec<Point>], radius: f64) -> Path {
    let mut path = Path::new();
    let Some(&first) = points.first() else {
        return path;
    };
    path.move_to(first);
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = a.distance_to(b);
        if len < 1e-9 {
            continue;
        }
        let d = (b - a).normalize();
        let mut hits: Vec<f64> = earlier
            .iter()
            .flat_map(|line| line.windows(2))
            .filter_map(|e| {
                let p = segment_intersection(a, b, e[0], e[1])?;
                let along = (p - a).dot(d);
                // Only real crossings: not parallel overlaps or shared ends.
                let e_dir = (e[1] - e[0]).normalize();
                (d.cross(e_dir).abs() > 0.2).then_some(along)
            })
            .filter(|t| *t > 2.0 * radius && *t < len - 2.0 * radius)
            .collect();
        hits.sort_by(f64::total_cmp);
        let mut last = f64::NEG_INFINITY;
        // Screen y grows downwards: the right-hand side of `d`.
        let bulge = Point::new(-d.y, d.x);
        for t in hits {
            if t - last < 2.0 * radius {
                continue;
            }
            last = t;
            let c = a + d * t;
            path.line_to(c - d * radius);
            let u = -d;
            let start = u.y.atan2(u.x);
            let clockwise = Point::new(-u.y, u.x);
            let sweep = if clockwise.dot(bulge) > 0.0 { PI } else { -PI };
            path.arc(c, radius, radius, start, sweep);
        }
        path.line_to(b);
    }
    path
}

#[cfg(test)]
mod tests {
    use oa_geom::{PathEl, Point};

    use super::{JUMP_RADIUS, interrupt_zigzag, jump_path};

    /// FR-VIS-251: the bolt adds four corners in the middle and keeps the
    /// ends.
    #[test]
    fn fr_vis_251_interrupt_flow_zigzag() {
        let pts = [Point::new(0.0, 0.0), Point::new(100.0, 0.0)];
        let z = interrupt_zigzag(&pts);
        assert_eq!(z.len(), 6);
        assert_eq!(z[0], pts[0]);
        assert_eq!(z[5], pts[1]);
        assert!(z[2].y.abs() > 5.0 && z[3].y.abs() > 5.0 && z[2].y * z[3].y < 0.0);
        let short = [Point::new(0.0, 0.0), Point::new(10.0, 0.0)];
        assert_eq!(interrupt_zigzag(&short), short.to_vec());
    }

    /// FR-VIS-237, FR-VIS-238: a line running left hops upwards over a
    /// crossing, one running down to the left; without crossings the path
    /// is the polyline.
    #[test]
    fn fr_vis_238_jump_bulges_to_the_right_hand_side() {
        let line = [Point::new(100.0, 50.0), Point::new(0.0, 50.0)];
        let other = vec![vec![Point::new(50.0, 0.0), Point::new(50.0, 100.0)]];
        let p = jump_path(&line, &other, JUMP_RADIUS);
        let b = p.bounds().unwrap();
        assert!((b.top() - (50.0 - JUMP_RADIUS)).abs() < 0.5, "{b:?}");
        assert!(
            p.elements()
                .iter()
                .any(|e| matches!(e, PathEl::CubicTo(..)))
        );
        let plain = jump_path(&line, &[], JUMP_RADIUS);
        assert_eq!(plain.elements().len(), 2);
        let vertical = [Point::new(50.0, 0.0), Point::new(50.0, 100.0)];
        let across = vec![line.to_vec()];
        let v = jump_path(&vertical, &across, JUMP_RADIUS).bounds().unwrap();
        assert!((v.left() - (50.0 - JUMP_RADIUS)).abs() < 0.5, "{v:?}");
        let rightward = [Point::new(0.0, 50.0), Point::new(100.0, 50.0)];
        let down = jump_path(&rightward, &other, JUMP_RADIUS).bounds().unwrap();
        assert!(
            (down.bottom() - (50.0 + JUMP_RADIUS)).abs() < 0.5,
            "{down:?}"
        );
    }
}
