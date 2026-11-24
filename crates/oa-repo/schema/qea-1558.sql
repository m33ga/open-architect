-- Open Architect project schema: EA repository schema release 1558 as found in .qea
-- files. Derived from docs/research/repository-schema.sql (part 1); see that file and
-- docs/research/repository-schema.md for the sources and confidence tags. Executed inside
-- one transaction after the file level pragmas (page size 4096, UTF-8, no auto vacuum,
-- rollback journal) by oa_repo when a new project is created.

-- t_attribute: Attributes (UML properties, enumeration literals, table columns) owned by an element. Automation: Attribute. [usysTables: "Object Attributes", RelOrder 6, since 1.1.0]
CREATE TABLE t_attribute
(
	Object_ID INTEGER NULL DEFAULT 0,
	Name TEXT NULL COLLATE NOCASE,
	Scope TEXT NULL COLLATE NOCASE,
	Stereotype TEXT NULL COLLATE NOCASE,
	Containment TEXT NULL COLLATE NOCASE,
	IsStatic INTEGER NULL DEFAULT 0,
	IsCollection INTEGER NULL DEFAULT 0,
	IsOrdered INTEGER NULL DEFAULT 0,
	AllowDuplicates INTEGER NULL DEFAULT 0,
	LowerBound TEXT NULL COLLATE NOCASE,
	UpperBound TEXT NULL COLLATE NOCASE,
	Container TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Derived TEXT NULL COLLATE NOCASE,
	ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Pos INTEGER NULL,
	GenOption TEXT NULL COLLATE NOCASE,
	Length INTEGER NULL,
	Precision INTEGER NULL,
	Scale INTEGER NULL,
	Const INTEGER NULL,
	Style TEXT NULL COLLATE NOCASE,
	Classifier TEXT NULL COLLATE NOCASE,
	"Default" TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	StyleEx TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_attribute_classifier ON t_attribute (Classifier ASC);
CREATE INDEX ix_attribute_name ON t_attribute (Name ASC);
CREATE INDEX ix_attribute_objectid ON t_attribute (Object_ID ASC);
CREATE INDEX ix_attribute_type ON t_attribute (Type ASC);
CREATE UNIQUE INDEX uq_attribute_eaguid ON t_attribute (ea_guid ASC);

-- t_attributeconstraints: Constraints on an attribute (keyed by attribute ID). Automation: AttributeConstraint. [usysTables: "Attribute Constraints", RelOrder 7, since 1.1.0]
CREATE TABLE t_attributeconstraints
(
	Object_ID INTEGER NULL DEFAULT 0,
	"Constraint" TEXT NOT NULL COLLATE NOCASE,
	AttName TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	ID INTEGER NOT NULL,
	CONSTRAINT pk_attributeconstraints PRIMARY KEY ("Constraint", ID)
);
CREATE INDEX ix_attributeconstraints_objid ON t_attributeconstraints (Object_ID ASC);

-- t_attributetag: Tagged values on attributes. Automation: AttributeTag. [usysTables: "Attribute Tag", RelOrder 7, since 3.0.0]
CREATE TABLE t_attributetag
(
	PropertyID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	ElementID INTEGER NULL DEFAULT 0,
	Property TEXT NULL COLLATE NOCASE,
	VALUE TEXT NULL COLLATE NOCASE,
	NOTES TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_attributetag_eaguid ON t_attributetag (ea_guid ASC);
CREATE INDEX ix_attributetag_elementid ON t_attributetag (ElementID ASC);
CREATE INDEX ix_attributetag_elementidprop ON t_attributetag (ElementID ASC, Property ASC);
CREATE INDEX ix_attributetag_property ON t_attributetag (Property ASC);
CREATE INDEX ix_attributetag_value ON t_attributetag (VALUE ASC);

-- t_authors: Project authors list (Settings > People). [usysTables: "Project Authors", RelOrder 1, since 1.1.0]
CREATE TABLE t_authors
(
	AuthorName TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Roles TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_cardinality: Pick list of multiplicity strings offered in the UI. [usysTables: "Object Cardinality", RelOrder 1, since 1.1.0]
CREATE TABLE t_cardinality
(
	Cardinality TEXT NOT NULL PRIMARY KEY COLLATE NOCASE
);

-- t_category: Categories (legacy grouping list). [usysTables: "Category", RelOrder 1, since 3.5.0]
CREATE TABLE t_category
(
	CategoryID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	NOTES TEXT NULL COLLATE NOCASE
);

-- t_clients: Project clients list. [usysTables: "Project Clients", RelOrder 1, since 1.1.0]
CREATE TABLE t_clients
(
	Name TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Organisation TEXT NULL COLLATE NOCASE,
	Phone1 TEXT NULL COLLATE NOCASE,
	Phone2 TEXT NULL COLLATE NOCASE,
	Mobile TEXT NULL COLLATE NOCASE,
	Fax TEXT NULL COLLATE NOCASE,
	Email TEXT NULL COLLATE NOCASE,
	Roles TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_complexitytypes: Complexity pick list with weights (estimation). [usysTables: "Complexity Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_complexitytypes
(
	Complexity TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	NumericWeight INTEGER NULL DEFAULT 0
);
CREATE INDEX ix_complexitytypes_numweight ON t_complexitytypes (NumericWeight ASC);

-- t_connector: All relationships (connectors) between elements. Automation: Connector + two ConnectorEnd views. [usysTables: "Connectors", RelOrder 6, since 1.1.0]
CREATE TABLE t_connector
(
	Connector_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	Direction TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Connector_Type TEXT NULL COLLATE NOCASE,
	SubType TEXT NULL COLLATE NOCASE,
	SourceCard TEXT NULL COLLATE NOCASE,
	SourceAccess TEXT NULL COLLATE NOCASE,
	SourceElement TEXT NULL COLLATE NOCASE,
	DestCard TEXT NULL COLLATE NOCASE,
	DestAccess TEXT NULL COLLATE NOCASE,
	DestElement TEXT NULL COLLATE NOCASE,
	SourceRole TEXT NULL COLLATE NOCASE,
	SourceRoleType TEXT NULL COLLATE NOCASE,
	SourceRoleNote TEXT NULL COLLATE NOCASE,
	SourceContainment TEXT NULL COLLATE NOCASE,
	SourceIsAggregate INTEGER NULL DEFAULT 0,
	SourceIsOrdered INTEGER NULL DEFAULT 0,
	SourceQualifier TEXT NULL COLLATE NOCASE,
	DestRole TEXT NULL COLLATE NOCASE,
	DestRoleType TEXT NULL COLLATE NOCASE,
	DestRoleNote TEXT NULL COLLATE NOCASE,
	DestContainment TEXT NULL COLLATE NOCASE,
	DestIsAggregate INTEGER NULL DEFAULT 0,
	DestIsOrdered INTEGER NULL DEFAULT 0,
	DestQualifier TEXT NULL COLLATE NOCASE,
	Start_Object_ID INTEGER NULL DEFAULT 0,
	End_Object_ID INTEGER NULL DEFAULT 0,
	Top_Start_Label TEXT NULL COLLATE NOCASE,
	Top_Mid_Label TEXT NULL COLLATE NOCASE,
	Top_End_Label TEXT NULL COLLATE NOCASE,
	Btm_Start_Label TEXT NULL COLLATE NOCASE,
	Btm_Mid_Label TEXT NULL COLLATE NOCASE,
	Btm_End_Label TEXT NULL COLLATE NOCASE,
	Start_Edge INTEGER NULL DEFAULT 0,
	End_Edge INTEGER NULL DEFAULT 0,
	PtStartX INTEGER NULL DEFAULT 0,
	PtStartY INTEGER NULL DEFAULT 0,
	PtEndX INTEGER NULL DEFAULT 0,
	PtEndY INTEGER NULL DEFAULT 0,
	SeqNo INTEGER NULL DEFAULT 0,
	HeadStyle INTEGER NULL DEFAULT 0,
	LineStyle INTEGER NULL DEFAULT 0,
	RouteStyle INTEGER NULL DEFAULT 0,
	IsBold INTEGER NULL DEFAULT 0,
	LineColor INTEGER NULL DEFAULT 0,
	Stereotype TEXT NULL COLLATE NOCASE,
	VirtualInheritance TEXT NULL COLLATE NOCASE,
	LinkAccess TEXT NULL COLLATE NOCASE,
	PDATA1 TEXT NULL COLLATE NOCASE,
	PDATA2 TEXT NULL COLLATE NOCASE,
	PDATA3 TEXT NULL COLLATE NOCASE,
	PDATA4 TEXT NULL COLLATE NOCASE,
	PDATA5 TEXT NULL COLLATE NOCASE,
	DiagramID INTEGER NULL DEFAULT 0,
	ea_guid TEXT NULL COLLATE NOCASE,
	SourceConstraint TEXT NULL COLLATE NOCASE,
	DestConstraint TEXT NULL COLLATE NOCASE,
	SourceIsNavigable INTEGER NULL,
	DestIsNavigable INTEGER NULL,
	IsRoot INTEGER NULL,
	IsLeaf INTEGER NULL,
	IsSpec INTEGER NULL,
	SourceChangeable TEXT NULL COLLATE NOCASE,
	DestChangeable TEXT NULL COLLATE NOCASE,
	SourceTS TEXT NULL COLLATE NOCASE,
	DestTS TEXT NULL COLLATE NOCASE,
	StateFlags TEXT NULL COLLATE NOCASE,
	ActionFlags TEXT NULL COLLATE NOCASE,
	IsSignal INTEGER NULL,
	IsStimulus INTEGER NULL,
	DispatchAction TEXT NULL COLLATE NOCASE,
	Target2 INTEGER NULL,
	StyleEx TEXT NULL COLLATE NOCASE,
	SourceStereotype TEXT NULL COLLATE NOCASE,
	DestStereotype TEXT NULL COLLATE NOCASE,
	SourceStyle TEXT NULL COLLATE NOCASE,
	DestStyle TEXT NULL COLLATE NOCASE,
	EventFlags TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_connector_connectortype ON t_connector (Connector_Type ASC);
CREATE INDEX ix_connector_diagramid ON t_connector (DiagramID ASC);
CREATE INDEX ix_connector_endobjectid ON t_connector (End_Object_ID ASC);
CREATE INDEX ix_connector_endobjidconnid ON t_connector (End_Object_ID ASC, Connector_ID ASC);
CREATE INDEX ix_connector_pdata1 ON t_connector (PDATA1 ASC);
CREATE INDEX ix_connector_pdata3 ON t_connector (PDATA3 ASC);
CREATE INDEX ix_connector_pdata5 ON t_connector (PDATA5 ASC);
CREATE INDEX ix_connector_seqno ON t_connector (SeqNo ASC);
CREATE INDEX ix_connector_startobjectid ON t_connector (Start_Object_ID ASC);
CREATE INDEX ix_connector_startobjidconnid ON t_connector (Start_Object_ID ASC, Connector_ID ASC);
CREATE INDEX ix_connector_subtype ON t_connector (SubType ASC);
CREATE UNIQUE INDEX uq_connector_eaguid ON t_connector (ea_guid ASC);

-- t_connectorconstraint: Constraints on a connector. Automation: ConnectorConstraint. [usysTables: "Connector Constraints", RelOrder 7, since 1.1.0]
CREATE TABLE t_connectorconstraint
(
	ConnectorID INTEGER NOT NULL DEFAULT 0,
	"Constraint" TEXT NOT NULL COLLATE NOCASE,
	ConstraintType TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_connectorconstraint PRIMARY KEY (ConnectorID, "Constraint")
);
CREATE INDEX ix_connectorconstraint_connid ON t_connectorconstraint (ConnectorID ASC);
CREATE INDEX ix_connectorconstraint_constr ON t_connectorconstraint ("Constraint" ASC);

-- t_connectortag: Tagged values on connectors. Automation: ConnectorTag. [usysTables: "Connector Tag", RelOrder 7, since 3.0.0]
CREATE TABLE t_connectortag
(
	PropertyID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	ElementID INTEGER NULL DEFAULT 0,
	Property TEXT NULL COLLATE NOCASE,
	VALUE TEXT NULL COLLATE NOCASE,
	NOTES TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_connectortag_eaguid ON t_connectortag (ea_guid ASC);
CREATE INDEX ix_connectortag_elementid ON t_connectortag (ElementID ASC);
CREATE INDEX ix_connectortag_property ON t_connectortag (Property ASC);
CREATE INDEX ix_connectortag_value ON t_connectortag (VALUE ASC);

-- t_connectortypes: Connector type vocabulary (seeded, 30 rows). [usysTables: "Connector Types", RelOrder 1, since 3.5.0]
CREATE TABLE t_connectortypes
(
	Connector_Type TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE
);

-- t_constants: Name/value constants (estimation factors, project name). [usysTables: "Constants", RelOrder 1, since 1.1.0]
CREATE TABLE t_constants
(
	ConstantName TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	ConstantValue TEXT NULL COLLATE NOCASE
);

-- t_constrainttypes: Constraint type vocabulary (Invariant, Pre-condition, ...). [usysTables: "Constraint Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_constrainttypes
(
	"Constraint" TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_datatypes: Language (Type=Code) and DBMS (Type=DDL) datatype catalogue per product. [usysTables: "Data Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_datatypes
(
	Type TEXT NULL COLLATE NOCASE,
	ProductName TEXT NULL COLLATE NOCASE,
	DataType TEXT NULL COLLATE NOCASE,
	Size INTEGER NULL,
	MaxLen INTEGER NULL,
	MaxPrec INTEGER NULL,
	MaxScale INTEGER NULL DEFAULT 0,
	DefaultLen INTEGER NULL,
	DefaultPrec INTEGER NULL,
	DefaultScale INTEGER NULL,
	User INTEGER NULL,
	PDATA1 TEXT NULL COLLATE NOCASE,
	PDATA2 TEXT NULL COLLATE NOCASE,
	PDATA3 TEXT NULL COLLATE NOCASE,
	PDATA4 TEXT NULL COLLATE NOCASE,
	HasLength TEXT NULL COLLATE NOCASE,
	GenericType TEXT NULL COLLATE NOCASE,
	DatatypeID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT
);
CREATE INDEX ix_datatypes_datatype ON t_datatypes (DataType ASC);
CREATE INDEX ix_datatypes_productname ON t_datatypes (ProductName ASC);

-- t_diagram: Diagrams. Automation: Diagram. [usysTables: "Diagrams", RelOrder 5, since 1.1.0]
CREATE TABLE t_diagram
(
	Diagram_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Package_ID INTEGER NULL DEFAULT 1,
	ParentID INTEGER NULL DEFAULT 0,
	Diagram_Type TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Version TEXT NULL DEFAULT '1.0' COLLATE NOCASE,
	Author TEXT NULL COLLATE NOCASE,
	ShowDetails INTEGER NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	Stereotype TEXT NULL COLLATE NOCASE,
	AttPub INTEGER NOT NULL DEFAULT 1,
	AttPri INTEGER NOT NULL DEFAULT 1,
	AttPro INTEGER NOT NULL DEFAULT 1,
	Orientation TEXT NULL DEFAULT 'P' COLLATE NOCASE,
	cx INTEGER NULL DEFAULT 0,
	cy INTEGER NULL DEFAULT 0,
	Scale INTEGER NULL DEFAULT 100,
	CreatedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	ModifiedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	HTMLPath TEXT NULL COLLATE NOCASE,
	ShowForeign INTEGER NOT NULL DEFAULT 1,
	ShowBorder INTEGER NOT NULL DEFAULT 1,
	ShowPackageContents INTEGER NOT NULL DEFAULT 1,
	PDATA TEXT NULL COLLATE NOCASE,
	Locked INTEGER NOT NULL DEFAULT 0,
	ea_guid TEXT NULL COLLATE NOCASE,
	TPos INTEGER NULL,
	Swimlanes TEXT NULL COLLATE NOCASE,
	StyleEx TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_diagram_diagramtype ON t_diagram (Diagram_Type ASC);
CREATE INDEX ix_diagram_packageid ON t_diagram (Package_ID ASC);
CREATE INDEX ix_diagram_parentid ON t_diagram (ParentID ASC);
CREATE UNIQUE INDEX uq_diagram_eaguid ON t_diagram (ea_guid ASC);

-- t_diagramlinks: Per-diagram presentation of a connector (route, label positions, hidden flag). Automation: DiagramLink. [usysTables: "Diagram Links", RelOrder 6, since 1.1.0]
CREATE TABLE t_diagramlinks
(
	DiagramID INTEGER NULL,
	ConnectorID INTEGER NULL DEFAULT 0,
	Geometry TEXT NULL COLLATE NOCASE,
	Style TEXT NULL COLLATE NOCASE,
	Hidden INTEGER NOT NULL DEFAULT 0,
	Path TEXT NULL COLLATE NOCASE,
	Instance_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT
);
CREATE INDEX ix_diagramlinks_connectorid ON t_diagramlinks (ConnectorID ASC);
CREATE INDEX ix_diagramlinks_diagramid ON t_diagramlinks (DiagramID ASC);

-- t_diagramobjects: Per-diagram placement of an element (rectangle, z-order, style). Automation: DiagramObject. [usysTables: "Diagram Objects", RelOrder 6, since 1.1.0]
CREATE TABLE t_diagramobjects
(
	Diagram_ID INTEGER NULL DEFAULT 0,
	Object_ID INTEGER NULL DEFAULT 0,
	RectTop INTEGER NULL DEFAULT 0,
	RectLeft INTEGER NULL DEFAULT 0,
	RectRight INTEGER NULL DEFAULT 0,
	RectBottom INTEGER NULL DEFAULT 0,
	Sequence INTEGER NULL DEFAULT 0,
	ObjectStyle TEXT NULL COLLATE NOCASE,
	Instance_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT
);
CREATE INDEX ix_diagramobjects_diagramid ON t_diagramobjects (Diagram_ID ASC);
CREATE INDEX ix_diagramobjects_objectid ON t_diagramobjects (Object_ID ASC);
CREATE INDEX ix_diagramobjects_sequence ON t_diagramobjects (Sequence ASC);

-- t_diagramtypes: Legacy diagram type vocabulary (seeded, 15 rows). [usysTables: "Diagram Types", RelOrder 2, since 1.1.0]
CREATE TABLE t_diagramtypes
(
	Diagram_Type TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Package_ID INTEGER NULL DEFAULT 0
);
CREATE INDEX ix_diagramtypes_packageid ON t_diagramtypes (Package_ID ASC);

-- t_document: Generic document/blob store: linked documents, baselines, profile backups (SSBackup), MDG technologies, etc. [usysTables: "Document", RelOrder 7, since 3.5.0]
CREATE TABLE t_document
(
	DocID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	DocName TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Style TEXT NULL COLLATE NOCASE,
	ElementID TEXT NOT NULL COLLATE NOCASE,
	ElementType TEXT NOT NULL COLLATE NOCASE,
	StrContent TEXT NULL COLLATE NOCASE,
	BinContent BLOB NULL,
	DocType TEXT NULL COLLATE NOCASE,
	Author TEXT NULL COLLATE NOCASE,
	Version TEXT NULL COLLATE NOCASE,
	IsActive INTEGER NULL DEFAULT 1,
	Sequence INTEGER NULL DEFAULT 0,
	DocDate TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_document_author ON t_document (Author ASC);
CREATE INDEX ix_document_doctype ON t_document (DocType ASC);
CREATE INDEX ix_document_elementid ON t_document (ElementID ASC);
CREATE INDEX ix_document_style ON t_document (Style ASC);
CREATE INDEX ix_document_version ON t_document (Version ASC);

-- t_ecf: Environment complexity factors (use case points estimation). [usysTables: "ECF Values", RelOrder 1, since 1.1.0]
CREATE TABLE t_ecf
(
	ECFID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Weight REAL NULL DEFAULT 1,
	Value REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_ecf_weight ON t_ecf (Weight ASC);

-- t_efforttypes: Effort type pick list. [usysTables: "Effort Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_efforttypes
(
	EffortType TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_efforttypes_numericweight ON t_efforttypes (NumericWeight ASC);

-- t_files: Repository-level file references. [usysTables: "Files", RelOrder 7, since 3.5.0]
CREATE TABLE t_files
(
	FileID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	AppliesTo TEXT NULL COLLATE NOCASE,
	Category TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	File TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	FileDate TEXT NULL COLLATE NOCASE,
	FileSize INTEGER NULL
);
CREATE INDEX ix_files_appliesto ON t_files (AppliesTo ASC);
CREATE INDEX ix_files_appliestoname ON t_files (AppliesTo ASC, Name ASC);
CREATE INDEX ix_files_appliestonamedatesize ON t_files (AppliesTo ASC, Name ASC, FileDate ASC, FileSize ASC);
CREATE INDEX ix_files_appliestonamesize ON t_files (AppliesTo ASC, Name ASC, FileSize ASC);
CREATE INDEX ix_files_category ON t_files (Category ASC);
CREATE INDEX ix_files_filesize ON t_files (FileSize ASC);
CREATE INDEX ix_files_name ON t_files (Name ASC);

-- t_genopt: Generation options per scope (code generation, state machine generation, MDG options). [usysTables: "Generation Options", RelOrder 1, since 1.1.0]
CREATE TABLE t_genopt
(
	AppliesTo TEXT NULL COLLATE NOCASE,
	Option TEXT NULL COLLATE NOCASE
);

-- t_glossary: Project glossary terms. Automation: Term. [usysTables: "Glossary", RelOrder 2, since 1.1.0]
CREATE TABLE t_glossary
(
	Term TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Meaning TEXT NULL COLLATE NOCASE,
	GlossaryID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT
);
CREATE INDEX ix_glossary_term ON t_glossary (Term ASC);
CREATE INDEX ix_glossary_type ON t_glossary (Type ASC);

-- t_html: HTML report templates. [usysTables: "HTML", RelOrder 7, since 3.5.0]
CREATE TABLE t_html
(
	Type TEXT NULL COLLATE NOCASE,
	Template TEXT NULL COLLATE NOCASE
);

-- t_image: Image library (alternate images for elements, ObjectStyle ImageID). [usysTables: "Images", RelOrder 7, since 3.1.0]
CREATE TABLE t_image
(
	ImageID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Image BLOB NULL
);

-- t_implement: Implementation type list. [usysTables: "Implementation Details", RelOrder 2, since 1.1.0]
CREATE TABLE t_implement
(
	Type TEXT NULL COLLATE NOCASE
);

-- t_issues: Project issues. Automation: ProjectIssues. [usysTables: "Issue Details", RelOrder 6, since 1.1.0]
CREATE TABLE t_issues
(
	Issue TEXT NULL COLLATE NOCASE,
	IssueDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	Owner TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Resolver TEXT NULL COLLATE NOCASE,
	DateResolved TEXT NULL COLLATE NOCASE,
	Resolution TEXT NULL COLLATE NOCASE,
	IssueID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Category TEXT NULL COLLATE NOCASE,
	Priority TEXT NULL COLLATE NOCASE,
	Severity TEXT NULL COLLATE NOCASE,
	IssueType TEXT NULL COLLATE NOCASE
);

-- t_lists: Generic GUID-keyed pick lists (constraint status types etc.). [usysTables: "Lists", RelOrder 1, since 3.5.0]
CREATE TABLE t_lists
(
	ListID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Category TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	NVal INTEGER NULL,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_mainttypes: Maintenance type pick list. [usysTables: "Maintenance Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_mainttypes
(
	MaintType TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_mainttypes_numericweight ON t_mainttypes (NumericWeight ASC);

-- t_method: Legacy method table (superseded by t_operation). [usysTables: "Methods", RelOrder 5, since 1.1.0]
CREATE TABLE t_method
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Name TEXT NOT NULL COLLATE NOCASE,
	Scope TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_method PRIMARY KEY (Object_ID, Name)
);
CREATE INDEX ix_method_objectid ON t_method (Object_ID ASC);

-- t_metrictypes: Metric type pick list. [usysTables: "Metric Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_metrictypes
(
	Metric TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_metrictypes_numericweight ON t_metrictypes (NumericWeight ASC);

-- t_object: All elements (classes, packages-as-elements, notes, boundaries, actions, ...). Automation: Element. [usysTables: "Object Details", RelOrder 3, since 1.1.0]
CREATE TABLE t_object
(
	Object_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Object_Type TEXT NULL COLLATE NOCASE,
	Diagram_ID INTEGER NULL DEFAULT 0,
	Name TEXT NULL COLLATE NOCASE,
	Alias TEXT NULL COLLATE NOCASE,
	Author TEXT NULL COLLATE NOCASE,
	Version TEXT NULL DEFAULT '1.0' COLLATE NOCASE,
	Note TEXT NULL COLLATE NOCASE,
	Package_ID INTEGER NULL DEFAULT 0,
	Stereotype TEXT NULL COLLATE NOCASE,
	NType INTEGER NULL DEFAULT 0,
	Complexity TEXT NULL DEFAULT '2' COLLATE NOCASE,
	Effort INTEGER NULL DEFAULT 0,
	Style TEXT NULL COLLATE NOCASE,
	Backcolor INTEGER NULL DEFAULT 0,
	BorderStyle INTEGER NULL DEFAULT 0,
	BorderWidth INTEGER NULL DEFAULT 0,
	Fontcolor INTEGER NULL DEFAULT 0,
	Bordercolor INTEGER NULL DEFAULT 0,
	CreatedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	ModifiedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	Abstract TEXT NULL COLLATE NOCASE,
	Tagged INTEGER NULL DEFAULT 0,
	PDATA1 TEXT NULL COLLATE NOCASE,
	PDATA2 TEXT NULL COLLATE NOCASE,
	PDATA3 TEXT NULL COLLATE NOCASE,
	PDATA4 TEXT NULL COLLATE NOCASE,
	PDATA5 TEXT NULL COLLATE NOCASE,
	Concurrency TEXT NULL COLLATE NOCASE,
	Visibility TEXT NULL COLLATE NOCASE,
	Persistence TEXT NULL COLLATE NOCASE,
	Cardinality TEXT NULL COLLATE NOCASE,
	GenType TEXT NULL COLLATE NOCASE,
	GenFile TEXT NULL COLLATE NOCASE,
	Header1 TEXT NULL COLLATE NOCASE,
	Header2 TEXT NULL COLLATE NOCASE,
	Phase TEXT NULL COLLATE NOCASE,
	Scope TEXT NULL COLLATE NOCASE,
	GenOption TEXT NULL COLLATE NOCASE,
	GenLinks TEXT NULL COLLATE NOCASE,
	Classifier INTEGER NULL,
	ea_guid TEXT NULL COLLATE NOCASE,
	ParentID INTEGER NULL,
	RunState TEXT NULL COLLATE NOCASE,
	Classifier_guid TEXT NULL COLLATE NOCASE,
	TPos INTEGER NULL,
	IsRoot INTEGER NULL DEFAULT 0,
	IsLeaf INTEGER NULL DEFAULT 0,
	IsSpec INTEGER NULL DEFAULT 0,
	IsActive INTEGER NULL DEFAULT 0,
	StateFlags TEXT NULL COLLATE NOCASE,
	PackageFlags TEXT NULL COLLATE NOCASE,
	Multiplicity TEXT NULL COLLATE NOCASE,
	StyleEx TEXT NULL COLLATE NOCASE,
	ActionFlags TEXT NULL COLLATE NOCASE,
	EventFlags TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_object_classifier ON t_object (Classifier ASC);
CREATE INDEX ix_object_classifierguid ON t_object (Classifier_guid ASC);
CREATE INDEX ix_object_eaguidclassifier ON t_object (ea_guid ASC, Classifier ASC);
CREATE INDEX ix_object_eventflags ON t_object (EventFlags ASC);
CREATE INDEX ix_object_name ON t_object (Name ASC);
CREATE INDEX ix_object_ntype ON t_object (NType ASC);
CREATE INDEX ix_object_objecttype ON t_object (Object_Type ASC);
CREATE INDEX ix_object_packageid ON t_object (Package_ID ASC);
CREATE INDEX ix_object_pdata1 ON t_object (PDATA1 ASC);
CREATE INDEX ix_object_pdata2 ON t_object (PDATA2 ASC);
CREATE INDEX ix_object_pdata3 ON t_object (PDATA3 ASC);
CREATE INDEX ix_object_pdata4 ON t_object (PDATA4 ASC);
CREATE INDEX ix_object_pdata5 ON t_object (PDATA5 ASC);
CREATE INDEX ix_object_pkgidpdata1class ON t_object (Package_ID ASC, PDATA1 ASC, Classifier ASC);
CREATE UNIQUE INDEX uq_object_eaguid ON t_object (ea_guid ASC);

-- t_objectconstraint: Element constraints. Automation: Constraint. [usysTables: "Object Constraints", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectconstraint
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	"Constraint" TEXT NOT NULL COLLATE NOCASE,
	ConstraintType TEXT NOT NULL COLLATE NOCASE,
	Weight REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectconstraint PRIMARY KEY (Object_ID, ConstraintType, "Constraint")
);
CREATE INDEX ix_objectconstraint_constr ON t_objectconstraint ("Constraint" ASC);
CREATE INDEX ix_objectconstraint_objectid ON t_objectconstraint (Object_ID ASC);

-- t_objecteffort: Element effort records. Automation: Effort. [usysTables: "Object Effort", RelOrder 5, since 1.1.0]
CREATE TABLE t_objecteffort
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Effort TEXT NOT NULL COLLATE NOCASE,
	EffortType TEXT NULL COLLATE NOCASE,
	EValue REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objecteffort PRIMARY KEY (Object_ID, Effort)
);
CREATE INDEX ix_objecteffort_objectid ON t_objecteffort (Object_ID ASC);

-- t_objectfiles: Files linked to an element. Automation: File. [usysTables: "Object Files", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectfiles
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	FileName TEXT NOT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Note TEXT NULL COLLATE NOCASE,
	FileSize TEXT NULL COLLATE NOCASE,
	FileDate TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectfiles PRIMARY KEY (Object_ID, FileName)
);

-- t_objectmetrics: Element metrics. Automation: Metric. [usysTables: "Object Metrics", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectmetrics
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Metric TEXT NOT NULL COLLATE NOCASE,
	MetricType TEXT NULL COLLATE NOCASE,
	EValue REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectmetrics PRIMARY KEY (Object_ID, Metric)
);
CREATE INDEX ix_objectmetrics_metric ON t_objectmetrics (Metric ASC);
CREATE INDEX ix_objectmetrics_metrictype ON t_objectmetrics (MetricType ASC);
CREATE INDEX ix_objectmetrics_objectid ON t_objectmetrics (Object_ID ASC);

-- t_objectproblems: Element issues/defects (maintenance). Automation: Issue. [usysTables: "Object Problems", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectproblems
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Problem TEXT NOT NULL COLLATE NOCASE,
	ProblemType TEXT NOT NULL COLLATE NOCASE,
	DateReported TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	ProblemNotes TEXT NULL COLLATE NOCASE,
	ReportedBy TEXT NULL COLLATE NOCASE,
	ResolvedBy TEXT NULL COLLATE NOCASE,
	DateResolved TEXT NULL COLLATE NOCASE,
	Version TEXT NULL COLLATE NOCASE,
	ResolverNotes TEXT NULL COLLATE NOCASE,
	Priority TEXT NULL COLLATE NOCASE,
	Severity TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectproblems PRIMARY KEY (Object_ID, ProblemType, Problem)
);
CREATE INDEX ix_objectproblems_objectid ON t_objectproblems (Object_ID ASC);
CREATE INDEX ix_objectproblems_problem ON t_objectproblems (Problem ASC);

-- t_objectproperties: Tagged values on elements. Automation: TaggedValue. [usysTables: "Object Properties", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectproperties
(
	PropertyID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Object_ID INTEGER NULL DEFAULT 0,
	Property TEXT NULL COLLATE NOCASE,
	Value TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_objectproperties_eaguid ON t_objectproperties (ea_guid ASC);
CREATE INDEX ix_objectproperties_objectid ON t_objectproperties (Object_ID ASC);
CREATE INDEX ix_objectproperties_objidprop ON t_objectproperties (Object_ID ASC, Property ASC);
CREATE INDEX ix_objectproperties_property ON t_objectproperties (Property ASC);
CREATE INDEX ix_objectproperties_value ON t_objectproperties (Value ASC);

-- t_objectrequires: Internal requirements of an element. Automation: Requirement. [usysTables: "Object Requires", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectrequires
(
	ReqID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Object_ID INTEGER NULL DEFAULT 0,
	Requirement TEXT NULL COLLATE NOCASE,
	ReqType TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Stability TEXT NULL COLLATE NOCASE,
	Difficulty TEXT NULL COLLATE NOCASE,
	Priority TEXT NULL COLLATE NOCASE,
	LastUpdate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE
);
CREATE INDEX ix_objectrequires_objectid ON t_objectrequires (Object_ID ASC);
CREATE INDEX ix_objectrequires_reqid ON t_objectrequires (ReqID ASC);
CREATE INDEX ix_objectrequires_requirement ON t_objectrequires (Requirement ASC);

-- t_objectresource: Resource allocation per element. Automation: Resource. [usysTables: "Object Resources", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectresource
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Resource TEXT NOT NULL COLLATE NOCASE,
	Role TEXT NOT NULL COLLATE NOCASE,
	Time REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	PercentComplete INTEGER NULL DEFAULT 0,
	DateStart TEXT NULL COLLATE NOCASE,
	DateEnd TEXT NULL COLLATE NOCASE,
	History TEXT NULL COLLATE NOCASE,
	ExpectedHours INTEGER NULL DEFAULT 0,
	ActualHours INTEGER NULL DEFAULT 0,
	CONSTRAINT pk_objectresource PRIMARY KEY (Object_ID, Resource, Role)
);
CREATE INDEX ix_objectresource_objectid ON t_objectresource (Object_ID ASC);

-- t_objectrisks: Element risks. Automation: Risk. [usysTables: "Object Risks", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectrisks
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Risk TEXT NOT NULL COLLATE NOCASE,
	RiskType TEXT NULL COLLATE NOCASE,
	EValue REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectrisks PRIMARY KEY (Object_ID, Risk)
);
CREATE INDEX ix_objectrisks_objectid ON t_objectrisks (Object_ID ASC);

-- t_objectscenarios: Element scenarios (use case flows). Automation: Scenario. [usysTables: "Object Scenarios", RelOrder 5, since 1.1.0]
CREATE TABLE t_objectscenarios
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Scenario TEXT NOT NULL COLLATE NOCASE,
	ScenarioType TEXT NULL COLLATE NOCASE,
	EValue REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	XMLContent TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objectscenarios PRIMARY KEY (Object_ID, Scenario)
);
CREATE INDEX ix_objectscenarios_objectid ON t_objectscenarios (Object_ID ASC);
CREATE INDEX ix_objectscenarios_oidevalscen ON t_objectscenarios (Object_ID ASC, EValue ASC, Scenario ASC);

-- t_objecttests: Element tests. Automation: Test. [usysTables: "Object Tests", RelOrder 5, since 1.1.0]
CREATE TABLE t_objecttests
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	Test TEXT NOT NULL COLLATE NOCASE,
	TestClass INTEGER NOT NULL DEFAULT 0,
	TestType TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	InputData TEXT NULL COLLATE NOCASE,
	AcceptanceCriteria TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	DateRun TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	Results TEXT NULL COLLATE NOCASE,
	RunBy TEXT NULL COLLATE NOCASE,
	CheckBy TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objecttests PRIMARY KEY (Object_ID, Test, TestClass)
);
CREATE INDEX ix_objecttests_objectid ON t_objecttests (Object_ID ASC);
CREATE INDEX ix_objecttests_objidtclassstat ON t_objecttests (Object_ID ASC, TestClass ASC, Status ASC);

-- t_objecttrx: Element transactions (estimation). [usysTables: "Object TRX", RelOrder 5, since 1.1.0]
CREATE TABLE t_objecttrx
(
	Object_ID INTEGER NOT NULL DEFAULT 0,
	TRX TEXT NOT NULL COLLATE NOCASE,
	TRXType TEXT NOT NULL COLLATE NOCASE,
	Weight REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_objecttrx PRIMARY KEY (Object_ID, TRXType, TRX)
);
CREATE INDEX ix_objecttrx_objectid ON t_objecttrx (Object_ID ASC);
CREATE INDEX ix_objecttrx_trx ON t_objecttrx (TRX ASC);

-- t_objecttypes: Element type vocabulary with legacy image ids (seeded, 80 rows). [usysTables: "Object Types", RelOrder 1, since 3.5.0]
CREATE TABLE t_objecttypes
(
	Object_Type TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	DesignObject INTEGER NULL,
	ImageID INTEGER NULL DEFAULT 0
);
CREATE INDEX ix_objecttypes_imageid ON t_objecttypes (ImageID ASC);

-- t_ocf: Object complexity factors (use case points). [usysTables: "OCF Values", RelOrder 1, since 1.1.0]
CREATE TABLE t_ocf
(
	ObjectType TEXT NULL COLLATE NOCASE,
	ComplexityWeight REAL NULL DEFAULT 0
);

-- t_operation: Operations owned by an element. Automation: Method. [usysTables: "Operations", RelOrder 5, since 1.1.0]
CREATE TABLE t_operation
(
	OperationID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Object_ID INTEGER NULL DEFAULT 0,
	Name TEXT NULL COLLATE NOCASE,
	Scope TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	ReturnArray TEXT NULL COLLATE NOCASE,
	Stereotype TEXT NULL COLLATE NOCASE,
	IsStatic TEXT NULL COLLATE NOCASE,
	Concurrency TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Behaviour TEXT NULL COLLATE NOCASE,
	Abstract TEXT NULL COLLATE NOCASE,
	GenOption TEXT NULL COLLATE NOCASE,
	Synchronized TEXT NULL COLLATE NOCASE,
	Pos INTEGER NULL,
	Const INTEGER NULL,
	Style TEXT NULL COLLATE NOCASE,
	Pure INTEGER NULL DEFAULT 0,
	Throws TEXT NULL COLLATE NOCASE,
	Classifier TEXT NULL COLLATE NOCASE,
	Code TEXT NULL COLLATE NOCASE,
	IsRoot INTEGER NULL DEFAULT 0,
	IsLeaf INTEGER NULL DEFAULT 0,
	IsQuery INTEGER NULL DEFAULT 0,
	StateFlags TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	StyleEx TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_operation_classifier ON t_operation (Classifier ASC);
CREATE INDEX ix_operation_name ON t_operation (Name ASC);
CREATE INDEX ix_operation_objectid ON t_operation (Object_ID ASC);
CREATE INDEX ix_operation_objectidopid ON t_operation (Object_ID ASC, OperationID ASC);
CREATE INDEX uq_operation_eaguid ON t_operation (ea_guid ASC);

-- t_operationparams: Operation parameters. Automation: Parameter. [usysTables: "Operation Parameters", RelOrder 6, since 1.1.0]
CREATE TABLE t_operationparams
(
	OperationID INTEGER NOT NULL DEFAULT 0,
	Name TEXT NOT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	"Default" TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Pos INTEGER NULL DEFAULT 0,
	Const INTEGER NULL,
	Style TEXT NULL COLLATE NOCASE,
	Kind TEXT NULL COLLATE NOCASE,
	Classifier TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	StyleEx TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_operationparams PRIMARY KEY (OperationID, Name)
);
CREATE INDEX ix_operationparams_classifier ON t_operationparams (Classifier ASC);
CREATE INDEX ix_operationparams_operationid ON t_operationparams (OperationID ASC);
CREATE INDEX ix_operationparams_opidpos ON t_operationparams (OperationID ASC, Pos ASC);
CREATE UNIQUE INDEX uq_operationparams_eaguid ON t_operationparams (ea_guid ASC);

-- t_operationposts: Operation post-conditions. Automation: MethodConstraint. [usysTables: "Operation Post Conditions", RelOrder 6, since 1.1.0]
CREATE TABLE t_operationposts
(
	OperationID INTEGER NOT NULL DEFAULT 0,
	PostCondition TEXT NOT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_operationposts PRIMARY KEY (OperationID, PostCondition)
);
CREATE INDEX ix_operationposts_operationid ON t_operationposts (OperationID ASC);

-- t_operationpres: Operation pre-conditions. Automation: MethodConstraint. [usysTables: "Operation Pre Conditions", RelOrder 6, since 1.1.0]
CREATE TABLE t_operationpres
(
	OperationID INTEGER NOT NULL DEFAULT 0,
	PreCondition TEXT NOT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_operationpres PRIMARY KEY (OperationID, PreCondition)
);
CREATE INDEX ix_operationpres_operationid ON t_operationpres (OperationID ASC);

-- t_operationtag: Tagged values on operations. Automation: MethodTag. [usysTables: "Operation Tag", RelOrder 7, since 3.0.0]
CREATE TABLE t_operationtag
(
	PropertyID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	ElementID INTEGER NULL DEFAULT 0,
	Property TEXT NULL COLLATE NOCASE,
	VALUE TEXT NULL COLLATE NOCASE,
	NOTES TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_operationtag_eaguid ON t_operationtag (ea_guid ASC);
CREATE INDEX ix_operationtag_elementid ON t_operationtag (ElementID ASC);
CREATE INDEX ix_operationtag_elementidprop ON t_operationtag (ElementID ASC, Property ASC);
CREATE INDEX ix_operationtag_property ON t_operationtag (Property ASC);
CREATE INDEX ix_operationtag_value ON t_operationtag (VALUE ASC);

-- t_package: Package tree (including root models). Automation: Package. [usysTables: "Packages", RelOrder 1, since 1.1.0]
CREATE TABLE t_package
(
	Package_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	Parent_ID INTEGER NULL DEFAULT 0,
	CreatedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	ModifiedDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	XMLPath TEXT NULL COLLATE NOCASE,
	IsControlled INTEGER NULL DEFAULT 0,
	LastLoadDate TEXT NULL COLLATE NOCASE,
	LastSaveDate TEXT NULL COLLATE NOCASE,
	Version TEXT NULL COLLATE NOCASE,
	Protected INTEGER NULL DEFAULT 0,
	PkgOwner TEXT NULL COLLATE NOCASE,
	UMLVersion TEXT NULL COLLATE NOCASE,
	UseDTD INTEGER NULL DEFAULT 0,
	LogXML INTEGER NULL DEFAULT 0,
	CodePath TEXT NULL COLLATE NOCASE,
	Namespace TEXT NULL COLLATE NOCASE,
	TPos INTEGER NULL,
	PackageFlags TEXT NULL COLLATE NOCASE,
	BatchSave INTEGER NULL,
	BatchLoad INTEGER NULL
);
CREATE INDEX ix_package_name ON t_package (Name ASC);
CREATE INDEX ix_package_packageid ON t_package (Package_ID ASC);
CREATE INDEX ix_package_parentid ON t_package (Parent_ID ASC);
CREATE UNIQUE INDEX uq_package_eaguid ON t_package (ea_guid ASC);

-- t_palette: Toolbox palettes (legacy). [usysTables: "Palettes", RelOrder 5, since 3.1.0]
CREATE TABLE t_palette
(
	PaletteID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE
);

-- t_paletteitem: Toolbox palette items (legacy). [usysTables: "Palette Items", RelOrder 7, since 3.1.0]
CREATE TABLE t_paletteitem
(
	PaletteID INTEGER NULL,
	ItemID INTEGER NULL
);

-- t_phase: Project phases. [usysTables: "Phases", RelOrder 7, since 3.5.0]
CREATE TABLE t_phase
(
	PhaseID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	PhaseName TEXT NULL COLLATE NOCASE,
	PhaseNotes TEXT NULL COLLATE NOCASE,
	PhaseStyle TEXT NULL COLLATE NOCASE,
	StartDate TEXT NULL COLLATE NOCASE,
	EndDate TEXT NULL COLLATE NOCASE,
	PhaseContent TEXT NULL COLLATE NOCASE
);

-- t_primitives: Primitive datatype list.
CREATE TABLE t_primitives
(
	Datatype TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE
);

-- t_problemtypes: Problem type pick list. [usysTables: "Problem Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_problemtypes
(
	ProblemType TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_problemtypes_numericweight ON t_problemtypes (NumericWeight ASC);

-- t_projectroles: Project roles pick list. Automation: ProjectRole. [usysTables: "Project Roles", RelOrder 1, since 1.1.0]
CREATE TABLE t_projectroles
(
	Role TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_propertytypes: Predefined tagged value types (tag definitions). Automation: PropertyType. [usysTables: "Property Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_propertytypes
(
	Property TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_requiretypes: Requirement type pick list. [usysTables: "Require Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_requiretypes
(
	Requirement TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_requiretypes_numericweight ON t_requiretypes (NumericWeight ASC);

-- t_resources: Project resources (people). Automation: ProjectResource. [usysTables: "Resources", RelOrder 1, since 1.1.0]
CREATE TABLE t_resources
(
	Name TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Organisation TEXT NULL COLLATE NOCASE,
	Phone1 TEXT NULL COLLATE NOCASE,
	Phone2 TEXT NULL COLLATE NOCASE,
	Mobile TEXT NULL COLLATE NOCASE,
	Fax TEXT NULL COLLATE NOCASE,
	Email TEXT NULL COLLATE NOCASE,
	Roles TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);

-- t_risktypes: Risk type pick list. [usysTables: "Risk Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_risktypes
(
	Risk TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_risktypes_numericweight ON t_risktypes (NumericWeight ASC);

-- t_roleconstraint: Constraints on a connector end (role). [usysTables: "Role Constraints", RelOrder 0, since 1.1.0]
CREATE TABLE t_roleconstraint
(
	ConnectorID INTEGER NOT NULL DEFAULT 0,
	"Constraint" TEXT NOT NULL COLLATE NOCASE,
	ConnectorEnd TEXT NOT NULL COLLATE NOCASE,
	ConstraintType TEXT NOT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_roleconstraint PRIMARY KEY (ConnectorID, "Constraint", ConnectorEnd, ConstraintType)
);
CREATE INDEX ix_roleconstraint_connectorid ON t_roleconstraint (ConnectorID ASC);
CREATE INDEX ix_roleconstraint_constraint ON t_roleconstraint ("Constraint" ASC);

-- t_rtf: RTF document generation settings (legacy). [usysTables: "RTF", RelOrder 7, since 3.5.0]
CREATE TABLE t_rtf
(
	Type TEXT NULL COLLATE NOCASE,
	Template TEXT NULL COLLATE NOCASE
);

-- t_rtfreport: RTF report definitions (legacy). [usysTables: "RTF Reports", RelOrder 1, since 1.1.0]
CREATE TABLE t_rtfreport
(
	TemplateID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	RootPackage INTEGER NULL DEFAULT 0,
	Filename TEXT NULL COLLATE NOCASE,
	Details INTEGER NULL DEFAULT 0,
	ProcessChildren INTEGER NULL DEFAULT 0,
	ShowDiagrams INTEGER NULL DEFAULT 0,
	Heading TEXT NULL COLLATE NOCASE,
	Requirements INTEGER NULL DEFAULT 0,
	Associations INTEGER NULL DEFAULT 0,
	Scenarios INTEGER NULL DEFAULT 0,
	ChildDiagrams INTEGER NULL DEFAULT 0,
	Attributes INTEGER NULL DEFAULT 0,
	Methods INTEGER NULL DEFAULT 0,
	ImageType INTEGER NULL DEFAULT 0,
	Paging INTEGER NULL DEFAULT 0,
	Intro TEXT NULL COLLATE NOCASE,
	Resources INTEGER NULL DEFAULT 1,
	Constraints INTEGER NULL DEFAULT 1,
	Tagged INTEGER NULL DEFAULT 0,
	ShowTag INTEGER NULL DEFAULT 0,
	ShowAlias INTEGER NULL DEFAULT 0,
	PDATA1 TEXT NULL COLLATE NOCASE,
	PDATA2 TEXT NULL COLLATE NOCASE,
	PDATA3 TEXT NULL COLLATE NOCASE,
	PDATA4 TEXT NULL COLLATE NOCASE
);

-- t_rules: Model validation rules. [usysTables: "Rules", RelOrder 7, since 3.5.0]
CREATE TABLE t_rules
(
	RuleID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	RuleName TEXT NULL COLLATE NOCASE,
	RuleType TEXT NULL COLLATE NOCASE,
	RuleActive INTEGER NULL DEFAULT 0,
	ErrorMsg TEXT NULL COLLATE NOCASE,
	Flags TEXT NULL COLLATE NOCASE,
	RuleOCL TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	RuleXML TEXT NULL COLLATE NOCASE
);

-- t_scenariotypes: Scenario type pick list. [usysTables: "Scenario Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_scenariotypes
(
	ScenarioType TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_scenariotypes_numericweight ON t_scenariotypes (NumericWeight ASC);

-- t_script: Scripts and script groups stored in the model. [usysTables: "Scripts", RelOrder 7, since 3.5.0]
CREATE TABLE t_script
(
	ScriptID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	ScriptCategory TEXT NULL COLLATE NOCASE,
	ScriptName TEXT NULL COLLATE NOCASE,
	ScriptAuthor TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Script TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_script_scriptcategory ON t_script (ScriptCategory ASC);

-- t_secgroup: Security groups. [usysTables: "Security Groups", RelOrder 3, since 3.5.0]
CREATE TABLE t_secgroup
(
	GroupID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	GroupName TEXT NULL COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE
);

-- t_secgrouppermission: Permissions granted to a security group. [usysTables: "Group Permissions", RelOrder 7, since 3.5.0]
CREATE TABLE t_secgrouppermission
(
	GroupID TEXT NOT NULL COLLATE NOCASE,
	PermissionID INTEGER NOT NULL DEFAULT 0,
	CONSTRAINT pk_secgrouppermission PRIMARY KEY (GroupID, PermissionID)
);

-- t_seclocks: Security locks on elements, diagrams, packages. [usysTables: "Security Locks", RelOrder 7, since 3.5.0]
CREATE TABLE t_seclocks
(
	UserID TEXT NULL COLLATE NOCASE,
	GroupID TEXT NULL COLLATE NOCASE,
	EntityType TEXT NULL COLLATE NOCASE,
	EntityID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Timestamp TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	LockType TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_seclocks_entityidtype ON t_seclocks (EntityID ASC, EntityType ASC);
CREATE INDEX ix_seclocks_entityiduserid ON t_seclocks (EntityID ASC, UserID ASC);
CREATE INDEX ix_seclocks_entityidusrtype ON t_seclocks (EntityID ASC, UserID ASC, EntityType ASC);
CREATE INDEX ix_seclocks_groupid ON t_seclocks (GroupID ASC);
CREATE INDEX ix_seclocks_groupiduserid ON t_seclocks (GroupID ASC, UserID ASC);

-- t_secpermission: Permission catalogue. [usysTables: "Permissions", RelOrder 3, since 3.5.0]
CREATE TABLE t_secpermission
(
	PermissionID INTEGER NOT NULL PRIMARY KEY,
	PermissionName TEXT NULL COLLATE NOCASE
);

-- t_secpolicies: Security policy settings (for example whether security is enabled). [usysTables: "Security Policies", RelOrder 1, since 3.5.0]
CREATE TABLE t_secpolicies
(
	Property TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Value TEXT NULL COLLATE NOCASE
);

-- t_secuser: Security users. [usysTables: "Security User", RelOrder 3, since 3.5.0]
CREATE TABLE t_secuser
(
	UserID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	UserLogin TEXT NULL COLLATE NOCASE,
	FirstName TEXT NULL COLLATE NOCASE,
	Surname TEXT NULL COLLATE NOCASE,
	Department TEXT NULL COLLATE NOCASE,
	Password TEXT NULL COLLATE NOCASE
);

-- t_secusergroup: User to group membership. [usysTables: "User Group", RelOrder 7, since 3.5.0]
CREATE TABLE t_secusergroup
(
	UserID TEXT NOT NULL COLLATE NOCASE,
	GroupID TEXT NOT NULL COLLATE NOCASE,
	CONSTRAINT pk_secusergroup PRIMARY KEY (UserID, GroupID)
);

-- t_secuserpermission: Permissions granted directly to a user. [usysTables: "User Permissions", RelOrder 7, since 3.5.0]
CREATE TABLE t_secuserpermission
(
	UserID TEXT NOT NULL COLLATE NOCASE,
	PermissionID INTEGER NOT NULL DEFAULT 0,
	CONSTRAINT pk_secuserpermission PRIMARY KEY (UserID, PermissionID)
);

-- t_snapshot: Audit log and baseline/snapshot storage. [usysTables: "Snapshots", RelOrder 7, since 3.5.0]
CREATE TABLE t_snapshot
(
	SnapshotID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	SeriesID TEXT NULL COLLATE NOCASE,
	Position INTEGER NULL DEFAULT 0,
	SnapshotName TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Style TEXT NULL COLLATE NOCASE,
	ElementID TEXT NULL COLLATE NOCASE,
	ElementType TEXT NULL COLLATE NOCASE,
	StrContent TEXT NULL COLLATE NOCASE,
	BinContent1 BLOB NULL,
	BinContent2 BLOB NULL
);
CREATE INDEX ix_snapshot_position ON t_snapshot (Position ASC);
CREATE INDEX ix_snapshot_seriesid ON t_snapshot (SeriesID ASC);

-- t_statustypes: Status pick list (Approved, Implemented, Mandatory, Proposed, Validated). [usysTables: "Status Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_statustypes
(
	Status TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE
);

-- t_stereotypes: Stereotype definitions (built-in seed plus profile-imported). Automation: Stereotype. [usysTables: "Stereotypes", RelOrder 1, since 1.1.0]
CREATE TABLE t_stereotypes
(
	Stereotype TEXT NOT NULL COLLATE NOCASE,
	AppliesTo TEXT NOT NULL COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	MFEnabled INTEGER NULL,
	MFPath TEXT NULL COLLATE NOCASE,
	Metafile BLOB NULL,
	Style TEXT NULL COLLATE NOCASE,
	ea_guid TEXT NULL COLLATE NOCASE,
	VisualType TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_stereotypes PRIMARY KEY (AppliesTo, Stereotype)
);
CREATE INDEX ix_stereotypes_eaguid ON t_stereotypes (ea_guid ASC);
CREATE INDEX ix_stereotypes_stereotype ON t_stereotypes (Stereotype ASC);

-- t_taggedvalue: GUID-keyed tags: connector role tags (ASSOCIATION_SOURCE/TARGET), parameter tags, package tags. Automation: RoleTag, ParamTag. [usysTables: "Model Tagged Values", RelOrder 7, since 3.5.0]
CREATE TABLE t_taggedvalue
(
	PropertyID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	ElementID TEXT NULL COLLATE NOCASE,
	BaseClass TEXT NULL COLLATE NOCASE,
	TagValue TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_taggedvalue_elementid ON t_taggedvalue (ElementID ASC);

-- t_tasks: Project task list. Automation: Task. [usysTables: "To Do List", RelOrder 7, since 3.1.0]
CREATE TABLE t_tasks
(
	TaskID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Name TEXT NULL COLLATE NOCASE,
	TaskType TEXT NULL COLLATE NOCASE,
	NOTES TEXT NULL COLLATE NOCASE,
	Priority TEXT NULL COLLATE NOCASE,
	Status TEXT NULL COLLATE NOCASE,
	Owner TEXT NULL COLLATE NOCASE,
	StartDate TEXT NULL COLLATE NOCASE,
	EndDate TEXT NULL COLLATE NOCASE,
	Phase TEXT NULL COLLATE NOCASE,
	History TEXT NULL COLLATE NOCASE,
	Percent INTEGER NULL,
	TotalTime INTEGER NULL,
	ActualTime INTEGER NULL,
	AssignedTo TEXT NULL COLLATE NOCASE
);

-- t_tcf: Technical complexity factors (use case points). [usysTables: "TCF Values", RelOrder 1, since 1.1.0]
CREATE TABLE t_tcf
(
	TCFID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Weight REAL NULL DEFAULT 1,
	Value REAL NULL DEFAULT 0,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_tcf_weight ON t_tcf (Weight ASC);

-- t_template: Document/report templates. [usysTables: "Templates", RelOrder 7, since 3.5.0]
CREATE TABLE t_template
(
	TemplateID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	TemplateType TEXT NULL COLLATE NOCASE,
	TemplateName TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Style TEXT NULL COLLATE NOCASE,
	Template TEXT NULL COLLATE NOCASE
);

-- t_testclass: Test class vocabulary. [usysTables: "Test Classes", RelOrder 1, since 1.1.0]
CREATE TABLE t_testclass
(
	TestClass TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE
);

-- t_testplans: Test plans. [usysTables: "Test Plans", RelOrder 7, since 3.5.0]
CREATE TABLE t_testplans
(
	PlanID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Category TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Author TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	TestPlan TEXT NULL COLLATE NOCASE
);

-- t_testtypes: Test type pick list. [usysTables: "Test Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_testtypes
(
	TestType TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_testtypes_numericweight ON t_testtypes (NumericWeight ASC);

-- t_trxtypes: Multi-purpose typed store: imported UML profiles (Description=UMLProfile), matrix profiles, auto-counters, settings. [usysTables: "TRX Types", RelOrder 1, since 1.1.0]
CREATE TABLE t_trxtypes
(
	Description TEXT NULL COLLATE NOCASE,
	NumericWeight REAL NULL DEFAULT 1,
	Notes TEXT NULL COLLATE NOCASE,
	TRX TEXT NULL COLLATE NOCASE,
	TRX_ID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	Style TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_trxtypes_description ON t_trxtypes (Description ASC);
CREATE INDEX ix_trxtypes_numericweight ON t_trxtypes (NumericWeight ASC);
CREATE INDEX ix_trxtypes_trx ON t_trxtypes (TRX ASC);

-- t_umlpattern: Stored UML patterns. [usysTables: "UML Patterns", RelOrder 7, since 3.5.0]
CREATE TABLE t_umlpattern
(
	PatternID INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
	PatternCategory TEXT NULL COLLATE NOCASE,
	PatternName TEXT NULL COLLATE NOCASE,
	Style TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	PatternXML TEXT NULL COLLATE NOCASE,
	Version TEXT NULL COLLATE NOCASE
);

-- t_version: Version-control / package baseline records. [usysTables: "Files", RelOrder 7, since 3.5.0]
CREATE TABLE t_version
(
	ElementID TEXT NOT NULL COLLATE NOCASE,
	VersionID TEXT NOT NULL COLLATE NOCASE,
	ElementType TEXT NULL COLLATE NOCASE,
	Flags TEXT NULL COLLATE NOCASE,
	ExternalFile TEXT NULL COLLATE NOCASE,
	Notes TEXT NULL COLLATE NOCASE,
	Owner TEXT NULL COLLATE NOCASE,
	VersionDate TEXT NULL DEFAULT (datetime('now','localtime')) COLLATE NOCASE,
	Branch TEXT NULL COLLATE NOCASE,
	ElementXML TEXT NULL COLLATE NOCASE,
	CONSTRAINT pk_version PRIMARY KEY (ElementID, VersionID)
);
CREATE INDEX ix_version_elementid ON t_version (ElementID ASC);

-- t_xref: Cross-reference store for extended properties: stereotype lists, custom properties, diagram properties, template bindings, etc. [usysTables: "XRef", RelOrder 7, since 3.1.0]
CREATE TABLE t_xref
(
	XrefID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Visibility TEXT NULL COLLATE NOCASE,
	Namespace TEXT NULL COLLATE NOCASE,
	Requirement TEXT NULL COLLATE NOCASE,
	"Constraint" TEXT NULL COLLATE NOCASE,
	Behavior TEXT NULL COLLATE NOCASE,
	"Partition" TEXT NULL COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Client TEXT NULL COLLATE NOCASE,
	Supplier TEXT NULL COLLATE NOCASE,
	Link TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_xref_client ON t_xref (Client ASC);
CREATE INDEX ix_xref_clientname ON t_xref (Client ASC, Name ASC);
CREATE INDEX ix_xref_name ON t_xref (Name ASC);
CREATE INDEX ix_xref_nametype ON t_xref (Name ASC, Type ASC);
CREATE INDEX ix_xref_supplier ON t_xref (Supplier ASC);
CREATE INDEX ix_xref_type ON t_xref (Type ASC);

-- t_xrefsystem: System cross-references (seeded with the Model Views row). [usysTables: "System XRef", RelOrder 7, since 3.5.0]
CREATE TABLE t_xrefsystem
(
	XrefID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	ToolID TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Visibility TEXT NULL COLLATE NOCASE,
	Namespace TEXT NULL COLLATE NOCASE,
	Requirement TEXT NULL COLLATE NOCASE,
	"Constraint" TEXT NULL COLLATE NOCASE,
	Behavior TEXT NULL COLLATE NOCASE,
	"Partition" TEXT NULL COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Client TEXT NULL COLLATE NOCASE,
	Supplier TEXT NULL COLLATE NOCASE,
	Link TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_xrefsystem_client ON t_xrefsystem (Client ASC);
CREATE INDEX ix_xrefsystem_supplier ON t_xrefsystem (Supplier ASC);
CREATE INDEX ix_xrefsystem_type ON t_xrefsystem (Type ASC);

-- t_xrefuser: User cross-references. [usysTables: "User XRef", RelOrder 7, since 3.5.0]
CREATE TABLE t_xrefuser
(
	XrefID TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	ToolID TEXT NULL COLLATE NOCASE,
	Name TEXT NULL COLLATE NOCASE,
	Type TEXT NULL COLLATE NOCASE,
	Visibility TEXT NULL COLLATE NOCASE,
	Namespace TEXT NULL COLLATE NOCASE,
	Requirement TEXT NULL COLLATE NOCASE,
	"Constraint" TEXT NULL COLLATE NOCASE,
	Behavior TEXT NULL COLLATE NOCASE,
	"Partition" TEXT NULL COLLATE NOCASE,
	Description TEXT NULL COLLATE NOCASE,
	Client TEXT NULL COLLATE NOCASE,
	Supplier TEXT NULL COLLATE NOCASE,
	Link TEXT NULL COLLATE NOCASE
);
CREATE INDEX ix_xrefuser_client ON t_xrefuser (Client ASC);
CREATE INDEX ix_xrefuser_supplier ON t_xrefuser (Supplier ASC);
CREATE INDEX ix_xrefuser_type ON t_xrefuser (Type ASC);

-- usys_schema: Schema version marker table; its single column name (V1558) is the schema version. Empty in QEA files inspected.
CREATE TABLE usys_schema
(
	V1558 TEXT NOT NULL PRIMARY KEY COLLATE NOCASE
);

-- usys_system: Repository-wide key/value settings and applied-upgrade flags (94 rows in a new QEA). [usysTables: "System Settings", RelOrder 7, since 3.1.0]
CREATE TABLE usys_system
(
	Property TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	Value TEXT NULL COLLATE NOCASE
);

-- usysOldTables: Upgrade bookkeeping for renamed tables (empty in new projects).
CREATE TABLE usysOldTables
(
	TableName TEXT NULL COLLATE NOCASE,
	NewName TEXT NULL COLLATE NOCASE,
	RelOrder INTEGER NULL DEFAULT 0,
	FixCode INTEGER NULL
);

-- usysQueries: Upgrade bookkeeping for queries (empty).
CREATE TABLE usysQueries
(
	QueryName TEXT NULL COLLATE NOCASE,
	NewName TEXT NULL COLLATE NOCASE,
	FixCode INTEGER NULL
);

-- usysTables: Catalogue of EA tables: display name, relational load order, version range (94 rows).
CREATE TABLE usysTables
(
	TableName TEXT NOT NULL PRIMARY KEY COLLATE NOCASE,
	RelOrder INTEGER NULL DEFAULT 0,
	DisplayName TEXT NULL COLLATE NOCASE,
	FromVer TEXT NULL COLLATE NOCASE,
	ToVer TEXT NULL COLLATE NOCASE
);
