//! Feature text of diagram compartments (FR-VIS-124 to FR-VIS-133,
//! FR-DGM-110 to FR-DGM-117).
//!
//! The functions here turn stored attributes and operations into the lines
//! a compartment shows, following the diagram's Features settings. They are
//! pure, so the formatting rules are tested without a repository.

use oa_model::{Attribute, Operation, Parameter, ParameterKind};
use oa_notation::{Feature, Visibility};

/// "Show Attribute Detail" (FR-DGM-114).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum AttributeDetail {
    /// `name: Type`.
    #[default]
    NameAndType,
    /// `name`.
    NameOnly,
}

/// "Show Parameter Detail" (FR-DGM-115). The stored `OpParams` value is the
/// position in the dialog list, so EA's default `OpParams=1` is Type Only,
/// as `exampleofaclassdiagram.png` shows (`setName(String)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ParameterDetail {
    /// `op()`.
    None,
    /// `op(int, String)`.
    #[default]
    TypeOnly,
    /// `op(count: int, out name: String = "x")`.
    Full,
    /// `op(count, name)`.
    NameOnly,
}

impl ParameterDetail {
    /// The detail for a stored `OpParams` value; unknown values are the
    /// default.
    pub(crate) fn from_code(code: i64) -> Self {
        match code {
            0 => Self::None,
            2 => Self::Full,
            3 => Self::NameOnly,
            _ => Self::TypeOnly,
        }
    }
}

/// The Features settings of a diagram.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent diagram option of the baseline"
)]
pub(crate) struct FeatureOptions {
    /// "Show Qualifiers and Visibility Indicators" (FR-DGM-110): the
    /// visibility column and the `/` of derived features.
    pub(crate) qualifiers: bool,
    /// "Show Attribute Detail".
    pub(crate) attribute_detail: AttributeDetail,
    /// "Show Parameter Detail".
    pub(crate) parameter_detail: ParameterDetail,
    /// "Show Operation Return Type".
    pub(crate) return_type: bool,
    /// Feature stereotypes in guillemets (FR-VIS-127).
    pub(crate) stereotypes: bool,
    /// Use « and » rather than << and >>.
    pub(crate) guillemets: bool,
    /// "Show Property String", for example `{readOnly}` (FR-DGM-111).
    pub(crate) property_string: bool,
    /// "Suppress Brackets for Operations Without Parameters".
    pub(crate) suppress_brackets: bool,
    /// Visible scopes (FR-VIS-129): public, protected, private, package.
    pub(crate) scopes: [bool; 4],
}

impl Default for FeatureOptions {
    fn default() -> Self {
        Self {
            qualifiers: true,
            attribute_detail: AttributeDetail::NameAndType,
            parameter_detail: ParameterDetail::TypeOnly,
            return_type: true,
            stereotypes: true,
            guillemets: true,
            property_string: true,
            suppress_brackets: false,
            scopes: [true; 4],
        }
    }
}

/// The visibility of a stored scope (`Public`, `Private`, `Protected`,
/// `Package`); other values have none.
pub(crate) fn visibility(scope: &str) -> Option<Visibility> {
    match scope.trim().to_ascii_lowercase().as_str() {
        "public" => Some(Visibility::Public),
        "private" => Some(Visibility::Private),
        "protected" => Some(Visibility::Protected),
        "package" => Some(Visibility::Package),
        _ => None,
    }
}

impl FeatureOptions {
    /// `true` when features of `scope` are shown (FR-VIS-129). Features of
    /// an unknown scope are always shown.
    pub(crate) fn shows_scope(&self, scope: &str) -> bool {
        match visibility(scope) {
            Some(Visibility::Public) => self.scopes[0],
            Some(Visibility::Protected) => self.scopes[1],
            Some(Visibility::Private) => self.scopes[2],
            Some(Visibility::Package) => self.scopes[3],
            None => true,
        }
    }

    fn stereotype_heading(&self, stereotype: &str) -> String {
        if self.guillemets {
            format!("\u{ab}{stereotype}\u{bb}")
        } else {
            format!("<<{stereotype}>>")
        }
    }

    fn column(&self, scope: &str) -> Option<Visibility> {
        if self.qualifiers {
            visibility(scope)
        } else {
            None
        }
    }
}

/// The multiplicity text `[lower..upper]` of an attribute; empty for the
/// default `1..1` and for unset bounds.
pub(crate) fn attribute_multiplicity(lower: &str, upper: &str) -> String {
    let (lower, upper) = (lower.trim(), upper.trim());
    match (lower, upper) {
        ("" | "1", "" | "1") => String::new(),
        (l, u) if l == u => format!("[{l}]"),
        ("", u) => format!("[{u}]"),
        (l, "") => format!("[{l}]"),
        (l, u) => format!("[{l}..{u}]"),
    }
}

