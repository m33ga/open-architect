//! Diagram geometry and the style strings of diagram objects and links
//! (research sections 13 and 14).
//!
//! Coordinates in the model are y-down: the origin is the diagram's top left
//! corner and y grows downward. EA stores y values negated (`RectTop -203`
//! means 203 units below the top), so conversion is a plain negation in both
//! directions and therefore lossless.

use std::fmt;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::color::Colorref;
use super::kv::KvList;

/// A point in diagram units, y-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct DiagramPoint {
    /// Distance from the left edge.
    pub x: i64,
    /// Distance from the top edge, growing downward.
    pub y: i64,
}

impl DiagramPoint {
    /// A point from its coordinates.
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

/// An axis aligned rectangle in diagram units, y-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct DiagramRect {
    /// Left edge.
    pub left: i64,
    /// Top edge.
    pub top: i64,
    /// Right edge.
    pub right: i64,
    /// Bottom edge.
    pub bottom: i64,
}

impl DiagramRect {
    /// A rectangle from its position and size.
    pub const fn from_xywh(x: i64, y: i64, width: i64, height: i64) -> Self {
        Self {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }

    /// A rectangle from EA's stored `RectTop`, `RectLeft`, `RectRight`,
    /// `RectBottom` (y values negative downward).
    pub const fn from_ea(top: i64, left: i64, right: i64, bottom: i64) -> Self {
        Self {
            left,
            top: -top,
            right,
            bottom: -bottom,
        }
    }

    /// The stored `(RectTop, RectLeft, RectRight, RectBottom)` values.
    pub const fn to_ea(self) -> (i64, i64, i64, i64) {
        (-self.top, self.left, self.right, -self.bottom)
    }

    /// Width (`right - left`).
    pub const fn width(self) -> i64 {
        self.right - self.left
    }

    /// Height (`bottom - top`).
    pub const fn height(self) -> i64 {
        self.bottom - self.top
    }

    /// Returns `true` when the two rectangles share interior area.
    pub const fn intersects(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

/// A label box in the colon separated sub-grammar used by link label slots
/// and the `LBL` key of an object style:
/// `CX=..:CY=..:OX=..:OY=..:HDN=..:BLD=..:ITA=..:UND=..:CLR=..:ALN=..:DIR=..:ROT=..`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelBox {
    fields: KvList,
}

impl LabelBox {
    /// Parses a label slot value.
    pub fn parse(text: &str) -> Self {
        Self {
            fields: KvList::parse_with(text, ':'),
        }
    }

    /// A label box of the given size at its default position, with every
    /// field Enterprise Architect writes for a link label.
    pub fn sized(width: i64, height: i64) -> Self {
        Self::parse(&format!(
            "CX={width}:CY={height}:OX=0:OY=0:HDN=0:BLD=0:ITA=0:UND=0:CLR=-1:ALN=0:DIR=0:ROT=0"
        ))
    }

    /// Sets the stored size (the text extent Enterprise Architect measured).
    pub fn set_size(&mut self, width: i64, height: i64) {
        self.fields.set("CX", width.to_string());
        self.fields.set("CY", height.to_string());
    }

    /// Label box width.
    pub fn width(&self) -> Option<i64> {
        self.fields.get_int("CX")
    }

    /// Label box height.
    pub fn height(&self) -> Option<i64> {
        self.fields.get_int("CY")
    }

    /// Offset from the default anchor.
    pub fn offset(&self) -> (i64, i64) {
        (
            self.fields.get_int("OX").unwrap_or(0),
            self.fields.get_int("OY").unwrap_or(0),
        )
    }

    /// Sets the offset from the default anchor.
    pub fn set_offset(&mut self, x: i64, y: i64) {
        self.fields.set("OX", x.to_string());
        self.fields.set("OY", y.to_string());
    }

    /// Hidden flag (`HDN`).
    pub fn hidden(&self) -> bool {
        self.fields.get_bool("HDN").unwrap_or(false)
    }

    /// Sets the hidden flag.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.fields.set("HDN", if hidden { "1" } else { "0" });
    }

    /// Bold flag (`BLD`).
    pub fn bold(&self) -> bool {
        self.fields.get_bool("BLD").unwrap_or(false)
    }

    /// Italic flag (`ITA`).
    pub fn italic(&self) -> bool {
        self.fields.get_bool("ITA").unwrap_or(false)
    }

    /// Underline flag (`UND`).
    pub fn underline(&self) -> bool {
        self.fields.get_bool("UND").unwrap_or(false)
    }

    /// Text colour (`CLR`).
    pub fn color(&self) -> Option<Colorref> {
        self.fields.get_int("CLR").map(Colorref)
    }

    /// Alignment (`ALN`): 0 left, 1 centre, 2 right.
    pub fn alignment(&self) -> Option<i64> {
        self.fields.get_int("ALN")
    }

    /// Rotation (`ROT`).
    pub fn rotation(&self) -> Option<i64> {
        self.fields.get_int("ROT")
    }

    /// The raw sub-key list.
    pub fn fields(&self) -> &KvList {
        &self.fields
    }
}

impl fmt::Display for LabelBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fields.fmt(f)
    }
}

