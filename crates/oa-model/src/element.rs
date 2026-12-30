//! Elements (`t_object`), FR-REPO-148 and SRS 7.2.

use serde::{Deserialize, Serialize};

use crate::codec::{Colorref, KvList};
use crate::id::{DiagramId, ElementId, Guid, PackageId};
use crate::vocab::ElementType;

/// A model element.
///
/// Fields cover the generic element properties. Type specific columns whose
/// meaning depends on the element type (`PDATA1` to `PDATA4`, flags) are
/// carried verbatim so that they survive edits of other properties
/// (FR-REPO-144).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Element {
    /// `Object_ID`.
    pub id: ElementId,
    /// `ea_guid`.
    pub guid: Guid,
    /// `Object_Type`.
    pub element_type: ElementType,
    /// `NType`: type specific subtype.
    pub subtype: i64,
    /// `Name`.
    pub name: String,
    /// `Alias`.
    pub alias: String,
    /// `Note`: notes in EA's rich text subset.
    pub notes: String,
    /// Owning package (`Package_ID`).
    pub package: PackageId,
    /// Owning element (`ParentID`, 0 when top level in its package).
    pub parent: Option<ElementId>,
    /// `Stereotype`: the first applied stereotype, unqualified.
    pub stereotype: String,
    /// `Author`.
    pub author: String,
    /// `Version`.
    pub version: String,
    /// `Phase`.
    pub phase: String,
    /// `Status`.
    pub status: String,
    /// `Complexity` (stored as text, `'1'` for new elements).
    pub complexity: String,
    /// `Scope` (Public, Private, Protected, Package).
    pub scope: String,
    /// `Visibility`.
    pub visibility: String,
    /// `Persistence`.
    pub persistence: String,
    /// `Concurrency`.
    pub concurrency: String,
    /// `Multiplicity`.
    pub multiplicity: String,
    /// `Cardinality`.
    pub cardinality: String,
    /// `Abstract` (stored as text `'0'`/`'1'`).
    pub is_abstract: bool,
    /// `IsRoot`.
    pub is_root: bool,
    /// `IsLeaf`.
    pub is_leaf: bool,
    /// `IsSpec`.
    pub is_spec: bool,
    /// `IsActive`.
    pub is_active: bool,
    /// `Classifier`: the classifying element of an instance, part or port.
    pub classifier: Option<ElementId>,
    /// `Classifier_guid`.
    pub classifier_guid: String,
    /// `TPos`: position among siblings.
    pub position: Option<i64>,
    /// `GenType`: code language.
    pub language: String,
    /// `GenFile`.
    pub gen_file: String,
    /// `GenOption`.
    pub gen_option: String,
    /// `GenLinks`.
    pub gen_links: String,
    /// `Header1`.
    pub header1: String,
    /// `Header2`.
    pub header2: String,
    /// `PDATA5`: keywords.
    pub keywords: String,
    /// `PDATA1` to `PDATA4`, type specific, kept verbatim.
    pub pdata: [String; 4],
    /// `Style`.
    pub style: KvList,
    /// `StyleEx`.
    pub style_ex: KvList,
    /// `RunState`: instance run state (`@VAR;...@ENDVAR;`).
    pub run_state: String,
    /// `Backcolor`.
    pub fill_color: Colorref,
    /// `Fontcolor`.
    pub font_color: Colorref,
    /// `Bordercolor`.
    pub border_color: Colorref,
    /// `BorderWidth`.
    pub border_width: i64,
    /// `BorderStyle`.
    pub border_style: i64,
    /// `Effort`.
    pub effort: i64,
    /// `Tagged`.
    pub tagged: i64,
    /// `Diagram_ID`: the owning diagram of a diagram-local element.
    pub diagram: Option<DiagramId>,
    /// `StateFlags`.
    pub state_flags: String,
    /// `PackageFlags`.
    pub package_flags: String,
    /// `ActionFlags`.
    pub action_flags: String,
    /// `EventFlags`.
    pub event_flags: String,
    /// `CreatedDate` as stored.
    pub created: String,
    /// `ModifiedDate` as stored.
    pub modified: String,
}

/// The `GenType` Enterprise Architect writes for an element without a code
/// language.
pub const NO_LANGUAGE: &str = "<none>";

/// The stereotype that makes an Object a datastore.
pub const DATASTORE_STEREOTYPE: &str = "datastore";

fn mirrors_status(element_type: &ElementType) -> bool {
    matches!(
        element_type,
        ElementType::Requirement
            | ElementType::Change
            | ElementType::Defect
            | ElementType::Feature
            | ElementType::Issue
            | ElementType::Risk
            | ElementType::Task
    )
}

/// The type specific values of a new element, as Enterprise Architect
/// writes them (research section 7.4).
struct TypeDefaults {
    subtype: i64,
    is_abstract: bool,
    border_style: i64,
    pdata: [String; 4],
    stereotype: &'static str,
}

