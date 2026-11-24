//! Connectors and their two ends (FR-REPO-152, SRS 3.21).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::codec::{Colorref, KvList};
use crate::id::{ConnectorId, DiagramId, ElementId, Guid};
use crate::vocab::ConnectorType;

/// Connector direction (`t_connector.Direction`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Direction {
    /// `Unspecified`.
    Unspecified,
    /// `Source -> Destination`.
    SourceToDestination,
    /// `Destination -> Source`.
    DestinationToSource,
    /// `Bi-Directional`.
    BiDirectional,
    /// Any other stored value.
    Other(String),
}

impl Direction {
    /// The stored text.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Unspecified => "Unspecified",
            Self::SourceToDestination => "Source -> Destination",
            Self::DestinationToSource => "Destination -> Source",
            Self::BiDirectional => "Bi-Directional",
            Self::Other(other) => other,
        }
    }

    /// The direction for a stored text.
    pub fn parse(text: &str) -> Self {
        match text {
            "Unspecified" => Self::Unspecified,
            "Source -> Destination" => Self::SourceToDestination,
            "Destination -> Source" => Self::DestinationToSource,
            "Bi-Directional" => Self::BiDirectional,
            other => Self::Other(other.to_owned()),
        }
    }

    /// The direction after swapping the two ends.
    #[must_use]
    pub fn reversed(&self) -> Self {
        match self {
            Self::SourceToDestination => Self::DestinationToSource,
            Self::DestinationToSource => Self::SourceToDestination,
            other => other.clone(),
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<String> for Direction {
    fn from(value: String) -> Self {
        Self::parse(&value)
    }
}

impl From<Direction> for String {
    fn from(value: Direction) -> Self {
        value.as_str().to_owned()
    }
}

/// Aggregation kind of a connector end (`SourceIsAggregate`, `DestIsAggregate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Aggregation {
    /// 0.
    None,
    /// 1: shared (hollow diamond).
    Shared,
    /// 2: composite (filled diamond).
    Composite,
    /// Any other stored value.
    Other(i64),
}

impl Aggregation {
    /// The kind for a stored number.
    pub const fn from_code(code: i64) -> Self {
        match code {
            0 => Self::None,
            1 => Self::Shared,
            2 => Self::Composite,
            other => Self::Other(other),
        }
    }

    /// The stored number.
    pub const fn code(self) -> i64 {
        match self {
            Self::None => 0,
            Self::Shared => 1,
            Self::Composite => 2,
            Self::Other(other) => other,
        }
    }
}

/// Navigability of a connector end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Navigability {
    /// `Navigable`.
    Navigable,
    /// `Non-Navigable`.
    NonNavigable,
    /// `Unspecified`.
    Unspecified,
}

impl Navigability {
    /// The text stored in the end style (`Navigable=<text>;`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Navigable => "Navigable",
            Self::NonNavigable => "Non-Navigable",
            Self::Unspecified => "Unspecified",
        }
    }

    /// The navigability for a stored text.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "Navigable" => Some(Self::Navigable),
            "Non-Navigable" => Some(Self::NonNavigable),
            "Unspecified" => Some(Self::Unspecified),
            _ => None,
        }
    }
}

/// One end of a connector: the `Source*` or `Dest*` columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorEnd {
    /// The element at this end (`Start_Object_ID` / `End_Object_ID`).
    pub element: ElementId,
    /// Role name.
    pub role: String,
    /// Role type.
    pub role_type: String,
    /// Role notes.
    pub role_notes: String,
    /// Multiplicity (`...Card`).
    pub multiplicity: String,
    /// Access (`Public`, ...).
    pub access: String,
    /// Containment (`Unspecified`, `Reference`, `Value`).
    pub containment: String,
    /// Aggregation kind.
    pub aggregation: Aggregation,
    /// `...IsOrdered`.
    pub is_ordered: bool,
    /// Qualifier text.
    pub qualifier: String,
    /// Constraint text.
    pub constraint: String,
    /// Legacy navigability integer (`...IsNavigable`); any non zero is true.
    pub navigable_flag: Option<i64>,
    /// End flags: `Union=0;Derived=0;AllowDuplicates=0;Owned=0;Navigable=..;`.
    pub style: KvList,
    /// `...Changeable` (`none`, `frozen`, `addOnly`).
    pub changeable: String,
    /// `...TS`: target scope (`instance`, `classifier`).
    pub scope: String,
    /// End stereotype.
    pub stereotype: String,
    /// Legacy `SourceElement` / `DestElement` text.
    pub legacy_element: String,
}

