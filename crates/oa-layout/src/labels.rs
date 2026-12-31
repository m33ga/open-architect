//! Default placement of the eight connector labels (FR-VIS-255 to
//! FR-VIS-258).
//!
//! The six standard label slots of Table VIS-T6 plus the two end extra
//! labels make up the eight label positions that the baseline stores with a
//! diagram link (`LLT`, `LLB`, `LMT`, `LMB`, `LRT`, `LRB`, `ILHS`, `IRHS`).

use oa_geom::{Point, Rect, Size};
use serde::{Deserialize, Serialize};

use crate::{EndSide, Route};

/// Gap between a middle label and the line (FR-VIS-257): Enterprise
/// Architect 17.2 keeps the name's ink 5 px above the line at 100 percent.
pub const MIDDLE_GAP: f64 = 2.0;
/// Distance of an end label anchor from the attach point along the line
/// for extra labels and self loops (FR-VIS-258).
pub const END_ALONG: f64 = 3.0;
/// Space between the end and the role label right-aligned left of a line
/// at the top or bottom side of an element (FR-VIS-258).
const END_ROLE_GAP: f64 = 9.0;
/// Space between the end and the multiplicity label right of a line at the
/// top or bottom side of an element (FR-VIS-258).
const END_MULTIPLICITY_GAP: f64 = 7.0;
/// Space between an end and the bottom of the labels above it (FR-VIS-258).
const END_ABOVE: f64 = 6.0;
/// Space between an end and the top of the labels below it (FR-VIS-258).
const END_BELOW: f64 = 4.0;
/// Space between an end on the left side of an element and the right of
/// its labels (FR-VIS-258).
const END_ALONG_LEFT: f64 = 4.0;
/// Space between an end on the right side of an element and the left of
/// its labels (FR-VIS-258).
const END_ALONG_RIGHT: f64 = 2.0;
/// Perpendicular gap between an end label and the line (FR-VIS-258).
pub const END_GAP: f64 = 5.0;
/// Perpendicular gap between an end label and a vertical line, wide enough
/// to clear a diamond or arrowhead at the end: `exampleofaclassdiagram.png`
/// keeps role and multiplicity 7 to 9 px beside vertical lines
/// (`-IsContainedIn`, `1`, `+Contains`, `+GroupedBy`), while labels
/// above and below horizontal lines keep about 5 px.
pub const END_GAP_VERTICAL: f64 = 8.0;

/// A connector label position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelSlot {
    /// `LLT`: source role, upper or left side near the source end.
    SourceTop,
    /// `LLB`: source multiplicity, opposite side near the source end.
    SourceBottom,
    /// `LMT`: connector name above the middle.
    MiddleTop,
    /// `LMB`: stereotype, guard and constraints below the middle.
    MiddleBottom,
    /// `LRT`: target role, upper or left side near the target end.
    TargetTop,
    /// `LRB`: target multiplicity, opposite side near the target end.
    TargetBottom,
    /// `ILHS`: source end stereotype and constraints [unverified mapping].
    SourceExtra,
    /// `IRHS`: target end stereotype and constraints [unverified mapping].
    TargetExtra,
}

impl LabelSlot {
    /// All eight slots.
    pub const ALL: [Self; 8] = [
        Self::SourceTop,
        Self::SourceBottom,
        Self::MiddleTop,
        Self::MiddleBottom,
        Self::TargetTop,
        Self::TargetBottom,
        Self::SourceExtra,
        Self::TargetExtra,
    ];
}

/// `true` when the side called "top" of a line running along `dir` is the
/// left side, which is the case for lines closer to vertical.
fn is_vertical(dir: Point) -> bool {
    dir.y.abs() > dir.x.abs()
}

/// The unit normal pointing to the "top" side of a line: up for
/// horizontal-ish lines, left for vertical-ish lines.
fn top_normal(dir: Point) -> Point {
    if is_vertical(dir) {
        Point::new(-1.0, 0.0)
    } else {
        Point::new(0.0, -1.0)
    }
}

