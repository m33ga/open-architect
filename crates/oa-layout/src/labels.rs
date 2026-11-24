//! Default placement of the eight connector labels (FR-VIS-255 to
//! FR-VIS-258).
//!
//! The six standard label slots of Table VIS-T6 plus the two end extra
//! labels make up the eight label positions that the baseline stores with a
//! diagram link (`LLT`, `LLB`, `LMT`, `LMB`, `LRT`, `LRB`, `ILHS`, `IRHS`).

use oa_geom::{Point, Rect, Size};
use serde::{Deserialize, Serialize};

use crate::Route;

/// Gap between a middle label and the line (FR-VIS-257).
pub const MIDDLE_GAP: f64 = 4.0;
/// Distance of an end label anchor from the attach point along the line
/// (FR-VIS-258, provisional).
pub const END_ALONG: f64 = 3.0;
/// Perpendicular gap between an end label and the line (FR-VIS-258).
pub const END_GAP: f64 = 5.0;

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

/// The default box of a label of `size` in `slot` along `route`.
pub fn place_label(route: &Route, slot: LabelSlot, size: Size) -> Rect {
    if route.self_loop {
        return place_self_loop(route, slot, size);
    }
    match slot {
        LabelSlot::MiddleTop | LabelSlot::MiddleBottom => {
            let (anchor, dir) = route.middle();
            let n = top_normal(dir);
            let n = if slot == LabelSlot::MiddleTop { n } else { -n };
            place(anchor, size, n, MIDDLE_GAP, None)
        }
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
            let mut rect = place(anchor, size, n, END_GAP, Some(away));
            if matches!(slot, LabelSlot::SourceExtra | LabelSlot::TargetExtra) {
                // Extra labels sit below the multiplicity, further from the end.
                rect = place(anchor, size, -top_normal(away), END_GAP, Some(away));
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

    use super::{LabelSlot, place_label};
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
        assert!((top.bottom() - 31.0).abs() < 1e-9, "{top:?}");
        assert!((bottom.top() - 39.0).abs() < 1e-9, "{bottom:?}");
        assert!((top.center().x - 195.0).abs() < 1e-9);
    }

    #[test]
    fn fr_vis_258_end_labels_extend_away_from_the_element() {
        let r = horizontal_route();
        let size = Size::new(30.0, 15.0);
        let role = place_label(&r, LabelSlot::SourceTop, size);
        let mult = place_label(&r, LabelSlot::SourceBottom, size);
        assert!((role.left() - 93.0).abs() < 1e-9, "{role:?}");
        assert!(role.bottom() <= 35.0 && mult.top() >= 35.0);
        let target_role = place_label(&r, LabelSlot::TargetTop, size);
        assert!(
            (target_role.right() - 297.0).abs() < 1e-9,
            "{target_role:?}"
        );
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
    fn vertical_line_puts_top_labels_on_the_left() {
        let a = Outline::Rect(Rect::new(0.0, 0.0, 90.0, 70.0));
        let b = Outline::Rect(Rect::new(0.0, 300.0, 90.0, 70.0));
        let r = route(&RouteRequest::new(&a, &b, LineStyle::Direct));
        let size = Size::new(30.0, 15.0);
        let top = place_label(&r, LabelSlot::MiddleTop, size);
        assert!(top.right() < 45.0);
        let role = place_label(&r, LabelSlot::SourceTop, size);
        assert!(role.right() < 45.0 && role.top() >= 70.0);
        assert_eq!(r.start(), Point::new(45.0, 70.0));
    }
}
