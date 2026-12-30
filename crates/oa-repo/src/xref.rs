//! `t_xref` cross references read as they are stored, and the element
//! partitions (regions) some of them carry (research section 10).
//!
//! The rows themselves are observed in every sample file (stereotype
//! lists, custom properties, diagram properties). The partition payload is
//! observed on the lifelines of timing diagrams, in Enterprise Architect
//! 17.2's example model and in rows it writes: `@PAR;Name=..;Size=..;
//! GUID=..;@ENDPAR;` blocks (`docs/research/timing-diagrams.md`). Combined
//! Fragment operands, State regions and Loop/Conditional Node partitions
//! are read with the same grammar and the automation interface's
//! `Partition` keys (`Name`, `Size`, `Operator`, `Note`); see
//! `docs/decisions/0007`.

use oa_model::codec::KvList;

/// One `t_xref` row owned by an item.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrossReference {
    /// Record kind (`Name`): `Stereotypes`, `CustomProperties`,
    /// `Partitions` and others.
    pub name: String,
    /// Owner kind (`Type`): `element property`, `diagram properties`, ...
    pub kind: String,
    /// Payload (`Description`).
    pub description: String,
    /// Target GUID or `<none>` (`Supplier`).
    pub supplier: String,
    /// `Behavior` column.
    pub behavior: String,
}

/// The `Name` of the cross reference that lists an element's partitions.
pub const PARTITIONS: &str = "Partitions";

/// One partition of an element: a Combined Fragment operand, a State
/// region, a Loop or Conditional Node partition, an Activity region
/// [inferred encoding].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredPartition {
    /// Name: the operand guard or region name.
    pub name: String,
    /// Extent across the dividing direction in pixels.
    pub size: Option<f64>,
    /// Operator (partition type), usually empty.
    pub operator: String,
    /// Free text note.
    pub note: String,
    /// The partition's own GUID (`GUID`), which Enterprise Architect
    /// gives the states of a timing diagram lifeline; empty when absent.
    pub guid: String,
}

/// Splits `@TAG;<inner>@ENDTAG;` blocks of any tag into their key lists;
/// `None` when the text does not follow the grammar.
fn blocks(text: &str) -> Option<Vec<KvList>> {
    let mut rest = text.trim();
    let mut out = Vec::new();
    while !rest.is_empty() {
        let after_at = rest.strip_prefix('@')?;
        let (tag, after_tag) = after_at.split_once(';')?;
        if tag.is_empty() || tag.starts_with("END") {
            return None;
        }
        let close = format!("@END{tag};");
        let end = after_tag.find(close.as_str())?;
        out.push(KvList::parse(&after_tag[..end]));
        rest = after_tag[end + close.len()..].trim_start();
    }
    Some(out)
}

/// The name Enterprise Architect stores for a partition without one (an
/// operand without a guard).
pub const ANONYMOUS: &str = "<anonymous>";

/// The partitions an element's cross references list, **top to bottom**
/// (left to right when side by side); empty when there is no
/// `Partitions` record or it does not parse.
///
/// Enterprise Architect stores the list bottom first, with a `Size` on
/// every entry (observed on every partition of its example model and in
/// its renders, `docs/research/sequence-storage.md`). Open Architect 0.1
/// stored it top first and left the last entry without a `Size`; a list
/// whose last entry has no `Size` is read in that order (decision 0006).
/// A partition named `<anonymous>` has no name.
pub fn partitions(refs: &[CrossReference]) -> Vec<StoredPartition> {
    let blocks = refs
        .iter()
        .filter(|r| r.name == PARTITIONS)
        .find_map(|r| blocks(&r.description))
        .unwrap_or_default();
    let top_first = blocks.last().is_some_and(|kv| kv.get("Size").is_none());
    let mut parts: Vec<StoredPartition> = blocks
        .into_iter()
        .map(|kv| StoredPartition {
            name: kv
                .get("Name")
                .filter(|n| n.trim() != ANONYMOUS)
                .unwrap_or_default()
                .to_owned(),
            size: kv
                .get("Size")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .filter(|s| s.is_finite() && *s > 0.0),
            operator: kv.get("Operator").unwrap_or_default().to_owned(),
            note: kv.get("Note").unwrap_or_default().to_owned(),
            guid: kv.get("GUID").unwrap_or_default().to_owned(),
        })
        .collect();
    if !top_first {
        parts.reverse();
    }
    parts
}

