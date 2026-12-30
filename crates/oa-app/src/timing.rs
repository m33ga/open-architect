//! Timing diagrams (FR-UML-228 to FR-UML-242) as Enterprise Architect
//! stores them (`docs/research/timing-diagrams.md`): the time axis in the diagram's
//! `StyleEx`, a lifeline's states and transitions with the element (see
//! [`oa_repo::StoredTimeline`]), a message's times in its `StyleEx`.

use oa_model::{Connector, Diagram, Element};
use oa_notation::TimeAxis;
use oa_repo::{ModelRead, StoredTimeline};

use crate::error::AppResult;

/// Connector `StyleEx` key of a timing diagram message's send time.
pub(crate) const SEND_TIME: &str = "SEQTS";
/// Its receive time.
pub(crate) const RECEIVE_TIME: &str = "SEQTE";
/// The keys Open Architect 0.1 wrote for the two times; still read.
const LEGACY_TIMES: (&str, &str) = ("StartTime", "EndTime");

/// Diagram `StyleEx` key of the first time of the axis.
const LOW: &str = "TDurLow";
/// The last time of the axis.
const HIGH: &str = "TDurHigh";
/// The unit written at the left of the ruler, `Time (ms)`.
const UNIT: &str = "TDurUnit";
/// `1` hides the ruler and the ticks.
const HIDE: &str = "TDurHide";
/// Distance of the start of the axis from the left edge of a lifeline.
const START_POS: &str = "StartPos";

/// The time axis keys Enterprise Architect writes on a new timing
/// diagram, in its order.
const AXIS_DEFAULTS: [(&str, &str); 6] = [
    (LOW, "0"),
    (HIGH, "100"),
    (UNIT, ""),
    (HIDE, "0"),
    (START_POS, "80"),
    ("TimeIntervalList", ""),
];

/// Size Enterprise Architect gives a new lifeline.
pub(crate) const DEFAULT_WIDTH: i64 = 390;
/// Height Enterprise Architect gives a new lifeline.
pub(crate) const DEFAULT_HEIGHT: i64 = 90;
/// Pixels per time unit of a new lifeline on a new diagram: 300 px for
/// the default axis of 100 units.
const DEFAULT_SCALE: f64 = 3.0;

/// `true` for a timing diagram lifeline (a State or Value Lifeline).
pub(crate) fn is_timeline(e: &Element) -> bool {
    e.element_type.as_str() == "TimeLine"
}

/// `true` for a Value Lifeline: a `TimeLine` of subtype 1.
pub(crate) fn is_value_lifeline(e: &Element) -> bool {
    is_timeline(e) && e.subtype == 1
}

/// The stored states and transitions of lifeline `e`.
pub(crate) fn timeline(model: &dyn ModelRead, e: &Element) -> AppResult<StoredTimeline> {
    Ok(oa_repo::timeline(
        &e.run_state,
        &model.cross_references(&e.guid)?,
    ))
}

/// The send and receive times of a timing diagram message.
pub(crate) fn message_times(c: &Connector) -> (Option<f64>, Option<f64>) {
    let get = |k: &str| {
        c.style_ex
            .get(k)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite())
    };
    let start = get(SEND_TIME).or_else(|| get(LEGACY_TIMES.0));
    let end = get(RECEIVE_TIME).or_else(|| get(LEGACY_TIMES.1));
    (start, end.or(start))
}

/// Stores the send and receive times of a timing diagram message as
/// Enterprise Architect does (`SEQTE=..;SEQTS=..;`).
pub(crate) fn set_message_times(c: &mut Connector, send: f64, receive: f64) {
    c.style_ex.set(RECEIVE_TIME, receive.to_string());
    c.style_ex.set(SEND_TIME, send.to_string());
}

/// Connector `StyleEx` key of the state a timing diagram message's
/// target enters when it is received.
const TARGET_STATE: &str = "SEQTX";
/// Connector edge of a message end on the top border of its lifeline.
const TOP_EDGE: i64 = 1;
/// Connector edge of a message end on the bottom border of its lifeline.
const BOTTOM_EDGE: i64 = 3;

