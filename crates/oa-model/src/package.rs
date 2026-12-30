//! Packages: model roots, Views and ordinary packages (SRS 2.11).

use serde::{Deserialize, Serialize};

use crate::codec::KvList;
use crate::id::{ElementId, Guid, PackageId};

/// The date EA writes where a date is not set (`LastLoadDate` and
/// `LastSaveDate` of a new package): day 0 of its date type.
pub const EA_ZERO_DATE: &str = "1899-12-30 00:00:00";

/// A package (`t_package`).
///
/// A root model node has no parent and no element twin. Every other package
/// is also an element of type `Package` in its parent (FR-REPO-146); that
/// twin's id is [`Package::element`], and its GUID equals [`Package::guid`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    /// `Package_ID`.
    pub id: PackageId,
    /// `ea_guid`, shared with the element twin.
    pub guid: Guid,
    /// `Name`.
    pub name: String,
    /// `Parent_ID`; `None` for a root model node (stored as 0).
    pub parent: Option<PackageId>,
    /// `Notes`.
    pub notes: String,
    /// `Version`.
    pub version: String,
    /// `TPos`: position among sibling packages.
    pub position: Option<i64>,
    /// `PackageFlags`, for example `isModel=1;VICON=3;` on Views.
    pub flags: KvList,
    /// `CreatedDate` as stored (`YYYY-MM-DD HH:MM:SS`, local time).
    pub created: String,
    /// `ModifiedDate` as stored.
    pub modified: String,
    /// `Namespace`.
    pub namespace: String,
    /// `CodePath`.
    pub code_path: String,
    /// `XMLPath` (controlled package file).
    pub xml_path: String,
    /// `IsControlled`.
    pub is_controlled: bool,
    /// `Protected`.
    pub protected: bool,
    /// `PkgOwner`.
    pub owner: String,
    /// `UMLVersion`.
    pub uml_version: String,
    /// `UseDTD`.
    pub use_dtd: bool,
    /// `LogXML`.
    pub log_xml: bool,
    /// `BatchSave`.
    pub batch_save: Option<i64>,
    /// `BatchLoad`.
    pub batch_load: Option<i64>,
    /// `LastLoadDate`: when a controlled package was last loaded from its
    /// file; EA writes its zero date `1899-12-30 00:00:00` on a new package.
    #[serde(default)]
    pub last_load: String,
    /// `LastSaveDate`: when a controlled package was last saved to its file.
    #[serde(default)]
    pub last_save: String,
    /// The element twin (`t_object` row with `Object_Type 'Package'`), when
    /// the package is not a root.
    pub element: Option<ElementId>,
}

impl Package {
    /// A new package named `name` under `parent` (`None` for a root model
    /// node), with a fresh GUID and the values EA writes: version `1.0`,
    /// batch flags 0 and the zero date as the last load and save.
    /// The id is assigned when the package is stored.
    pub fn new(name: impl Into<String>, parent: Option<PackageId>) -> Self {
        Self {
            id: PackageId(0),
            guid: Guid::new_random(),
            name: name.into(),
            parent,
            notes: String::new(),
            version: "1.0".to_owned(),
            position: None,
            flags: KvList::default(),
            created: String::new(),
            modified: String::new(),
            namespace: String::new(),
            code_path: String::new(),
            xml_path: String::new(),
            is_controlled: false,
            protected: false,
            owner: String::new(),
            uml_version: String::new(),
            use_dtd: false,
            log_xml: false,
            batch_save: Some(0),
            batch_load: Some(0),
            last_load: EA_ZERO_DATE.to_owned(),
            last_save: EA_ZERO_DATE.to_owned(),
            element: None,
        }
    }

    /// `true` for a model root node.
    pub fn is_root(&self) -> bool {
        self.parent.is_none()
    }

    /// The View icon number when this package is flagged as a View
    /// (`isModel=1;VICON=<n>;`).
    pub fn view_icon(&self) -> Option<i64> {
        (self.flags.get("isModel") == Some("1"))
            .then(|| self.flags.get_int("VICON"))
            .flatten()
    }
}
