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

    /// Sets navigability (the `Navigable=` style key). The legacy
    /// `...IsNavigable` flag is left as it is: Enterprise Architect sets it
    /// by connector type, not by navigability (an association navigable to
    /// its target keeps `DestIsNavigable` 0).
    pub fn set_navigability(&mut self, navigability: Navigability) {
        self.style.set("Navigable", navigability.as_str());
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
    /// A new connector from `source` to `target` with the values
    /// Enterprise Architect's editor writes for a new connector of its type
    /// (research section 9.2, decision 0014).
    pub fn new(connector_type: ConnectorType, source: ElementId, target: ElementId) -> Self {
        let form = EndForm::of(&connector_type);
        let mut source_end = ConnectorEnd::new(source);
        let mut target_end = ConnectorEnd::new(target);
        source_end.navigable_flag = Some(0);
        target_end.navigable_flag = Some(i64::from(form.target_flag));
        for (end, navigability) in [
            (&mut source_end, form.source),
            (&mut target_end, form.target),
        ] {
            if form.flags {
                end.style.set("Union", "0");
                end.style.set("Derived", "0");
                end.style.set("AllowDuplicates", "0");
            }
            if form.owned {
                end.style.set("Owned", "0");
            }
            end.style.set("Navigable", navigability.as_str());
            if connector_type == ConnectorType::NoteLink {
                // A note link has no ends to speak of: Enterprise Architect
                // leaves their properties empty.
                end.changeable.clear();
                end.containment.clear();
                end.scope.clear();
            }
        }
        // Enterprise Architect draws an interrupt flow as a direct line
        // (`RouteStyle` 1, as both of its example model's interrupt flows
        // are) and a new connector of any other type as a custom line.
        let route_style = if connector_type == ConnectorType::InterruptFlow {
            1
        } else {
            3
        };
        Self {
            id: ConnectorId(0),
            guid: Guid::new_random(),
            virtual_inheritance: if connector_type == ConnectorType::Generalization {
                "0".to_owned()
            } else {
                String::new()
            },
            subtype: String::new(),
            name: String::new(),
            notes: String::new(),
            direction: form.direction,
            connector_type,
            stereotype: String::new(),
            source: source_end,
            target: target_end,
            route_style,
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

    /// Sets an association's direction from the navigability of its ends,
    /// as Enterprise Architect does: `Source -> Destination` when only the
    /// target is navigable, `Destination -> Source` when only the source
    /// is, `Bi-Directional` when both are, else `Unspecified`. Other
    /// connector types keep their direction.
    pub fn sync_direction(&mut self) {
        if self.connector_type != ConnectorType::Association {
            return;
        }
        let navigable = |end: &ConnectorEnd| end.navigability() == Navigability::Navigable;
        self.direction = match (navigable(&self.source), navigable(&self.target)) {
            (true, true) => Direction::BiDirectional,
            (false, true) => Direction::SourceToDestination,
            (true, false) => Direction::DestinationToSource,
            (false, false) => Direction::Unspecified,
        };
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

    /// The guard text of a flow or transition (`PDATA2`). A Message keeps
    /// its call details there instead (see [`Connector::message_label`]),
    /// so it has no guard.
    pub fn guard(&self) -> &str {
        if self.is_message() {
            ""
        } else {
            &self.pdata[1]
        }
    }

    /// `true` for a Message: a `Sequence` or `Collaboration` connector.
    pub fn is_message(&self) -> bool {
        matches!(
            self.connector_type,
            ConnectorType::Sequence | ConnectorType::Collaboration
        )
    }

    /// Whether a Message is a reply: `StateFlags` `IsReturn=true;` on a
    /// communication Message, whose `PDATA4` is its sequence number, and
    /// `PDATA4 = 1` on a sequence Message (observed with Enterprise
    /// Architect 17.2, `docs/research/sequence-storage.md`).
    pub fn is_reply(&self) -> bool {
        if self.connector_type == ConnectorType::Collaboration {
            return KvList::parse(&self.state_flags)
                .get("IsReturn")
                .is_some_and(|v| v.trim() == "true");
        }
        self.pdata[3].trim() == "1"
    }

    /// The sequence number a communication Message shows before its label
    /// (`PDATA4`: `1`, `1.2`); the order (`SeqNo`) when it has none.
    pub fn message_number(&self) -> String {
        let number = self.pdata[3].trim();
        if number.is_empty() {
            self.sequence.to_string()
        } else {
            number.to_owned()
        }
    }

    /// The link a communication Message is drawn along: Enterprise
    /// Architect stores the link's `Connector_ID` in the Message's
    /// `SourceIsAggregate`, and draws a Message without one as a label
    /// only.
    pub fn message_link(&self) -> Option<ConnectorId> {
        let id = self.source.aggregation.code();
        (self.connector_type == ConnectorType::Collaboration && id > 0).then_some(ConnectorId(id))
    }

    /// Sets the link a communication Message is drawn along.
    pub fn set_message_link(&mut self, link: ConnectorId) {
        self.source.aggregation = Aggregation::from_code(link.0);
    }

    /// One key of a Message's call details (`PDATA2`): `retval` (the
    /// return value), `retatt` (the attribute the result is assigned to),
    /// `params` (parameter types of the bound operation) or `paramsDlg`
    /// (their names).
    pub fn message_detail(&self, key: &str) -> Option<String> {
        KvList::parse(&self.pdata[1])
            .get(key)
            .map(|v| v.trim().to_owned())
    }

    /// The label Enterprise Architect 17.2 draws on a Message, observed in
    /// its renders of edited rows (`docs/research/sequence-storage.md`):
    /// `[<retatt>= ]<name>(<arguments>)[: <retval>]`.
    ///
    /// - The name is cut at its first bracket. The arguments are `StyleEx`
    ///   `paramvalues`; without that key they are `PDATA2` `params` (commas
    ///   followed by a space), and without either the name keeps its own
    ///   brackets (`setName(String)`, the signature EA writes for a bound
    ///   operation).
    /// - The return value is `PDATA2` `retval` unless it is empty or `void`;
    ///   the assignment target is `PDATA2` `retatt`.
    /// - A Message without a name has no label. The cached
    ///   `Top_Mid_Label` is not read: EA recomputes the label.
    pub fn message_label(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() {
            return String::new();
        }
        let base = name.find('(').map_or(name, |open| name[..open].trim_end());
        let args = self
            .style_ex
            .get("paramvalues")
            .map(str::to_owned)
            .or_else(|| {
                self.message_detail("params")
                    .map(|p| p.split(',').map(str::trim).collect::<Vec<_>>().join(", "))
            });
        let call = match args {
            Some(args) => format!("{base}({args})"),
            None if name.contains('(') => name.to_owned(),
            None => format!("{name}()"),
        };
        let mut label = String::new();
        if let Some(target) = self.message_detail("retatt").filter(|t| !t.is_empty()) {
            label.push_str(&target);
            label.push_str("= ");
        }
        label.push_str(&call);
        if let Some(value) = self
            .message_detail("retval")
            .filter(|v| !v.is_empty() && v != "void")
        {
            label.push_str(": ");
            label.push_str(&value);
        }
        label
    }

    /// Swaps source and target with their role data (FR-UML-305).
    pub fn reverse(&mut self) {
        std::mem::swap(&mut self.source, &mut self.target);
        self.direction = self.direction.reversed();
    }

    /// Recomputes the cached label texts from roles, multiplicities, name,
    /// stereotype and guard (research section 9.3). A Message caches its
    /// label with a leading space in `Top_Mid_Label` and nothing else, as
    /// Enterprise Architect writes it (a bottom label would be drawn as a
    /// prefix of the Message's label).
    pub fn refresh_labels(&mut self) {
        if self.connector_type == ConnectorType::Collaboration {
            // A communication Message caches `<number>: <label>` in
            // `Top_Start_Label` (every one in Enterprise Architect's
            // example model).
            self.labels = CachedLabels {
                top_start: format!("{}: {}", self.message_number(), self.message_label()),
                ..CachedLabels::default()
            };
            return;
        }
        if self.is_message() {
            self.labels = CachedLabels {
                top_mid: format!(" {}", self.message_label()),
                ..CachedLabels::default()
            };
            return;
        }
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

/// The ends and direction Enterprise Architect writes for a new connector
/// of one type: the majority form of each type in its example model, with
/// the `Navigable=` key that it adds to every end it updates.
struct EndForm {
    /// `Union=0;Derived=0;AllowDuplicates=0;` on both ends.
    flags: bool,
    /// `Owned=0;` on both ends.
    owned: bool,
    /// `Navigable=` of the source end.
    source: Navigability,
    /// `Navigable=` of the target end.
    target: Navigability,
    /// `DestIsNavigable`.
    target_flag: bool,
    direction: Direction,
}

impl EndForm {
    fn of(connector_type: &ConnectorType) -> Self {
        use ConnectorType as T;
        let directed = |target_flag| Self {
            flags: true,
            owned: true,
            source: Navigability::NonNavigable,
            target: Navigability::Navigable,
            target_flag,
            direction: Direction::SourceToDestination,
        };
        match connector_type {
            T::Association | T::Connector => Self {
                source: Navigability::Unspecified,
                target: Navigability::Unspecified,
                direction: Direction::Unspecified,
                ..directed(false)
            },
            T::ControlFlow
            | T::ObjectFlow
            | T::StateFlow
            | T::InterruptFlow
            | T::Generalization
            | T::ProtocolTransition => Self {
                owned: false,
                ..directed(true)
            },
            T::NoteLink => Self {
                flags: false,
                owned: false,
                ..directed(false)
            },
            // Enterprise Architect's editor makes the part's end navigable
            // and leaves the whole's unspecified (its model patterns), so
            // the aggregation is drawn with the diamond alone.
            T::Aggregation => Self {
                source: Navigability::Navigable,
                target: Navigability::Unspecified,
                ..directed(false)
            },
            T::Abstraction
            | T::CommunicationPath
            | T::InformationFlow
            | T::Nesting
            | T::Usage
            | T::UseCase => directed(false),
            // Messages keep the form the sequence storage writes.
            T::Sequence | T::Collaboration => Self {
                source: Navigability::Unspecified,
                ..directed(true)
            },
            _ => directed(true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Aggregation, Connector, Direction, Navigability};
    use crate::codec::KvList;
    use crate::id::{ConnectorId, ElementId};
    use crate::vocab::ConnectorType;

    /// A sequence Message with the given name, `PDATA2` and `StyleEx`.
    fn message(name: &str, details: &str, style: &str) -> Connector {
        let mut c = Connector::new(ConnectorType::Sequence, ElementId(1), ElementId(2));
        name.clone_into(&mut c.name);
        details.clone_into(&mut c.pdata[1]);
        c.style_ex = KvList::parse(style);
        c
    }

    /// The labels Enterprise Architect 17.2 drew for edited Message rows
    /// (`docs/research/sequence-storage.md`, section 2).
    #[test]
    fn message_labels_are_drawn_as_enterprise_architect_draws_them() {
        let cases = [
            (
                "checkout",
                "retval=void;",
                "paramvalues=cart;",
                "checkout(cart)",
            ),
            (
                "place",
                "retval=Order;",
                "paramvalues=cart;",
                "place(cart): Order",
            ),
            (
                "charge",
                "retval=void;",
                "retval=Money;paramvalues=total;",
                "charge(total)",
            ),
            ("ok", "retval=total;", "", "ok(): total"),
            ("ok", "", "", "ok()"),
            (
                "cancel",
                "retval=void;retatt=x;",
                "paramvalues=a;",
                "x= cancel(a)",
            ),
            (
                "confirm(id)",
                "retval=void;",
                "paramvalues=7;",
                "confirm(7)",
            ),
            (
                "send",
                "retval=void;params=array_size;",
                "",
                "send(array_size)",
            ),
            (
                "AddBook(string, string, decimal, bool)",
                "params=string,string,decimal,bool;",
                "",
                "AddBook(string, string, decimal, bool)",
            ),
            ("setName(String)", "retval=void;", "", "setName(String)"),
            ("", "retval=void;", "paramvalues=a;", ""),
        ];
        for (name, details, style, drawn) in cases {
            assert_eq!(
                message(name, details, style).message_label(),
                drawn,
                "{name}"
            );
        }
    }

    /// A sequence Message caches its label in `Top_Mid_Label` with a leading
    /// space and leaves `Btm_Mid_Label` empty: Enterprise Architect draws a
    /// bottom label as a prefix of the label.
    #[test]
    fn a_sequence_message_caches_only_its_top_label() {
        let mut c = message(
            "checkout",
            "retval=void;params=;paramsDlg=;",
            "paramvalues=cart;",
        );
        c.refresh_labels();
        assert_eq!(c.labels.top_mid, " checkout(cart)");
        assert_eq!(c.labels.bottom_mid, "");
        assert_eq!(c.labels.top_start, "");
    }

    /// A communication Message: its number is `PDATA4`, a reply is marked
    /// in `StateFlags` and its link is `SourceIsAggregate` (Enterprise
    /// Architect's example model, diagram "Delete User").
    #[test]
    fn a_communication_message_is_read_as_enterprise_architect_stores_it() {
        let mut c = Connector::new(ConnectorType::Collaboration, ElementId(206), ElementId(163));
        "DeleteUser()".clone_into(&mut c.name);
        "1.1".clone_into(&mut c.pdata[3]);
        "IsReturn=false;".clone_into(&mut c.state_flags);
        c.source.aggregation = Aggregation::from_code(1402);
        assert!(!c.is_reply());
        assert_eq!(c.message_number(), "1.1");
        assert_eq!(c.message_link(), Some(ConnectorId(1402)));
        c.refresh_labels();
        assert_eq!(c.labels.top_start, "1.1: DeleteUser()");
        assert_eq!(c.labels.top_mid, "");
        // PDATA4 = 1 is a number here, not the reply mark.
        "1".clone_into(&mut c.pdata[3]);
        assert!(!c.is_reply());
        "IsReturn=true;".clone_into(&mut c.state_flags);
        assert!(c.is_reply());
        // A sequence Message keeps the reply mark in PDATA4.
        let mut m = message("ok", "", "");
        "1".clone_into(&mut m.pdata[3]);
        assert!(m.is_reply());
        assert_eq!(m.message_link(), None);
    }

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
    fn flows_and_generalizations_write_no_owned_key() {
        for t in [ConnectorType::Generalization, ConnectorType::ControlFlow] {
            let c = Connector::new(t, ElementId(1), ElementId(2));
            assert_eq!(
                c.source.style.to_string(),
                "Union=0;Derived=0;AllowDuplicates=0;Navigable=Non-Navigable;"
            );
            assert_eq!(
                c.target.style.to_string(),
                "Union=0;Derived=0;AllowDuplicates=0;Navigable=Navigable;"
            );
            assert_eq!(c.target.navigable_flag, Some(1));
            assert_eq!(c.direction, Direction::SourceToDestination);
        }
        let g = Connector::new(ConnectorType::Generalization, ElementId(1), ElementId(2));
        assert_eq!(g.virtual_inheritance, "0");
    }

    #[test]
    fn directed_connectors_make_the_source_non_navigable() {
        let c = Connector::new(ConnectorType::Dependency, ElementId(1), ElementId(2));
        assert_eq!(
            c.source.style.to_string(),
            "Union=0;Derived=0;AllowDuplicates=0;Owned=0;Navigable=Non-Navigable;"
        );
        assert_eq!(c.target.navigable_flag, Some(1));
        let a = Connector::new(ConnectorType::Aggregation, ElementId(1), ElementId(2));
        assert_eq!(
            a.source.style.to_string(),
            "Union=0;Derived=0;AllowDuplicates=0;Owned=0;Navigable=Navigable;"
        );
        assert_eq!(a.target.navigability(), Navigability::Unspecified);
        assert_eq!(a.target.navigable_flag, Some(0));
        assert_eq!(a.direction, Direction::SourceToDestination);
    }

    #[test]
    fn note_links_have_no_end_properties() {
        let c = Connector::new(ConnectorType::NoteLink, ElementId(1), ElementId(2));
        assert_eq!(c.direction, Direction::SourceToDestination);
        assert_eq!(c.source.style.to_string(), "Navigable=Non-Navigable;");
        assert_eq!(c.target.navigable_flag, Some(0));
        assert!(c.target.changeable.is_empty() && c.target.scope.is_empty());
    }

    #[test]
    fn an_association_points_where_it_navigates() {
        let mut c = Connector::new(ConnectorType::Association, ElementId(1), ElementId(2));
        c.target.set_navigability(Navigability::Navigable);
        c.sync_direction();
        assert_eq!(c.direction, Direction::SourceToDestination);
        c.source.set_navigability(Navigability::Navigable);
        c.sync_direction();
        assert_eq!(c.direction, Direction::BiDirectional);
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
    fn navigability_is_read_from_the_style_then_the_flag() {
        let mut c = Connector::new(ConnectorType::Association, ElementId(1), ElementId(2));
        c.target.set_navigability(Navigability::Navigable);
        assert_eq!(c.target.navigable_flag, Some(0));
        assert_eq!(c.target.navigability(), Navigability::Navigable);
        c.target.style = KvList::default();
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