/// Stores what Enterprise Architect keeps for a message on timing
/// diagram `d` besides its times: `SubType` `Timing`, `PDATA2` `void`,
/// the state its target enters at the transition its end goes to
/// (`SEQTX`), and the
/// borders its ends leave from (`Start_Edge`, `End_Edge` and the
/// `EDGE` of `PDATA5`: the bottom of the upper lifeline, the top of the
/// lower one).
pub(crate) fn finish_message(
    model: &dyn ModelRead,
    d: &Diagram,
    c: &mut Connector,
) -> AppResult<()> {
    "Timing".clone_into(&mut c.subtype);
    "void".clone_into(&mut c.pdata[1]);
    let (_, receive) = message_times(c);
    if let Some(receive) = receive {
        let target = model.element(c.target.element)?;
        let stored = timeline(model, &target)?;
        // The end goes to the nearest transition when the time lies
        // between two (oa_notation::timeline_receive_time).
        let before = stored
            .transitions
            .iter()
            .rev()
            .find(|tr| tr.time <= receive);
        let after = stored.transitions.iter().find(|tr| tr.time >= receive);
        let entered = match (before, after) {
            (Some(b), Some(a)) if receive - b.time < a.time - receive => Some(b),
            (Some(_), Some(a)) => Some(a),
            (b, _) => b,
        }
        .map(|tr| tr.state.clone());
        match entered {
            Some(state) => c.style_ex.set(TARGET_STATE, state),
            None => {
                c.style_ex.remove(TARGET_STATE);
            }
        }
    }
    let objects = model.diagram_objects(d.id)?;
    let top = |e| objects.iter().find(|o| o.element == e).map(|o| o.rect.top);
    if let (Some(source), Some(target)) = (top(c.source.element), top(c.target.element)) {
        let down = source <= target;
        (c.start_edge, c.end_edge) = if down {
            (BOTTOM_EDGE, TOP_EDGE)
        } else {
            (TOP_EDGE, BOTTOM_EDGE)
        };
        c.default_geometry = with_edge(&c.default_geometry, c.start_edge);
    }
    Ok(())
}

/// Link geometry (`PDATA5`) `geometry` with its `EDGE` set to `edge`,
/// keeping the rest (moved labels); Enterprise Architect's default
/// geometry when it is empty.
fn with_edge(geometry: &str, edge: i64) -> String {
    let value = format!("EDGE={edge};");
    if geometry.trim().is_empty() {
        return format!("SX=0;SY=0;EX=0;EY=0;{value}");
    }
    let mut out = String::new();
    let mut replaced = false;
    for part in geometry.split_inclusive(';') {
        if !replaced && part.starts_with("EDGE=") {
            out.push_str(&value);
            replaced = true;
        } else {
            out.push_str(part);
        }
    }
    if !replaced {
        out = format!("{value}{out}");
    }
    out
}

/// Gives a new timing diagram the time axis keys Enterprise Architect
/// writes: 0 to 100, starting 80 px into each lifeline.
pub(crate) fn set_default_axis(d: &mut Diagram) {
    for (k, v) in AXIS_DEFAULTS {
        if d.style_ex.get(k).is_none() {
            d.style_ex.set(k, v);
        }
    }
}

/// The time axis of diagram `d`, from its `StyleEx`; Enterprise
/// Architect's defaults where a key is missing.
pub(crate) fn axis(d: &Diagram) -> TimeAxis {
    let num = |k: &str| {
        d.style_ex
            .get(k)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite())
    };
    let defaults = TimeAxis::default();
    let start = num(LOW).unwrap_or(defaults.start);
    let end = num(HIGH).unwrap_or(defaults.end);
    TimeAxis {
        start,
        end: if end > start { end } else { start + 1.0 },
        offset: num(START_POS).unwrap_or(defaults.offset).max(0.0),
        unit: d.style_ex.get(UNIT).unwrap_or_default().trim().to_owned(),
        hidden: d.style_ex.get_bool(HIDE).unwrap_or(false),
    }
}