/// Places a box of `size` so that its edge nearest to `anchor`, on the side
/// `normal`, lies `gap` away from the anchor; along the line the box is
/// centred (`along = None`) or extends in direction `along` from the anchor.
fn place(anchor: Point, size: Size, normal: Point, gap: f64, along: Option<Point>) -> Rect {
    let (w, h) = (size.width, size.height);
    let mut x = anchor.x - w / 2.0;
    let mut y = anchor.y - h / 2.0;
    if normal.y < -0.5 {
        y = anchor.y - gap - h;
    } else if normal.y > 0.5 {
        y = anchor.y + gap;
    } else if normal.x < -0.5 {
        x = anchor.x - gap - w;
    } else if normal.x > 0.5 {
        x = anchor.x + gap;
    }
    if let Some(d) = along {
        if normal.x.abs() < 0.5 {
            // Horizontal line: extend left or right of the anchor.
            x = if d.x >= 0.0 { anchor.x } else { anchor.x - w };
        } else {
            y = if d.y >= 0.0 { anchor.y } else { anchor.y - h };
        }
    }
    Rect::new(x, y, w, h)
}

/// Labels of a self loop: roles outside the loop (source above the upper
/// segment, target below the lower one), multiplicities inside it.
fn place_self_loop(route: &Route, slot: LabelSlot, size: Size) -> Rect {
    let pts = &route.points;
    let (start, end) = (route.start(), route.end());
    let reach = pts.get(1).map_or(start.x, |p| p.x);
    let above = |x: f64, y: f64| Rect::new(x, y - END_GAP - size.height, size.width, size.height);
    let below = |x: f64, y: f64| Rect::new(x, y + END_GAP, size.width, size.height);
    match slot {
        LabelSlot::SourceTop => above(start.x + END_GAP, start.y),
        LabelSlot::SourceBottom => below(start.x + END_GAP, start.y),
        LabelSlot::SourceExtra => above(reach + END_GAP, start.y - size.height),
        LabelSlot::TargetTop => below(end.x + END_GAP, end.y),
        LabelSlot::TargetBottom => above(end.x + END_GAP, end.y),
        LabelSlot::TargetExtra => below(reach + END_GAP, end.y + size.height),
        LabelSlot::MiddleTop | LabelSlot::MiddleBottom => {
            let (anchor, _) = route.middle();
            let x = if slot == LabelSlot::MiddleTop {
                anchor.x + MIDDLE_GAP
            } else {
                anchor.x + MIDDLE_GAP + size.width
            };
            Rect::new(x, anchor.y - size.height / 2.0, size.width, size.height)
        }
    }
}

/// The segment of a polyline route that carries the middle labels, by the
/// index of its first vertex: the middle segment for an odd number of
/// segments; for an even number, the one of the two segments meeting at
/// the middle vertex that holds the half-way point of the drawn length
/// (`exampleofastatemachineorstatechart.png`, `activity-decision-6260.png`:
/// both bent labels sit on the segment after the bend, which is the longer
/// one and holds the half-way point). `None` for curves and single points.
fn label_segment(route: &Route) -> Option<usize> {
    let pts = &route.points;
    let curved = route.path.elements().iter().any(|el| {
        matches!(
            el,
            oa_geom::PathEl::CubicTo(..) | oa_geom::PathEl::QuadTo(..)
        )
    });
    if pts.len() < 2 || curved {
        return None;
    }
    let segments = pts.len() - 1;
    if segments % 2 == 1 {
        return Some(segments / 2);
    }
    let lengths: Vec<f64> = pts.windows(2).map(|w| w[0].distance_to(w[1])).collect();
    let half = lengths.iter().sum::<f64>() / 2.0;
    let before: f64 = lengths[..segments / 2].iter().sum();
    Some(if before >= half {
        segments / 2 - 1
    } else {
        segments / 2
    })
}