/// The `Partitions` payload of `parts` (top to bottom, as [`partitions`]
/// returns them) the way Enterprise Architect writes it: bottom first, one
/// `@PAR;Name=..;Size=..;GUID=..;@ENDPAR;` block per partition, `Size=0`
/// for a partition without a size, `<anonymous>` for one without a name.
/// A partition without a GUID keeps the GUID of the partition of the same
/// name in `previous` (the stored partitions) or gets a new one.
/// Characters of the grammar in a name (`;`, `=`, `@`) are replaced by
/// spaces, since the encoding has no escape.
pub fn partitions_text(parts: &[StoredPartition], previous: &[StoredPartition]) -> String {
    use std::fmt::Write as _;
    let clean = |s: &str| s.replace([';', '=', '@'], " ");
    let mut used: Vec<&str> = Vec::new();
    let mut out = String::new();
    for p in parts.iter().rev() {
        let name = clean(&p.name);
        let name = if name.trim().is_empty() {
            ANONYMOUS.to_owned()
        } else {
            name
        };
        let _ = write!(
            out,
            "@PAR;Name={name};Size={};",
            p.size.map_or(0.0, f64::round)
        );
        let guid = if p.guid.is_empty() {
            previous
                .iter()
                .find(|q| {
                    q.name == p.name && !q.guid.is_empty() && !used.contains(&q.guid.as_str())
                })
                .map_or_else(
                    || oa_model::Guid::new_random().to_string(),
                    |q| q.guid.clone(),
                )
        } else {
            p.guid.clone()
        };
        if let Some(q) = previous.iter().find(|q| q.guid == guid) {
            used.push(q.guid.as_str());
        }
        let _ = write!(out, "GUID={};", clean(&guid));
        if !p.operator.is_empty() {
            let _ = write!(out, "Operator={};", clean(&p.operator));
        }
        if !p.note.is_empty() {
            let _ = write!(out, "Note={};", clean(&p.note));
        }
        out.push_str("@ENDPAR;");
    }
    out
}

/// The `Name` of the cross reference in which Open Architect 0.1 wrote a
/// timing diagram lifeline's states and transitions, before the stored
/// form was observed in Enterprise Architect's files. Read when an
/// element has no states and transitions of its own; never written
/// (decision 0006).
pub const LEGACY_TIMELINE: &str = "Timeline";

/// The states and transitions of a timing diagram State or Value Lifeline,
/// as Enterprise Architect stores them (observed in its example model and
/// in projects it builds, `docs/research/timing-diagrams.md`):
///
/// - the states (the values of a Value Lifeline) are the element's
///   `Partitions` cross reference, one `@PAR;Name=..;Size=40;@ENDPAR;`
///   block per state, **bottom to top**;
/// - the transitions are the element's `t_object.RunState`, one
///   `@VAR;Variable=<state>;Value=<time>;Op==;[Event=..;][DConst=..;]
///   [TConst=..;]@ENDVAR;` block per transition, **latest first**. The
///   constraints are stored without their braces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredTimeline {
    /// States (or values), top to bottom.
    pub states: Vec<String>,
    /// Transitions in time order (ties in the order they were added).
    pub transitions: Vec<StoredTransition>,
}