impl ConnectorEnd {
    /// An end at `element` with the values EA writes for a new connector.
    pub fn new(element: ElementId) -> Self {
        Self {
            element,
            role: String::new(),
            role_type: String::new(),
            role_notes: String::new(),
            multiplicity: String::new(),
            access: "Public".to_owned(),
            containment: "Unspecified".to_owned(),
            aggregation: Aggregation::None,
            is_ordered: false,
            qualifier: String::new(),
            constraint: String::new(),
            navigable_flag: Some(0),
            style: KvList::default(),
            changeable: "none".to_owned(),
            scope: "instance".to_owned(),
            stereotype: String::new(),
            legacy_element: String::new(),
        }
    }

    /// Navigability: the `Navigable=` style key when present, else derived
    /// from the legacy flag.
    pub fn navigability(&self) -> Navigability {
        self.style
            .get("Navigable")
            .and_then(Navigability::parse)
            .unwrap_or(match self.navigable_flag {
                Some(flag) if flag != 0 => Navigability::Navigable,
                _ => Navigability::Unspecified,
            })
    }

    /// Sets navigability in both stored forms, keeping them consistent.
    pub fn set_navigability(&mut self, navigability: Navigability) {
        self.style.set("Navigable", navigability.as_str());
        self.navigable_flag = Some(i64::from(navigability == Navigability::Navigable));
    }

    /// The `Owned` flag (end owned by the opposite classifier).
    pub fn owned(&self) -> bool {
        self.style.get_bool("Owned").unwrap_or(false)
    }

    /// Sets the `Owned` flag.
    pub fn set_owned(&mut self, owned: bool) {
        self.style.set("Owned", if owned { "1" } else { "0" });
    }

    /// The `AllowDuplicates` flag.
    pub fn allow_duplicates(&self) -> bool {
        self.style.get_bool("AllowDuplicates").unwrap_or(false)
    }

    /// The `Derived` flag.
    pub fn derived(&self) -> bool {
        self.style.get_bool("Derived").unwrap_or(false)
    }

    /// The `Union` (derived union) flag.
    pub fn derived_union(&self) -> bool {
        self.style.get_bool("Union").unwrap_or(false)
    }
}

/// The cached label texts EA stores on a connector (research section 9.3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedLabels {
    /// `Top_Start_Label`.
    pub top_start: String,
    /// `Top_Mid_Label`.
    pub top_mid: String,
    /// `Top_End_Label`.
    pub top_end: String,
    /// `Btm_Start_Label`.
    pub bottom_start: String,
    /// `Btm_Mid_Label`.
    pub bottom_mid: String,
    /// `Btm_End_Label`.
    pub bottom_end: String,
}