/// The anchor of a route's middle labels and the unit direction of the
/// line there: the middle of the label segment (see [`place_label`],
/// FR-VIS-256); the curve mid-point on curves.
pub fn middle_anchor(route: &Route) -> (Point, Point) {
    match label_segment(route) {
        Some(i) => {
            let (a, b) = (route.points[i], route.points[i + 1]);
            (a.midpoint(b), (b - a).normalize())
        }
        None => route.middle(),
    }
}

/// A thin box around the segment from `a` to `b`, for overlap tests.
fn segment_box(a: Point, b: Point) -> Rect {
    Rect::from_points(
        Point::new(a.x.min(b.x) - 0.5, a.y.min(b.y) - 0.5),
        Point::new(a.x.max(b.x) + 0.5, a.y.max(b.y) + 0.5),
    )
}

/// The default box of a middle label (FR-VIS-256, FR-VIS-257).
///
/// The baseline keeps a middle label above (name) or below (stereotype,
/// guard) its anchor whatever the direction of the line, centred
/// horizontally on it: on a vertical line the label is centred on the
/// line, which the line runs through unless labels are opaque
/// (`exampleofastatemachineorstatechart.png`: `[Cancel]`, `[Delete]`,
/// `[Restore]` and `[Purge]` all straddle their lines, with the label's
/// bottom at the line's mid-point). The anchor is the middle of the label
/// segment ([`label_segment`]); a label that would reach across the
/// neighbouring segment at a bend is moved along its segment until it
/// clears that segment by [`END_GAP`] (the `Account Limit Reached` label
/// starts 5 px right of its bend; `[Send]` sits centred on its segment).
fn place_middle(route: &Route, slot: LabelSlot, size: Size) -> Rect {
    let segment = label_segment(route);
    let anchor = match segment {
        Some(i) => route.points[i].midpoint(route.points[i + 1]),
        None => route.middle().0,
    };
    let top = if slot == LabelSlot::MiddleTop {
        anchor.y - MIDDLE_GAP - size.height
    } else {
        anchor.y + MIDDLE_GAP
    };
    let mut rect = Rect::new(anchor.x - size.width / 2.0, top, size.width, size.height);
    let Some(i) = segment else {
        return rect;
    };
    let pts = &route.points;
    let dir = (pts[i + 1] - pts[i]).normalize();
    let horizontal = dir.x.abs() >= dir.y.abs();
    // Neighbouring segments at the start and at the end of the label
    // segment; the label moves away from the bend it overlaps.
    for (neighbour, away) in [
        (i.checked_sub(1).map(|k| (pts[k], pts[k + 1])), dir),
        (pts.get(i + 2).map(|&p| (pts[i + 1], p)), -dir),
    ] {
        let Some((a, b)) = neighbour else { continue };
        let block = segment_box(a, b);
        if !rect.intersects(&block) {
            continue;
        }
        rect = if horizontal {
            if away.x >= 0.0 {
                rect.translate(block.right() + END_GAP - 0.5 - rect.left(), 0.0)
            } else {
                rect.translate(block.left() - END_GAP + 0.5 - rect.right(), 0.0)
            }
        } else if away.y >= 0.0 {
            rect.translate(0.0, block.bottom() + END_GAP - 0.5 - rect.top())
        } else {
            rect.translate(0.0, block.top() - END_GAP + 0.5 - rect.bottom())
        };
    }
    rect
}

/// Distance between the alternative positions [`place_label_clear`] tries
/// along a segment.
const CLEAR_STEP: f64 = 8.0;

