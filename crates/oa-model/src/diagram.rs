//! Diagrams, diagram objects and diagram links (FR-REPO-149 to 151).

use serde::{Deserialize, Serialize};

use crate::codec::{DiagramRect, KvList, LinkGeometry, LinkPath, LinkStyle, ObjectStyle};
use crate::id::{
    ConnectorId, DiagramId, DiagramLinkId, DiagramObjectId, ElementId, Guid, PackageId,
};
use crate::vocab::DiagramType;

/// The `PDATA` EA writes on a new diagram (research section 12.2).
pub const DEFAULT_DIAGRAM_PDATA: &str = "HideRel=0;ShowTags=0;ShowReqs=0;ShowCons=0;OpParams=1;\
ShowSN=0;ScalePI=0;PPgs.cx=0;PPgs.cy=0;PSize=9;ShowIcons=1;SuppCN=0;HideProps=0;HideParents=0;\
UseAlias=0;HideAtts=0;HideOps=0;HideStereo=0;HideEStereo=0;ShowRec=1;ShowRes=0;ShowShape=1;FormName=;";

/// The `Swimlanes` value EA writes on a new diagram.
pub const DEFAULT_SWIMLANES: &str = "locked=false;orientation=0;width=0;inbar=false;names=false;\
color=-1;bold=false;fcol=0;tcol=-1;ofCol=-1;ufCol=-1;hl=1;ufh=0;hh=0;cls=0;bw=0;hli=0;bro=0;";

/// The `StyleEx` keys Enterprise Architect writes first on a new diagram.
const STYLE_HEAD: &str = "ExcludeRTF=0;DocAll=0;HideQuals=0;AttPkg=1;ShowTests=0;ShowMaint=0;";
/// The `StyleEx` keys after the diagram type's own ones.
const STYLE_BODY: &str = "MatrixActive=0;SwimlanesActive=1;KanbanActive=0;MatrixLineWidth=1;\
MatrixLineClr=0;MatrixLocked=0;TConnectorNotation=UML 2.1;TExplicitNavigability=0;\
AdvancedElementProps=1;AdvancedFeatureProps=1;AdvancedConnectorProps=1;m_bElementClassifier=1;\
SPT=1;MDGDgm=;STBLDgm=;ShowNotes=0;";
/// The last `StyleEx` keys.
const STYLE_TAIL: &str = "VisibleAttributeDetail=0;ShowOpRetType=1;SuppressBrackets=0;\
SuppConnectorLabels=0;PrintPageHeadFoot=0;ShowAsList=0;SuppressedCompartments=;Theme=:119;";

/// The `StyleEx` Enterprise Architect writes on a new diagram of a type
/// (research section 12.3): the same keys for every type, with sequence,
/// timing and state machine diagrams adding their own.
pub fn default_diagram_style(diagram_type: &DiagramType) -> KvList {
    let own = match diagram_type.as_str() {
        "Sequence" => "SuppressFOC=0;INT_ARGS=;INT_RET=;INT_ATT=;SeqTopMargin=50;",
        "Timing" => {
            "SuppressFOC=1;TDurLow=0;TDurHigh=100;TDurUnit=;TDurHide=0;StartPos=80;\
             TimeIntervalList=;INT_ARGS=;INT_RET=;INT_ATT=;"
        }
        _ => "SuppressFOC=1;",
    };
    let options = if diagram_type.as_str() == "Statechart" {
        "OPTIONS_CA564E64=6E228=79:4CCAC=100:;"
    } else {
        ""
    };
    KvList::parse(&format!(
        "{STYLE_HEAD}{own}{STYLE_BODY}{options}{STYLE_TAIL}"
    ))
}

