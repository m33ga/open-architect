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

impl Element {
    /// A new element with the values EA writes for a new element (research
    /// section 7.4): version and phase `1.0`, complexity `1`, status
    /// `Proposed`, scope `Public`, default colours. The id is assigned when
    /// the element is stored.
    pub fn new(element_type: ElementType, name: impl Into<String>, package: PackageId) -> Self {
        let is_class = element_type == ElementType::Class;
        Self {
            id: ElementId(0),
            guid: Guid::new_random(),
            element_type,
            subtype: 0,
            name: name.into(),
            alias: String::new(),
            notes: String::new(),
            package,
            parent: None,
            stereotype: String::new(),
            author: String::new(),
            version: "1.0".to_owned(),
            phase: "1.0".to_owned(),
            status: "Proposed".to_owned(),
            complexity: "1".to_owned(),
            scope: "Public".to_owned(),
            visibility: String::new(),
            persistence: String::new(),
            concurrency: String::new(),
            multiplicity: String::new(),
            cardinality: String::new(),
            is_abstract: false,
            is_root: false,
            is_leaf: false,
            is_spec: false,
            is_active: false,
            classifier: None,
            classifier_guid: String::new(),
            position: None,
            language: String::new(),
            gen_file: String::new(),
            gen_option: String::new(),
            gen_links: String::new(),
            header1: String::new(),
            header2: String::new(),
            keywords: String::new(),
            pdata: [
                String::new(),
                String::new(),
                String::new(),
                if is_class {
                    "0".to_owned()
                } else {
                    String::new()
                },
            ],
            style: KvList::default(),
            style_ex: KvList::default(),
            run_state: String::new(),
            fill_color: Colorref::DEFAULT,
            font_color: Colorref::DEFAULT,
            border_color: Colorref::DEFAULT,
            border_width: if is_class { 1 } else { -1 },
            border_style: 0,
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