/// Typed appearance overrides of a diagram object. `None` means "no override"
/// (the key is absent); `Some(Colorref::DEFAULT)` means the key is present
/// with EA's default marker.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appearance {
    /// Fill colour (`BCol`).
    pub fill: Option<Colorref>,
    /// Font colour (`BFol`).
    pub font_color: Option<Colorref>,
    /// Border colour (`LCol`).
    pub line_color: Option<Colorref>,
    /// Border width (`LWth`), -1 default.
    pub line_width: Option<i64>,
    /// Font face (`font`).
    pub font: Option<String>,
    /// Font size (`fontsz`), 0 default.
    pub font_size: Option<i64>,
    /// Bold font (`bold`).
    pub bold: Option<bool>,
    /// Italic font (`italic`).
    pub italic: Option<bool>,
    /// Underlined font (`ul`).
    pub underline: Option<bool>,
    /// Hide the stereotype or type icon (`HideIcon`).
    pub hide_icon: Option<bool>,
}

fn flag(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

/// `t_diagramobjects.ObjectStyle`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObjectStyle(pub KvList);

impl ObjectStyle {
    /// Parses a stored style.
    pub fn parse(text: &str) -> Self {
        Self(KvList::parse(text))
    }

    /// The style EA writes for a new placement: `DUID=<id>;`.
    pub fn with_duid(duid: &str) -> Self {
        let mut list = KvList::default();
        list.set("DUID", duid);
        Self(list)
    }

    /// The diagram unique id of this placement (the first `DUID`, which is
    /// the one link `SOID`/`EOID` values refer to).
    pub fn duid(&self) -> Option<&str> {
        self.0.get("DUID")
    }

    /// The label box of an embedded element (`LBL`).
    pub fn label(&self) -> Option<LabelBox> {
        self.0.get("LBL").map(LabelBox::parse)
    }

    /// The typed appearance overrides.
    pub fn appearance(&self) -> Appearance {
        let s = &self.0;
        Appearance {
            fill: s.get_int("BCol").map(Colorref),
            font_color: s.get_int("BFol").map(Colorref),
            line_color: s.get_int("LCol").map(Colorref),
            line_width: s.get_int("LWth"),
            font: s.get("font").map(str::to_owned),
            font_size: s.get_int("fontsz"),
            bold: s.get_bool("bold"),
            italic: s.get_bool("italic"),
            underline: s.get_bool("ul"),
            hide_icon: s.get_bool("HideIcon"),
        }
    }

    /// Writes appearance overrides: `Some` sets the key, `None` removes it.
    /// Keys whose typed value does not change keep their exact text.
    pub fn set_appearance(&mut self, appearance: &Appearance) {
        if &self.appearance() == appearance {
            return;
        }
        let current = self.appearance();
        let s = &mut self.0;
        let mut put = |key: &str, old: Option<String>, new: Option<String>| {
            if old == new {
                return;
            }
            match new {
                Some(value) => s.set(key, value),
                None => {
                    s.remove(key);
                }
            }
        };
        let num = |c: Option<Colorref>| c.map(|c| c.0.to_string());
        put("BCol", num(current.fill), num(appearance.fill));
        put("BFol", num(current.font_color), num(appearance.font_color));
        put("LCol", num(current.line_color), num(appearance.line_color));
        let int = |v: Option<i64>| v.map(|v| v.to_string());
        put("LWth", int(current.line_width), int(appearance.line_width));
        put("font", current.font.clone(), appearance.font.clone());
        put("fontsz", int(current.font_size), int(appearance.font_size));
        let b = |v: Option<bool>| v.map(|v| flag(v).to_owned());
        put("bold", b(current.bold), b(appearance.bold));
        put("italic", b(current.italic), b(appearance.italic));
        put("ul", b(current.underline), b(appearance.underline));
        put("HideIcon", b(current.hide_icon), b(appearance.hide_icon));
    }
}

impl fmt::Display for ObjectStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Connector line styles (`DiagramLink.LineStyle`, `Mode=` in the link style,
/// `t_connector.RouteStyle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LineStyle {
    /// 1: straight line between the ends.
    Direct,
    /// 2: automatic routing.
    AutoRouting,
    /// 3: custom line with user bend points.
    Custom,
    /// 4: tree, vertical.
    TreeVertical,
    /// 5: tree, horizontal.
    TreeHorizontal,
    /// 6: lateral, vertical.
    LateralVertical,
    /// 7: lateral, horizontal.
    LateralHorizontal,
    /// 8: orthogonal, square corners.
    OrthogonalSquare,
    /// 9: orthogonal, rounded corners.
    OrthogonalRounded,
    /// Any other stored value, kept as is.
    Other(i64),
}

impl LineStyle {
    /// The style for a stored number.
    pub const fn from_code(code: i64) -> Self {
        match code {
            1 => Self::Direct,
            2 => Self::AutoRouting,
            3 => Self::Custom,
            4 => Self::TreeVertical,
            5 => Self::TreeHorizontal,
            6 => Self::LateralVertical,
            7 => Self::LateralHorizontal,
            8 => Self::OrthogonalSquare,
            9 => Self::OrthogonalRounded,
            other => Self::Other(other),
        }
    }

    /// The stored number.
    pub const fn code(self) -> i64 {
        match self {
            Self::Direct => 1,
            Self::AutoRouting => 2,
            Self::Custom => 3,
            Self::TreeVertical => 4,
            Self::TreeHorizontal => 5,
            Self::LateralVertical => 6,
            Self::LateralHorizontal => 7,
            Self::OrthogonalSquare => 8,
            Self::OrthogonalRounded => 9,
            Self::Other(other) => other,
        }
    }
}

/// `t_diagramlinks.Style`:
/// `Mode=<line style>;EOID=<target DUID>;SOID=<source DUID>;Color=..;LWidth=..;`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LinkStyle(pub KvList);

impl LinkStyle {
    /// Parses a stored style.
    pub fn parse(text: &str) -> Self {
        Self(KvList::parse(text))
    }

    /// The style EA writes for a fresh link.
    pub fn new(source_duid: &str, target_duid: &str) -> Self {
        let mut list = KvList::default();
        list.set("Mode", "3");
        list.set("EOID", target_duid);
        list.set("SOID", source_duid);
        list.set("Color", "-1");
        list.set("LWidth", "0");
        Self(list)
    }

    /// Line style (`Mode`).
    pub fn line_style(&self) -> Option<LineStyle> {
        self.0.get_int("Mode").map(LineStyle::from_code)
    }

    /// Sets the line style.
    pub fn set_line_style(&mut self, style: LineStyle) {
        self.0.set("Mode", style.code().to_string());
    }

    /// DUID of the source placement (`SOID`).
    pub fn source_duid(&self) -> Option<&str> {
        self.0.get("SOID")
    }

    /// DUID of the target placement (`EOID`).
    pub fn target_duid(&self) -> Option<&str> {
        self.0.get("EOID")
    }

    /// Line colour (`Color`).
    pub fn color(&self) -> Option<Colorref> {
        self.0.get_int("Color").map(Colorref)
    }

    /// Sets the line colour.
    pub fn set_color(&mut self, color: Colorref) {
        self.0.set("Color", color.0.to_string());
    }

    /// Line width (`LWidth`).
    pub fn width(&self) -> Option<i64> {
        self.0.get_int("LWidth")
    }

    /// Sets the line width.
    pub fn set_width(&mut self, width: i64) {
        self.0.set("LWidth", width.to_string());
    }

    /// Tree orientation (`TREE`: `V`, `H`, `LV`, `LH`).
    pub fn tree(&self) -> Option<&str> {
        self.0.get("TREE")
    }

    /// Hidden labels flag (`Hidden`).
    pub fn labels_hidden(&self) -> bool {
        self.0.get_bool("Hidden").unwrap_or(false)
    }
}

impl fmt::Display for LinkStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The eight label slots of a link, in EA's stored order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LabelSlot {
    /// `LLB`: source bottom (source multiplicity).
    SourceBottom,
    /// `LLT`: source top (source role).
    SourceTop,
    /// `LMT`: middle top (name).
    MiddleTop,
    /// `LMB`: middle bottom (stereotype, guard).
    MiddleBottom,
    /// `LRT`: target top (target role).
    TargetTop,
    /// `LRB`: target bottom (target multiplicity).
    TargetBottom,
    /// `IRHS`: purpose not established.
    Irhs,
    /// `ILHS`: purpose not established.
    Ilhs,
}