/// The lines of a feature compartment grouped by stereotype as Enterprise
/// Architect lists them (FR-VIS-127): the features without a stereotype
/// first, then one heading per stereotype, in name order, above the
/// features that carry it. Each entry is a feature's stereotype and line.
pub(crate) fn grouped_by_stereotype(
    lines: Vec<(String, Feature)>,
    o: &FeatureOptions,
) -> Vec<Feature> {
    if !o.stereotypes {
        return lines.into_iter().map(|(_, line)| line).collect();
    }
    let (plain, mut stereotyped): (Vec<_>, Vec<_>) =
        lines.into_iter().partition(|(s, _)| s.is_empty());
    stereotyped.sort_by_cached_key(|(s, _)| s.to_lowercase());
    let mut out: Vec<Feature> = plain.into_iter().map(|(_, line)| line).collect();
    let mut current: Option<String> = None;
    for (stereotype, line) in stereotyped {
        if current.as_deref() != Some(stereotype.as_str()) {
            out.push(Feature::group(o.stereotype_heading(&stereotype)));
            current = Some(stereotype);
        }
        out.push(line);
    }
    out
}

/// The line of an attribute (FR-VIS-125, FR-VIS-128); its stereotype is a
/// heading of the compartment ([`grouped_by_stereotype`]).
pub(crate) fn attribute_line(a: &Attribute, o: &FeatureOptions) -> Feature {
    let mut text = String::new();
    if a.is_derived && o.qualifiers {
        text.push('/');
    }
    text.push_str(&a.name);
    if o.attribute_detail == AttributeDetail::NameAndType {
        if !a.type_name.is_empty() {
            text.push_str(": ");
            text.push_str(&a.type_name);
        }
        let multiplicity = attribute_multiplicity(&a.lower_bound, &a.upper_bound);
        if !multiplicity.is_empty() {
            text.push(' ');
            text.push_str(&multiplicity);
        }
        if !a.default.is_empty() {
            text.push_str(" = ");
            text.push_str(&a.default);
        }
    }
    if o.property_string && a.is_const {
        text.push_str(" {readOnly}");
    }
    Feature {
        visibility: o.column(&a.scope),
        text,
        is_static: a.is_static,
        ..Feature::default()
    }
}

/// The line of an enumeration literal: its name.
pub(crate) fn literal_line(a: &Attribute) -> Feature {
    Feature::new(None, a.name.clone())
}

fn parameter_text(p: &Parameter, detail: ParameterDetail) -> String {
    match detail {
        ParameterDetail::None => String::new(),
        ParameterDetail::TypeOnly => p.type_name.clone(),
        ParameterDetail::NameOnly => p.name.clone(),
        ParameterDetail::Full => {
            let mut text = String::new();
            if !matches!(p.kind, ParameterKind::In) {
                text.push_str(p.kind.as_str());
                text.push(' ');
            }
            text.push_str(&p.name);
            if !p.type_name.is_empty() {
                text.push_str(": ");
                text.push_str(&p.type_name);
            }
            if !p.default.is_empty() {
                text.push_str(" = ");
                text.push_str(&p.default);
            }
            text
        }
    }
}

/// The line of an operation with its parameters in stored order
/// (FR-VIS-126, FR-VIS-022); its stereotype is a heading of the
/// compartment ([`grouped_by_stereotype`]).
pub(crate) fn operation_line(op: &Operation, params: &[Parameter], o: &FeatureOptions) -> Feature {
    let mut text = op.name.clone();
    let list: Vec<String> = if o.parameter_detail == ParameterDetail::None {
        Vec::new()
    } else {
        params
            .iter()
            .filter(|p| !matches!(p.kind, ParameterKind::Return))
            .map(|p| parameter_text(p, o.parameter_detail))
            .collect()
    };
    let no_parameters = params.is_empty();
    if !(o.suppress_brackets && no_parameters) {
        text.push('(');
        text.push_str(&list.join(", "));
        text.push(')');
    }
    if o.return_type && !op.return_type.is_empty() {
        text.push_str(": ");
        text.push_str(&op.return_type);
        if op.return_array {
            text.push_str("[]");
        }
    }
    if o.property_string && op.is_query {
        text.push_str(" {query}");
    }
    Feature {
        visibility: o.column(&op.scope),
        text,
        is_static: op.is_static,
        is_abstract: op.is_abstract,
        ..Feature::default()
    }
}

