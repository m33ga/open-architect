//! Timing diagram lifelines (FR-UML-228 to FR-UML-242): a State Lifeline
//! steps between its states over the time axis, a Value Lifeline writes
//! its values between two parallel lines that cross where the value
//! changes. Measured on `exampleofatimingdiagram.png` (decision 0007):
//! the name turned to read upwards 8 px inside the frame in a 24 px
//! column, state labels 40 px in, time 0 at 82 px, 1 px lines, value
//! lines 21 px apart crossing over 10 px, duration constraints with 12 px
//! end bars and short open arrows, a 19 px ruler below the lowest
//! lifeline.

use std::f64::consts::FRAC_PI_2;

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::icons::rotated_text;
use super::{NativeShape, ShapeContext, border_rect};
use crate::{DrawOp, ElementContent, Stroke, TimeAxis, Timeline};

/// Width of the name column.
const NAME_COLUMN: f64 = 24.0;
/// Distance of the turned name from the left edge.
const NAME_INSET: f64 = 8.0;
/// Distance of the state labels from the left edge.
const STATE_LABEL_X: f64 = 40.0;
/// Room above the states of a State Lifeline.
const STATES_TOP: f64 = 22.0;
/// Room below them.
const STATES_BOTTOM: f64 = 9.0;
/// Half the distance between the two lines of a Value Lifeline.
const VALUE_HALF: f64 = 10.5;
/// Half the width of a value crossing.
const CROSS_HALF: f64 = 5.0;
/// Distance of a duration constraint above the top of what it measures.
const CONSTRAINT_RISE: f64 = 15.0;
/// Half the height of a duration constraint's end bars.
const BAR_HALF: f64 = 6.0;
/// Length of a duration constraint's arrowheads.
const ARROW: f64 = 6.0;
/// Length of a ruler tick.
const TICK: f64 = 4.0;
/// Default height of a lifeline band with up to two states.
const BAND_MIN: f64 = 90.0;
/// Extra band height per state beyond two
/// (`exampleofatimingdiagram.png`: 160 px for three states).
const BAND_PER_STATE: f64 = 40.0;

/// The rectangle of a lifeline's band: its rectangle without the ruler.
pub fn timeline_band(t: &Timeline, rect: Rect) -> Rect {
    if t.ruler {
        Rect::new(
            rect.left(),
            rect.top(),
            rect.width(),
            (rect.height() - TimeAxis::RULER).max(1.0),
        )
    } else {
        rect
    }
}

/// The default height of a lifeline with `states` states, ruler excluded.
#[expect(clippy::cast_precision_loss, reason = "few states")]
pub fn timeline_height(states: usize) -> f64 {
    if states <= 2 {
        BAND_MIN
    } else {
        BAND_PER_STATE * states as f64 + BAND_PER_STATE
    }
}