impl LabelSlot {
    /// All slots in stored order.
    pub const ALL: [Self; 8] = [
        Self::SourceBottom,
        Self::SourceTop,
        Self::MiddleTop,
        Self::MiddleBottom,
        Self::TargetTop,
        Self::TargetBottom,
        Self::Irhs,
        Self::Ilhs,
    ];

    /// The stored key.
    pub const fn key(self) -> &'static str {
        match self {
            Self::SourceBottom => "LLB",
            Self::SourceTop => "LLT",
            Self::MiddleTop => "LMT",
            Self::MiddleBottom => "LMB",
            Self::TargetTop => "LRT",
            Self::TargetBottom => "LRB",
            Self::Irhs => "IRHS",
            Self::Ilhs => "ILHS",
        }
    }
}

/// Side of the source element a link leaves (`EDGE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Edge {
    /// 1.
    Top,
    /// 2.
    Right,
    /// 3.
    Bottom,
    /// 4.
    Left,
    /// Any other value.
    Other(i64),
}

impl Edge {
    /// The edge for a stored number.
    pub const fn from_code(code: i64) -> Self {
        match code {
            1 => Self::Top,
            2 => Self::Right,
            3 => Self::Bottom,
            4 => Self::Left,
            other => Self::Other(other),
        }
    }

