//! Timing diagram lifelines (FR-UML-228 to FR-UML-242), drawn as
//! Enterprise Architect 17.2 draws them (measured on its example model and
//! on projects it renders, `docs/research/timing-diagrams.md`): a band
//! with a 2 px border and a flat fill, the name turned to read upwards, the states
//! spread evenly over the band, a State Lifeline's line stepping between
//! them, a Value Lifeline's values written between two parallel lines
//! that cross where the value changes, events beside the changes,
//! duration constraints near the top, ticks on the bottom border and,
//! below the lowest lifeline, the time ruler.

use std::f64::consts::FRAC_PI_2;

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::icons::rotated_text;
use super::{NativeShape, ShapeContext};
use crate::{Color, DrawOp, ElementContent, Paint, Stroke, TimeAxis, Timeline};

/// Width of the border of a lifeline and of the ruler.
const BORDER: f64 = 2.0;
/// Distance of the turned name's top from the left edge.
const NAME_INSET: f64 = 8.0;
/// Distance of the state labels from the left edge.
const STATE_LABEL_X: f64 = 40.0;
/// How far below its even share of the band a state's line lies.
const STATE_SHIFT: f64 = 7.0;
/// Distance of each line of a Value Lifeline from the middle of the band.
const VALUE_HALF: f64 = 10.0;
/// Half the width of a value crossing.
const CROSS_HALF: f64 = 5.0;
/// Distance of a State Lifeline's line end from the end of the axis.
const STATE_LINE_SHORT: f64 = 4.0;
/// Height of duration constraints above the top of the band.
const CONSTRAINT_Y: f64 = 22.0;
/// Half the height of a duration constraint's end bars.
const BAR_HALF: f64 = 6.0;
/// Length of a duration constraint's arrowheads.
const ARROW: f64 = 8.0;
/// Half the width of a duration constraint's arrowheads.
const ARROW_HALF: f64 = 4.0;
/// Distance of an event's baseline above the line it labels, when the
/// lifeline steps up.
const EVENT_ABOVE: f64 = 12.0;
/// Distance of an event's baseline below the line it labels otherwise.
const EVENT_BELOW: f64 = 15.0;
/// Distance of the ruler labels' baseline from the bottom of the ruler.
const RULER_BASELINE: f64 = 4.0;
/// Distance of an event from its change.
const EVENT_X: f64 = 1.0;
/// Length of a tick above the bottom border.
const TICK_UP: f64 = 4.0;
/// Length of a tick below the bottom border.
const TICK_DOWN: f64 = 5.0;
/// Distance of the ruler unit from the left edge.
const UNIT_X: f64 = 4.0;

/// `text` in braces, as Enterprise Architect writes constraints; text
/// already in braces stays as it is.
fn braced(text: &str) -> String {
    let t = text.trim();
    if t.starts_with('{') && t.ends_with('}') {
        t.to_owned()
    } else {
        format!("{{{t}}}")
    }
}

/// The y of state `index` of a State Lifeline in `rect`: the states share
/// the band evenly, `height / (states + 1)` apart.
#[expect(clippy::cast_precision_loss, reason = "few states")]
fn state_y(t: &Timeline, rect: Rect, index: usize) -> f64 {
    let n = t.states.len().max(1) as f64;
    (rect.top() + rect.height() * (index as f64 + 1.0) / (n + 1.0) + STATE_SHIFT).round() + 0.5
}

/// The state index of `name` (the first state when unknown).
fn state_index(t: &Timeline, name: &str) -> usize {
    t.states
        .iter()
        .position(|s| s == name)
        .or_else(|| {
            t.states
                .iter()
                .position(|s| s.eq_ignore_ascii_case(name.trim()))
        })
        .unwrap_or(0)
}

/// The transitions in time order (ties keep their stored order).
fn sorted(t: &Timeline) -> Vec<&crate::TimelineTransition> {
    let mut v: Vec<_> = t.transitions.iter().collect();
    v.sort_by(|a, b| a.time.total_cmp(&b.time));
    v
}