/// The box of a label in `slot` along `route`, kept clear of the
/// `obstacles` (element bounds) where the default box would overlap one.
/// The label is given as the sizes of its lines, stacked and left aligned
/// as the baseline draws them; only the lines, not the empty corners of
/// their bounding box, have to stay clear.
///
/// The default box of [`place_label`] is kept whenever it overlaps no
/// obstacle; obstacles that contain the label's anchor (a Boundary,
/// Partition or composite element the connector runs inside) are ignored.
/// Otherwise the first clear box is taken from, in order: the other side of
/// the line, positions slid along the label's segment away from the anchor
/// in both directions, and the middles of the other segments on either
/// side. When no box is clear the default stays, so the result never
/// depends on more than the route, the size and the obstacles.
pub fn place_label_clear(
    route: &Route,
    slot: LabelSlot,
    lines: &[Size],
    obstacles: &[Rect],
) -> Rect {
    let size = Size::new(
        lines.iter().map(|l| l.width).fold(0.0, f64::max),
        lines.iter().map(|l| l.height).sum(),
    );
    let default = place_lines(route, slot, lines);
    if route.self_loop || matches!(slot, LabelSlot::SourceExtra | LabelSlot::TargetExtra) {
        return default;
    }
    let anchor = match slot {
        LabelSlot::MiddleTop | LabelSlot::MiddleBottom => label_segment(route).map_or_else(
            || route.middle().0,
            |i| route.points[i].midpoint(route.points[i + 1]),
        ),
        LabelSlot::SourceTop | LabelSlot::SourceBottom => route.start(),
        _ => route.end(),
    };
    let blocking: Vec<&Rect> = obstacles
        .iter()
        .filter(|o| o.width() > 0.0 && o.height() > 0.0 && !o.contains(anchor))
        .collect();
    let clear = |r: &Rect| {
        let mut y = r.top();
        lines.iter().all(|l| {
            let line = Rect::new(r.left(), y, l.width, l.height);
            y += l.height;
            !blocking.iter().any(|o| o.intersects(&line))
        })
    };
    if clear(&default) {
        return default;
    }
    let mut candidates = Vec::new();
    let opposite = match slot {
        LabelSlot::MiddleTop => LabelSlot::MiddleBottom,
        LabelSlot::MiddleBottom => LabelSlot::MiddleTop,
        LabelSlot::SourceTop => LabelSlot::SourceBottom,
        LabelSlot::SourceBottom => LabelSlot::SourceTop,
        LabelSlot::TargetTop => LabelSlot::TargetBottom,
        _ => LabelSlot::TargetTop,
    };
    let flipped = place_lines(route, opposite, lines);
    candidates.push(flipped);
    let pts = &route.points;
    match slot {
        LabelSlot::MiddleTop | LabelSlot::MiddleBottom => {
            if let Some(i) = label_segment(route) {
                let dir = (pts[i + 1] - pts[i]).normalize();
                let half = pts[i].distance_to(pts[i + 1]) / 2.0;
                let mut step = CLEAR_STEP;
                while step <= half {
                    for base in [default, flipped] {
                        for sign in [1.0, -1.0] {
                            let d = dir * (sign * step);
                            candidates.push(base.translate(d.x, d.y));
                        }
                    }
                    step += CLEAR_STEP;
                }
                for (k, w) in pts.windows(2).enumerate() {
                    if k == i {
                        continue;
                    }
                    let mid = w[0].midpoint(w[1]);
                    let x = mid.x - size.width / 2.0;
                    candidates.push(Rect::new(
                        x,
                        mid.y - MIDDLE_GAP - size.height,
                        size.width,
                        size.height,
                    ));
                    candidates.push(Rect::new(x, mid.y + MIDDLE_GAP, size.width, size.height));
                }
            }
        }
        _ => {
            // End labels move further out along the line.
            let inward = if matches!(slot, LabelSlot::SourceTop | LabelSlot::SourceBottom) {
                route.source_direction
            } else {
                route.target_direction
            };
            let away = -inward;
            for k in 1..=6u8 {
                let d = away * (CLEAR_STEP * f64::from(k));
                candidates.push(default.translate(d.x, d.y));
                candidates.push(flipped.translate(d.x, d.y));
            }
        }
    }
    candidates.into_iter().find(clear).unwrap_or(default)
}