/// Plain text of an EA notes field: the formatting tags EA stores (`<b>`,
/// `<i>`, `<u>`, `<font ...>`, list tags) are dropped, the character
/// entities decoded and line breaks normalised. Formatting itself is not
/// reproduced yet.
pub(crate) fn plain_notes(notes: &str) -> String {
    let mut out = String::with_capacity(notes.len());
    let mut rest = notes;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        // Only `<` followed by a letter or `/` opens a tag; `3 < 4` is text.
        let opens_tag = after[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '/');
        if let Some(end) = after.find('>').filter(|_| opens_tag) {
            let tag = after[1..end].trim().to_ascii_lowercase();
            if tag.trim_matches('/').trim() == "br" {
                // Enterprise Architect 17.2 shows break tags as text.
                out.push_str(&after[..=end]);
            } else if tag == "/p" || tag == "li" {
                out.push('\n');
            }
            rest = &after[end + 1..];
        } else {
            out.push('<');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    decode_entities(&out.replace("\r\n", "\n").replace('\r', "\n"))
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let decoded = after.find(';').filter(|&end| end <= 10).and_then(|end| {
            let name = &after[1..end];
            let ch = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            };
            ch.map(|c| (c, end))
        });
        if let Some((c, end)) = decoded {
            out.push(c);
            rest = &after[end + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use oa_model::{Attribute, ElementId, Operation, OperationId, Parameter, ParameterKind};
    use oa_notation::{Feature, Visibility};
    use proptest::prelude::*;

    use super::{
        AttributeDetail, FeatureOptions, ParameterDetail, attribute_line, attribute_multiplicity,
        grouped_by_stereotype, operation_line, plain_notes,
    };

    fn attribute(name: &str, type_name: &str) -> Attribute {
        let mut a = Attribute::new(ElementId(1), name);
        a.type_name = type_name.into();
        a
    }

    fn parameter(name: &str, type_name: &str, kind: ParameterKind) -> Parameter {
        let mut p = Parameter::new(OperationId(1), name, type_name);
        p.kind = kind;
        p
    }

    /// FR-VIS-125: `name: Type [n..m] = default {readOnly}`.
    #[test]
    fn fr_vis_125_attribute_text() {
        let o = FeatureOptions::default();
        let mut a = attribute("total", "double");
        a.scope = "Private".into();
        let line = attribute_line(&a, &o);
        assert_eq!(line.text, "total: double");
        assert_eq!(line.visibility, Some(Visibility::Private));
        a.lower_bound = "0".into();
        a.upper_bound = "*".into();
        a.default = "0.0".into();
        a.is_const = true;
        assert_eq!(
            attribute_line(&a, &o).text,
            "total: double [0..*] = 0.0 {readOnly}"
        );
        let names = FeatureOptions {
            attribute_detail: AttributeDetail::NameOnly,
            property_string: false,
            ..FeatureOptions::default()
        };
        assert_eq!(attribute_line(&a, &names).text, "total");
    }

    /// FR-VIS-127, FR-VIS-128, FR-VIS-021: stereotype, derived and static.
    #[test]
    fn fr_vis_128_qualifiers_and_stereotypes() {
        let mut a = attribute("age", "int");
        a.is_derived = true;
        a.is_static = true;
        a.stereotype = "column".into();
        a.scope = "Public".into();
        let line = attribute_line(&a, &FeatureOptions::default());
        assert_eq!(line.text, "/age: int");
        assert!(line.is_static);
        let hidden = FeatureOptions {
            qualifiers: false,
            stereotypes: false,
            ..FeatureOptions::default()
        };
        let line = attribute_line(&a, &hidden);
        assert_eq!(line.text, "age: int");
        assert_eq!(line.visibility, None);
    }

    /// FR-VIS-127: features are listed under one heading per stereotype,
    /// after the features without one, as Enterprise Architect 17.2 lists
    /// them.
    #[test]
    fn fr_vis_127_features_are_grouped_by_stereotype() {
        let line = |s: &str, name: &str| (s.to_owned(), Feature::new(None, name));
        let lines = vec![
            line("id", "idA"),
            line("", "plain"),
            line("column", "col"),
            line("id", "idB"),
        ];
        let texts = |o: &FeatureOptions| -> Vec<(String, bool)> {
            grouped_by_stereotype(lines.clone(), o)
                .into_iter()
                .map(|f| (f.text, f.is_group))
                .collect()
        };
        let own = |t: &str, g| (t.to_owned(), g);
        assert_eq!(
            texts(&FeatureOptions::default()),
            [
                own("plain", false),
                own("\u{ab}column\u{bb}", true),
                own("col", false),
                own("\u{ab}id\u{bb}", true),
                own("idA", false),
                own("idB", false),
            ]
        );
        let hidden = FeatureOptions {
            stereotypes: false,
            ..FeatureOptions::default()
        };
        assert_eq!(
            texts(&hidden),
            [
                own("idA", false),
                own("plain", false),
                own("col", false),
                own("idB", false),
            ]
        );
    }

    /// FR-VIS-126: every parameter detail.
    #[test]
    fn fr_vis_126_operation_text() {
        let mut op = Operation::new(ElementId(1), "setName");
        op.return_type = "void".into();
        op.scope = "Public".into();
        let params = [
            parameter("name", "String", ParameterKind::In),
            parameter("old", "String", ParameterKind::Out),
        ];
        let with = |detail| FeatureOptions {
            parameter_detail: detail,
            ..FeatureOptions::default()
        };
        assert_eq!(
            operation_line(&op, &params, &with(ParameterDetail::TypeOnly)).text,
            "setName(String, String): void"
        );
        assert_eq!(
            operation_line(&op, &params, &with(ParameterDetail::Full)).text,
            "setName(name: String, out old: String): void"
        );
        assert_eq!(
            operation_line(&op, &params, &with(ParameterDetail::NameOnly)).text,
            "setName(name, old): void"
        );
        assert_eq!(
            operation_line(&op, &params, &with(ParameterDetail::None)).text,
            "setName(): void"
        );
        op.is_abstract = true;
        let line = operation_line(&op, &[], &FeatureOptions::default());
        assert_eq!(line.text, "setName(): void");
        assert!(line.is_abstract);
        let bare = FeatureOptions {
            suppress_brackets: true,
            return_type: false,
            ..FeatureOptions::default()
        };
        assert_eq!(operation_line(&op, &[], &bare).text, "setName");
    }

    #[test]
    fn fr_vis_129_scope_filter() {
        let o = FeatureOptions {
            scopes: [true, true, false, true],
            ..FeatureOptions::default()
        };
        assert!(o.shows_scope("Public"));
        assert!(!o.shows_scope("Private"));
        assert!(o.shows_scope("Package"));
        assert!(o.shows_scope("Unknown"));
    }

    #[test]
    fn parameter_detail_codes() {
        assert_eq!(ParameterDetail::from_code(1), ParameterDetail::TypeOnly);
        assert_eq!(ParameterDetail::from_code(0), ParameterDetail::None);
        assert_eq!(ParameterDetail::from_code(2), ParameterDetail::Full);
        assert_eq!(ParameterDetail::from_code(3), ParameterDetail::NameOnly);
        assert_eq!(ParameterDetail::from_code(42), ParameterDetail::TypeOnly);
    }

    #[test]
    fn multiplicity_text() {
        assert_eq!(attribute_multiplicity("1", "1"), "");
        assert_eq!(attribute_multiplicity("", ""), "");
        assert_eq!(attribute_multiplicity("0", "1"), "[0..1]");
        assert_eq!(attribute_multiplicity("*", "*"), "[*]");
        assert_eq!(attribute_multiplicity("0", ""), "[0]");
    }

    #[test]
    fn notes_lose_their_markup() {
        assert_eq!(
            plain_notes("<b>Bold</b> &amp; <i>more</i>\r\nline&#33; &lt;x&gt; a & b"),
            "Bold & more\nline! <x> a & b"
        );
        assert_eq!(plain_notes("a<br/>b<br>c"), "a<br/>b<br>c");
        assert_eq!(plain_notes("3 < 4"), "3 < 4");
        assert_eq!(plain_notes("x < y and y > z"), "x < y and y > z");
    }

    proptest! {
        /// Plain text without markup characters is kept as it is.
        #[test]
        fn plain_text_is_unchanged(text in "[a-zA-Z0-9 .,:;()=+\\-*/\n]{0,60}") {
            prop_assert_eq!(plain_notes(&text), text);
        }

        /// The attribute line always starts with the name when stereotypes
        /// and qualifiers are off, and contains the type when shown.
        #[test]
        fn attribute_line_has_name_and_type(
            name in "[a-zA-Z_][a-zA-Z0-9_]{0,12}",
            type_name in "[a-zA-Z][a-zA-Z0-9]{0,8}",
        ) {
            let o = FeatureOptions { qualifiers: false, stereotypes: false, ..FeatureOptions::default() };
            let line = attribute_line(&attribute(&name, &type_name), &o);
            prop_assert!(line.text.starts_with(&name));
            let expected = format!(": {type_name}");
            prop_assert!(line.text.ends_with(&expected));
        }
    }
}