    /// The stored number.
    pub const fn code(self) -> i64 {
        match self {
            Self::Top => 1,
            Self::Right => 2,
            Self::Bottom => 3,
            Self::Left => 4,
            Self::Other(other) => other,
        }
    }
}

/// `t_diagramlinks.Geometry` (and `t_connector.PDATA5`):
/// `<point part>$<label part>`, both `key=value;` lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkGeometry {
    points: KvList,
    labels: Option<KvList>,
}

impl LinkGeometry {
    /// Parses a stored geometry; every input round trips.
    pub fn parse(text: &str) -> Self {
        match text.split_once('$') {
            Some((points, labels)) => Self {
                points: KvList::parse(points),
                labels: Some(KvList::parse(labels)),
            },
            None => Self {
                points: KvList::parse(text),
                labels: None,
            },
        }
    }

    /// The geometry EA writes for a fresh link leaving the source on `edge`.
    pub fn new(edge: Edge) -> Self {
        let mut points = KvList::default();
        for key in ["SX", "SY", "EX", "EY"] {
            points.set(key, "0");
        }
        points.set("EDGE", edge.code().to_string());
        let mut labels = KvList::default();
        for slot in LabelSlot::ALL {
            labels.set(slot.key(), "");
        }
        Self {
            points,
            labels: Some(labels),
        }
    }

    /// Sets the source edge the line leaves (`EDGE`).
    pub fn set_edge(&mut self, edge: Edge) {
        self.points.set("EDGE", edge.code().to_string());
    }

    /// Start offset from the centre of the source, y-down.
    pub fn start_offset(&self) -> (i64, i64) {
        (
            self.points.get_int("SX").unwrap_or(0),
            -self.points.get_int("SY").unwrap_or(0),
        )
    }

    /// End offset from the centre of the target, y-down.
    pub fn end_offset(&self) -> (i64, i64) {
        (
            self.points.get_int("EX").unwrap_or(0),
            -self.points.get_int("EY").unwrap_or(0),
        )
    }

    /// Sets both end offsets (y-down).
    pub fn set_offsets(&mut self, start: (i64, i64), end: (i64, i64)) {
        self.points.set("SX", start.0.to_string());
        self.points.set("SY", (-start.1).to_string());
        self.points.set("EX", end.0.to_string());
        self.points.set("EY", (-end.1).to_string());
    }