/// The state the lifeline is in just before `time` (`before`) or at it:
/// the state of the last change before it, or of the first change.
fn state_at(t: &Timeline, time: f64, before: bool) -> Option<usize> {
    let changes = sorted(t);
    let first = changes.first()?;
    let mut state = state_index(t, &first.state);
    for tr in changes {
        if tr.time < time || (!before && tr.time <= time) {
            state = state_index(t, &tr.state);
        }
    }
    Some(state)
}

/// The rectangle of the ruler below a lifeline drawn in `rect`: its top
/// border is the lifeline's bottom border.
fn ruler_rect(rect: Rect) -> Rect {
    Rect::new(
        rect.left(),
        rect.bottom() - BORDER,
        rect.width(),
        TimeAxis::RULER + BORDER,
    )
}

/// The time at which a message received at `time` reaches a lifeline:
/// Enterprise Architect attaches the end to the nearest transition (the
/// later of two as near) when `time` lies between two transitions, and
/// leaves it at `time` before the first transition or after the last.
pub fn timeline_receive_time(t: &Timeline, time: f64) -> f64 {
    let changes = sorted(t);
    let before = changes.iter().rev().find(|tr| tr.time <= time);
    let after = changes.iter().find(|tr| tr.time >= time);
    match (before, after) {
        (Some(b), Some(a)) if time - b.time < a.time - time => b.time,
        (Some(_), Some(a)) => a.time,
        _ => time,
    }
}

/// The point at `time` on a lifeline drawn in `rect` where a message
/// starts or ends: on the line of the state it is in just before the
/// time, or on the line of a Value Lifeline that faces `toward`.
pub fn timeline_point(t: &Timeline, rect: Rect, time: f64, toward: Point) -> Point {
    // Enterprise Architect rounds message ends to whole pixels (the
    // `PtStartX` and `PtEndX` it stores).
    let x = t.axis.x(rect.left(), rect.right(), time).round() + 0.5;
    let y = if t.value {
        let yc = (rect.top() + rect.height() / 2.0).round();
        if toward.y < yc {
            yc - VALUE_HALF + 0.5
        } else {
            yc + VALUE_HALF + 0.5
        }
    } else {
        state_at(t, time, true).map_or_else(|| rect.center().y, |s| state_y(t, rect, s))
    };
    Point::new(x, y)
}

/// Timing diagram State and Value Lifelines.
#[derive(Debug)]
pub(crate) struct TimelineShape;

impl TimelineShape {
    fn text(ctx: &ShapeContext<'_>, text: &str, bold: bool, x: f64, baseline: f64) -> DrawOp {
        let mut style = ctx.style.font.clone();
        style.bold = bold;
        DrawOp::Text {
            origin: Point::new(x.round(), baseline.round()),
            text: text.to_owned(),
            style,
            color: ctx.style.text,
        }
    }

    /// The baseline that centres a line of text on `y`.
    fn centred(ctx: &ShapeContext<'_>, y: f64) -> f64 {
        let m = ctx.fonts.line_metrics(&ctx.style.font);
        y - m.height / 2.0 + m.ascent
    }

    /// The x of the middle of a 1 px line at `time`: Enterprise Architect
    /// does not snap times to whole pixels.
    fn x(t: &Timeline, rect: Rect, time: f64) -> f64 {
        t.axis.x(rect.left(), rect.right(), time) + 0.5
    }

