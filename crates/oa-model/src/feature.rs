//! Features: attributes, operations and parameters (FR-REPO-153, SRS 3.20).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::codec::KvList;
use crate::id::{AttributeId, ElementId, Guid, OperationId};

/// An attribute or enumeration literal (`t_attribute`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribute {
    /// `ID`.
    pub id: AttributeId,
    /// `ea_guid`.
    pub guid: Guid,
    /// Owning element (`Object_ID`).
    pub owner: ElementId,
    /// `Name`.
    pub name: String,
    /// `Type`: the type name as shown.
    pub type_name: String,
    /// `Classifier`: the type element (stored as text, `'0'` for none).
    pub classifier: Option<ElementId>,
    /// `Scope`.
    pub scope: String,
    /// `Stereotype`: first stereotype.
    pub stereotype: String,
    /// `Containment`.
    pub containment: String,
    /// `IsStatic`.
    pub is_static: bool,
    /// `IsCollection`.
    pub is_collection: bool,
    /// `IsOrdered`.
    pub is_ordered: bool,
    /// `AllowDuplicates`.
    pub allow_duplicates: bool,
    /// `Const`.
    pub is_const: bool,
    /// `Derived` (stored as text).
    pub is_derived: bool,
    /// `LowerBound`.
    pub lower_bound: String,
    /// `UpperBound`.
    pub upper_bound: String,
    /// `Container`.
    pub container: String,
    /// `Default`: initial value.
    pub default: String,
    /// `Notes`.
    pub notes: String,
    /// `Pos`: 0-based order within the owner.
    pub position: i64,
    /// `Length`.
    pub length: Option<i64>,
    /// `Precision`.
    pub precision: Option<i64>,
    /// `Scale`.
    pub scale: Option<i64>,
    /// `GenOption`.
    pub gen_option: String,
    /// `Style`.
    pub style: String,
    /// `StyleEx`: `volatile=0;`, `IsLiteral=1;` and others.
    pub style_ex: KvList,
}

impl Attribute {
    /// A new attribute with the values EA writes.
    pub fn new(owner: ElementId, name: impl Into<String>) -> Self {
        let mut style_ex = KvList::default();
        style_ex.set("volatile", "0");
        Self {
            id: AttributeId(0),
            guid: Guid::new_random(),
            owner,
            name: name.into(),
            type_name: String::new(),
            classifier: None,
            scope: "Private".to_owned(),
            stereotype: String::new(),
            containment: "Not Specified".to_owned(),
            is_static: false,
            is_collection: false,
            is_ordered: false,
            allow_duplicates: false,
            is_const: false,
            is_derived: false,
            lower_bound: "1".to_owned(),
            upper_bound: "1".to_owned(),
            container: String::new(),
            default: String::new(),
            notes: String::new(),
            position: 0,
            length: Some(0),
            precision: Some(0),
            scale: Some(0),
            gen_option: String::new(),
            style: String::new(),
            style_ex,
        }
    }

    /// `true` for an enumeration literal (`StyleEx` `IsLiteral=1`).
    pub fn is_literal(&self) -> bool {
        self.style_ex.get_bool("IsLiteral").unwrap_or(false)
    }

    /// Marks or unmarks the attribute as an enumeration literal. A new flag
    /// goes first, where Enterprise Architect writes it
    /// (`IsLiteral=1;volatile=0;`).
    pub fn set_literal(&mut self, literal: bool) {
        let value = if literal { "1" } else { "0" };
        if self.style_ex.get("IsLiteral").is_none() {
            let mut style = KvList::default();
            style.set("IsLiteral", value);
            for (key, old) in self.style_ex.entries() {
                style.set(key, old);
            }
            self.style_ex = style;
        } else {
            self.style_ex.set("IsLiteral", value);
        }
    }
}

/// An operation (`t_operation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    /// `OperationID`.
    pub id: OperationId,
    /// `ea_guid`.
    pub guid: Guid,
    /// Owning element (`Object_ID`).
    pub owner: ElementId,
    /// `Name`.
    pub name: String,
    /// `Type`: return type.
    pub return_type: String,
    /// `Classifier`: return type element.
    pub classifier: Option<ElementId>,
    /// `Scope`.
    pub scope: String,
    /// `Stereotype`.
    pub stereotype: String,
    /// `Concurrency`.
    pub concurrency: String,
    /// `IsStatic` (stored as text).
    pub is_static: bool,
    /// `Abstract` (stored as text).
    pub is_abstract: bool,
    /// `Synchronized` (stored as text).
    pub is_synchronized: bool,
    /// `ReturnArray` (stored as text).
    pub return_array: bool,
    /// `Const`.
    pub is_const: bool,
    /// `Pure`.
    pub is_pure: bool,
    /// `IsQuery`.
    pub is_query: bool,
    /// `IsRoot`.
    pub is_root: bool,
    /// `IsLeaf`.
    pub is_leaf: bool,
    /// `Notes`.
    pub notes: String,
    /// `Behaviour`.
    pub behaviour: String,
    /// `Code`.
    pub code: String,
    /// `Throws`.
    pub throws: String,
    /// `Pos`.
    pub position: i64,
    /// `GenOption`.
    pub gen_option: String,
    /// `Style`.
    pub style: String,
    /// `StateFlags`.
    pub state_flags: String,
    /// `StyleEx`.
    pub style_ex: KvList,
}