/// A connector (`t_connector`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connector {
    /// `Connector_ID`.
    pub id: ConnectorId,
    /// `ea_guid`.
    pub guid: Guid,
    /// `Connector_Type`.
    pub connector_type: ConnectorType,
    /// `SubType` (`Weak`/`Strong` for aggregations, ...).
    pub subtype: String,
    /// `Name`.
    pub name: String,
    /// `Notes`.
    pub notes: String,
    /// `Direction`.
    pub direction: Direction,
    /// `Stereotype`: first stereotype.
    pub stereotype: String,
    /// Source end (client).
    pub source: ConnectorEnd,
    /// Target end (supplier).
    pub target: ConnectorEnd,
    /// `RouteStyle`.
    pub route_style: i64,
    /// `LineStyle`.
    pub line_style: i64,
    /// `HeadStyle`.
    pub head_style: i64,
    /// `IsBold`.
    pub is_bold: bool,
    /// `LineColor`.
    pub line_color: Colorref,
    /// `VirtualInheritance` (stored as text).
    pub virtual_inheritance: String,
    /// `LinkAccess`.
    pub link_access: String,
    /// `PDATA1` to `PDATA4`, type specific (guard in `PDATA2` for flows).
    pub pdata: [String; 4],
    /// `PDATA5`: default geometry.
    pub default_geometry: String,
    /// `DiagramID`: owning diagram of a diagram bound connector.
    pub diagram: Option<DiagramId>,
    /// `SeqNo`.
    pub sequence: i64,
    /// `Start_Edge`.
    pub start_edge: i64,
    /// `End_Edge`.
    pub end_edge: i64,
    /// `PtStartX`, `PtStartY`.
    pub start_point: (i64, i64),
    /// `PtEndX`, `PtEndY`.
    pub end_point: (i64, i64),
    /// `IsRoot`.
    pub is_root: bool,
    /// `IsLeaf`.
    pub is_leaf: bool,
    /// `IsSpec`.
    pub is_spec: bool,
    /// `IsSignal`.
    pub is_signal: bool,
    /// `IsStimulus`.
    pub is_stimulus: bool,
    /// `StateFlags`.
    pub state_flags: String,
    /// `ActionFlags`.
    pub action_flags: String,
    /// `EventFlags`.
    pub event_flags: String,
    /// `DispatchAction`.
    pub dispatch_action: String,
    /// `Target2`.
    pub target2: Option<i64>,
    /// `StyleEx`.
    pub style_ex: KvList,
    /// Cached label texts.
    pub labels: CachedLabels,
}

impl Connector {
    /// A new connector from `source` to `target` with the values EA writes
    /// for a new connector (research section 9.2).
    pub fn new(connector_type: ConnectorType, source: ElementId, target: ElementId) -> Self {
        let plain_association = connector_type == ConnectorType::Association;
        let mut source_end = ConnectorEnd::new(source);
        let mut target_end = ConnectorEnd::new(target);
        source_end.navigable_flag = Some(0);
        target_end.navigable_flag = Some(i64::from(!plain_association));
        if !matches!(
            connector_type,
            ConnectorType::Generalization | ConnectorType::ControlFlow
        ) {
            for (end, nav) in [
                (&mut source_end, Navigability::Unspecified),
                (
                    &mut target_end,
                    if plain_association {
                        Navigability::Unspecified
                    } else {
                        Navigability::Navigable
                    },
                ),
            ] {
                end.style.set("Union", "0");
                end.style.set("Derived", "0");
                end.style.set("AllowDuplicates", "0");
                end.style.set("Owned", "0");
                end.style.set("Navigable", nav.as_str());
            }
        }
        Self {
            id: ConnectorId(0),
            guid: Guid::new_random(),
            virtual_inheritance: if connector_type == ConnectorType::Generalization {
                "0".to_owned()
            } else {
                String::new()
            },
            connector_type,
            subtype: String::new(),
            name: String::new(),
            notes: String::new(),
            direction: if plain_association {
                Direction::Unspecified
            } else {
                Direction::SourceToDestination
            },
            stereotype: String::new(),
            source: source_end,
            target: target_end,
            route_style: 3,
            line_style: 0,
            head_style: 0,
            is_bold: false,
            line_color: Colorref::DEFAULT,
            link_access: String::new(),
            pdata: Default::default(),
            default_geometry: String::new(),
            diagram: None,
            sequence: 0,
            start_edge: 0,
            end_edge: 0,
            start_point: (0, 0),
            end_point: (0, 0),
            is_root: false,
            is_leaf: false,
            is_spec: false,
            is_signal: false,
            is_stimulus: false,
            state_flags: String::new(),
            action_flags: String::new(),
            event_flags: String::new(),
            dispatch_action: String::new(),
            target2: Some(0),
            style_ex: KvList::default(),
            labels: CachedLabels::default(),
        }
    }

    /// Sets the aggregation kind the way EA stores it for `Aggregation`
    /// connectors: the diamond on the target end and `SubType` `Weak` or
    /// `Strong` (FR-UML-309).
    pub fn set_aggregation(&mut self, kind: Aggregation) {
        self.target.aggregation = kind;
        self.subtype = match kind {
            Aggregation::Composite => "Strong".to_owned(),
            Aggregation::Shared => "Weak".to_owned(),
            _ => self.subtype.clone(),
        };
    }