    fn state_line(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let changes = sorted(t);
        let Some(first) = changes.first() else {
            return;
        };
        let x = |time: f64| Self::x(t, rect, time.max(t.axis.start));
        let end = Self::x(t, rect, t.axis.end) - STATE_LINE_SHORT;
        let mut state = state_index(t, &first.state);
        let mut p = Path::new();
        p.move_to(Point::new(x(t.axis.start), state_y(t, rect, state)));
        let mut open = true;
        for tr in changes.iter().skip(1) {
            if tr.time > t.axis.end {
                // Enterprise Architect leaves out a state that lasts
                // past the end of the axis.
                open = false;
                break;
            }
            let next = state_index(t, &tr.state);
            let xt = x(tr.time);
            p.line_to(Point::new(xt, state_y(t, rect, state)));
            p.line_to(Point::new(xt, state_y(t, rect, next)));
            state = next;
        }
        if open {
            p.line_to(Point::new(end, state_y(t, rect, state)));
        }
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, 1.0),
        });
        // Events and time constraints beside each change: above the new
        // state's line when the lifeline steps up, below it otherwise.
        let mut previous = state_index(t, &first.state);
        for tr in &changes {
            let next = state_index(t, &tr.state);
            let label = Self::event_label(tr);
            if !label.is_empty() && tr.time <= t.axis.end {
                let y = state_y(t, rect, next);
                let baseline = if next < previous {
                    y - EVENT_ABOVE
                } else {
                    y + EVENT_BELOW
                };
                ops.push(Self::text(
                    ctx,
                    &label,
                    true,
                    x(tr.time) + EVENT_X,
                    baseline,
                ));
            }
            previous = next;
        }
    }

    /// An event followed by its time constraint in braces.
    fn event_label(tr: &crate::TimelineTransition) -> String {
        let tc = tr.time_constraint.trim();
        let tc = (!tc.is_empty()).then(|| braced(tc));
        [Some(tr.event.trim().to_owned()), tc]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn value_line(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let changes = sorted(t);
        let Some(first) = changes.first() else {
            return;
        };
        let x = |time: f64| t.axis.x(rect.left(), rect.right(), time.max(t.axis.start));
        let yc = (rect.top() + rect.height() / 2.0).round();
        let (top, bottom) = (yc - VALUE_HALF + 0.5, yc + VALUE_HALF + 0.5);
        let end = rect.right() - BORDER / 2.0;
        let mut p = Path::new();
        let mut from = x(first.time);
        // A Value Lifeline with one value opens with half a crossing.
        if changes.len() == 1 {
            p.move_to(Point::new(from + CROSS_HALF, top))
                .line_to(Point::new(from, yc + 0.5))
                .line_to(Point::new(from + CROSS_HALF, bottom));
            from += CROSS_HALF;
        }
        let mut value = state_index(t, &first.state);
        let mut segments = Vec::new();
        for tr in changes.iter().skip(1) {
            let xt = x(tr.time);
            p.move_to(Point::new(from, top))
                .line_to(Point::new(xt - CROSS_HALF, top));
            p.move_to(Point::new(from, bottom))
                .line_to(Point::new(xt - CROSS_HALF, bottom));
            p.move_to(Point::new(xt - CROSS_HALF, top))
                .line_to(Point::new(xt + CROSS_HALF, bottom));
            p.move_to(Point::new(xt - CROSS_HALF, bottom))
                .line_to(Point::new(xt + CROSS_HALF, top));
            segments.push((from, xt - CROSS_HALF, value));
            from = xt + CROSS_HALF;
            value = state_index(t, &tr.state);
        }
        p.move_to(Point::new(from, top))
            .line_to(Point::new(end, top));
        p.move_to(Point::new(from, bottom))
            .line_to(Point::new(end, bottom));
        segments.push((from, end, value));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, 1.0),
        });
        let mut style = ctx.style.font.clone();
        style.bold = true;
        let baseline = Self::centred(ctx, yc);
        for (a, b, v) in segments {
            let Some(text) = t.states.get(v) else {
                continue;
            };
            let w = ctx.fonts.measure(text, &style);
            ops.push(Self::text(ctx, text, true, (a + b - w) / 2.0, baseline));
        }
        // Events below the lower line, at the change.
        for tr in &changes {
            let label = Self::event_label(tr);
            if !label.is_empty() {
                ops.push(Self::text(
                    ctx,
                    &label,
                    true,
                    x(tr.time) + 0.5 + EVENT_X,
                    bottom + EVENT_BELOW,
                ));
            }
        }
    }

    /// Duration constraints: from a change to the next one, near the top
    /// of the band.
    fn constraints(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let x = |time: f64| Self::x(t, rect, time.max(t.axis.start));
        let y = (rect.top() + CONSTRAINT_Y).round() + 0.5;
        let changes = sorted(t);
        let mut style = ctx.style.font.clone();
        style.bold = true;
        for (i, tr) in changes.iter().enumerate() {
            let label = tr.duration_constraint.trim();
            if label.is_empty() {
                continue;
            }
            let label = braced(label);
            let until = changes.get(i + 1).map_or(t.axis.end, |n| n.time);
            let (a, b) = (x(tr.time), x(until.min(t.axis.end)));
            let mut p = Path::new();
            p.move_to(Point::new(a, y - BAR_HALF))
                .line_to(Point::new(a, y + BAR_HALF));
            p.move_to(Point::new(b, y - BAR_HALF))
                .line_to(Point::new(b, y + BAR_HALF));
            for (tip, dir) in [(a, 1.0), (b, -1.0)] {
                p.move_to(Point::new(tip, y))
                    .line_to(Point::new(tip + dir * ARROW, y));
                p.move_to(Point::new(tip + dir * ARROW, y - ARROW_HALF))
                    .line_to(Point::new(tip, y))
                    .line_to(Point::new(tip + dir * ARROW, y + ARROW_HALF));
            }
            ops.push(DrawOp::Stroke {
                path: p,
                stroke: Stroke::solid(ctx.style.line, 1.0),
            });
            let w = ctx.fonts.measure(&label, &style);
            ops.push(Self::text(
                ctx,
                &label,
                true,
                f64::midpoint(a, b) - w / 2.0,
                Self::centred(ctx, y),
            ));
        }
    }

    /// The ticks on the bottom border, at every tick step of the axis.
    fn tick_times(t: &Timeline, rect: Rect) -> Vec<f64> {
        let x0 = t.axis.x(rect.left(), rect.right(), t.axis.start);
        let x1 = t.axis.x(rect.left(), rect.right(), t.axis.end);
        let step = t.axis.tick_step(x1 - x0);
        let mut out = Vec::new();
        let mut k = (t.axis.start / step).ceil();
        while k * step <= t.axis.end + step * 1e-9 {
            out.push(k * step);
            k += 1.0;
        }
        out
    }

    fn ticks(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let y = rect.bottom() - BORDER / 2.0;
        let mut p = Path::new();
        for time in Self::tick_times(t, rect) {
            let x = Self::x(t, rect, time);
            p.move_to(Point::new(x, y - TICK_UP))
                .line_to(Point::new(x, y + TICK_DOWN));
        }
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, 1.0),
        });
    }

    fn ruler(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let r = ruler_rect(rect);
        let mut outline = Path::new();
        outline.rect(r.inflate(-BORDER / 2.0));
        ops.push(DrawOp::Fill {
            path: outline.clone(),
            paint: Paint::Solid(Color::WHITE),
        });
        ops.push(DrawOp::Stroke {
            path: outline,
            stroke: Stroke::solid(ctx.style.line, BORDER),
        });
        let baseline = r.bottom() - RULER_BASELINE;
        let right = r.right() - BORDER;
        for time in Self::tick_times(t, rect) {
            let label = TimeAxis::label(time);
            let w = ctx.fonts.measure(&label, &ctx.style.font);
            let x = (Self::x(t, rect, time) - w / 2.0).min(right - w);
            ops.push(Self::text(ctx, &label, false, x, baseline));
        }
        if !t.axis.unit.is_empty() {
            ops.push(Self::text(
                ctx,
                &t.axis.unit,
                false,
                r.left() + UNIT_X,
                baseline,
            ));
        }
    }
}