/// A diagram (`t_diagram`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagram {
    /// `Diagram_ID`.
    pub id: DiagramId,
    /// `ea_guid`.
    pub guid: Guid,
    /// `Diagram_Type`.
    pub diagram_type: DiagramType,
    /// `Name`.
    pub name: String,
    /// Owning package (`Package_ID`).
    pub package: PackageId,
    /// Owning element of a child diagram (`ParentID`).
    pub parent: Option<ElementId>,
    /// `Notes`.
    pub notes: String,
    /// `Stereotype`.
    pub stereotype: String,
    /// `Author`.
    pub author: String,
    /// `Version`.
    pub version: String,
    /// `ShowDetails`.
    pub show_details: bool,
    /// `AttPub`.
    pub show_public: bool,
    /// `AttPri`.
    pub show_private: bool,
    /// `AttPro`.
    pub show_protected: bool,
    /// `ShowForeign` (show namespace).
    pub show_foreign: bool,
    /// `ShowBorder`.
    pub show_border: bool,
    /// `ShowPackageContents`.
    pub show_package_contents: bool,
    /// `Locked`.
    pub locked: bool,
    /// `Orientation` (`P` or `L`).
    pub orientation: String,
    /// `cx`: page width.
    pub page_width: i64,
    /// `cy`: page height.
    pub page_height: i64,
    /// `Scale`: zoom percent.
    pub scale: i64,
    /// `TPos`.
    pub position: Option<i64>,
    /// `HTMLPath`.
    pub html_path: String,
    /// `PDATA`: diagram display options.
    pub options: KvList,
    /// `StyleEx`: extended options (`MDGDgm=`, `Theme=`, ...).
    pub style_ex: KvList,
    /// `Swimlanes`.
    pub swimlanes: KvList,
    /// `CreatedDate` as stored.
    pub created: String,
    /// `ModifiedDate` as stored.
    pub modified: String,
}

impl Diagram {
    /// A new diagram with the values EA writes (research checklist item 6).
    pub fn new(diagram_type: DiagramType, name: impl Into<String>, package: PackageId) -> Self {
        Self {
            id: DiagramId(0),
            guid: Guid::new_random(),
            style_ex: default_diagram_style(&diagram_type),
            diagram_type,
            name: name.into(),
            package,
            parent: None,
            notes: String::new(),
            stereotype: String::new(),
            author: String::new(),
            version: "1.0".to_owned(),
            show_details: false,
            show_public: true,
            show_private: true,
            show_protected: true,
            show_foreign: true,
            show_border: true,
            show_package_contents: true,
            locked: false,
            orientation: "P".to_owned(),
            // The page Enterprise Architect 17.2 gives a new diagram.
            page_width: 800,
            page_height: 1100,
            scale: 100,
            position: None,
            html_path: String::new(),
            options: KvList::parse(DEFAULT_DIAGRAM_PDATA),
            swimlanes: KvList::parse(DEFAULT_SWIMLANES),
            created: String::new(),
            modified: String::new(),
        }
    }

    /// The extended (MDG) diagram type `Technology::Type` from `StyleEx`.
    pub fn extended_type(&self) -> Option<&str> {
        self.style_ex.get("MDGDgm").filter(|v| !v.is_empty())
    }
}

/// An element placed on a diagram (`t_diagramobjects`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagramObject {
    /// `Instance_ID`.
    pub id: DiagramObjectId,
    /// `Diagram_ID`.
    pub diagram: DiagramId,
    /// `Object_ID`.
    pub element: ElementId,
    /// Bounds, y-down.
    pub rect: DiagramRect,
    /// `Sequence`: z-order, 1-based, lowest value in front.
    pub z_order: i64,
    /// `ObjectStyle`.
    pub style: ObjectStyle,
}

impl DiagramObject {
    /// A new placement with a fresh `DUID`.
    pub fn new(diagram: DiagramId, element: ElementId, rect: DiagramRect) -> Self {
        Self {
            id: DiagramObjectId(0),
            diagram,
            element,
            rect,
            z_order: 1,
            style: ObjectStyle::with_duid(&crate::id::new_duid()),
        }
    }
}

/// A connector shown on a diagram (`t_diagramlinks`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagramLink {
    /// `Instance_ID`.
    pub id: DiagramLinkId,
    /// `DiagramID`.
    pub diagram: DiagramId,
    /// `ConnectorID`.
    pub connector: ConnectorId,
    /// `Geometry`: end offsets and label positions.
    pub geometry: LinkGeometry,
    /// `Style`: line style, placement references, colour and width.
    pub style: LinkStyle,
    /// `Path`: bend points.
    pub path: LinkPath,
    /// `Hidden`: the connector is hidden on this diagram.
    pub hidden: bool,
}