    /// The guard text of a flow or transition (`PDATA2`).
    pub fn guard(&self) -> &str {
        &self.pdata[1]
    }

    /// Swaps source and target with their role data (FR-UML-305).
    pub fn reverse(&mut self) {
        std::mem::swap(&mut self.source, &mut self.target);
        self.direction = self.direction.reversed();
    }

    /// Recomputes the cached label texts from roles, multiplicities, name,
    /// stereotype and guard (research section 9.3).
    pub fn refresh_labels(&mut self) {
        let role = |end: &ConnectorEnd| {
            if end.role.is_empty() {
                String::new()
            } else {
                format!("+{}", end.role)
            }
        };
        let mut middle_bottom = String::new();
        if !self.stereotype.is_empty() {
            middle_bottom = format!("\u{ab}{}\u{bb}", self.stereotype);
        }
        if !self.guard().is_empty() {
            middle_bottom = format!("[{}]", self.guard());
        }
        self.labels = CachedLabels {
            top_start: role(&self.source),
            top_mid: self.name.clone(),
            top_end: role(&self.target),
            bottom_start: self.source.multiplicity.clone(),
            bottom_mid: middle_bottom,
            bottom_end: self.target.multiplicity.clone(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::{Aggregation, Connector, Direction, Navigability};
    use crate::id::ElementId;
    use crate::vocab::ConnectorType;

    #[test]
    fn new_association_matches_ea_defaults() {
        let c = Connector::new(ConnectorType::Association, ElementId(1), ElementId(2));
        assert_eq!(c.direction, Direction::Unspecified);
        assert_eq!(c.target.navigable_flag, Some(0));
        assert_eq!(
            c.source.style.to_string(),
            "Union=0;Derived=0;AllowDuplicates=0;Owned=0;Navigable=Unspecified;"
        );
    }

    #[test]
    fn generalization_omits_end_styles() {
        let c = Connector::new(ConnectorType::Generalization, ElementId(1), ElementId(2));
        assert!(c.source.style.is_empty());
        assert_eq!(c.virtual_inheritance, "0");
        assert_eq!(c.direction, Direction::SourceToDestination);
    }

    /// FR-UML-309: composition is a strong aggregation with the diamond on
    /// the target end.
    #[test]
    fn composition_is_stored_on_the_target_end() {
        let mut c = Connector::new(ConnectorType::Aggregation, ElementId(1), ElementId(2));
        c.set_aggregation(Aggregation::Composite);
        assert_eq!(c.subtype, "Strong");
        assert_eq!(c.target.aggregation.code(), 2);
    }

    /// FR-UML-305: reversing swaps ends with their roles.
    #[test]
    fn reverse_swaps_role_data() {
        let mut c = Connector::new(ConnectorType::Dependency, ElementId(1), ElementId(2));
        c.source.role = "client".into();
        c.reverse();
        assert_eq!(c.source.element, ElementId(2));
        assert_eq!(c.target.role, "client");
        assert_eq!(c.direction, Direction::DestinationToSource);
    }

    #[test]
    fn navigability_is_written_in_both_forms() {
        let mut c = Connector::new(ConnectorType::Association, ElementId(1), ElementId(2));
        c.target.set_navigability(Navigability::Navigable);
        assert_eq!(c.target.navigable_flag, Some(1));
        assert_eq!(c.target.navigability(), Navigability::Navigable);
        c.target.style = super::KvList::default();
        c.target.navigable_flag = Some(255);
        assert_eq!(c.target.navigability(), Navigability::Navigable);
    }

    #[test]
    fn labels_are_derived_from_properties() {
        let mut c = Connector::new(ConnectorType::Association, ElementId(1), ElementId(2));
        c.name = "owns".into();
        c.target.role = "items".into();
        c.target.multiplicity = "0..*".into();
        c.refresh_labels();
        assert_eq!(c.labels.top_mid, "owns");
        assert_eq!(c.labels.top_end, "+items");
        assert_eq!(c.labels.bottom_end, "0..*");
    }
}