impl NativeShape for TimelineShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let default = Timeline::default();
        let t = el.timeline.as_ref().unwrap_or(&default);
        let mut ops = Vec::new();
        let mut frame = Path::new();
        frame.rect(rect.inflate(-BORDER / 2.0));
        ops.push(DrawOp::Fill {
            path: frame.clone(),
            paint: Paint::Solid(ctx.style.fill_start),
        });
        // The name, bold, reading upwards and centred along the band.
        let mut bold = ctx.style.font.clone();
        bold.bold = true;
        let m = ctx.fonts.line_metrics(&bold);
        let w = ctx.fonts.measure(&el.name, &bold);
        ops.extend(rotated_text(
            ctx,
            &el.name,
            &bold,
            ctx.style.text,
            Point::new(
                (rect.left() + NAME_INSET + m.ascent).round(),
                (rect.center().y + w / 2.0).round(),
            ),
            -FRAC_PI_2,
        ));
        if t.value {
            Self::value_line(ctx, t, rect, &mut ops);
        } else {
            for (k, state) in t.states.iter().enumerate() {
                let y = state_y(t, rect, k);
                ops.push(Self::text(
                    ctx,
                    state,
                    true,
                    rect.left() + STATE_LABEL_X,
                    Self::centred(ctx, y),
                ));
            }
            Self::state_line(ctx, t, rect, &mut ops);
        }
        Self::constraints(ctx, t, rect, &mut ops);
        ops.push(DrawOp::Stroke {
            path: frame,
            stroke: Stroke::solid(ctx.style.line, BORDER),
        });
        if !t.axis.hidden {
            if t.ruler {
                Self::ruler(ctx, t, rect, &mut ops);
            }
            Self::ticks(ctx, t, rect, &mut ops);
        }
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        // A new lifeline's size in Enterprise Architect.
        Size::new(390.0, 90.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

#[cfg(test)]
mod tests {
    use super::{braced, timeline_receive_time};
    use crate::TimeAxis;

    /// Message ends as Enterprise Architect 17.2 draws them, on a
    /// lifeline changing at 10 and 50.
    #[test]
    fn messages_end_at_transitions() {
        let t = crate::Timeline {
            states: vec!["a".into(), "b".into()],
            transitions: [(10.0, "a"), (50.0, "b")]
                .into_iter()
                .map(|(time, state)| crate::TimelineTransition {
                    time,
                    state: state.into(),
                    ..crate::TimelineTransition::default()
                })
                .collect(),
            ..crate::Timeline::default()
        };
        for (time, end) in [
            (5.0, 5.0),
            (10.0, 10.0),
            (25.0, 10.0),
            (30.0, 50.0),
            (40.0, 50.0),
            (80.0, 80.0),
        ] {
            assert!(
                (timeline_receive_time(&t, time) - end).abs() < 1e-9,
                "{time}"
            );
        }
    }

    #[test]
    fn ticks_and_labels() {
        let axis = |end: f64| TimeAxis {
            end,
            ..TimeAxis::default()
        };
        // The steps Enterprise Architect 17.2 draws for an axis from 0,
        // over the 308 px of a new lifeline and over other widths.
        for (end, width, step) in [
            (3.0, 308.0, 1.0),
            (7.0, 308.0, 1.0),
            (11.0, 308.0, 1.0),
            (13.0, 308.0, 1.0),
            (20.0, 308.0, 1.0),
            (26.0, 308.0, 5.0),
            (40.0, 308.0, 5.0),
            (90.0, 308.0, 5.0),
            (100.0, 308.0, 10.0),
            (150.0, 308.0, 10.0),
            (200.0, 308.0, 15.0),
            (250.0, 308.0, 15.0),
            (300.0, 308.0, 20.0),
            (400.0, 308.0, 25.0),
            (500.0, 308.0, 30.0),
            (700.0, 308.0, 45.0),
            (1000.0, 308.0, 75.0),
            (1500.0, 308.0, 115.0),
            (2000.0, 308.0, 150.0),
            (3000.0, 308.0, 225.0),
            (5000.0, 308.0, 375.0),
            (10000.0, 308.0, 910.0),
            (100.0, 250.0, 10.0),
            (100.0, 350.0, 10.0),
            (100.0, 388.0, 5.0),
            (100.0, 400.0, 5.0),
            (190.0, 549.0, 10.0),
        ] {
            let got = axis(end).tick_step(width);
            assert!(
                (got - step).abs() < 1e-9,
                "0 to {end} over {width} px: {got}"
            );
        }
        assert_eq!(TimeAxis::label(20.0), "20");
        assert_eq!(TimeAxis::label(2.5), "2.5");
        assert_eq!(braced("d..d*3"), "{d..d*3}");
        assert_eq!(braced("{t..t+3}"), "{t..t+3}");
    }
}
