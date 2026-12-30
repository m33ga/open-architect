//! `@TAG;...@ENDTAG;` block lists: `t_xref` stereotype lists and custom
//! properties, and element run states (research sections 7.6 and 10).
//!
//! Parsers return `None` when the text does not follow the grammar or when
//! writing the parsed value back would not reproduce the input exactly; the
//! caller then keeps the original text untouched (FR-REPO-144, FR-REPO-155).

use std::fmt;

use serde::{Deserialize, Serialize};

use super::kv::KvList;

/// Splits `@TAG;<inner>@ENDTAG;` repeated blocks into their inner lists.
fn parse_blocks(text: &str, tag: &str) -> Option<Vec<KvList>> {
    let open = format!("@{tag};");
    let close = format!("@END{tag};");
    let mut rest = text;
    let mut blocks = Vec::new();
    while !rest.is_empty() {
        let after_open = rest.strip_prefix(open.as_str())?;
        let end = after_open.find(close.as_str())?;
        blocks.push(KvList::parse(&after_open[..end]));
        rest = &after_open[end + close.len()..];
    }
    Some(blocks)
}

fn write_blocks(f: &mut fmt::Formatter<'_>, tag: &str, blocks: &[&KvList]) -> fmt::Result {
    for block in blocks {
        write!(f, "@{tag};{block}@END{tag};")?;
    }
    Ok(())
}

/// One applied stereotype inside a `Stereotypes` cross reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stereotype {
    fields: KvList,
}

impl Stereotype {
    /// A stereotype written as `Name=<name>;` (a local, label only
    /// stereotype). A `Profile::name` input is split into profile and name.
    pub fn new(qualified: &str) -> Self {
        if let Some((profile, name)) = qualified.rsplit_once("::") {
            return Self::with_profile(profile, name);
        }
        let mut fields = KvList::default();
        fields.set("Name", qualified);
        Self { fields }
    }

    /// A profile stereotype written as `Name=<name>;FQName=<profile>::<name>;`.
    pub fn with_profile(profile: &str, name: &str) -> Self {
        let mut fields = KvList::default();
        fields.set("Name", name);
        fields.set("FQName", format!("{profile}::{name}"));
        Self { fields }
    }

    /// The unqualified name.
    pub fn name(&self) -> &str {
        self.fields.get("Name").unwrap_or_default()
    }

    /// The qualified name `Profile::name`, when the stereotype comes from a
    /// profile.
    pub fn fq_name(&self) -> Option<&str> {
        self.fields.get("FQName").filter(|v| !v.is_empty())
    }

    /// The profile part of the qualified name.
    pub fn profile(&self) -> Option<&str> {
        self.fq_name()
            .and_then(|fq| fq.rsplit_once("::"))
            .map(|(profile, _)| profile)
    }

    /// The GUID of a local stereotype definition (`t_stereotypes.ea_guid`).
    pub fn definition_guid(&self) -> Option<&str> {
        self.fields.get("GUID").filter(|v| !v.is_empty())
    }

    /// Records the GUID of the stereotype's definition, written after the
    /// name the way Enterprise Architect writes it
    /// (`Name=trace;GUID={...};`).
    pub fn set_definition_guid(&mut self, guid: &str) {
        self.fields.set("GUID", guid);
    }

    /// The qualified name when known, else the plain name.
    pub fn display_name(&self) -> &str {
        self.fq_name().unwrap_or_else(|| self.name())
    }
}

/// The payload of a `t_xref` row named `Stereotypes`:
/// `@STEREO;Name=..;FQName=..;@ENDSTEREO;` per stereotype, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StereotypeList {
    /// The stereotypes in order; the first equals the owner's `Stereotype`
    /// column.
    pub items: Vec<Stereotype>,
}