/// Sets the end of diagram `d`'s axis.
pub(crate) fn set_axis_end(d: &mut Diagram, end: f64) {
    set_default_axis(d);
    d.style_ex.set(HIGH, end.to_string());
}

/// The latest transition or message time of the lifelines on diagram `d`.
pub(crate) fn latest_time(model: &dyn ModelRead, d: &Diagram) -> AppResult<Option<f64>> {
    let mut last: Option<f64> = None;
    let mut see = |t: f64| last = Some(last.map_or(t, |l| l.max(t)));
    for o in model.diagram_objects(d.id)? {
        let e = model.element(o.element)?;
        if !is_timeline(&e) {
            continue;
        }
        for tr in timeline(model, &e)?.transitions {
            see(tr.time);
        }
        for c in model.element_connectors(e.id)? {
            if c.diagram == Some(d.id) {
                let (a, b) = message_times(&c);
                a.into_iter().chain(b).for_each(&mut see);
            }
        }
    }
    Ok(last)
}

/// The end of an axis that shows times up to `last`: a fifth more,
/// rounded up to a whole tick, at least 10.
pub(crate) fn axis_end(last: f64) -> f64 {
    let wanted = (last * 1.2).max(10.0);
    let unit = 10f64.powf(wanted.log10().floor());
    (wanted / unit).ceil() * unit
}

/// The width of a lifeline that shows `axis` at the scale of a new
/// lifeline on a new diagram, at least a new lifeline's width.
#[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
pub(crate) fn lifeline_width(axis: &TimeAxis) -> i64 {
    let span = (axis.end - axis.start) * DEFAULT_SCALE;
    ((axis.offset + span + TimeAxis::RIGHT).round() as i64).max(DEFAULT_WIDTH)
}

#[cfg(test)]
mod tests {
    use oa_model::{Diagram, DiagramType, PackageId};

    use super::{axis, axis_end, lifeline_width, set_default_axis};

    #[test]
    fn axis_ends_on_a_round_time() {
        assert!((axis_end(75.0) - 90.0).abs() < 1e-9);
        assert!((axis_end(0.0) - 10.0).abs() < 1e-9);
        assert!((axis_end(160.0) - 200.0).abs() < 1e-9);
        assert!((axis_end(4.0) - 10.0).abs() < 1e-9);
    }

    /// FR-UML-230, FR-UML-231: the axis keys of Enterprise Architect's
    /// example timing diagram.
    #[test]
    fn reads_the_axis_enterprise_architect_stores() {
        let mut d = Diagram::new(DiagramType::parse("Timing"), "T", PackageId(1));
        d.style_ex = oa_model::codec::KvList::parse(
            "SuppressFOC=1;TDurLow=0;TDurHigh=190;TDurUnit=Time (ms);TDurHide=0;StartPos=80;\
             TimeIntervalList=;",
        );
        let a = axis(&d);
        assert!((a.end - 190.0).abs() < 1e-9);
        assert_eq!(a.unit, "Time (ms)");
        assert!(!a.hidden);
        assert!((a.offset - 80.0).abs() < 1e-9);
        // A new diagram gets Enterprise Architect's defaults, and a new
        // lifeline its default width.
        let mut d = Diagram::new(DiagramType::parse("Timing"), "T", PackageId(1));
        d.style_ex = oa_model::codec::KvList::default();
        set_default_axis(&mut d);
        assert_eq!(
            d.style_ex.to_string(),
            "TDurLow=0;TDurHigh=100;TDurUnit=;TDurHide=0;StartPos=80;TimeIntervalList=;"
        );
        // Enterprise Architect writes the axis keys after `SuppressFOC`.
        let d = Diagram::new(DiagramType::parse("Timing"), "T", PackageId(1));
        assert!(d.style_ex.to_string().contains(
            "SuppressFOC=1;TDurLow=0;TDurHigh=100;TDurUnit=;TDurHide=0;StartPos=80;\
             TimeIntervalList=;INT_ARGS=;"
        ));
        assert_eq!(lifeline_width(&axis(&d)), 390);
    }
}
