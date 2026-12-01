//! Timing diagrams (FR-UML-228 to FR-UML-242): the time axis a diagram
//! shows, read from the stored transitions and messages, shared by the
//! projection and the layout.

use oa_model::{Connector, Diagram, Element};
use oa_notation::TimeAxis;
use oa_repo::ModelRead;

use crate::error::AppResult;

/// `StyleEx` key of a timing diagram message's send time [inferred].
pub(crate) const START_TIME: &str = "StartTime";
/// `StyleEx` key of its receive time [inferred].
pub(crate) const END_TIME: &str = "EndTime";

/// `true` for a timing diagram lifeline (a State or Value Lifeline).
pub(crate) fn is_timeline(e: &Element) -> bool {
    e.element_type.as_str() == "TimeLine"
}

/// `true` for a Value Lifeline: a `TimeLine` of subtype 1 [inferred].
pub(crate) fn is_value_lifeline(e: &Element) -> bool {
    is_timeline(e) && e.subtype == 1
}

/// The send and receive times of a timing diagram message.
pub(crate) fn message_times(c: &Connector) -> (Option<f64>, Option<f64>) {
    let get = |k: &str| {
        c.style_ex
            .get(k)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite())
    };
    let start = get(START_TIME);
    (start, get(END_TIME).or(start))
}

/// The end of the axis for times up to `last`: a fifth more, rounded up
/// to a whole tick, at least 10 [inferred; the baseline lets the user set
/// the range, FR-UML-230].
pub(crate) fn axis_end(last: f64) -> f64 {
    let wanted = (last * 1.2).max(10.0);
    let unit = 10f64.powf(wanted.log10().floor());
    (wanted / unit).ceil() * unit
}

/// The time axis of diagram `d`: from 0 to a little after the last
/// transition or message time.
pub(crate) fn axis(model: &dyn ModelRead, d: &Diagram) -> AppResult<TimeAxis> {
    let mut last: f64 = 0.0;
    for o in model.diagram_objects(d.id)? {
        let e = model.element(o.element)?;
        if !is_timeline(&e) {
            continue;
        }
        if let Some(t) = oa_repo::timeline(&model.cross_references(&e.guid)?) {
            for tr in &t.transitions {
                last = last.max(tr.time);
            }
        }
        for c in model.element_connectors(e.id)? {
            if c.diagram == Some(d.id) {
                let (a, b) = message_times(&c);
                last = last.max(a.unwrap_or(0.0)).max(b.unwrap_or(0.0));
            }
        }
    }
    Ok(TimeAxis {
        start: 0.0,
        end: axis_end(last),
        ..TimeAxis::default()
    })
}

/// The width of a lifeline showing `axis` at the baseline's scale, at
/// least as wide as `exampleofatimingdiagram.png`'s.
#[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
pub(crate) fn lifeline_width(axis: &TimeAxis) -> i64 {
    let span = ((axis.end - axis.start) * TimeAxis::SCALE).max(454.0);
    (axis.offset + span + TimeAxis::RIGHT).round() as i64
}

#[cfg(test)]
mod tests {
    use super::axis_end;

    #[test]
    fn axis_ends_on_a_round_time() {
        assert!((axis_end(75.0) - 90.0).abs() < 1e-9);
        assert!((axis_end(0.0) - 10.0).abs() < 1e-9);
        assert!((axis_end(160.0) - 200.0).abs() < 1e-9);
        assert!((axis_end(4.0) - 10.0).abs() < 1e-9);
    }
}