/// The default box of a role (`top`) or multiplicity label at a connector
/// end, as Enterprise Architect 17.2 places them at 100 percent
/// (`docs/research/vis-measurements.md`, "Connector labels"): by the side
/// of the element the end lies on, whatever the slope of the line. At an
/// end on the top or bottom side both labels stand beyond the end, the role
/// right-aligned left of the line and the multiplicity right of it; at an
/// end on the left or right side both extend away from the element, the
/// role above the line and the multiplicity below it.
fn place_end(end: Point, edge: EndSide, at_source: bool, top: bool, size: Size) -> Rect {
    let (w, h) = (size.width, size.height);
    match edge {
        EndSide::Top | EndSide::Bottom => {
            // A line leaving its source upwards keeps both labels 5 px
            // closer to it; one arriving at its target from below keeps the
            // multiplicity 4 px further out.
            let up_from_source = at_source && edge == EndSide::Top;
            let y = if edge == EndSide::Bottom {
                end.y + END_BELOW
            } else if at_source {
                end.y - END_ABOVE + 1.0 - h
            } else {
                end.y - END_ABOVE - h
            };
            let x = if top {
                let gap = if up_from_source {
                    END_ROLE_GAP - 5.0
                } else {
                    END_ROLE_GAP
                };
                end.x - gap - w
            } else if up_from_source {
                end.x + END_MULTIPLICITY_GAP - 5.0
            } else if !at_source && edge == EndSide::Bottom {
                end.x + END_MULTIPLICITY_GAP + 4.0
            } else {
                end.x + END_MULTIPLICITY_GAP
            };
            Rect::new(x, y, w, h)
        }
        EndSide::Left | EndSide::Right => {
            let x = if edge == EndSide::Left {
                end.x - END_ALONG_LEFT - w
            } else {
                end.x + END_ALONG_RIGHT
            };
            let y = if top {
                end.y - END_ABOVE - h
            } else {
                end.y + END_BELOW
            };
            Rect::new(x, y, w, h)
        }
    }
}

/// The default box of a label made of `lines` (their sizes, stacked) in
/// `slot` along `route`. Enterprise Architect 17.2 places a name label
/// above the line by its first line and lets further lines run down over
/// the line (the `trigger [guard]` over `/effect` of a long transition
/// label), so a label in `LabelSlot::MiddleTop` keeps the top of a
/// one-line label.
pub fn place_lines(route: &Route, slot: LabelSlot, lines: &[Size]) -> Rect {
    let size = Size::new(
        lines.iter().map(|l| l.width).fold(0.0, f64::max),
        lines.iter().map(|l| l.height).sum(),
    );
    match (slot, lines.first()) {
        (LabelSlot::MiddleTop, Some(first)) if !route.self_loop => {
            let r = place_label(route, slot, Size::new(size.width, first.height));
            Rect::new(r.left(), r.top(), size.width, size.height)
        }
        _ => place_label(route, slot, size),
    }
}