impl StereotypeList {
    /// Parses a description; `None` when it does not round trip exactly.
    pub fn parse(text: &str) -> Option<Self> {
        let items = parse_blocks(text, "STEREO")?
            .into_iter()
            .map(|fields| Stereotype { fields })
            .collect();
        let list = Self { items };
        (list.to_string() == text).then_some(list)
    }

    /// The unqualified names in order.
    pub fn names(&self) -> Vec<&str> {
        self.items.iter().map(Stereotype::name).collect()
    }
}

impl fmt::Display for StereotypeList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields: Vec<&KvList> = self.items.iter().map(|s| &s.fields).collect();
        write_blocks(f, "STEREO", &fields)
    }
}

/// One `@PROP=...@ENDPROP;` entry of a `CustomProperties` cross reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomProperty {
    /// Property name (`isID`, `isFinalSpecialization`, ...).
    pub name: String,
    /// Property type (`Boolean`, ...).
    pub type_name: String,
    /// Value text.
    pub value: String,
    /// Parameter text, usually empty.
    pub params: String,
}

/// The payload of an element or attribute `CustomProperties` row:
/// `@PROP=@NAME=n@ENDNAME;@TYPE=t@ENDTYPE;@VALU=v@ENDVALU;@PRMT=p@ENDPRMT;@ENDPROP;`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomProperties {
    /// The properties in order.
    pub items: Vec<CustomProperty>,
}

fn take_field<'a>(text: &'a str, tag: &str) -> Option<(&'a str, &'a str)> {
    let open = format!("@{tag}=");
    let close = format!("@END{tag};");
    let rest = text.strip_prefix(open.as_str())?;
    let end = rest.find(close.as_str())?;
    Some((&rest[..end], &rest[end + close.len()..]))
}

impl CustomProperties {
    /// Parses a description; `None` when it does not round trip exactly.
    pub fn parse(text: &str) -> Option<Self> {
        let mut rest = text;
        let mut items = Vec::new();
        while !rest.is_empty() {
            rest = rest.strip_prefix("@PROP=")?;
            let (name, r) = take_field(rest, "NAME")?;
            let (type_name, r) = take_field(r, "TYPE")?;
            let (value, r) = take_field(r, "VALU")?;
            let (params, r) = take_field(r, "PRMT")?;
            rest = r.strip_prefix("@ENDPROP;")?;
            items.push(CustomProperty {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
                value: value.to_owned(),
                params: params.to_owned(),
            });
        }
        let props = Self { items };
        (props.to_string() == text).then_some(props)
    }
}

impl fmt::Display for CustomProperties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for p in &self.items {
            write!(
                f,
                "@PROP=@NAME={}@ENDNAME;@TYPE={}@ENDTYPE;@VALU={}@ENDVALU;@PRMT={}@ENDPRMT;@ENDPROP;",
                p.name, p.type_name, p.value, p.params
            )?;
        }
        Ok(())
    }
}

/// One run state entry of an instance: `Variable`, `Op` and `Value`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunStateVar {
    fields: KvList,
}

impl RunStateVar {
    /// A new entry.
    pub fn new(variable: &str, op: &str, value: &str) -> Self {
        let mut fields = KvList::default();
        fields.set("Variable", variable);
        fields.set("Value", value);
        fields.set("Op", op);
        Self { fields }
    }

    /// The variable (attribute) name.
    pub fn variable(&self) -> &str {
        self.fields.get("Variable").unwrap_or_default()
    }

    /// The value text.
    pub fn value(&self) -> &str {
        self.fields.get("Value").unwrap_or_default()
    }

    /// The operator (`=`, `>`, `<`, `>=`, `<=`, `!=`, `<>`).
    pub fn op(&self) -> &str {
        self.fields.get("Op").unwrap_or_default()
    }
}

/// `t_object.RunState`: `@VAR;Variable=..;Value=..;Op=..;@ENDVAR;` repeated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunState {
    /// The entries in order.
    pub vars: Vec<RunStateVar>,
}