/// One transition of a timing diagram lifeline.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredTransition {
    /// When it happens (`Value`), in the diagram's time units.
    pub time: f64,
    /// The state it changes to (`Variable`).
    pub state: String,
    /// The event that causes it (`Event`).
    pub event: String,
    /// Time constraint without braces (`TConst`), `t..t+3`.
    pub time_constraint: String,
    /// Duration constraint on the state entered, without braces
    /// (`DConst`), `d..d*3`.
    pub duration_constraint: String,
}

/// The extent Enterprise Architect writes for each timeline state
/// (`Size=40`); it does not affect the drawing.
const STATE_SIZE: f64 = 40.0;

/// `text` without one pair of enclosing braces: Enterprise Architect adds
/// them when it draws a constraint.
pub fn unbraced(text: &str) -> &str {
    let t = text.trim();
    t.strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .map_or(t, str::trim)
}

/// Like [`blocks`], keeping each block's tag.
fn tagged_blocks(text: &str) -> Option<Vec<(String, KvList)>> {
    let mut rest = text.trim();
    let mut out = Vec::new();
    while !rest.is_empty() {
        let after_at = rest.strip_prefix('@')?;
        let (tag, after_tag) = after_at.split_once(';')?;
        if tag.is_empty() || tag.starts_with("END") {
            return None;
        }
        let close = format!("@END{tag};");
        let end = after_tag.find(close.as_str())?;
        out.push((tag.to_owned(), KvList::parse(&after_tag[..end])));
        rest = after_tag[end + close.len()..].trim_start();
    }
    Some(out)
}

