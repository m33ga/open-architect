//! `t_xref` cross references read as they are stored, and the element
//! partitions (regions) some of them carry (research section 10).
//!
//! The rows themselves are observed in every sample file (stereotype
//! lists, custom properties, diagram properties). The partition payload is
//! not: none of the sample files holds a Combined Fragment operand, State
//! region or Loop/Conditional Node partition. Its reading here is inferred
//! from the automation interface's `Partition` class (`Name`, `Size`,
//! `Operator`, `Note`) and the `@TAG;key=value;...@ENDTAG;` block grammar
//! that the observed stereotype lists use; see `docs/decisions/0007`.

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

/// The `Name` of the cross reference that lists an element's partitions
/// [inferred].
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

/// The partitions an element's cross references list, in stored order;
/// empty when there is no `Partitions` record or it does not parse.
pub fn partitions(refs: &[CrossReference]) -> Vec<StoredPartition> {
    refs.iter()
        .filter(|r| r.name == PARTITIONS)
        .find_map(|r| blocks(&r.description))
        .unwrap_or_default()
        .into_iter()
        .map(|kv| StoredPartition {
            name: kv.get("Name").unwrap_or_default().to_owned(),
            size: kv
                .get("Size")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .filter(|s| s.is_finite() && *s > 0.0),
            operator: kv.get("Operator").unwrap_or_default().to_owned(),
            note: kv.get("Note").unwrap_or_default().to_owned(),
        })
        .collect()
}

/// The `Partitions` payload of `parts`, in the grammar [`partitions`]
/// reads: one `@PAR;Name=..;Size=..;@ENDPAR;` block per partition
/// [inferred encoding]. Characters of the grammar in a name (`;`, `=`,
/// `@`) are replaced by spaces, since the encoding has no escape.
pub fn partitions_text(parts: &[StoredPartition]) -> String {
    use std::fmt::Write as _;
    let clean = |s: &str| s.replace([';', '=', '@'], " ");
    let mut out = String::new();
    for p in parts {
        let _ = write!(out, "@PAR;Name={};", clean(&p.name));
        if let Some(size) = p.size {
            let _ = write!(out, "Size={};", size.round());
        }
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

/// The `Name` of the cross reference that holds a timing diagram
/// lifeline's states and transitions [inferred].
pub const TIMELINE: &str = "Timeline";

/// The states and transitions of a timing diagram State or Value Lifeline
/// [inferred encoding]: the automation interface's `Transitions`
/// collection (`TxTime`, `TxState`, `Event`, `TimeConstraint`,
/// `DurationConstraint`) and the states of the Timeline Properties
/// dialog, written in the `@TAG;key=value;...@ENDTAG;` grammar of the
/// other cross references: one `@STATE;Name=..;@ENDSTATE;` block per
/// state, top to bottom, then one `@TX;...@ENDTX;` block per transition.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredTimeline {
    /// States (or values), top to bottom.
    pub states: Vec<String>,
    /// Transitions in stored order.
    pub transitions: Vec<StoredTransition>,
}

/// One transition of a timing diagram lifeline.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoredTransition {
    /// When it happens (`TxTime`), in the diagram's time units.
    pub time: f64,
    /// The state it changes to (`TxState`).
    pub state: String,
    /// The event that causes it.
    pub event: String,
    /// Time constraint, `{t..t+3}`.
    pub time_constraint: String,
    /// Duration constraint on the state entered, `{d..d*3}`.
    pub duration_constraint: String,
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

/// The timeline an element's cross references hold, if any.
pub fn timeline(refs: &[CrossReference]) -> Option<StoredTimeline> {
    let blocks = refs
        .iter()
        .filter(|r| r.name == TIMELINE)
        .find_map(|r| tagged_blocks(&r.description))?;
    let mut t = StoredTimeline::default();
    for (tag, kv) in blocks {
        let get = |k: &str| kv.get(k).unwrap_or_default().to_owned();
        match tag.as_str() {
            "STATE" => t.states.push(get("Name")),
            "TX" => t.transitions.push(StoredTransition {
                time: kv
                    .get("Time")
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.0),
                state: get("State"),
                event: get("Event"),
                time_constraint: get("TimeConstraint"),
                duration_constraint: get("DurationConstraint"),
            }),
            _ => {}
        }
    }
    Some(t)
}

/// The `Timeline` payload of `t` in the grammar [`timeline`] reads; empty
/// for a timeline without states and transitions.
pub fn timeline_text(t: &StoredTimeline) -> String {
    use std::fmt::Write as _;
    let clean = |s: &str| s.replace([';', '=', '@'], " ");
    let mut out = String::new();
    for s in &t.states {
        let _ = write!(out, "@STATE;Name={};@ENDSTATE;", clean(s));
    }
    for tx in &t.transitions {
        let _ = write!(out, "@TX;Time={};State={};", tx.time, clean(&tx.state));
        for (k, v) in [
            ("Event", &tx.event),
            ("TimeConstraint", &tx.time_constraint),
            ("DurationConstraint", &tx.duration_constraint),
        ] {
            if !v.is_empty() {
                let _ = write!(out, "{k}={};", clean(v));
            }
        }
        out.push_str("@ENDTX;");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        CrossReference, PARTITIONS, StoredPartition, StoredTimeline, StoredTransition, TIMELINE,
        partitions, partitions_text, timeline, timeline_text,
    };

    /// What [`timeline_text`] writes, [`timeline`] reads back.
    #[test]
    fn timeline_round_trip() {
        let t = StoredTimeline {
            states: vec!["Idle".into(), "Has Card".into()],
            transitions: vec![StoredTransition {
                time: 22.5,
                state: "Has Card".into(),
                event: "insert".into(),
                duration_constraint: "{d..d*3}".into(),
                ..StoredTransition::default()
            }],
        };
        let refs = [CrossReference {
            name: TIMELINE.to_owned(),
            description: timeline_text(&t),
            ..CrossReference::default()
        }];
        assert_eq!(timeline(&refs), Some(t));
    }

    /// What [`partitions_text`] writes, [`partitions`] reads back.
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
        ];
        let text = partitions_text(&parts);
        let back = partitions(&[record(&text)]);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0], parts[0]);
        assert_eq!(back[1].name, "else  really");
        assert_eq!(back[1].size, None);
    }

    fn record(description: &str) -> CrossReference {
        CrossReference {
            name: PARTITIONS.to_owned(),
            kind: "element property".to_owned(),
            description: description.to_owned(),
            ..CrossReference::default()
        }
    }

    /// FR-UML-209, FR-UML-210: operands with guards and sizes.
    #[test]
    fn fr_uml_209_partitions_list_operands_in_order() {
        let refs = [record(
            "@PAR;Name=x > 0;Size=60;GUID={A};@ENDPAR;@PAR;Name=else;Size=40;@ENDPAR;",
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