impl RunState {
    /// Parses a run state; `None` when it does not round trip exactly.
    pub fn parse(text: &str) -> Option<Self> {
        let vars = parse_blocks(text, "VAR")?
            .into_iter()
            .map(|fields| RunStateVar { fields })
            .collect();
        let state = Self { vars };
        (state.to_string() == text).then_some(state)
    }
}

impl fmt::Display for RunState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields: Vec<&KvList> = self.vars.iter().map(|v| &v.fields).collect();
        write_blocks(f, "VAR", &fields)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{CustomProperties, RunState, Stereotype, StereotypeList};

    #[test]
    fn parses_profile_and_local_stereotypes() {
        let text = "@STEREO;Name=DataModel;FQName=NAFv4::DataModel;@ENDSTEREO;\
                    @STEREO;Name=import;GUID={4C1D99EB-03DD-45a8-B4EE-765741A43800};@ENDSTEREO;";
        let list = StereotypeList::parse(text).unwrap();
        assert_eq!(list.names(), vec!["DataModel", "import"]);
        assert_eq!(list.items[0].profile(), Some("NAFv4"));
        assert_eq!(
            list.items[1].definition_guid(),
            Some("{4C1D99EB-03DD-45a8-B4EE-765741A43800}")
        );
        assert_eq!(list.to_string(), text);
    }

    #[test]
    fn builds_the_written_form() {
        let list = StereotypeList {
            items: vec![Stereotype::new("SysML1.4::block"), Stereotype::new("trace")],
        };
        assert_eq!(
            list.to_string(),
            "@STEREO;Name=block;FQName=SysML1.4::block;@ENDSTEREO;@STEREO;Name=trace;@ENDSTEREO;"
        );
    }

    #[test]
    fn rejects_text_outside_the_grammar() {
        assert_eq!(StereotypeList::parse("{igna}"), None);
        assert_eq!(StereotypeList::parse("@STEREO;Name=x;"), None);
    }

    #[test]
    fn parses_custom_properties() {
        let text = "@PROP=@NAME=isID@ENDNAME;@TYPE=Boolean@ENDTYPE;@VALU=-1@ENDVALU;@PRMT=@ENDPRMT;@ENDPROP;";
        let props = CustomProperties::parse(text).unwrap();
        assert_eq!(props.items[0].name, "isID");
        assert_eq!(props.items[0].value, "-1");
        assert_eq!(props.to_string(), text);
    }

    #[test]
    fn parses_run_state_with_operators() {
        let text =
            "@VAR;Variable=age;Value=5;Op=>=;@ENDVAR;@VAR;Variable=name;Value=Bo;Op==;@ENDVAR;";
        let state = RunState::parse(text).unwrap();
        assert_eq!(state.vars[0].op(), ">=");
        assert_eq!(state.vars[1].op(), "=");
        assert_eq!(state.vars[1].value(), "Bo");
        assert_eq!(state.to_string(), text);
    }

    proptest! {
        /// FR-REPO-155: a parsed stereotype list writes back byte for byte.
        #[test]
        fn stereotype_lists_round_trip(names in proptest::collection::vec(("[A-Za-z0-9]{1,8}", proptest::option::of("[A-Za-z0-9.]{1,6}")), 0..5)) {
            let list = StereotypeList {
                items: names.iter().map(|(n, p)| match p {
                    Some(p) => Stereotype::with_profile(p, n),
                    None => Stereotype::new(n),
                }).collect(),
            };
            let text = list.to_string();
            prop_assert_eq!(StereotypeList::parse(&text), Some(list));
        }

        #[test]
        fn parse_never_changes_text(text in ".*") {
            if let Some(list) = StereotypeList::parse(&text) { prop_assert_eq!(list.to_string(), text.clone()); }
            if let Some(p) = CustomProperties::parse(&text) { prop_assert_eq!(p.to_string(), text.clone()); }
            if let Some(r) = RunState::parse(&text) { prop_assert_eq!(r.to_string(), text); }
        }
    }
}