fn parse_time(text: Option<&str>) -> f64 {
    text.and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

/// The timeline of an element with run state `run_state` and cross
/// references `refs`: the stored form Enterprise Architect writes, or,
/// when the element has neither states nor transitions in that form, the
/// `Timeline` record Open Architect 0.1 wrote.
pub fn timeline(run_state: &str, refs: &[CrossReference]) -> StoredTimeline {
    let mut t = StoredTimeline {
        states: partitions(refs).into_iter().map(|p| p.name).collect(),
        transitions: Vec::new(),
    };
    if let Some(blocks) = tagged_blocks(run_state) {
        for (tag, kv) in blocks.into_iter().rev() {
            if tag != "VAR" {
                continue;
            }
            let get = |k: &str| kv.get(k).unwrap_or_default().to_owned();
            t.transitions.push(StoredTransition {
                time: parse_time(kv.get("Value")),
                state: get("Variable"),
                event: get("Event"),
                time_constraint: get("TConst"),
                duration_constraint: get("DConst"),
            });
        }
    }
    if t.states.is_empty()
        && t.transitions.is_empty()
        && let Some(legacy) = legacy_timeline(refs)
    {
        return legacy;
    }
    // A stable sort keeps transitions at the same time in the order they
    // were added.
    t.transitions.sort_by(|a, b| a.time.total_cmp(&b.time));
    t
}

/// The `Timeline` record of Open Architect 0.1: `@STATE;Name=..;@ENDSTATE;`
/// blocks top to bottom, then `@TX;Time=..;State=..;...@ENDTX;` blocks.
fn legacy_timeline(refs: &[CrossReference]) -> Option<StoredTimeline> {
    let blocks = refs
        .iter()
        .filter(|r| r.name == LEGACY_TIMELINE)
        .find_map(|r| tagged_blocks(&r.description))?;
    let mut t = StoredTimeline::default();
    for (tag, kv) in blocks {
        let get = |k: &str| kv.get(k).unwrap_or_default().to_owned();
        match tag.as_str() {
            "STATE" => t.states.push(get("Name")),
            "TX" => t.transitions.push(StoredTransition {
                time: parse_time(kv.get("Time")),
                state: get("State"),
                event: get("Event"),
                time_constraint: unbraced(&get("TimeConstraint")).to_owned(),
                duration_constraint: unbraced(&get("DurationConstraint")).to_owned(),
            }),
            _ => {}
        }
    }
    t.transitions.sort_by(|a, b| a.time.total_cmp(&b.time));
    Some(t)
}

/// The `Partitions` payload of a timeline's states as Enterprise
/// Architect writes them: bottom to top, each with `Size=40` and a GUID of
/// its own. A state keeps the GUID it has in `previous` (the stored
/// partitions); a new state gets a new one.
pub fn timeline_states_text(t: &StoredTimeline, previous: &[StoredPartition]) -> String {
    let parts: Vec<StoredPartition> = t
        .states
        .iter()
        .map(|s| StoredPartition {
            name: s.clone(),
            size: Some(STATE_SIZE),
            ..StoredPartition::default()
        })
        .collect();
    partitions_text(&parts, previous)
}

/// The `RunState` of a timeline's transitions: latest first, as
/// Enterprise Architect writes them, constraints without braces.
/// Characters of the grammar in a text (`;`, `=`, `@`) are replaced by
/// spaces, since the encoding has no escape.
pub fn timeline_run_state(t: &StoredTimeline) -> String {
    use std::fmt::Write as _;
    let clean = |s: &str| s.replace([';', '=', '@'], " ");
    let mut ordered: Vec<&StoredTransition> = t.transitions.iter().collect();
    ordered.sort_by(|a, b| a.time.total_cmp(&b.time));
    let mut out = String::new();
    for tx in ordered.into_iter().rev() {
        let _ = write!(
            out,
            "@VAR;Variable={};Value={};Op==;",
            clean(&tx.state),
            tx.time
        );
        for (k, v) in [
            ("Event", tx.event.trim()),
            ("DConst", unbraced(&tx.duration_constraint)),
            ("TConst", unbraced(&tx.time_constraint)),
        ] {
            if !v.is_empty() {
                let _ = write!(out, "{k}={};", clean(v));
            }
        }
        out.push_str("@ENDVAR;");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        CrossReference, LEGACY_TIMELINE, PARTITIONS, StoredPartition, StoredTimeline,
        StoredTransition, partitions, partitions_text, timeline, timeline_run_state,
        timeline_states_text,
    };

    /// The "User" State Lifeline of Enterprise Architect's example timing
    /// diagram, as it stores it: states bottom to top, transitions latest
    /// first, constraints without braces.
    #[test]
    fn reads_the_stored_form_of_enterprise_architect() {
        let refs = [record(
            "@PAR;Name=Idle;Size=40;@ENDPAR;@PAR;Name=WaitCard;Size=40;@ENDPAR;\
             @PAR;Name=WaitAccess;Size=40;@ENDPAR;",
        )];
        let run_state = "@VAR;Variable=Idle;Value=70;Op==;Event=OK;TConst=t..t+3;@ENDVAR;\
                         @VAR;Variable=WaitAccess;Value=60;Op==;@ENDVAR;\
                         @VAR;Variable=WaitCard;Value=20;Op==;Event=Code;DConst=d..d*3;@ENDVAR;\
                         @VAR;Variable=Idle;Value=0;Op==;Event=Start;@ENDVAR;";
        let t = timeline(run_state, &refs);
        assert_eq!(t.states, ["WaitAccess", "WaitCard", "Idle"]);
        let times: Vec<f64> = t.transitions.iter().map(|tr| tr.time).collect();
        assert_eq!(times, [0.0, 20.0, 60.0, 70.0]);
        assert_eq!(t.transitions[0].event, "Start");
        assert_eq!(t.transitions[1].state, "WaitCard");
        assert_eq!(t.transitions[1].duration_constraint, "d..d*3");
        assert_eq!(t.transitions[3].time_constraint, "t..t+3");
        // Times as Enterprise Architect writes them.
        let odd = "@VAR;Variable=b;Value=1.66666666666667E-03;Op==;@ENDVAR;\
                   @VAR;Variable=a;Value=00;Op==;@ENDVAR;";
        let t = timeline(odd, &[]);
        assert!((t.transitions[1].time - 0.001_666_666_666_666_67).abs() < 1e-12);
        assert!(t.transitions[0].time.abs() < 1e-12);
    }

    /// What Open Architect writes is what Enterprise Architect writes, and
    /// reads back the same.
    #[test]
    fn writes_the_stored_form_of_enterprise_architect() {
        let t = StoredTimeline {
            states: vec!["State 1".into(), "State 2".into(), "State 3".into()],
            transitions: vec![
                StoredTransition {
                    time: 0.0,
                    state: "State 1".into(),
                    ..StoredTransition::default()
                },
                StoredTransition {
                    time: 20.0,
                    state: "State 2".into(),
                    duration_constraint: "{Duration Constraint}".into(),
                    time_constraint: "Time Constraint".into(),
                    ..StoredTransition::default()
                },
                StoredTransition {
                    time: 90.0,
                    state: "State 3".into(),
                    event: "Event".into(),
                    ..StoredTransition::default()
                },
            ],
        };
        // A state keeps its GUID, a new one gets one.
        let previous = partitions(&[record(
            "@PAR;Name=State 2;Size=40;GUID={9458CF36-47E7-4a64-9210-4EB238BA4CF8};@ENDPAR;",
        )]);
        let states = timeline_states_text(&t, &previous);
        let parts = partitions(&[record(&states)]);
        let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["State 1", "State 2", "State 3"]);
        assert!(parts.iter().all(|p| p.size == Some(40.0)));
        assert_eq!(parts[1].guid, "{9458CF36-47E7-4a64-9210-4EB238BA4CF8}");
        assert!(parts[0].guid.starts_with('{') && parts[0].guid != parts[2].guid);
        assert!(states.starts_with("@PAR;Name=State 3;Size=40;GUID={"));
        let run_state = timeline_run_state(&t);
        assert_eq!(
            run_state,
            "@VAR;Variable=State 3;Value=90;Op==;Event=Event;@ENDVAR;\
             @VAR;Variable=State 2;Value=20;Op==;DConst=Duration Constraint;\
             TConst=Time Constraint;@ENDVAR;@VAR;Variable=State 1;Value=0;Op==;@ENDVAR;"
        );
        let back = timeline(&run_state, &[record(&states)]);
        assert_eq!(back.states, t.states);
        assert_eq!(
            back.transitions[1].duration_constraint,
            "Duration Constraint"
        );
        assert_eq!(back.transitions[2].event, "Event");
    }

    /// Projects written by Open Architect 0.1 keep their timelines.
    #[test]
    fn reads_the_timeline_record_of_open_architect_0_1() {
        let legacy = CrossReference {
            name: LEGACY_TIMELINE.to_owned(),
            description: "@STATE;Name=Idle;@ENDSTATE;@STATE;Name=Has Card;@ENDSTATE;\
                          @TX;Time=22.5;State=Has Card;Event=insert;\
                          DurationConstraint={d..d*3};@ENDTX;"
                .to_owned(),
            ..CrossReference::default()
        };
        let t = timeline("", std::slice::from_ref(&legacy));
        assert_eq!(t.states, ["Idle", "Has Card"]);
        assert!((t.transitions[0].time - 22.5).abs() < 1e-12);
        assert_eq!(t.transitions[0].duration_constraint, "d..d*3");
        // The stored form wins over the old record.
        let t = timeline(
            "@VAR;Variable=Idle;Value=0;Op==;@ENDVAR;",
            &[legacy, record("@PAR;Name=Idle;Size=40;@ENDPAR;")],
        );
        assert_eq!(t.states, ["Idle"]);
        assert_eq!(t.transitions.len(), 1);
    }

    /// What [`partitions_text`] writes, [`partitions`] reads back: bottom
    /// first, every entry with a size and a GUID, as Enterprise Architect
    /// writes it.
    #[test]
    fn partitions_round_trip() {
        let parts = vec![
            StoredPartition {
                name: "x > 0".to_owned(),
                size: Some(60.0),
                ..StoredPartition::default()
            },
            StoredPartition {
                name: "else; really".to_owned(),
                ..StoredPartition::default()
            },
            StoredPartition::default(),
        ];
        let previous = [StoredPartition {
            name: "x > 0".to_owned(),
            guid: "{A}".to_owned(),
            ..StoredPartition::default()
        }];
        let text = partitions_text(&parts, &previous);
        assert!(
            text.starts_with("@PAR;Name=<anonymous>;Size=0;GUID={"),
            "{text}"
        );
        assert!(
            text.ends_with("@PAR;Name=x > 0;Size=60;GUID={A};@ENDPAR;"),
            "{text}"
        );
        let back = partitions(&[record(&text)]);
        assert_eq!(back.len(), 3);
        assert_eq!(back[0].name, "x > 0");
        assert_eq!(back[0].size, Some(60.0));
        assert_eq!(back[0].guid, "{A}");
        assert_eq!(back[1].name, "else  really");
        assert_eq!(back[1].size, None);
        assert_eq!(back[2].name, "");
    }

    /// Enterprise Architect's example model, diagram "doReadUSB": the
    /// `[bValid]` operand is drawn on top, the anonymous one below it.
    #[test]
    fn enterprise_architect_stores_partitions_bottom_first() {
        let parts = partitions(&[record(
            "@PAR;Name=<anonymous>;Size=81;@ENDPAR;@PAR;Name=bValid;Size=110;@ENDPAR;",
        )]);
        let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["bValid", ""]);
        assert_eq!(parts[0].size, Some(110.0));
        // A Loop Node's sections.
        let parts = partitions(&[record(
            "@PAR;Name=Body;Size=40;GUID={1};@ENDPAR;@PAR;Name=Test;Size=111;GUID={2};@ENDPAR;\
             @PAR;Name=Setup;Size=40;GUID={3};@ENDPAR;",
        )]);
        let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Setup", "Test", "Body"]);
    }

    /// Open Architect 0.1 wrote the list top first and left the last entry
    /// without a size (decision 0006).
    #[test]
    fn partitions_of_open_architect_0_1_are_read_top_first() {
        let parts = partitions(&[record(
            "@PAR;Name=card accepted;Size=140;@ENDPAR;@PAR;Name=else;@ENDPAR;",
        )]);
        let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["card accepted", "else"]);
        let parts = partitions(&[record("@PAR;Name=Upper;@ENDPAR;@PAR;Name=Lower;@ENDPAR;")]);
        assert_eq!(parts[0].name, "Upper");
    }

    fn record(description: &str) -> CrossReference {
        CrossReference {
            name: PARTITIONS.to_owned(),
            kind: "element property".to_owned(),
            description: description.to_owned(),
            ..CrossReference::default()
        }
    }

    /// FR-UML-209, FR-UML-210: operands with guards and sizes, top first.
    #[test]
    fn fr_uml_209_partitions_list_operands_in_order() {
        let refs = [record(
            "@PAR;Name=else;Size=40;@ENDPAR;@PAR;Name=x > 0;Size=60;GUID={A};@ENDPAR;",
        )];
        let parts = partitions(&refs);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].name, "x > 0");
        assert_eq!(parts[0].size, Some(60.0));
        assert_eq!(parts[1].name, "else");
    }

    #[test]
    fn other_records_and_bad_payloads_give_no_partitions() {
        let mut stereo = record("@STEREO;Name=x;@ENDSTEREO;");
        stereo.name = "Stereotypes".to_owned();
        assert_eq!(partitions(&[stereo]), Vec::new());
        assert_eq!(partitions(&[record("Name=x;")]), Vec::new());
        assert_eq!(partitions(&[record("@PAR;Name=x;")]), Vec::new());
        let parts = partitions(&[record("@PAR;Name=y;Size=abc;@ENDPAR;")]);
        assert_eq!(parts[0].size, None);
    }
}