/// The default box of a label of `size` in `slot` along `route`.
pub fn place_label(route: &Route, slot: LabelSlot, size: Size) -> Rect {
    if route.self_loop {
        return place_self_loop(route, slot, size);
    }
    match slot {
        LabelSlot::MiddleTop | LabelSlot::MiddleBottom => place_middle(route, slot, size),
        _ => {
            let at_source = matches!(
                slot,
                LabelSlot::SourceTop | LabelSlot::SourceBottom | LabelSlot::SourceExtra
            );
            let (end, inward) = if at_source {
                (route.start(), route.source_direction)
            } else {
                (route.end(), route.target_direction)
            };
            if matches!(
                slot,
                LabelSlot::SourceTop
                    | LabelSlot::SourceBottom
                    | LabelSlot::TargetTop
                    | LabelSlot::TargetBottom
            ) {
                let edge = if at_source {
                    route.source_side
                } else {
                    route.target_side
                };
                let top = matches!(slot, LabelSlot::SourceTop | LabelSlot::TargetTop);
                return place_end(end, edge, at_source, top, size);
            }
            // Direction pointing away from the element along the line.
            let away = -inward;
            let mut along = END_ALONG;
            if matches!(slot, LabelSlot::SourceExtra | LabelSlot::TargetExtra) {
                along += size.height + END_GAP;
            }
            let anchor = end + away * along;
            let n = top_normal(away);
            let top = matches!(slot, LabelSlot::SourceTop | LabelSlot::TargetTop);
            let n = if top { n } else { -n };
            let gap = if is_vertical(away) {
                END_GAP_VERTICAL
            } else {
                END_GAP
            };
            let mut rect = place(anchor, size, n, gap, Some(away));
            if matches!(slot, LabelSlot::SourceExtra | LabelSlot::TargetExtra) {
                // Extra labels sit below the multiplicity, further from the end.
                rect = place(anchor, size, -top_normal(away), gap, Some(away));
                if !is_vertical(away) {
                    rect = rect.translate(0.0, size.height);
                }
            }
            rect
        }
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::{Outline, Point, Rect, Size};

    use super::{LabelSlot, MIDDLE_GAP, place_label, place_label_clear};
    use crate::{LineStyle, RouteRequest, route};

    fn horizontal_route() -> crate::Route {
        let a = Outline::Rect(Rect::new(0.0, 0.0, 90.0, 70.0));
        let b = Outline::Rect(Rect::new(300.0, 0.0, 90.0, 70.0));
        route(&RouteRequest::new(&a, &b, LineStyle::Direct))
    }

    #[test]
    fn fr_vis_257_middle_labels_sit_above_and_below() {
        let r = horizontal_route();
        let size = Size::new(40.0, 15.0);
        let top = place_label(&r, LabelSlot::MiddleTop, size);
        let bottom = place_label(&r, LabelSlot::MiddleBottom, size);
        assert!((top.bottom() - 33.0).abs() < 1e-9, "{top:?}");
        assert!((bottom.top() - 37.0).abs() < 1e-9, "{bottom:?}");
        assert!((top.center().x - 195.0).abs() < 1e-9);
    }

    #[test]
    fn fr_vis_258_end_labels_extend_away_from_the_element() {
        let r = horizontal_route();
        let size = Size::new(30.0, 15.0);
        let role = place_label(&r, LabelSlot::SourceTop, size);
        let mult = place_label(&r, LabelSlot::SourceBottom, size);
        assert!((role.left() - 92.0).abs() < 1e-9, "{role:?}");
        assert!(role.bottom() <= 35.0 && mult.top() >= 35.0);
        let target_role = place_label(&r, LabelSlot::TargetTop, size);
        assert!(
            (target_role.right() - 296.0).abs() < 1e-9,
            "{target_role:?}"
        );
    }

    /// FR-VIS-258: at the top and bottom sides the labels stand beyond the
    /// end on either side of the line, whatever its slope, with Enterprise
    /// Architect's offsets for a line leaving its source upwards and one
    /// arriving at its target from below.
    #[test]
    fn fr_vis_258_end_labels_follow_the_side_of_the_end() {
        let a = Outline::Rect(Rect::new(0.0, 300.0, 100.0, 60.0));
        let b = Outline::Rect(Rect::new(200.0, 0.0, 100.0, 60.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::Direct));
        let size = Size::new(30.0, 15.0);
        let (start, end) = (r.start(), r.end());
        assert!((start.y - 300.0).abs() < 1e-9 && (end.y - 60.0).abs() < 1e-9);
        let role = place_label(&r, LabelSlot::SourceTop, size);
        let mult = place_label(&r, LabelSlot::SourceBottom, size);
        assert!((role.right() - (start.x - 4.0)).abs() < 1e-9, "{role:?}");
        assert!((mult.left() - (start.x + 2.0)).abs() < 1e-9, "{mult:?}");
        assert!((role.bottom() - 295.0).abs() < 1e-9, "{role:?}");
        let role = place_label(&r, LabelSlot::TargetTop, size);
        let mult = place_label(&r, LabelSlot::TargetBottom, size);
        assert!((role.right() - (end.x - 9.0)).abs() < 1e-9, "{role:?}");
        assert!((mult.left() - (end.x + 11.0)).abs() < 1e-9, "{mult:?}");
        assert!((mult.top() - 64.0).abs() < 1e-9, "{mult:?}");
    }

    #[test]
    fn fr_vis_255_all_eight_slots_are_distinct() {
        let r = horizontal_route();
        let size = Size::new(30.0, 15.0);
        let rects: Vec<Rect> = LabelSlot::ALL
            .iter()
            .map(|s| place_label(&r, *s, size))
            .collect();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(!a.intersects(b), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn fr_vis_256_vertical_line_centres_middle_labels_on_the_line() {
        let a = Outline::Rect(Rect::new(0.0, 0.0, 90.0, 70.0));
        let b = Outline::Rect(Rect::new(0.0, 300.0, 90.0, 70.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::Direct));
        let size = Size::new(30.0, 15.0);
        // `[Cancel]` in `exampleofastatemachineorstatechart.png`: centred on
        // the line, its bottom just above the mid-point.
        let top = place_label(&r, LabelSlot::MiddleTop, size);
        assert!((top.center().x - 45.0).abs() < 1e-9, "{top:?}");
        assert!(
            (top.bottom() - (185.0 - MIDDLE_GAP)).abs() < 1e-9,
            "{top:?}"
        );
        let bottom = place_label(&r, LabelSlot::MiddleBottom, size);
        assert!((bottom.top() - (185.0 + MIDDLE_GAP)).abs() < 1e-9);
        // End labels still take the sides of a vertical line.
        let role = place_label(&r, LabelSlot::SourceTop, size);
        assert!(role.right() < 45.0 && role.top() >= 70.0);
        assert_eq!(r.start(), Point::new(45.0, 70.0));
    }

    fn bent(points: &[(f64, f64)]) -> crate::Route {
        let pts: Vec<Point> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
        crate::Route::polyline(pts)
    }

    /// FR-VIS-256: on a two segment route the label sits on the segment
    /// holding the half-way point, centred on it (`[Send]`).
    #[test]
    fn fr_vis_256_two_segments_centre_on_the_longer_segment() {
        let r = bent(&[(69.5, 148.0), (69.5, 226.5), (172.0, 226.5)]);
        let rect = place_label(&r, LabelSlot::MiddleTop, Size::new(32.0, 13.0));
        assert!((rect.center().x - 120.75).abs() < 1e-9, "{rect:?}");
        assert!(rect.bottom() <= 226.5 - MIDDLE_GAP + 1e-9);
    }

    /// FR-VIS-256: a label wider than its segment does not reach across
    /// the segment before the bend; it starts 5 px after it (`Account
    /// Limit Reached [HighPriority]`).
    #[test]
    fn fr_vis_256_label_moves_clear_of_the_bend() {
        let r = bent(&[(327.5, 267.0), (327.5, 383.5), (449.0, 383.5)]);
        let rect = place_label(&r, LabelSlot::MiddleTop, Size::new(175.0, 26.0));
        assert!((rect.left() - 332.5).abs() < 1e-9, "{rect:?}");
    }

    /// The default box is kept when it is clear, and another position is
    /// taken when it overlaps an element.
    #[test]
    fn labels_keep_clear_of_elements() {
        let r = horizontal_route();
        let lines = [Size::new(40.0, 15.0)];
        let default = place_label(&r, LabelSlot::MiddleTop, lines[0]);
        assert_eq!(
            place_label_clear(&r, LabelSlot::MiddleTop, &lines, &[]),
            default
        );
        let blocker = Rect::new(150.0, 0.0, 90.0, 30.0);
        let moved = place_label_clear(&r, LabelSlot::MiddleTop, &lines, &[blocker]);
        assert!(!moved.intersects(&blocker), "{moved:?}");
        // An element the label's anchor lies in (a container) is ignored.
        let container = Rect::new(-50.0, -50.0, 500.0, 200.0);
        assert_eq!(
            place_label_clear(&r, LabelSlot::MiddleTop, &lines, &[container]),
            default
        );
    }
}