    /// The vertical offset of a sequence diagram Message from the position
    /// Enterprise Architect gives it (`SY`, positive upwards); 0 when absent.
    pub fn sequence_offset(&self) -> i64 {
        self.points.get_int("SY").unwrap_or(0)
    }

    /// Sets the vertical offset of a sequence diagram Message (`SY`, and the
    /// same `EY` for its end), or removes the offsets when it is 0.
    pub fn set_sequence_offset(&mut self, offset: i64) {
        if offset == 0 {
            for key in ["SX", "SY", "EX", "EY"] {
                self.points.remove(key);
            }
        } else {
            self.points.set("SX", "0");
            self.points.set("SY", offset.to_string());
            self.points.set("EX", "0");
            self.points.set("EY", offset.to_string());
        }
    }

    /// Adds the eight empty label slots when there is no label part.
    #[must_use]
    pub fn with_label_slots(mut self) -> Self {
        if self.labels.is_none() {
            let mut labels = KvList::default();
            for slot in LabelSlot::ALL {
                labels.set(slot.key(), "");
            }
            self.labels = Some(labels);
        }
        self
    }

    /// The source edge the line leaves.
    pub fn edge(&self) -> Option<Edge> {
        self.points.get_int("EDGE").map(Edge::from_code)
    }

    /// The label box stored in `slot`; `None` when the slot is empty (default
    /// position) or absent.
    pub fn label(&self, slot: LabelSlot) -> Option<LabelBox> {
        self.labels
            .as_ref()?
            .get(slot.key())
            .filter(|v| !v.is_empty())
            .map(LabelBox::parse)
    }

    /// Stores a label box (`None` resets the slot to the default position).
    pub fn set_label(&mut self, slot: LabelSlot, label: Option<&LabelBox>) {
        let labels = self.labels.get_or_insert_with(KvList::default);
        labels.set(
            slot.key(),
            label.map_or_else(String::new, ToString::to_string),
        );
    }

    /// The raw point part.
    pub fn points(&self) -> &KvList {
        &self.points
    }
}

impl fmt::Display for LinkGeometry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.points.fmt(f)?;
        if let Some(labels) = &self.labels {
            write!(f, "${labels}")?;
        }
        Ok(())
    }
}

/// `t_diagramlinks.Path`: bend points as `x:y;` in stored coordinates.
///
/// The text is kept verbatim; [`LinkPath::waypoints`] decodes it to y-down
/// points when it follows the grammar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LinkPath(String);

impl LinkPath {
    /// Wraps a stored path.
    pub fn parse(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The path for the given y-down bend points.
    pub fn from_waypoints(points: &[DiagramPoint]) -> Self {
        let mut text = String::new();
        for p in points {
            let _ = write!(text, "{}:{};", p.x, -p.y);
        }
        Self(text)
    }

    /// The bend points, y-down; `None` when the text is not `x:y;` pairs.
    pub fn waypoints(&self) -> Option<Vec<DiagramPoint>> {
        let mut points = Vec::new();
        for piece in self.0.split(';') {
            if piece.is_empty() {
                continue;
            }
            let (x, y) = piece.split_once(':')?;
            let x: i64 = x.trim().parse().ok()?;
            let y: i64 = y.trim().parse().ok()?;
            points.push(DiagramPoint::new(x, -y));
        }
        Some(points)
    }

    /// `true` when there are no bend points.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for LinkPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        Appearance, Colorref, DiagramPoint, DiagramRect, Edge, LabelBox, LabelSlot, LineStyle,
        LinkGeometry, LinkPath, LinkStyle, ObjectStyle,
    };

    /// FR-REPO-150: EA's negative y coordinates map to a y-down rectangle.
    #[test]
    fn rect_converts_from_negative_y() {
        let r = DiagramRect::from_ea(-203, 100, 283, -295);
        assert_eq!(r, DiagramRect::from_xywh(100, 203, 183, 92));
        assert_eq!(r.to_ea(), (-203, 100, 283, -295));
    }

    #[test]
    fn object_style_reads_overrides() {
        let style = ObjectStyle::parse(
            " DUID=661F85A8;NSL=0;BFol=-1;LCol=255;LWth=2;fontsz=0;bold=1;BCol=65535;DUID=7A1B25BD;",
        );
        assert_eq!(style.duid(), Some("661F85A8"));
        let a = style.appearance();
        assert_eq!(a.fill, Some(Colorref::from_rgb(255, 255, 0)));
        assert_eq!(a.line_color, Some(Colorref(255)));
        assert_eq!(a.line_width, Some(2));
        assert_eq!(a.bold, Some(true));
        assert_eq!(a.italic, None);
    }