impl Operation {
    /// A new operation with the values EA writes (return type `void`,
    /// concurrency `Sequential`, scope `Public`).
    pub fn new(owner: ElementId, name: impl Into<String>) -> Self {
        Self {
            id: OperationId(0),
            guid: Guid::new_random(),
            owner,
            name: name.into(),
            return_type: "void".to_owned(),
            classifier: None,
            scope: "Public".to_owned(),
            stereotype: String::new(),
            concurrency: "Sequential".to_owned(),
            is_static: false,
            is_abstract: false,
            is_synchronized: false,
            return_array: false,
            is_const: false,
            is_pure: false,
            is_query: false,
            is_root: false,
            is_leaf: false,
            notes: String::new(),
            behaviour: String::new(),
            code: String::new(),
            throws: String::new(),
            position: 0,
            gen_option: String::new(),
            style: String::new(),
            state_flags: String::new(),
            style_ex: KvList::default(),
        }
    }
}

/// Parameter direction (`t_operationparams.Kind`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum ParameterKind {
    /// `in`.
    In,
    /// `out`.
    Out,
    /// `inout`.
    InOut,
    /// `return`.
    Return,
    /// Any other stored value.
    Other(String),
}

impl ParameterKind {
    /// The stored text.
    pub fn as_str(&self) -> &str {
        match self {
            Self::In => "in",
            Self::Out => "out",
            Self::InOut => "inout",
            Self::Return => "return",
            Self::Other(other) => other,
        }
    }

    /// The kind for a stored text.
    pub fn parse(text: &str) -> Self {
        match text {
            "in" => Self::In,
            "out" => Self::Out,
            "inout" => Self::InOut,
            "return" => Self::Return,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl fmt::Display for ParameterKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<String> for ParameterKind {
    fn from(value: String) -> Self {
        Self::parse(&value)
    }
}

impl From<ParameterKind> for String {
    fn from(value: ParameterKind) -> Self {
        value.as_str().to_owned()
    }
}

/// An operation parameter (`t_operationparams`). Its identity is its GUID;
/// the stored primary key is `(OperationID, Name)`, so names are unique
/// within an operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parameter {
    /// `ea_guid`.
    pub guid: Guid,
    /// `OperationID`.
    pub operation: OperationId,
    /// `Name`.
    pub name: String,
    /// `Type`.
    pub type_name: String,
    /// `Classifier`: type element.
    pub classifier: Option<ElementId>,
    /// `Kind`.
    pub kind: ParameterKind,
    /// `Default`.
    pub default: String,
    /// `Const`.
    pub is_const: bool,
    /// `Notes`.
    pub notes: String,
    /// `Pos`.
    pub position: i64,
    /// `Style`.
    pub style: String,
    /// `StyleEx`.
    pub style_ex: KvList,
}

impl Parameter {
    /// A new `in` parameter.
    pub fn new(
        operation: OperationId,
        name: impl Into<String>,
        type_name: impl Into<String>,
    ) -> Self {
        Self {
            guid: Guid::new_random(),
            operation,
            name: name.into(),
            type_name: type_name.into(),
            classifier: None,
            kind: ParameterKind::In,
            default: String::new(),
            is_const: false,
            notes: String::new(),
            position: 0,
            style: String::new(),
            style_ex: KvList::default(),
        }
    }
}

/// Parses the quick parameter entry form `name:type, name:type`
/// (FR-UML-294). Entries without a type get an empty type.
pub fn parse_parameter_list(text: &str) -> Vec<(String, String)> {
    text.split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| match entry.split_once(':') {
            Some((name, ty)) => (name.trim().to_owned(), ty.trim().to_owned()),
            None => (entry.to_owned(), String::new()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Attribute, ParameterKind, parse_parameter_list};
    use crate::id::ElementId;

    /// FR-UML-294: `name:type` quick entry.
    #[test]
    fn parses_quick_parameter_entry() {
        assert_eq!(
            parse_parameter_list("age:int, max : int,flag"),
            vec![
                ("age".to_owned(), "int".to_owned()),
                ("max".to_owned(), "int".to_owned()),
                ("flag".to_owned(), String::new()),
            ]
        );
    }

    /// FR-UML-259: enumeration literals are flagged in `StyleEx`.
    #[test]
    fn literal_flag_lives_in_style_ex() {
        let mut a = Attribute::new(ElementId(1), "RED");
        assert!(!a.is_literal());
        a.set_literal(true);
        assert!(a.is_literal());
        assert_eq!(a.style_ex.to_string(), "IsLiteral=1;volatile=0;");
    }

    #[test]
    fn parameter_kinds_round_trip() {
        for text in ["in", "out", "inout", "return", "weird"] {
            assert_eq!(ParameterKind::parse(text).as_str(), text);
        }
    }
}