impl TypeDefaults {
    fn of(element_type: &ElementType, status: &str) -> Self {
        let pdata = |values: [&str; 4]| values.map(str::to_owned);
        let mut d = Self {
            subtype: 0,
            is_abstract: false,
            border_style: 0,
            pdata: Default::default(),
            stereotype: "",
        };
        match element_type {
            ElementType::Class => d.pdata = pdata(["", "", "", "0"]),
            ElementType::Interface | ElementType::DeploymentSpecification => d.is_abstract = true,
            ElementType::RequiredInterface => d.subtype = 1,
            // Enterprise Architect stores a datastore as an Object with
            // `NType` 5 and the `datastore` stereotype.
            ElementType::DataStore => {
                d.subtype = 5;
                d.stereotype = DATASTORE_STEREOTYPE;
            }
            ElementType::Boundary => {
                d.border_style = 3;
                d.pdata = pdata(["1", "1", "0", ""]);
            }
            ElementType::ActivityPartition => d.border_style = 3,
            ElementType::Interaction
            | ElementType::InteractionFragment
            | ElementType::InteractionOccurrence => {
                d.border_style = 3;
                d.pdata = pdata(["0", "", "", ""]);
            }
            ElementType::State => d.pdata = pdata(["0", "0", "", ""]),
            ElementType::Text => d.pdata = pdata(["0", "", "0", ""]),
            t if mirrors_status(t) => d.pdata = pdata([status, "Medium", "Medium", ""]),
            _ => {}
        }
        d
    }
}

impl Element {
    /// A new element with the values Enterprise Architect writes for a new
    /// element of its type (research section 7.4, decision 0014): version
    /// and phase `1.0`, complexity `1`, status `Proposed`, scope `Public`,
    /// language `<none>`, default colours and border width, plus the
    /// type specific `NType`, `Abstract`, `BorderStyle` and `PDATA`
    /// values. The id is assigned when the element is stored.
    pub fn new(element_type: ElementType, name: impl Into<String>, package: PackageId) -> Self {
        let status = "Proposed".to_owned();
        let defaults = TypeDefaults::of(&element_type, &status);
        Self {
            id: ElementId(0),
            guid: Guid::new_random(),
            element_type,
            subtype: defaults.subtype,
            name: name.into(),
            alias: String::new(),
            notes: String::new(),
            package,
            parent: None,
            stereotype: defaults.stereotype.to_owned(),
            author: String::new(),
            version: "1.0".to_owned(),
            phase: "1.0".to_owned(),
            status,
            complexity: "1".to_owned(),
            scope: "Public".to_owned(),
            visibility: String::new(),
            persistence: String::new(),
            concurrency: String::new(),
            multiplicity: String::new(),
            cardinality: String::new(),
            is_abstract: defaults.is_abstract,
            is_root: false,
            is_leaf: false,
            is_spec: false,
            is_active: false,
            classifier: None,
            classifier_guid: String::new(),
            position: None,
            language: NO_LANGUAGE.to_owned(),
            gen_file: String::new(),
            gen_option: String::new(),
            gen_links: String::new(),
            header1: String::new(),
            header2: String::new(),
            keywords: String::new(),
            pdata: defaults.pdata,
            style: KvList::default(),
            style_ex: KvList::default(),
            run_state: String::new(),
            fill_color: Colorref::DEFAULT,
            font_color: Colorref::DEFAULT,
            border_color: Colorref::DEFAULT,
            border_width: -1,
            border_style: defaults.border_style,
            effort: 0,
            tagged: 0,
            diagram: None,
            state_flags: String::new(),
            package_flags: String::new(),
            action_flags: String::new(),
            event_flags: String::new(),
            created: String::new(),
            modified: String::new(),
        }
    }

    /// `true` for the types whose `PDATA1` repeats the status, with
    /// priority and difficulty `Medium` in `PDATA2` and `PDATA3`
    /// (requirements and the other project management items).
    pub fn mirrors_status(&self) -> bool {
        mirrors_status(&self.element_type)
    }

    /// Sets the status, and its copy in `PDATA1` for the types that keep
    /// one (see [`Element::mirrors_status`]).
    pub fn set_status(&mut self, status: &str) {
        status.clone_into(&mut self.status);
        if self.mirrors_status() {
            status.clone_into(&mut self.pdata[0]);
        }
    }

    /// `true` for the element twin of a package.
    pub fn is_package(&self) -> bool {
        self.element_type == ElementType::Package
    }

    /// For a package twin, the package id stored in `PDATA1`.
    pub fn twin_package(&self) -> Option<PackageId> {
        self.is_package()
            .then(|| self.pdata[0].trim().parse().ok().map(PackageId))
            .flatten()
    }
}