    #[test]
    fn set_appearance_touches_only_changed_keys() {
        let text = "DUID=0A0B0C0D;BCol=-1;HideIcon=0;NSL=0;";
        let mut style = ObjectStyle::parse(text);
        let same = style.appearance();
        style.set_appearance(&same);
        assert_eq!(style.to_string(), text);
        style.set_appearance(&Appearance {
            fill: Some(Colorref(255)),
            hide_icon: None,
            ..same
        });
        assert_eq!(style.to_string(), "DUID=0A0B0C0D;BCol=255;NSL=0;");
    }

    #[test]
    fn link_style_fresh_form() {
        let style = LinkStyle::new("AAAA0001", "BBBB0002");
        assert_eq!(
            style.to_string(),
            "Mode=3;EOID=BBBB0002;SOID=AAAA0001;Color=-1;LWidth=0;"
        );
        assert_eq!(style.line_style(), Some(LineStyle::Custom));
        assert_eq!(style.source_duid(), Some("AAAA0001"));
    }

    #[test]
    fn geometry_fresh_form_and_label_slots() {
        let mut g = LinkGeometry::new(Edge::Bottom);
        assert_eq!(
            g.to_string(),
            "SX=0;SY=0;EX=0;EY=0;EDGE=3;$LLB=;LLT=;LMT=;LMB=;LRT=;LRB=;IRHS=;ILHS=;"
        );
        assert_eq!(g.label(LabelSlot::MiddleTop), None);
        let mut label = LabelBox::parse("CX=50:CY=16:OX=0:OY=0:HDN=0:");
        label.set_offset(5, -7);
        g.set_label(LabelSlot::MiddleTop, Some(&label));
        let back = LinkGeometry::parse(&g.to_string());
        assert_eq!(back.label(LabelSlot::MiddleTop).unwrap().offset(), (5, -7));
    }

    #[test]
    fn geometry_offsets_are_y_down() {
        let g = LinkGeometry::parse("SX=92;SY=0;EX=0;EY=35;EDGE=2;$LLB=;");
        assert_eq!(g.start_offset(), (92, 0));
        assert_eq!(g.end_offset(), (0, -35));
        assert_eq!(g.edge(), Some(Edge::Right));
    }

    #[test]
    fn path_decodes_waypoints() {
        let path = LinkPath::parse("391:-283;391:-353;");
        assert_eq!(
            path.waypoints().unwrap(),
            vec![DiagramPoint::new(391, 283), DiagramPoint::new(391, 353)]
        );
        assert_eq!(
            LinkPath::from_waypoints(&path.waypoints().unwrap()).to_string(),
            "391:-283;391:-353;"
        );
        assert_eq!(LinkPath::parse("junk").waypoints(), None);
    }

    proptest! {
        /// FR-REPO-151: geometry, style and object style strings round trip.
        #[test]
        fn link_strings_round_trip(text in ".*") {
            prop_assert_eq!(LinkGeometry::parse(&text).to_string(), text.clone());
            prop_assert_eq!(LinkStyle::parse(&text).to_string(), text.clone());
            prop_assert_eq!(ObjectStyle::parse(&text).to_string(), text.clone());
            prop_assert_eq!(LinkPath::parse(&text).to_string(), text);
        }

        #[test]
        fn waypoints_round_trip(points in proptest::collection::vec((-5000i64..5000, -5000i64..5000), 0..6)) {
            let points: Vec<DiagramPoint> = points.into_iter().map(|(x, y)| DiagramPoint::new(x, y)).collect();
            prop_assert_eq!(LinkPath::from_waypoints(&points).waypoints(), Some(points));
        }

        #[test]
        fn rect_conversion_is_lossless(t in any::<i32>(), l in any::<i32>(), r in any::<i32>(), b in any::<i32>()) {
            let ea = (i64::from(t), i64::from(l), i64::from(r), i64::from(b));
            prop_assert_eq!(DiagramRect::from_ea(ea.0, ea.1, ea.2, ea.3).to_ea(), ea);
        }
    }
}