/// The y of state `index` of a State Lifeline in `band`: the states
/// share the band below the room kept for duration constraints, each in
/// the middle of its share (`exampleofatimingdiagram.png`, to within
/// 2 px on both lifelines).
#[expect(clippy::cast_precision_loss, reason = "few states")]
fn state_y(t: &Timeline, band: Rect, index: usize) -> f64 {
    let n = t.states.len().max(1) as f64;
    let share = (band.height() - STATES_TOP - STATES_BOTTOM).max(n) / n;
    (band.top() + STATES_TOP + share * (index as f64 + 0.5)).round() + 0.5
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

/// The state a lifeline starts in: the state of a change at or before
/// the start of the axis, otherwise its first state.
fn initial(t: &Timeline) -> usize {
    t.transitions
        .iter()
        .filter(|tr| tr.time <= t.axis.start)
        .max_by(|a, b| a.time.total_cmp(&b.time))
        .map_or(0, |tr| state_index(t, &tr.state))
}

/// The state the lifeline is in just before `time` (`before`) or at it.
fn state_at(t: &Timeline, time: f64, before: bool) -> usize {
    let mut state = initial(t);
    for tr in &t.transitions {
        if tr.time < time || (!before && tr.time <= time) {
            state = state_index(t, &tr.state);
        }
    }
    state
}

/// The point at `time` on a lifeline drawn in `rect`: on the line of the
/// state it is in (just before a change when `before`), or in the middle
/// of a Value Lifeline. Messages start and end there.
pub fn timeline_point(t: &Timeline, rect: Rect, time: f64, before: bool) -> Point {
    let band = timeline_band(t, rect);
    let x = t.axis.x(rect.left(), rect.right(), time);
    let y = if t.value {
        band.center().y
    } else {
        state_y(t, band, state_at(t, time, before))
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

    /// The change points of the lifeline inside the axis: time and state.
    fn changes(t: &Timeline) -> Vec<(f64, usize)> {
        let mut out: Vec<(f64, usize)> = t
            .transitions
            .iter()
            .filter(|tr| tr.time > t.axis.start && tr.time <= t.axis.end)
            .map(|tr| (tr.time, state_index(t, &tr.state)))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    fn state_line(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let band = timeline_band(t, rect);
        let x = |time| t.axis.x(rect.left(), rect.right(), time).round() + 0.5;
        let mut state = initial(t);
        let mut p = Path::new();
        p.move_to(Point::new(x(t.axis.start), state_y(t, band, state)));
        for (time, next) in Self::changes(t) {
            let xt = x(time);
            p.line_to(Point::new(xt, state_y(t, band, state)));
            p.line_to(Point::new(xt, state_y(t, band, next)));
            state = next;
        }
        p.line_to(Point::new(x(t.axis.end), state_y(t, band, state)));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: ctx.style.border(),
        });
        // Events (and time constraints) beside each change, on the side
        // of the new state's line away from the old one.
        let m = ctx.fonts.line_metrics(&ctx.style.font);
        let mut previous = initial(t);
        for tr in &t.transitions {
            let next = state_index(t, &tr.state);
            let text = [tr.event.trim(), tr.time_constraint.trim()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" ");
            if !text.is_empty() {
                let y = state_y(t, band, next);
                let baseline = if next < previous {
                    y - 4.0 - m.descent
                } else {
                    y + 3.0 + m.ascent
                };
                ops.push(Self::text(ctx, &text, true, x(tr.time) + 1.0, baseline));
            }
            previous = next;
        }
    }

    fn value_line(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let band = timeline_band(t, rect);
        let x = |time| t.axis.x(rect.left(), rect.right(), time).round();
        let yc = band.center().y.round();
        let (top, bottom) = (yc - VALUE_HALF + 0.5, yc + VALUE_HALF + 0.5);
        let changes = Self::changes(t);
        let mut p = Path::new();
        let mut from = x(t.axis.start);
        let mut value = initial(t);
        let mut segments = Vec::new();
        for &(time, next) in &changes {
            let xt = x(time);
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
            value = next;
        }
        let end = x(t.axis.end);
        p.move_to(Point::new(from, top))
            .line_to(Point::new(end, top));
        p.move_to(Point::new(from, bottom))
            .line_to(Point::new(end, bottom));
        segments.push((from, end, value));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: ctx.style.border(),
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
    }

    /// Duration constraints: from a change to the next one, above the
    /// lifeline's top line.
    fn constraints(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let band = timeline_band(t, rect);
        let x = |time| t.axis.x(rect.left(), rect.right(), time).round() + 0.5;
        let y = if t.value {
            band.center().y.round() - VALUE_HALF - CONSTRAINT_RISE
        } else {
            band.top() + CONSTRAINT_RISE
        }
        .round()
            + 0.5;
        let mut sorted: Vec<_> = t.transitions.iter().collect();
        sorted.sort_by(|a, b| a.time.total_cmp(&b.time));
        let mut style = ctx.style.font.clone();
        style.bold = true;
        for (i, tr) in sorted.iter().enumerate() {
            let label = tr.duration_constraint.trim();
            if label.is_empty() {
                continue;
            }
            let until = sorted.get(i + 1).map_or(t.axis.end, |n| n.time);
            let (a, b) = (x(tr.time), x(until));
            let mut p = Path::new();
            p.move_to(Point::new(a, y - BAR_HALF))
                .line_to(Point::new(a, y + BAR_HALF));
            p.move_to(Point::new(b, y - BAR_HALF))
                .line_to(Point::new(b, y + BAR_HALF));
            let w = ctx.fonts.measure(label, &style);
            let mid = f64::midpoint(a, b);
            let gap = w / 2.0 + 4.0;
            if mid - gap > a + ARROW {
                p.move_to(Point::new(a, y))
                    .line_to(Point::new(mid - gap, y));
                p.move_to(Point::new(mid + gap, y))
                    .line_to(Point::new(b, y));
            }
            for (tip, dir) in [(a, 1.0), (b, -1.0)] {
                p.move_to(Point::new(tip + dir * ARROW, y - ARROW / 2.0))
                    .line_to(Point::new(tip, y))
                    .line_to(Point::new(tip + dir * ARROW, y + ARROW / 2.0));
            }
            ops.push(DrawOp::Stroke {
                path: p,
                stroke: ctx.style.border(),
            });
            ops.push(Self::text(
                ctx,
                label,
                true,
                mid - w / 2.0,
                Self::centred(ctx, y),
            ));
        }
    }

    fn ruler(ctx: &ShapeContext<'_>, t: &Timeline, rect: Rect, ops: &mut Vec<DrawOp>) {
        let top = rect.bottom() - TimeAxis::RULER;
        let x0 = t.axis.x(rect.left(), rect.right(), t.axis.start);
        let x1 = t.axis.x(rect.left(), rect.right(), t.axis.end);
        let step = t.axis.tick_step(x1 - x0);
        let m = ctx.fonts.line_metrics(&ctx.style.font);
        let mut p = Path::new();
        let mut k = (t.axis.start / step).ceil();
        while k * step <= t.axis.end + step * 1e-9 {
            let time = k * step;
            let x = t.axis.x(rect.left(), rect.right(), time).round() + 0.5;
            p.move_to(Point::new(x, top.round() + 0.5))
                .line_to(Point::new(x, top.round() + 0.5 + TICK));
            let label = format_time(time);
            let w = ctx.fonts.measure(&label, &ctx.style.font);
            ops.push(Self::text(
                ctx,
                &label,
                false,
                x - w / 2.0,
                rect.bottom() - 2.0 - m.descent,
            ));
            k += 1.0;
        }
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: ctx.style.border(),
        });
    }
}

/// A time as the ruler writes it: whole numbers without decimals.
fn format_time(t: f64) -> String {
    if (t - t.round()).abs() < 1e-9 {
        format!("{}", t.round())
    } else {
        let s = format!("{t:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

impl NativeShape for TimelineShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let default = Timeline::default();
        let t = el.timeline.as_ref().unwrap_or(&default);
        let mut ops = Vec::new();
        let lw = ctx.style.line_width;
        let i = border_rect(rect, lw);
        let band = timeline_band(t, rect);
        let mut frame = Path::new();
        frame.rect(i);
        let column = (i.left() + NAME_COLUMN).round() + 0.5;
        frame
            .move_to(Point::new(column, i.top()))
            .line_to(Point::new(column, i.bottom()));
        if t.ruler {
            let y = band.bottom().round() + 0.5;
            frame
                .move_to(Point::new(i.left(), y))
                .line_to(Point::new(i.right(), y));
        }
        ops.push(DrawOp::Stroke {
            path: frame,
            stroke: Stroke::solid(ctx.style.line, lw),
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
                (band.center().y + w / 2.0).round(),
            ),
            -FRAC_PI_2,
        ));
        if t.value {
            Self::value_line(ctx, t, rect, &mut ops);
        } else {
            for (k, state) in t.states.iter().enumerate() {
                let y = state_y(t, band, k);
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
        if t.ruler {
            Self::ruler(ctx, t, rect, &mut ops);
        }
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let states = el
            .timeline
            .as_ref()
            .filter(|t| !t.value)
            .map_or(0, |t| t.states.len());
        let mut bold = ctx.style.font.clone();
        bold.bold = true;
        let labels = el
            .timeline
            .iter()
            .flat_map(|t| t.states.iter())
            .map(|s| ctx.fonts.measure(s, &bold))
            .fold(0.0, f64::max);
        let ruler = if el.timeline.as_ref().is_some_and(|t| t.ruler) {
            TimeAxis::RULER
        } else {
            0.0
        };
        Size::new(
            (STATE_LABEL_X + labels + 200.0).ceil(),
            timeline_height(states) + ruler,
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

#[cfg(test)]
mod tests {
    use super::{format_time, timeline_height};
    use crate::TimeAxis;

    #[test]
    fn heights_and_ticks() {
        assert!((timeline_height(2) - 90.0).abs() < 1e-9);
        assert!((timeline_height(3) - 160.0).abs() < 1e-9);
        let axis = TimeAxis {
            start: 0.0,
            end: 194.0,
            ..TimeAxis::default()
        };
        assert!((axis.tick_step(461.0) - 10.0).abs() < 1e-9);
        // A short axis keeps whole units.
        let short = TimeAxis {
            end: 10.0,
            ..TimeAxis::default()
        };
        assert!((short.tick_step(570.0) - 1.0).abs() < 1e-9);
        assert_eq!(format_time(20.0), "20");
        assert_eq!(format_time(2.5), "2.5");
    }
}
