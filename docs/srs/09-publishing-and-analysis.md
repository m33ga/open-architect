# 09 - Publishing, search and model analysis

Area code: `PUB`

Baseline: Sparx Systems Enterprise Architect 17.2, Ultimate edition, as described by the Enterprise Architect User Guide for version 17.2 (online guide at https://sparxsystems.com/enterprise_architect_user_guide/17.2/ and the matching 17.2 PDF User Guide library dated 28 May 2026 at https://sparxsystems.com/resources/user-guides/17.2/). The online HTML pages refuse automated retrieval, so the facts in this chapter were taken from the 17.2 PDF library, which is generated from the same help topics.

Scope: document reporting (document generator, template model and editor, virtual documents, custom documents, legacy RTF generator, quick reports), HTML and web publishing, publishing packages to other formats, diagram image output, charts and dashboards, model search, and the analysis views (Traceability, Relationship Matrix, Gap Analysis, Specification Manager, Package Browser, Model Views and related windows). The layout of windows, ribbons and portals is owned by the user interface chapter; this chapter states only their functional behaviour.

Conventions used in this chapter:

- "Document generator" means the template driven generator that EA calls the Enhanced Template Driven Generator.
- "Model Search" and "Find in Project" are the same facility.
- Requirements that name EA built-in template, search or option names require the same names so that EA users recognise them; the visual layout of the dialogs is free.

## 1. Document generation

Open Architect shall generate formatted documents from any Package, element, diagram or selection, using a template that defines which model content is reported and how it is formatted. Generation is driven from a "Generate Documentation" dialog with Generate, Options, filter and substitution pages, and is also available to scripts and add-ins.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-001 | The system shall provide a Generate Documentation command for the Package selected in the Browser, bound by default to the F8 key. | Select a Package, press F8; the Generate Documentation dialog opens with the Package name shown. | P3 |
| FR-PUB-002 | The system shall provide a "Generate Documentation from Selected Objects" command that reports only the elements, Packages and diagrams multi-selected (Ctrl+click) in the Browser or on a diagram. | Select three elements, run the command; the document contains exactly those three elements. | P3 |
| FR-PUB-003 | The Generate page shall let the user choose the output file path, and the file extension (.docx, .pdf or .rtf) shall select the output format. | Generate the same Package to x.docx, x.pdf and x.rtf; each file opens in a conforming reader and shows the same content. | P3 |
| FR-PUB-004 | DOCX output shall conform to ECMA-376 / ISO/IEC 29500 WordprocessingML and open without repair prompts in Microsoft Word and LibreOffice Writer. | Open the generated file in both applications; no repair or conversion prompt appears. | P3 |
| FR-PUB-005 | PDF output shall embed the fonts used, keep internal bookmarks and hyperlinks between document sections, and render diagrams as vector graphics when the diagram format is Metafile. | Inspect the PDF with a PDF validator; fonts are embedded, outline bookmarks exist, diagram images are vector paths. | P3 |
| FR-PUB-006 | RTF output shall conform to RTF 1.9.1 and contain diagrams as embedded pictures (EMF for Metafile format, PNG or BMP for Bitmap format). | Open the RTF in Word; diagrams display; the RTF source contains \emfblip or \pngblip groups. | P3 |
| FR-PUB-007 | The Generate page shall provide a Template selector listing system templates, Technology templates and custom templates grouped by template group. | Open the drop-down; templates appear under their group headings. | P3 |
| FR-PUB-008 | The Generate page shall provide optional Cover Page, Table of Contents and Stylesheet selectors, each with a "<none>" value that leaves the template's own definitions in force. | Select <none> for all three on a template that defines its own cover page; the output uses the template's cover page. | P3 |
| FR-PUB-009 | The system shall ship two Cover Page templates (portrait and landscape) that print report title, Package or element name, version, status, generation date, author of the generation and the generated file name. | Generate with the portrait cover page; the first page shows all seven values. | P3 |
| FR-PUB-010 | The system shall ship two Table of Contents templates (portrait and landscape) with predefined heading styles and numbering. | Generate with each TOC template; a populated table of contents appears with page numbers. | P3 |
| FR-PUB-011 | The system shall ship six Stylesheets, three for printed documentation and three for online documentation, which override same-named styles of the template and of Normal.rtf. | Generate one template with two different stylesheets; heading fonts and colours differ as defined by the stylesheets. | P3 |
| FR-PUB-012 | The Generate page shall offer a "Language Substitution" checkbox that applies the Word Substitution table to field labels during generation. | Substitute "Notes" with "Remarques", tick the box, generate; labels read "Remarques". | P3 |
| FR-PUB-013 | The Generate page shall show a progress indicator and a log of warnings, and shall allow cancellation of a running generation. | Start a large report, press Cancel; generation stops and no partial file is left marked as complete. | P3 |
| FR-PUB-014 | After generation the system shall offer a View command that opens the output file in the default application for its type. | Click View after generating a DOCX; the system opens it in the registered application. | P3 |
| FR-PUB-015 | The Generate page shall provide a "Resource Document" button that saves the current generation settings as a named Resource Document in the Report Library. | Click the button, enter a name; the document appears under Resources > Document Publishing > Report Library. | P3 |
| FR-PUB-016 | The Generate page shall provide an "Include all Diagram Elements in Report" checkbox, selected by default, that reports elements from other Packages that appear on reported diagrams. | Report a Package whose diagram shows an element owned elsewhere; with the box ticked the external element is reported in the Diagram > Element section. | P3 |
| FR-PUB-017 | The system shall enforce the "Generate Documents" security permission when repository security is enabled. | Log in as a user without the permission; the Generate command is disabled or refused with a message. | P5 |
| FR-PUB-018 | The system shall provide a Dynamic Preview window that regenerates a document for the current context element using a user-selected template whenever the selection changes. | Open Dynamic Preview, click different elements; the preview updates within 2 seconds for an element with 20 attributes. | P3 |
| FR-PUB-019 | The system shall provide a "Simple Diagram Report" command that opens Generate Documentation preset to the Diagram Report template for the current Package. | Run the command; the Template field shows "Diagram Report". | P3 |
| FR-PUB-020 | The system shall provide commands to open an existing RTF or DOCX file in the built-in document editor and to create a new blank document for manual editing and export to RTF or DOCX. | Open a DOCX through the command, edit a word, save as RTF; the RTF contains the edit. | P3 |
| FR-PUB-021 | The document generator shall be callable without a user interface from automation (DocumentGenerator class and Project.RunReport) with the same output as the dialog for the same template and options. | Generate via script and via dialog with identical settings; the DOCX document.xml parts are equal apart from timestamps. | P4 |
| FR-PUB-022 | The system shall generate documentation from the Browser context menu of a Package, element or diagram (Documentation > Generate Documentation). | Right-click an element in the Browser; the menu contains the command and opens the dialog for that element. | P3 |
| FR-PUB-023 | Generation of a Package of 1 000 elements and 50 diagrams with the Model Report template shall complete in under 120 seconds on the reference hardware defined in the non-functional chapter. | Time the generation on the reference machine. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 2. Document options

Document options control ordering, inclusion and formatting. They exist in two places: on the Options page of the Generate Documentation dialog (per run) and in the template's Document Options dialog (defaults stored in the template). Run settings override template defaults.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-024 | The system shall store document options in the template (Document Options dialog) and allow each run to override them on the Options page of Generate Documentation, resetting the run values when the dialog closes or another template is chosen. | Set ordering in the template to Name, override to Tree Order in the dialog, generate, reopen; the dialog shows Name again. | P3 |
| FR-PUB-025 | The option "Packages by" shall order Packages by Name, Tree Order, Modified Date or Created Date, ascending or descending. | Generate with each value; Package order in output matches. | P3 |
| FR-PUB-026 | The option "Elements by" shall order elements by Name, Tree Order, Modified Date, Created Date or None, ascending or descending. | Generate with each value; element order matches. | P3 |
| FR-PUB-027 | The option "Diagrams by" shall order diagrams by Name, Tree Order, Modified Date or Created Date, ascending or descending. | Generate with each value; diagram order matches. | P3 |
| FR-PUB-028 | The system shall provide these boolean options: Hide 'note-less' elements; Hide 'note-less' connectors; Hide <Anonymous> elements; Propagate Package Filters; Use style defined in template for notes; Include child elements even if the parent element is filtered out; Hide Diagram Borders; Hide non-printable objects (default on); Show status colors; Convert Element hyperlinks to Help hyperlinks; No bookmarks; Skip root package. | Toggle each option on a test model; the output changes as the option name states. | P3 |
| FR-PUB-029 | The Options page (run only) shall additionally provide: Disable large OLE file support; Insert page breaks when generating a Master Document; Indent Linked Document Headings; and a Switch generator button that opens the legacy RTF generator. | The four controls exist on the run dialog and not in the template Document Options dialog. | P3 |
| FR-PUB-030 | The Diagram Format option shall select Metafile (vector) or Bitmap images for diagrams in the document. | Generate with each value; image parts are EMF/SVG-backed vectors or PNG respectively. | P3 |
| FR-PUB-031 | The "Adjust Heading Levels" option shall cap the heading level used for nested sub-Packages at a chosen level from Heading 2 to Heading 9, with deeper Packages using the cap level. | Set Heading 4 on a five-level Package tree; levels 1-3 use Heading 2-4 and deeper levels use Heading 4. | P3 |
| FR-PUB-032 | The system shall filter elements by date with three fields: Modified or Created; After or Before; and a date value enabled by a checkbox. | Set "Modified After" yesterday; only elements modified since yesterday are reported. | P3 |
| FR-PUB-033 | The system shall filter elements by Package Phase with a qualifier (=, <>, like, not like) and a value. | Set Phase = 2.0; only Packages with phase 2.0 are reported. | P3 |
| FR-PUB-034 | The system shall filter elements by status with qualifier like, not like, in or not in and a comma separated list of quoted values. | Set status in "Proposed","Approved"; only those statuses are reported. | P3 |
| FR-PUB-035 | The Connector Direction option shall restrict reported connectors to Source -> Destination, Destination -> Source, Bidirectional or Both; with Both a connector is documented once for each end element. | Generate with Both; a connector appears under both its source and target element. | P3 |
| FR-PUB-036 | The "Except where Query excludes Package" option shall exclude a Package or child Package when a Custom SQL query or a Custom Script, entered in the option, returns that Package's ID in a column named ExcludePackage, with #PACKAGEID# and #OBJECTID# macros substituted for the Package being processed. | Enter SELECT Package_ID AS ExcludePackage FROM t_package WHERE Package_ID = #PACKAGEID# AND Name = 'Test'; the Package named Test is omitted. | P3 |
| FR-PUB-037 | A Custom Script used for Package exclusion shall return the EADATA XML row format (Dataset_0/Data/Row/ExcludePackage) and the system shall parse it. | Script returns the XML with ID 89; Package 89 is omitted. | P4 |
| FR-PUB-038 | The Document Options dialog shall include a Custom Query page used by template fragments to hold the fragment's SQL, script or document script settings. | Open Document Options on a fragment; the Custom Query page is present. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 3. Report filters, suppression and substitution

Filters restrict which object types, elements and element features are reported. Suppress Profiles omit template sections for a given audience. Project Constants, Word Substitution and Language Substitution change the text written into the document.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-039 | The Exclude Filters page shall list all element types, connector types and diagram types in three panels, each with All and None buttons and Ctrl+click multi-selection, and shall exclude the selected types from the report. | Exclude "Note" elements and "Dependency" connectors; neither appears in the output. | P3 |
| FR-PUB-040 | The Element Filters page shall define filters on element properties and features with columns Search In, Condition (Contains, Equal To, Not Equals, One Of), Look For and Required, and Add, Edit and Remove Filter buttons. | Add Element.Status Equal To Approved; only Approved elements are reported. | P3 |
| FR-PUB-041 | The Element Filters page shall offer an Element Features setting with Optional (any feature filter matches) and Required (all feature filters must match) choices. | Combine Name = Class11 with Attribute Name = m_Att1 in both modes; result sets differ as described. | P3 |
| FR-PUB-042 | The template Document Options Element Filters page shall offer Import Search that copies the filters of a built-in or user Model Search or of an exported XML search file. | Import the "Simple" search; its filters appear in the list. | P3 |
| FR-PUB-043 | The Other Filters page shall filter element features (attributes, operations, constraints, requirements, tests, maintenance items, resources and similar) by field, using the same condition model as Element Filters. | Filter attributes with Scope Equal To Public; private attributes are absent. | P3 |
| FR-PUB-044 | Filters set in a template shall apply only to that template and not to its subtemplates or fragments. | Filter the parent template; a fragment inserted in it still lists filtered elements unless filtered itself. | P3 |
| FR-PUB-045 | Element filter values for Test Class shall use the stored integer codes 1 to 6 for Unit, Integration, System, Acceptance, Scenario and Inspection. | Filter TestClass Equal To 2; only Integration tests are listed. | P3 |
| FR-PUB-046 | The system shall provide named Suppress Profiles in which the user ticks template sections to omit for the current generation; ticking a section also omits its child sections; profiles can be created, selected and deleted. | Create profile "Executive" suppressing Element > Attribute; generate with it; no attribute sections appear. | P3 |
| FR-PUB-047 | The system shall provide Project Constants (name/value pairs) with Add, Delete, Import from XML and Export to XML, replaced in templates where the constant field is used. | Define constant ProjectCode=OA-1, insert it in a template, generate; "OA-1" appears. | P3 |
| FR-PUB-048 | The system shall provide a Word Substitution table listing every English label used by the generator with an editable Substitute column. | Set a substitute for "Priority"; generated documents use it when Language Substitution is on. | P3 |
| FR-PUB-049 | The system shall provide Language Substitution settings for Language code, Codepage and Charset, and a table of English language tags with editable substitute tags, persisted for all later reports. | Set Language to French (fr-FR) and generate; the DOCX w:lang values are fr-FR. | P3 |
| FR-PUB-050 | Templates, Word Substitution and Language settings shall be exportable and importable as reference data (RTF Document Templates, Templates - RTF Style Detail, Templates - RTF Tag & Language Options). | Export reference data from one model and import into another; the templates and substitutions are present. | P3 |
| FR-PUB-051 | Each diagram shall carry the document options Exclude Image from RTF Documents, Document Each Contained Element in RTF, Divide Diagram Into Multiple Pages and Rotate Images (90 degrees, bitmap only), honoured by the generator. | Set Exclude Image on a diagram; its image is absent while its name section remains. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 4. Resource documents and batch generation

A Resource Document stores a complete generation recipe (Package, output path and format, template, options and filters) in the Report Library of the Browser's Resources tab so it can be regenerated or generated in batches.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-052 | A Resource Document shall store Package, output file path and extension, template, Options page settings, Exclude Filters, Element Filters and Other Filters. | Save, restart, open the Resource Document; all settings are restored. | P3 |
| FR-PUB-053 | The Report Library context menu of a Resource Document shall offer Edit Name, Open Document, Generate Document (opens the dialog preloaded), Auto Generate Document (generates without dialog) and Delete Document. | Each command performs its stated action. | P3 |
| FR-PUB-054 | The system shall support Document Groups (New Generation Group, Edit Name, Delete Document Group) in the Report Library, with drag and drop of Resource Documents between groups. | Create a group, drag two documents into it; they appear under the group. | P3 |
| FR-PUB-055 | The system shall provide a Batch Document Generation dialog listing all Resource Documents (or all in one group) with checkboxes and Select All / Deselect All, generating the ticked documents to their own output paths. | Untick one of three documents, press OK; two files are written. | P3 |
| FR-PUB-056 | The system shall provide "Generate All Documents" for the Report Library and for a group, generating every document without showing the batch dialog. | Run the command; all documents are regenerated with new timestamps. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 5. Template management

Document templates are model resources. They are organised into template types (Document template, Template Fragment, Cover Page, Table of Contents, Stylesheet) and template groups, and are listed in the Browser Resources tab under Report Templates.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-057 | The system shall support five template types: Document, Fragment, Cover Page, Table of Contents and Stylesheet. | Create one of each type; each appears under its type folder. | P3 |
| FR-PUB-058 | The New Document Template dialog shall take a name, a template type, an optional base template ("None" or any system, Technology or custom template of the same type) and an optional template group (existing, new or blank for default). | Create a template copied from "Model Report" in a new group "Corporate"; it opens with the copied content under Corporate. | P3 |
| FR-PUB-059 | System templates shall be read-only; the user shall copy them ("Save As New") to modify them. | Attempt to edit a system template; editing is refused and Save As New is offered. | P3 |
| FR-PUB-060 | MDG Technologies shall be able to contribute document templates that appear in the template lists under the technology's name. | Load a technology containing a template; the template appears in the Template drop-down. | P3 |
| FR-PUB-061 | The system shall import custom templates from reference data XML files through an "Import From Reference File" command, adding them to the template list. | Import a file with two templates; both are listed. | P3 |
| FR-PUB-062 | The system shall delete custom templates after confirmation. | Delete a template; it disappears from all lists. | P3 |
| FR-PUB-063 | Creating or editing templates shall require the "Configure Resources" permission when security is enabled. | Log in without it; New and Edit are refused. | P5 |
| FR-PUB-064 | Templates shall be stored in the repository so that every user of a shared repository sees the same custom templates. | Create a template on one client; a second client connected to the same repository lists it. | P3 |
| FR-PUB-065 | Resources > Report Templates shall show System Templates and Custom Templates trees with context menu commands Open, Copy, Rename, Delete and Find in Resource Browser. | Use each command on a custom template. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 6. Template designer, sections and fields

The Document Template Designer edits a template as rich text with paired section markers (`package >` ... `< package`) chosen from a Sections tree, and field placeholders (`{Element.Name}`) inserted between them. Fields are replaced by model values during generation; sections repeat for every matching model item.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-066 | The designer shall consist of a toolbar (New, Open Template, Save, Save As Template, Options, Find in Resource Browser, Show Sections, Generate Document, View Document), a Sections tree panel and a rich text Content panel. | Open a template; all three parts and all nine toolbar commands are available. | P3 |
| FR-PUB-067 | Ticking a section in the Sections tree shall insert the opening and closing section markers into the Content panel at the position implied by the tree order, and ticking a child shall tick its ancestors. | Tick Package > Element > Attribute; Package, Element and Attribute markers appear nested. | P3 |
| FR-PUB-068 | The designer shall allow reordering sections with up and down buttons in the Sections tree, moving the corresponding marker blocks in the content. | Move Diagram above Element; the diagram block moves above the element block. | P3 |
| FR-PUB-069 | New section markers shall be accompanied by hint text "[right-click-to-insert-<object>-fields]" that the user replaces with fields or text. | Tick a section; the hint text appears between the markers. | P3 |
| FR-PUB-070 | The Sections tree shall provide, at minimum, these sections: Model; Package; Package > Package Element (with Tagged Value, Constraint, Requirement, External Requirements, Scenario, Linked Document, Files); Package > Element; Package > Diagram; Package > Diagram > Element; Package > Diagram > Connector; Package > Child Package; Package > Relationship Matrix; Package > Connector (with Source, Target, Tagged Value, Constraint); Model > Glossary; Model > Issues; Model > Tasks; Model > Resources/Roles [unverified]. | Inspect the Sections tree; every listed section is present. | P3 |
| FR-PUB-071 | The Element section shall provide child sections: Child Element, Embedded Elements, Diagram, Attribute (with Tagged Value, Constraint), Method (with Parameter, Tagged Value, Constraint), Connector (with Source, Target, Tagged Value, Constraint), Constraint, Constraint-Pre, Constraint-Post, Requirement (internal), External Requirements, Scenario (with Exception, Structured Scenarios, Structured Scenarios > Exception), Tagged Value, Linked Document, Files, Test, Resource, Effort, Risk, Metric, Change, Defect, Issue, Task, Event, Decision, Document, Feature, Problem Type, Rules, Cross Reference [unverified for the last three]. | Inspect the Element subtree; every listed section is present. | P3 |
| FR-PUB-072 | Child sections left empty (no fields or text) shall be rendered with the same layout as the parent section of the same kind (Child Element as Element, Child Package as Package, Diagram > Element as Element). | Leave Child Element empty; child elements are formatted exactly like top-level elements. | P3 |
| FR-PUB-073 | The Embedded Elements section shall report structural elements owned by an element (ActivityParameter, ActionPin, EntryPoint, ExitPoint, ExpansionNode, ObjectNode, Port, Part, ProvidedInterface, RequiredInterface). | Report a Class with a Port and a Part; both are listed under the Embedded Elements section. | P3 |
| FR-PUB-074 | The Relationship Matrix section shall render the image of the Relationship Matrix profile associated with the reported Package ({Matrix.Image}) and fields describing the profile; a Matrix Specification Artifact in the Package shall take precedence over a profile saved directly from the matrix. | Report a Package with both; only the artifact's matrix is rendered. | P3 |
| FR-PUB-075 | The Scenario sections shall report all scenarios, exception paths, structured scenario steps and the steps of exception paths, as selected. | Tick Structured Scenarios; each step number, action and result appear in a table. | P3 |
| FR-PUB-076 | The Constraint, Constraint-Pre and Constraint-Post sections shall split constraints by type, with Constraint reporting all constraints not already reported by the other two. | Element with one pre, one post and one invariant; each appears once in the correct section. | P3 |
| FR-PUB-077 | The Linked Document section shall render the element's or Package's Linked Document inline at that position without requiring fields. | Report an element with a Linked Document; its formatted content appears. | P3 |
| FR-PUB-078 | Right-clicking between section markers shall offer Insert Field with the context-specific list of fields for that section (for example Element.Name, Element.Alias, Element.Notes, Element.Status, Element.Version, Element.Phase, Element.Author, Element.DateCreated, Element.DateModified, Element.DateCreatedShort, Element.Stereotype, Element.Type, Element.Keywords, Element.Complexity, Element.Difficulty, Element.Priority, Element.GUID, Element.FullName, Element.ParentPackage, Element.Diagram). | Right-click in an Element section; the field list contains at least the listed fields. | P3 |
| FR-PUB-079 | Every section that has Tagged Values shall support a field of the form {Objecttype.valueOf(tagname)} returning the value of the named tag. | Insert {Connector.valueOf(ConnectorAltName)}; the value prints. | P3 |
| FR-PUB-080 | Short date fields shall use the operating system short date format unless overridden by a date format set in the template. | Change the OS short date format; DateCreatedShort output follows it. | P3 |
| FR-PUB-081 | The context menu shall also offer Insert Project Constant, Insert Report Constant, change Stylesheet (any system or custom stylesheet or Normal.rtf), Show/Hide Sections panel, Cut, Copy, Paste, Undo and Redo. | Each command is present and works. | P3 |
| FR-PUB-082 | The system shall provide report constants derived from the report subject, including ReportName, ReportTitle, ReportAuthor, ReportDate, ReportVersion, ReportStatus, ReportSummary, ReportAlias, ReportPhase and ReportKeywords [unverified list]. | Insert each constant; it is replaced by the value of the reported root Package or element. | P3 |
| FR-PUB-083 | A section may be rendered as a two-row table: a header row formatted by the user and a data row of fields repeated for every item; no blank paragraph shall be emitted between rows when there is no carriage return between the table and the closing marker. | Create Model > Glossary as a table; output is one contiguous table. | P3 |
| FR-PUB-084 | The designer shall support user-defined multi-level numbering through numbered list definitions and list overrides (Create List Item, Create List Override, Edit List Level) applied to heading styles 1 to 9. | Define 1 / 1.1 / 1.1.1 numbering for Package, Element, child element; output headings are numbered. | P3 |
| FR-PUB-085 | The editor shall insert an automatic bookmark at the start and end of every reported model section, named from the object's GUID, so that Word master documents can link to generated sections. | Inspect the DOCX; each element section is enclosed in a bookmark whose name derives from the element GUID. | P3 |
| FR-PUB-086 | The user shall be able to insert, relocate, list and go to named bookmarks and to insert hyperlinks to bookmarks inside the same document. | Insert bookmark "Intro", link to it from page 3; the link jumps to it. | P3 |
| FR-PUB-087 | All new templates shall inherit the global styles from a repository-wide Normal.rtf style template, editable by the user; template-level style edits shall override Normal.rtf styles of the same name, and stylesheet styles shall override both. | Change Heading 1 in Normal.rtf; a template without its own Heading 1 picks up the change. | P3 |
| FR-PUB-088 | Templates shall be generated as a test report from within the designer to a target file for a chosen Package. | Click Generate Document in the designer; the file is produced. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 7. Template fragments and selectors

A template fragment is a small template inserted into another template. Fragments may obtain their data from the model sections, from a Custom SQL query, from a Custom Script, from a Document Script, or from a custom XML script; a Template Selector fragment chooses a different template per element type or stereotype.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-089 | The system shall allow a fragment to be inserted into any section of a document template, where it is evaluated once for each object of that section. | Insert a fragment in the Element section; it renders once per element. | P3 |
| FR-PUB-090 | A Custom SQL fragment shall run a SQL SELECT against the repository with macros #OBJECTID#, #PACKAGEID#, #DIAGRAMID#, #CONNECTORID# [unverified for the last two] and the Model Search macros, and shall expose every result column as a field {ColumnName} inside a custom > ... < custom section that repeats per row. | Query SELECT Name AS ElemName FROM t_object WHERE Object_ID=#OBJECTID#; {ElemName} prints the element name. | P3 |
| FR-PUB-091 | The Custom SQL editor shall offer autocompletion of table and column names (Ctrl+Space) and a test run against the current context. | Press Ctrl+Space after "SELECT * FROM t_"; table names are offered. | P3 |
| FR-PUB-092 | A Custom Script fragment shall call a named script function with #OBJECTID# or #PACKAGEID# arguments and accept its return value as EADATA XML (Dataset_0/Data/Row/<field>), exposing each field to the custom section. | A JavaScript function returns two rows; the fragment renders two rows. | P4 |
| FR-PUB-093 | A Document Script fragment shall call a script function that returns a complete rich text document (for example built through the DocumentGenerator class), which is inserted at the fragment position. | A script builds a document with a heading; the heading appears in the output. | P4 |
| FR-PUB-094 | A custom XML script fragment shall accept script output in a documented XML format describing rows and fields, including values formatted as rich text. [unverified detail] | A script returns XML with a formatted note field; formatting is preserved. | P4 |
| FR-PUB-095 | A Template Selector fragment shall map element types and stereotypes (including MDG stereotypes such as BPMN2.0::Activity) to fragment templates, applying the first matching mapping per element and an optional default template for unmatched elements. | Map Requirement to fragment A and Class to fragment B; requirements render with A and classes with B. | P3 |
| FR-PUB-096 | Fragments shall have their own Document Options (ordering, filters, exclusion queries), which do not inherit from the parent template unless Propagate Package Filters is set in the parent. | Filter the parent with propagation on; the fragment's output is filtered. | P3 |
| FR-PUB-097 | A fragment shall be able to include its own nested fragments to any depth with cycle detection that stops infinite recursion with a warning. | Fragment A includes B which includes A; generation completes with a warning. | P3 |
| FR-PUB-098 | Fragments that use custom data shall support conditional output: a field returning empty shall suppress its surrounding custom section when the section contains no static text. [unverified] | Query returns no rows; the custom section produces no output. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 8. Document editor

The same rich text editor is used for templates, Linked Documents, generated documents opened for review, and custom documents. It edits RTF and DOCX and provides the Document - Edit ribbon commands.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-099 | The editor shall open, save and save-as documents in RTF and DOCX formats and export to PDF. | Open a DOCX, save as RTF, export as PDF; both outputs match the source. | P3 |
| FR-PUB-100 | The editor shall provide display options: page layout view, draft view, rulers, gridlines for invisible tables, paragraph marks, hidden text, and zoom from 25 to 400 percent. | Toggle each option. | P3 |
| FR-PUB-101 | The editor shall support paragraph and character styles, a style list, style editing and applying a stylesheet. | Create style "Callout", apply it, change its colour; all uses update. | P3 |
| FR-PUB-102 | The editor shall insert and update fields: table of contents, table of figures, page number, page count, section page count and date. | Insert a TOC field, add a heading, update; the heading appears in the TOC. | P3 |
| FR-PUB-103 | The editor shall support find, replace, select all and keyboard navigation (Ctrl+Home, Ctrl+End, Ctrl+Arrow, Page Up, Page Down). | Replace all occurrences of a word; count matches. | P3 |
| FR-PUB-104 | The editor shall format characters (font, size, bold, italic, underline styles, strike-through, superscript, subscript, colour, highlight, small caps, all caps, hidden). | Apply each format; it is preserved after save and reopen. | P3 |
| FR-PUB-105 | The editor shall create and edit tables: insert table with rows and columns, insert and delete rows and columns, merge and split cells, cell borders and shading, column widths, header rows repeated on each page, row height, and vertical alignment. | Build a 3x3 table using each operation; DOCX output reflects them. | P3 |
| FR-PUB-106 | The editor shall format paragraphs: alignment (left, centre, right, justify), indents, spacing before and after, line spacing, borders, shading, keep with next, keep together, page break before, bullets and numbered lists with list overrides. | Apply each property; output reflects it. | P3 |
| FR-PUB-107 | The editor shall define document sections with independent page size, orientation, margins, columns and header/footer sets, and support section breaks (next page, continuous). | Insert a landscape section in a portrait document. | P3 |
| FR-PUB-108 | The editor shall set left, centre, right and decimal tab stops with leaders. | Set a right tab with dot leader; output shows dots. | P3 |
| FR-PUB-109 | The editor shall insert manual page breaks and column breaks and support page counting restart per section. | Restart numbering at section 2; page numbering restarts at 1. | P3 |
| FR-PUB-110 | The editor shall insert headers, footers (first page and odd/even variants), footnotes and endnotes. | Add a footnote; it numbers automatically and appears at page bottom. | P3 |
| FR-PUB-111 | The editor shall insert hyperlinks to URLs, to bookmarks and to model objects; model object links shall open the object in Open Architect. | Ctrl+click a model link in a Linked Document; the Browser selects the element. | P3 |
| FR-PUB-112 | The editor shall insert images (PNG, JPEG, BMP, GIF, EMF, SVG), embedded objects, text frames and simple drawing objects, with wrapping and positioning. | Insert a PNG with square wrapping; text flows around it. | P3 |
| FR-PUB-113 | The editor shall provide spell checking with user dictionaries and a word count. | Misspell a word; it is underlined and a suggestion is offered. | P3 |
| FR-PUB-114 | The editor shall track changes (insertions, deletions, formatting) with author and time, and accept or reject individual or all changes. | Turn on tracking, edit, reject; the edit disappears. | P3 |
| FR-PUB-115 | The editor shall protect document content: read-only regions and protect/unprotect document with optional password. | Protect a document; typing is blocked until unprotected. | P3 |
| FR-PUB-116 | The editor shall provide the Document - Edit commands File (New, Open, Save, Save As, Print, Print Preview, Page Setup), Edit, Font and Paragraph groups as a contextual command set when a document view is active. | Open a template; the contextual commands become available. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 9. System document templates

The system ships a set of predefined, read-only document templates. Each has a defined purpose; the following list must be reproduced with the same names and equivalent content (content wording and styling are original to Open Architect).

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-117 | The system shall ship an "Audit Report" template that reports information from the latest audit runs. | Generate it on an audited model; audit entries appear. | P5 |
| FR-PUB-118 | The system shall ship a "Data Modeling Report" template for physical database models in UML DDL, Information Engineering and IDEF1X notations, reporting tables, columns, keys, indexes, constraints and triggers. | Generate on a data model; each table lists its columns with types and keys. | P3 |
| FR-PUB-119 | The system shall ship a "Diagram Report" template that outputs diagram images and titles for a Package, with bookmarks suitable for linking into a Word master document. | Generate; each diagram appears with its title and bookmark. | P3 |
| FR-PUB-120 | The system shall ship a "Glossary" template that reports project Glossary terms with their types and meanings. | Generate; all glossary terms appear in a table. | P3 |
| FR-PUB-121 | The system shall ship a "Maintenance Report" template reporting the Change, Defect, Document and Issue records of all elements in a Package. | Generate; each maintenance item appears with status and dates. | P4 |
| FR-PUB-122 | The system shall ship a "Model Report" template, the most general template, covering the commonly used sections and fields in table form. | Generate; Packages, elements, attributes, operations, connectors and diagrams are reported. | P3 |
| FR-PUB-123 | The system shall ship a "Project Issues" template reporting the repository-wide project issues. | Generate; global issues are listed. | P4 |
| FR-PUB-124 | The system shall ship a "Project Management Report" template reporting Resource allocation, Effort, Metric and Risk details for each element in a Package. | Generate; each element lists its resources, efforts, metrics and risks. | P4 |
| FR-PUB-125 | The system shall ship a "Requirements Report Details" template reporting external Requirements of a Package with their model structure, internal responsibilities, scenarios and project management records. | Generate; each requirement is fully detailed. | P4 |
| FR-PUB-126 | The system shall ship a "Requirements Report Summary" template giving a brief description of each Requirement element in a Package. | Generate; one short entry per requirement. | P4 |
| FR-PUB-127 | The system shall ship a "Specification Manager List" template listing elements and sub-Packages of the current Specification Manager Package, alphabetically within each level. | Generate from the Specification Manager; output order is alphabetical per level. | P3 |
| FR-PUB-128 | The system shall ship a "Test Report" template reporting the test records of all elements in a Package, including xUnit and Testpoint results. | Generate; tests by class with status and results appear. | P4 |
| FR-PUB-129 | The system shall ship a "Use Case Details" template reporting Use Cases with scenario details and without child structures. | Generate; each Use Case shows its scenarios. | P3 |
| FR-PUB-130 | The system shall ship a "Use Case Summary" template reporting basic Use Case descriptions without scenarios or child structures. | Generate; scenarios are absent. | P3 |
| FR-PUB-131 | The system shall ship templates that MDG Technologies of the baseline provide for their domains (for example BPMN, ArchiMate, SysML, UAF, TOGAF) where the baseline ships them, listed under the technology name. [unverified list] | Enable the BPMN technology; its templates appear. | P3 |
| FR-PUB-132 | The "Diagram > Element" section shall be inactive in system templates for elements defined in other Packages, so that system templates report only owned elements. | Generate Model Report on a Package whose diagram shows an external element; the external element is not detailed. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 10. Virtual documents

Virtual documents assemble a document from several Packages and templates without moving model content. A Master Document Package (stereotype «master document») or a Report Package (stereotype «report package») contains Model Document elements (Artifacts with stereotype «model document»); each Model Document references Packages and a template, and may hold a Model Search to select content.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-133 | The system shall provide a Model Document element (Artifact stereotyped «model document») with Tagged Values for template, report title, report alias, author, version, status, phase, summary, keywords, search name, search value, include and exclude options [unverified tag names]. | Create a Model Document; the tag set is present. | P3 |
| FR-PUB-134 | Dragging a Package from the Browser onto a Model Document (on a diagram) shall add a reference to that Package as an attribute of the Model Document. | Drop two Packages; two references are listed. | P3 |
| FR-PUB-135 | Package references within a Model Document shall be ordered by the user and that order shall define the order of output; references shall be deletable without affecting the referenced Package. | Reorder references, generate; output order follows. | P3 |
| FR-PUB-136 | A Model Document shall alternatively select its content by a named Model Search and search term instead of Package references. | Set search "Simple" with term "Login"; only matching elements are reported. | P3 |
| FR-PUB-137 | The system shall provide a Master Document Package (stereotype «master document») holding Model Documents and master-level tags (title, version, author, status, date, summary) and generating them as one document with a single cover page and table of contents. | Generate a Master Document with three Model Documents; one file results with one TOC. | P3 |
| FR-PUB-138 | The system shall provide a Report Package (stereotype «report package») generating its Model Documents as one combined document, with an option to insert a page break after each Model Document. | Generate with the page-break option; each Model Document starts on a new page. | P3 |
| FR-PUB-139 | Model Documents within Master Documents and Report Packages shall be ordered by tree order in the Browser, adjustable by the user. | Move one Model Document up; output order changes. | P3 |
| FR-PUB-140 | Each Model Document shall be able to use a different template from the others in the same virtual document. | Two Model Documents with different templates produce differently formatted parts in one file. | P3 |
| FR-PUB-141 | The system shall create a virtual document from a Model Builder pattern ("New from Pattern") under a Document Publishing perspective. | Apply a document pattern; a Master Document with Model Documents is created. | P3 |
| FR-PUB-142 | The system shall provide "Find Model Documents" and "Find Document Packages" searches whose results support generating documentation from one or more selected items. | Run "Find Document Packages", select two, generate; two documents are produced. | P3 |
| FR-PUB-143 | Model Documents and virtual documents shall also be publishable as HTML reports through the HTML report generator. | Generate an HTML report from a Report Package; its Model Documents appear as pages. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/web-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 11. Custom documents

A Custom Document is a Document Artifact whose body mixes static text typed by the user with dynamic content (Packages, elements, diagrams, searches) that is rendered from the model with a chosen template and refreshed on demand.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-144 | The system shall create a Custom Document as an element in a chosen Package, opened in the document editor. | Use the Custom Document command; a new document element opens. | P3 |
| FR-PUB-145 | The user shall add dynamic content by dragging a Package, element or diagram from the Browser into the Custom Document and choosing a template (or template fragment) for it. | Drag an element, pick "Model Report"; the element's section is rendered at the drop point. | P3 |
| FR-PUB-146 | Dynamic content blocks shall be visibly marked and shall be refreshed from the model by a Refresh command, while static text is preserved. | Change the element's notes, refresh; only the dynamic block changes. | P3 |
| FR-PUB-147 | The user shall add static content anywhere in a Custom Document using the full document editor. | Type and format a paragraph between two dynamic blocks; it survives refresh. | P3 |
| FR-PUB-148 | Only document templates designated as suitable (template prerequisites, such as having content at the element or Package level) shall be offered for dynamic content. [unverified detail] | The template list in the drop dialog excludes cover pages and stylesheets. | P3 |
| FR-PUB-149 | Custom Documents shall be exportable to DOCX, PDF and RTF and included in HTML reports. | Export to each format. | P3 |
| FR-PUB-150 | The system shall provide a "Find Custom Documents" search listing all Custom Documents in the model. | Run it; all custom documents are listed. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/custom-documents.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 12. Document Artifacts and Linked Document templates

Any element can own a Linked Document, a rich text document stored in the repository. Document Artifacts are Artifact elements whose primary content is a Linked Document. Linked Document templates provide the starting content of new Linked Documents.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-151 | The system shall create, edit and delete a Linked Document for any element or Package and open it with Ctrl+Alt+D. | Select an element, press Ctrl+Alt+D; its Linked Document opens or a template chooser appears. | P3 |
| FR-PUB-152 | When creating a Linked Document the system shall offer a choice of Linked Document templates (system and custom, grouped), including "Normal". | Create a Linked Document; the chooser lists the templates. | P3 |
| FR-PUB-153 | The system shall provide a Document Artifact element whose double-click action opens its Linked Document. | Double-click a Document Artifact; the editor opens. | P3 |
| FR-PUB-154 | The system shall allow users to create and edit custom Linked Document templates as a template type in Resources, with groups. | Create a Linked Document template; it is offered in the chooser. | P3 |
| FR-PUB-155 | Linked Documents shall support embedded model hyperlinks and an indicator on elements that have a Linked Document, both in the Browser and on diagrams. | An element with a Linked Document shows the indicator in both places. | P3 |
| FR-PUB-156 | The system shall create elements from selected text in a Linked Document ("Create element from selected text") and link them to the document. | Select a phrase, create a Requirement; it is created with the phrase as name. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 13. Legacy RTF report generator

The legacy generator produces RTF reports from a fixed set of checkable sections rather than a template, and remains available for compatibility. It is reached from Generate Documentation by the Switch generator button.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-157 | The system shall provide a legacy RTF Report dialog with the main properties: Package, output file, report heading, template name (legacy style template), and generation options, savable as named legacy report templates. | Open the dialog from Switch generator; save settings as a named template and reload them. | P3 |
| FR-PUB-158 | The legacy generator shall document a single element as well as a Package tree. | Generate on one element; only that element is reported. | P3 |
| FR-PUB-159 | The legacy generator shall filter by element type, status, phase, modified or created date, and keywords. | Apply each filter; output changes. | P3 |
| FR-PUB-160 | The legacy generator shall exclude elements of selected types. | Exclude Notes; no notes appear. | P3 |
| FR-PUB-161 | The legacy generator shall set the diagram image format (Metafile or Bitmap) and scaling of diagrams. | Choose Bitmap; images are raster. | P3 |
| FR-PUB-162 | The legacy generator shall include model items selectable as: Glossary, Issues, Tasks and the project table of contents [unverified list]. | Tick Glossary; the glossary is appended. | P3 |
| FR-PUB-163 | The legacy generator shall provide report options for ordering elements, page break per Package, indentation, including child Packages and showing element hyperlinks. [unverified list] | Toggle each option. | P3 |
| FR-PUB-164 | The legacy generator shall let the user tick document sections (Package, element, attributes, methods, connectors, constraints, requirements, scenarios, tagged values, maintenance, testing, diagrams, child diagrams, embedded elements) and choose details per section. | Untick Attributes; attributes are omitted. | P3 |
| FR-PUB-165 | The legacy generator shall apply custom language settings (codepage, charset, language) to the RTF. | Set codepage 1251; the RTF header declares \ansicpg1251. | P3 |
| FR-PUB-166 | The legacy generator shall write image links that the user can convert to embedded images, and insert bookmarks for every Package and element so that Word master documents can refresh linked sections. | Open the output in Word, refresh links; content updates. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 14. Quick reports and built-in reports

Besides template-driven documents, the baseline provides a set of fixed purpose reports and report views, several of which print or export directly from a window.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-167 | The system shall provide an Implementation Details report for a Package that lists, for each element, the components or nodes that implement or realize it, with options to include child Packages and to filter by element type. [unverified detail] | Run on a Package with Realization links; each implemented element lists its implementers. | P3 |
| FR-PUB-168 | The system shall provide a Dependency Details report for a Package listing every element with its Dependency relationships, including child Packages optionally, printable and locatable in the Browser. | Run on a Package with Dependencies; all dependencies are listed. | P3 |
| FR-PUB-169 | The system shall provide a Testing report that outputs the test records of a Package by test class (Unit, Integration, System, Acceptance, Scenario, Inspection) as a document. | Run the Testing report; all six classes appear. | P4 |
| FR-PUB-170 | The system shall provide a Resource report (Resource Allocation report) listing resource assignments by element and by resource, with dates and percent complete. | Generate; values match the Resource Allocation window. | P4 |
| FR-PUB-171 | The system shall provide a Maintenance report listing changes, defects, issues and tasks of elements by status. | Generate; maintenance items appear grouped by status. | P4 |
| FR-PUB-172 | The system shall provide a Project Issues report and a Project Tasks report generated from the project-level issue and task lists, in RTF/DOCX. | Generate both; each lists all entries with status and dates. | P4 |
| FR-PUB-173 | The system shall provide a Glossary report generated from the Project Glossary with filtering by term type. | Generate filtered by "Business"; only business terms appear. | P3 |
| FR-PUB-174 | The system shall provide the Use Case Metrics report and the Gap Analysis report as described in their sections, exportable as documents. | Export each to a file. | P4 |
| FR-PUB-175 | The system shall allow any list or grid view (search results, Package Browser, Specification Manager, Gantt, matrix) to be printed and to generate documentation for its selected items. | Select items in Package Browser, choose Generate Documentation; a document is produced. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/testing.pdf

## 15. HTML report

The HTML report publishes a Package tree as a static, navigable web site containing a model tree, diagram images with clickable image maps, element pages and optional extra content.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-176 | The system shall provide a Standard HTML Report command for the selected Package, bound to Shift+F8. | Press Shift+F8 with a Package selected; the Publish as HTML dialog opens. | P3 |
| FR-PUB-177 | The HTML report dialog shall provide: Package, Title (defaults to Package name), Output to (folder), Style (web style template or <default>), File extension (default .htm), Theme (Diagram Theme applied to diagram images), and Header Image (default product logo, replaceable). | Each field is present and changes the output. | P3 |
| FR-PUB-178 | The HTML report shall offer options Preserve White space in Notes, No Page for Note and Text Items, and Hide Stereotype in Browser Window. | Toggle each; output changes accordingly. | P3 |
| FR-PUB-179 | The HTML report shall offer an External Hyperlink target of _top (default), _blank or _self for hyperlinked external documents. | Set _blank; linked documents open in a new tab. | P3 |
| FR-PUB-180 | The HTML report shall store diagram images as PNG or GIF as selected. | Choose GIF; image files are GIF. | P3 |
| FR-PUB-181 | The HTML report shall offer Include checkboxes for Maintenance Items, Resource allocations, Hyperlinked files, Non-printable elements, Test Cases, Glossary, Model Tasks and Model Issues. | Tick Glossary; a glossary page is generated. | P3 |
| FR-PUB-182 | The HTML report shall start on a selectable Default Diagram: the model default diagram, the currently selected diagram, another diagram picked by browsing, or None (default). | Pick a diagram; index page opens it. | P3 |
| FR-PUB-183 | Diagram images in the HTML report shall carry image maps so that clicking an element opens its page. | Click an element on a published diagram; its page opens. | P3 |
| FR-PUB-184 | The HTML report shall open a specific element or diagram page when the index URL is called with ?guid=<GUID> (lower-case parameter name, no braces). | Open Index.htm?guid=DC62B0DA-...; the element page shows. | P3 |
| FR-PUB-185 | The HTML report shall include a navigable model tree, element pages with properties, notes, attributes, operations, connectors, tagged values, constraints, scenarios and Linked Documents, and a search facility usable from the file system. [unverified for search] | Inspect a generated site. | P3 |
| FR-PUB-186 | Packages flagged as excluded from HTML reports shall be omitted with their sub-Packages. | Flag a Package; it is absent. | P3 |
| FR-PUB-187 | The HTML report shall work when opened from the file system in current Chromium, Firefox and Safari browsers, documenting any required browser flags, and when served from a web server. | Open the site from disk in each browser. | P3 |
| FR-PUB-188 | The HTML report shall show progress and offer a View button that launches the default browser on the index page. | Click View; the browser opens. | P3 |
| FR-PUB-189 | The HTML report command shall be available from the Specification Manager (Publish as HTML) and from Browser context menus. | Invoke from each place. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/web-reports.pdf

## 16. HTML style templates

Web style templates customise the HTML and CSS fragments used to build the HTML report.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-190 | The system shall manage web style templates under Resources > HTML Publishing (Create HTML Template, Modify HTML Style Template, Delete HTML Template). | Create, edit and delete a template. | P3 |
| FR-PUB-191 | The HTML and CSS Style Editor shall list the template fragments (page frame, CSS, table of contents, element body sections, diagram page, Linked Document, connector, attribute, operation, tagged value, scenario, maintenance, testing, resource, glossary and similar) and show default and modified text side by side. [unverified fragment list] | Open the editor; fragments are listed with both panels. | P3 |
| FR-PUB-192 | Fragments shall contain special tag names delimited by '#' (for example #NAME#, #NOTES#, #CSS#) that are replaced with model data during generation. [unverified delimiter] | Add #NOTES# to a fragment; notes appear. | P3 |
| FR-PUB-193 | The user shall be able to delete a modified fragment to restore the default text. | Delete a modification; the default returns. | P3 |
| FR-PUB-194 | Web style templates shall be transferable as reference data. | Export and import into another model. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/web-reports.pdf

## 17. Web publishing integrations and help generation

The baseline publishes to a Joomla! content database, and provides a Generate Help facility for Packages modelled as help documents. The WebEA browser client and similar server-side viewers are external products covered as interoperability requirements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-195 | The system shall publish a Package as Joomla! articles into a Joomla! database through an ODBC or native database connection, creating categories that mirror the Package tree. | Publish to a local Joomla! instance; articles appear in the mirrored categories. | P5 |
| FR-PUB-196 | Joomla! publishing shall use editable Joomla! content templates that define the article HTML for Packages, elements and diagrams. | Edit the element content template; articles change. | P5 |
| FR-PUB-197 | Joomla! publishing shall publish diagram images with image maps linking to element articles and shall support enabling Joomla! search over the published content. | Search in Joomla! for an element name; its article is found. | P5 |
| FR-PUB-198 | The system shall provide Generate Help for a Package with the help-document stereotype, with generation templates, output folder and options, producing HTML help pages. [unverified stereotype name] | Generate help; pages are written to the folder. | P3 |
| FR-PUB-199 | Open Architect shall interoperate with a server-side read-only web viewer by exposing the repository through the Open Architect server API so that a WebEA-equivalent client can browse Packages, diagrams, element properties, discussions and reviews. | A web client lists Packages and renders a diagram image from the server. | P5 |
| FR-PUB-200 | Open Architect should optionally interoperate with the Prolaborate product through the same server API used by the Pro Cloud Server equivalent. [unverified] | Prolaborate connects and lists Packages. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/web-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 18. Publish model Package to other formats

The Publish Model Package facility exports a Package to one of several XML formats; this chapter lists the options of the publish command, while the format semantics are specified in the model exchange chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-201 | The system shall provide a Publish Model Package command (shortcut Ctrl+Alt+E) for the selected Package. | Press Ctrl+Alt+E; the dialog opens for the Package. | P2 |
| FR-PUB-202 | The XML Type list shall offer UML 2.1 (XMI 2.1), UML 2.0, 2.1.1, 2.1.2, 2.2, 2.3, 2.4.1, 2.5 and 2.5.1 XMI, UML 1.3 (XMI 1.0 and 1.1), UML 1.4 (XMI 1.2), Native XML, Native XEA, Ecore, BPMN 2.0 XML, XPDL 2.2 and ArcGIS. | Open the list; all entries are present and each produces a file. | P2 |
| FR-PUB-203 | The system shall also publish to ODM (OWL/RDF), NIEM, MOF and other technology-specific formats where the corresponding MDG Technology provides an exporter, listed in the same dialog or the technology's menu. [unverified list] | Enable the ODM technology; an OWL/RDF export is available. | P2 |
| FR-PUB-204 | The Publish dialog shall provide options Export Diagrams, Export Alternate Images, Format XML Output, Write Log File, Use DTD (XMI 1.0/1.1), Exclude EA Extensions, Unisys/Rose Format and Generate Diagram Images, disabling options not supported by the chosen XML type. | Choose Ecore; non-applicable options become disabled. | P2 |
| FR-PUB-205 | Generate Diagram Images shall write diagram images in Metafile, Bitmap, GIF, PNG, JPG or SVG format into an "Images" folder in the output directory. | Choose SVG; SVG files are written. | P2 |
| FR-PUB-206 | The Publish dialog shall accept an optional XSL stylesheet to post-process the XML before saving. | Apply an XSLT that renames the root; the file has the new root. | P2 |
| FR-PUB-207 | The Publish dialog shall offer View XML (opens the output) and show export progress. | Click View XML after export. | P2 |
| FR-PUB-208 | When Use DTD is set for XMI 1.1, the system shall write the DTD file into the output directory if it is not already present. | Export with Use DTD; the DTD file exists. | P2 |
| FR-PUB-209 | Publishing to XML shall require the "Export XML" permission when security is enabled. | Without the permission, export is refused. | P5 |
| FR-PUB-210 | The system shall provide a "Normative XMI 2.4.2" export option that writes UML without tool extensions and without diagram information. | Export; the file has no extension elements. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/model-exchange.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 19. Diagram images and printing

Diagrams can be printed, previewed, printed to PDF, saved to image files individually or in bulk, and copied to the clipboard.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-211 | The system shall print the current diagram, show a print preview and open the printer setup. | Print and preview a diagram. | P1 |
| FR-PUB-212 | The system shall print the current diagram to a PDF file, omitting elements marked non-printable and their connectors. | Mark an element non-printable, print to PDF; it is absent. | P1 |
| FR-PUB-213 | The system shall save the current diagram to an image file in BMP, GIF, JPEG, PNG, TIFF, EMF, WMF and SVG formats. [unverified full list] | Save to each format; each file opens in an image viewer. | P1 |
| FR-PUB-214 | The system shall copy the current diagram image, or the selected elements only, to the clipboard in bitmap and metafile formats. | Paste into a word processor; the image appears. | P1 |
| FR-PUB-215 | The system shall scale saved bitmap images by a setting from 100% to 400% (default 137%), kept in sync with the "Scale Saved Bitmaps to" preference. | Set 200%; saved PNG has twice the base pixel size. | P1 |
| FR-PUB-216 | The system shall save the images of all diagrams of a Package and, optionally, its sub-Packages to a folder in one operation, naming files by diagram name and optionally creating a folder hierarchy that mirrors the Packages. | Run on a three-level tree; all diagram images exist in mirrored folders. | P3 |
| FR-PUB-217 | Saved images shall honour the "On Saved Images" diagram border setting and the diagram's Theme. | Turn borders off; saved images have no frame. | P1 |
| FR-PUB-218 | Print scaling shall support none, fit to N pages wide by M pages high, and percentage, with optional page dividing lines and page headers and footers. [unverified detail] | Fit a large diagram to 1x1 page. | P1 |
| FR-PUB-219 | The automation interface shall save a diagram image to file (Project.PutDiagramImageToFile, SaveDiagramImageToFile) and to the clipboard (PutDiagramImageOnClipboard). | Call each method from a script; files and clipboard are populated. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 20. Charts

Charts are diagram elements (stereotypes such as EAUML::Chart, TimeSeriesChart and ModelView) whose image is computed from model data when the definition is saved, the diagram opens, or the user refreshes them. Standard Charts are defined in three steps: name, Source (type, data and source) and Appearance.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-220 | The system shall provide Chart elements in the Dashboard Toolbox pages "Pie Charts", "Bar Charts", "Series Charts" and "Model Views", in two groups: patterned charts predefined for a purpose and basic templates (Pie, Bar, Heat Map, Time Series, Model View table). | Open the Dashboard toolbox; all pages and both groups are present. | P3 |
| FR-PUB-221 | The system shall render these chart kinds: Pie 2D and 3D, Doughnut 2D and 3D, Torus, Horizontal Bar 2D and 3D, Vertical Column 2D and 3D, stacked and clustered bars, Line Graph (Time Series), Table (Model View) and Heat Map. | Create one of each; each renders. | P3 |
| FR-PUB-222 | The system shall additionally render scatter, area and line charts where the chart engine supports them, exposed through the automation Chart class ChartType enumeration. [unverified for UI exposure] | Create a scatter chart through automation; it renders. | P3 |
| FR-PUB-223 | The Source page of a Standard Chart shall select Type (Pie, 2D Bar, 3D Bar, Heat Map), a Series field chosen from object type and property (for example Element.Status), and for bar charts and heat maps an optional Group By property (for example Element.ObjectType). | Define Series = Element.Status, Group By = Element.ObjectType; bars group by type. | P3 |
| FR-PUB-224 | A Standard Chart shall take its data from the whole model, from one or more selected Packages (with optional child Packages), from a custom SQL query, or from a CSV file. | Define one chart per source; each shows the expected counts. | P3 |
| FR-PUB-225 | A Standard Chart shall support Element Filters equal to those of the document generator, including importing filters from a Model Search. | Filter on Stereotype = "feature"; counts include only features. | P3 |
| FR-PUB-226 | A custom SQL chart shall accept a query returning series and value columns (and a group column for grouped charts) with the Model Search macros available. | A query returning Status and COUNT(*) drives the chart. | P3 |
| FR-PUB-227 | A CSV chart shall read series and values from a CSV file path stored in the chart definition. | Point to a CSV; values appear. | P3 |
| FR-PUB-228 | A Heat Map chart shall render a matrix of cells coloured by value along two category axes, with configurable colour gradient, minimum and maximum values and legend. | Configure a red-to-green gradient; cells reflect values. | P3 |
| FR-PUB-229 | The Appearance page shall configure title, title font, legend position and visibility, labels and value display, colours per series, 3D depth and rotation, bar shape, gridlines, axis titles and background fill. | Change each setting; the chart reflects it. | P3 |
| FR-PUB-230 | A Model View Chart (table) shall display the result of a Model Search or SQL query as a formatted table inside the diagram, with selectable columns and a row limit. | Define a Model View chart with a search; rows appear. | P3 |
| FR-PUB-231 | A Time Series Chart shall plot one or more series against time from recorded snapshots of a query or search, with manual recording (Manual Record button) and automatic recording at a defined interval. | Record three snapshots on different days; the line has three points. | P3 |
| FR-PUB-232 | A Time Series Chart shall configure the date range, interval unit (day, week, month), line style, markers and per-series colour. | Change interval to week; the x axis shows weeks. | P3 |
| FR-PUB-233 | Charts shall refresh when their definition is saved, when the containing diagram opens, and from a Refresh Chart / Refresh List context menu command. | Change model data, use Refresh Chart; the chart updates. | P3 |
| FR-PUB-234 | Charts shall be included in document reports and HTML reports as images at generation time. | Generate a document from a dashboard diagram; the chart image is present. | P3 |
| FR-PUB-235 | Charts shall be creatable and configurable from automation through the Chart, ChartSeries, ChartDataValue, ChartFormatSeries, ChartDiagram3D and ChartAxisIndex classes and the enumerations ChartType, ChartCategory, ChartColorMode, ChartCurveType, ChartBarShape, ChartMarkerShape, ChartDashStyle, ChartFrameStyle, ChartGradientType, ChartAxisType, ChartAxisLabelType, ChartAxisTickMarkType, ChartAxisCrossType, ChartAxisIndex, ChartWallOptions and ChartStockSeriesType. | A script creates a pie chart with three values; it renders. | P4 |
| FR-PUB-236 | Charts shall be creatable from the resource and test commands (Chart of Active Tasks, Chart of Overdue Tasks, Chart of Completed Tasks, Chart for Time Period, 30 days grouped by resource, 30 Day Task Summary, test outcome charts) into the open diagram. | Run "Chart of Overdue Tasks"; a chart appears on the diagram. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/charts.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 21. Dashboard diagrams, specification artifacts and Calendar view

Dashboard diagrams hold charts, Model Views and legends arranged by Dashboard Styles. Report and Matrix Specification artifacts store report and matrix settings as model elements. The Calendar view presents dated project information; the Project Calendar function itself is specified in chapter 10.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-237 | The system shall provide a Dashboard diagram type whose toolbox contains the Chart, Model View and Legend elements. | Create a Dashboard diagram; the toolbox pages are shown. | P3 |
| FR-PUB-238 | The system shall provide Dashboard Styles that lay out the chart elements of a dashboard diagram in predefined grid arrangements with consistent sizing. [unverified style names] | Apply a four-panel style; four charts are arranged in a 2x2 grid. | P3 |
| FR-PUB-239 | The system shall provide a Report Specification Artifact that stores a document generation configuration (scope Package or search, template, output path and options) and generates the document from the element's context menu. [unverified name and fields] | Create one and generate from it. | P3 |
| FR-PUB-240 | The system shall provide a Matrix Specification Artifact that stores Relationship Matrix settings (source and target scope, element types, connector type, direction, overlay, options), opens the matrix on double-click and renders it in reports. | Double-click the artifact; the matrix opens with the stored settings. | P3 |
| FR-PUB-241 | The system shall provide a Calendar view displaying dated items (Project Calendar events and meetings, resource allocation dates, test runs and maintenance dates) by month, week and day, printable and exportable as an image. [unverified for item types] | Open the calendar for a month; dated items appear on their days. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/charts.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 22. Model Search window (Find in Project)

The Model Search window runs built-in, user-defined, technology and add-in searches and lists results in a configurable grid.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-242 | The system shall open the Model Search window with Ctrl+F and with Ctrl+Alt+A. | Press each shortcut; the window opens with focus in the search term field. | P3 |
| FR-PUB-243 | The Model Search toolbar shall provide a Search Term field, Search Category selector (default Common Searches), Search selector (default Simple), Run, New Search, Copy Search, Edit Search, Delete Search (user searches only) and a Documentation and QA menu. | Each control is present; Delete is disabled for system searches. | P3 |
| FR-PUB-244 | The Documentation and QA menu shall offer Edit Notes, Generate Documentation for selected results, CSV Import/Export of results, View Notes (hide, first line, full), Import Search (XML), Export Search (XML, checkbox selection), Dock in Output Bar and Dock in Main View. | Use each command. | P3 |
| FR-PUB-245 | Search results shall be displayed in a grid whose columns the user can show, hide, reorder and resize, group by dragging a column to a group area, sort by header click, and filter with the Filter Bar. | Group results by Type; groups appear. | P3 |
| FR-PUB-246 | In the results, double-click or Enter shall open the item's Properties, Ctrl+drag shall drop items onto a diagram (prompting for link or instance), and Ctrl+Alt+D shall open the Linked Document. | Perform each action. | P3 |
| FR-PUB-247 | The results context menu shall offer Find in Project Browser, Find in all Diagrams, Properties, Add to diagram, Bookmark, Delete, Generate Documentation, Scripts (Find in Project and Element script groups) and a bulk update of a Tagged Value on all selected results. [unverified for bulk Tagged Value command name] | Select ten results, set Tagged Value "Owner" on all; all ten have it. | P3 |
| FR-PUB-248 | The system shall export search results to CSV with the visible columns and import CSV updates through a CSV specification. | Export results; the CSV contains the visible columns. | P3 |
| FR-PUB-249 | Model Search shall be invocable from an MDG Technology, an Add-In (Repository.RunModelSearch), a model hyperlink ($search://) and a login shortcut, with a search name and term. | Run via each path; the same results appear. | P3 |
| FR-PUB-250 | User searches shall be stored per user and be exportable; technology searches shall appear in their technology's category; the Search Category selector shall reveal all categories. | Export a user search and import it into another model. | P3 |
| FR-PUB-251 | A Model Search shall be usable as the source or target scope of the Relationship Matrix and of charts, except searches requiring a search term. | Use a search as matrix source. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 23. Built-in searches

The baseline ships predefined searches grouped by category. Open Architect shall provide each with the same name and equivalent semantics; where a search uses a number of days, the search term supplies it and the stated default applies when it is empty.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-252 | Common Searches shall include Simple (Name, Alias, Notes), Extended (many element fields including attributes, operations, tags and test cases), Element Name (exact name, alias, method or operation), Attribute Details, Method Details, Recently Modified Elements, Find Operations by Name, Find Attributes by Name, Find Package, Find Scenarios, Schema Profiles, Recently Modified Schema Profiles, Recently Modified Linked Documents, Recently Modified Decision Tables, Find Linked Documents, Find Decision Tables, Find Baselines, Recent Model Chat, Recent Group Chats and Find Model Chat. | Run each on a seeded test model; results match the definition. | P3 |
| FR-PUB-253 | Test and Verification searches shall include Failed Internal Tests, Tests on Recently Modified Elements, Tests Not Run (status Not Run, Cancelled or Deferred), Tests Not Checked (empty Checked By), Passed Tests, Failed Tests, Deferred Tests and Recently Run Tests. | Run each on seeded tests. | P4 |
| FR-PUB-254 | Requirements searches shall include Internal Requirements, Requirements, Recently Discussed Elements and Recent Element Posts. | Run each. | P4 |
| FR-PUB-255 | Resource Tracking searches shall include Resources, Tasks Overdue, Active Tasks, Tasks Completed, Recently Finished Tasks, Tasks Ending Today, Tasks Starting Today, Authors with no Active Tasks, 30-Day Task Summary (Simplified), 30-Day Task Summary (Full), 30 Day Resources and 30 Day Roles. | Run each on seeded allocations. | P4 |
| FR-PUB-256 | Diagram searches shall include Diagram Name, Diagram Details, Recently Modified Diagrams, Find Bookmarked Elements, Find Kanban Diagrams and Find Orphans (elements not on any diagram, filterable by a search term). | Run each. | P3 |
| FR-PUB-257 | Project Status searches shall include My Checked Out Packages (version controlled Packages checked out to the current user). | Check out a Package; the search lists it. | P5 |
| FR-PUB-258 | Simulation searches shall include StateMachine Diagrams, Activity Diagrams, Recent StateMachine Diagrams, Recent Activity Diagrams (default 7 days), Executable StateMachines, SysMLSim Configuration, BPSim Report, BPSim Chart and BPSim. | Run each. | P4 |
| FR-PUB-259 | Maintenance searches shall include, for each of Changes, Defects, Issues and Tasks: Verified, Recently Requested or Reported (default 7 days), Recently Completed or Resolved (default 7 days), New, and Incomplete or Unresolved; for Events: Recently Reported Events, Recently Completed Events, High Priority Events and Open Events; for Decisions: Verified Decisions, Recently Created Decisions, Recently Effective Decisions, New Decisions and Unresolved Decisions. | Run each on seeded maintenance items. | P4 |
| FR-PUB-260 | Test Point searches shall include Test Suites, Test Sets and Test Cuts, filtered by name with the search term. | Run each. | P4 |
| FR-PUB-261 | Publish searches shall include Find Model Documents, Find Document Packages, Find Linked Documents and Find Custom Documents. | Run each. | P3 |
| FR-PUB-262 | Database Engineering searches shall include Data Models, Database Objects, Functions, Procedures, Sequences, Table Column Datatypes, Table Columns, Table Foreign Keys, Table Indexes, Table Primary Keys, Tables, Triggers and Views. | Run each on a data model. | P3 |
| FR-PUB-263 | Searches that list test, maintenance or resource records shall show record details in the result rows and open the record's details dialog on double-click. | Double-click a Failed Tests row; the test details open. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 24. Query Builder searches

The Query Builder defines searches without SQL, as filter sets on model tables with conditions and Required flags.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-264 | The New Search dialog shall create a search of type Query Builder, SQL Editor or Add-In Search (in the form AddinName.MethodName), stored in the My Searches group. | Create one of each type. | P3 |
| FR-PUB-265 | The Add Filters dialog shall select a filter set (Element, Attribute, Method, Connector, Diagram, Tagged Value, Constraint, Requirement, Scenario, Test, Resource, Change, Defect, Issue, Task, Event, Decision, Effort, Risk, Metric, File and similar), then fields with Add Filter and Required checkboxes, Condition (Contains, Equal To, Not Equals, One Of) and Value (default <Search Term>, with a picker button for constrained fields), plus Check All and Uncheck All. [unverified full filter set list] | Add an Element filter set with Name and Status. | P3 |
| FR-PUB-266 | Selecting the Diagram filter set first shall restrict further filter sets to Diagram only. | Start with Diagram; other sets are unavailable. | P3 |
| FR-PUB-267 | The Query Builder tab shall show filters as a tree with columns Search In (checkbox), Condition, Look For and Required, editable in place, with multiple comma separated values allowed in Look For. | Edit Look For to "A,B" with One Of; both values match. | P3 |
| FR-PUB-268 | Required semantics shall be: no Required ticks means OR across fields; all ticked means AND; mixed means AND over ticked fields combined with OR over unticked fields. | Verify the three cases on the Simple search. | P3 |
| FR-PUB-269 | The Query Builder shall offer Remove Filter (item, or whole set after confirmation), Save Search and Restore Default (roll back an edited copy of a system search). | Edit a copied system search, Restore Default; the original filters return. | P3 |
| FR-PUB-270 | Search Options shall choose "Return matching items for the entire model" (default) or "for the selected Package", and whether items must match All Tables (every filter set) or any one. | Choose selected Package; only that Package's items are returned. | P3 |
| FR-PUB-271 | Search Options shall include including child Packages for the selected-Package scope and limiting the number of results. [unverified] | Toggle each. | P3 |
| FR-PUB-272 | Query Builder filters shall be reusable as document Element Filters and chart filters by import. | Import a search into a template's Element Filters. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 25. SQL searches and macros

SQL searches run a SELECT statement against the repository schema. Results return the object GUID and type so the system can show icons and properties. Macros make a search portable across users and database types.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-273 | The SQL Editor shall be based on the common code editor with syntax highlighting and Ctrl+Space autocompletion of the repository schema's table and column names. | Type "t_ob" and Ctrl+Space; t_object is offered. | P3 |
| FR-PUB-274 | The search builder shall provide an SQL Scratch Pad tab with Run, Save as New Search (switching to the Query Builder tab with the statement copied) and Clear. | Run a query from the scratch pad; results appear. | P3 |
| FR-PUB-275 | SQL results that alias ea_guid AS CLASSGUID and a type AS CLASSTYPE shall show type icons and open Properties; connector and diagram queries shall also return CLASSTABLE ('t_connector' or 't_diagram'). | Query t_connector with the three aliases; double-click opens connector properties. | P3 |
| FR-PUB-276 | SQL results that include t_object.Object_ID and t_object.Object_Type, or CLASSGUID, shall support dragging items onto diagrams. | Drag a result row onto a diagram; the element is placed. | P3 |
| FR-PUB-277 | The macro <Search Term> shall be replaced by the text in the Search Term field. | WHERE Name='<Search Term>' finds the typed name. | P3 |
| FR-PUB-278 | The macro #WC# shall be replaced by the wildcard character of the current database, usable inside string literals. | Name LIKE '#WC#Test#WC#' works on every supported repository type. | P3 |
| FR-PUB-279 | The macro #Branch# shall be replaced by the comma separated IDs of the selected Package and all its descendant Packages; #Branch=<GUID>#, #Branch=<ID># and #Branch=<ID>,<ID>,...# shall do the same for the specified Packages. | Package_ID in (#Branch#) returns elements of the whole subtree. | P3 |
| FR-PUB-280 | The macro #Package# shall be replaced by the Package_ID of the currently selected Package. | Package_ID=#Package# returns only that Package's items. | P3 |
| FR-PUB-281 | The macros #CurrentElementID# and #CurrentElementGUID# shall be replaced by the Object_ID and ea_guid of the currently selected element. | Select an element, run; only it is returned. | P3 |
| FR-PUB-282 | The macro #Author# shall be replaced by the Author name set in the user's General preferences. | Set Author "ann"; Author='#Author#' finds ann's elements. | P3 |
| FR-PUB-283 | The macro #UserName# shall be replaced by the version control user name, used inside a string. | The "My Checked Out Packages" search works for the current user. | P5 |
| FR-PUB-284 | The macro #Now <offset># shall insert the current date-time adjusted by an offset in days (d, the default) or hours (h), formatted for the current database. | ModifiedDate >= #Now -4d# returns items modified in the last four days. | P3 |
| FR-PUB-285 | The macro #DB=<DBNAME># shall include the enclosed SQL only when the repository type matches one of SL3, FIREBIRD, JET, ACCESS2007, MYSQL, ORACLE, SQLSVR, ASA, POSTGRES or Other. | A query with #DB=SQLSVR# and #DB=Other# blocks runs correctly on SQLite and SQL Server. | P3 |
| FR-PUB-286 | The macros #Concat v1, v2, ...#, #Datepart <field>, <column># (field one of year, month, day, dayofyear, weekday, week, dayname), #Left <field>, <count>#, #Right <field>, <count>#, #Substring <field>, <start># and #Substring <field>, <start>, <count># shall expand to dialect-correct SQL for the repository database. | Each macro returns the same results on SQLite, PostgreSQL and SQL Server. | P3 |
| FR-PUB-287 | The same SQL rules and macros shall apply to SQL used in document fragments, Model Views, charts, Specification Manager searches and automation (Repository.SQLQuery, Repository.GetElementsByQuery). | Use #Package# in a chart query; it resolves. | P3 |
| FR-PUB-288 | SQL searches shall be read-only: statements other than SELECT shall be rejected when run as searches. | Enter a DELETE statement; the system refuses to run it. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 26. Add-in and script searches

Searches can also be implemented by add-in methods and by scripts in Search script groups.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-289 | An Add-In search shall call the named add-in method with the Repository, the search term and an output XML string, and display the rows described by the returned XML in the result grid. | A test add-in returns two rows; two rows display. | P4 |
| FR-PUB-290 | The add-in search XML format shall define field names and rows with CLASSGUID and CLASSTYPE values, as in the documented EA_SampleSearch example, so that results support Properties and navigation. | Rows with CLASSGUID open element properties. | P4 |
| FR-PUB-291 | Scripts in a Search script group shall appear in the Search selector in the last category and run as searches, returning results through the Repository.RunModelSearch interface. | Create a Search group script; it appears and returns results. | P4 |
| FR-PUB-292 | Scripts and add-ins shall define searches programmatically (Repository.AddDefinedSearches) and run them (Repository.RunModelSearch with search name, term, options and data). | A script adds and runs a search. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf

## 27. Other search facilities

Other search facilities include searching text files, finding items in the current diagram, quick find in the Browser and Focus window, and the Filter Bar on lists.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-293 | The system shall provide Search in Files over a chosen folder with file type masks, recursion, case sensitivity, whole word and regular expression options, listing file, line number and text; double-clicking opens the file at that line in the code editor. | Search "TODO" in a source tree; double-click opens the line. | P3 |
| FR-PUB-294 | Search in Files shall offer scopes of current file, open files, a folder or the model's source paths, and list or tree result views. [unverified detail] | Switch scope and view. | P3 |
| FR-PUB-295 | The system shall find elements in the current diagram by name, selecting and scrolling to each match in turn. | Type a name; the matching element is selected. | P1 |
| FR-PUB-296 | The Browser shall provide an incremental search box that locates items by name, and every view showing a model item shall offer Find in Project Browser (Alt+G). | Press Alt+G on a diagram element; it is selected in the Browser. | P1 |
| FR-PUB-297 | The Focus window shall provide Quick Find over element names with live results. | Type three letters; matching elements appear. | P3 |
| FR-PUB-298 | Every list view (search results, Package Browser, Specification Manager, test, maintenance, resource and Gantt lists) shall provide a Filter Bar with one filter cell per column supporting text, wildcards and comparison operators. | Type ">2" in a numeric column filter; only larger values remain. | P3 |
| FR-PUB-299 | The system shall provide Find in all Diagrams listing every diagram that contains the element, and open a chosen diagram with the element selected. | Run on an element used in three diagrams; three entries are listed. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 28. Traceability window and Relationships window

The Traceability window shows the trace tree of the selected element (or of all elements of the selected diagram) through relationships of selected kinds. The Relationships window lists all connectors of the selected element(s) in a grid.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-300 | The system shall provide a Traceability window (Ctrl+7) and an equivalent Trace tab of the Inspector window. | Press Ctrl+7; the window opens. | P3 |
| FR-PUB-301 | The selected element shall become the root of the trace tree; selecting a diagram shall list all its elements as roots; the tree shall expand recursively through related elements and mark cycles instead of looping. | Select an element with cyclic dependencies; the tree expands and marks recursion. | P3 |
| FR-PUB-302 | The Traceability options shall select the relationship kinds to follow, including Abstraction (Trace, Realize, Refine, Derive), Dependency, Generalization, Association, Aggregation and Composition, Nesting, Instantiation, Information Flow, Delegation and other links such as value references; technology relationships shall be treated by their UML base type. [unverified grouping] | Untick Generalization; inheritance no longer appears. | P3 |
| FR-PUB-303 | The window toolbar shall provide Locate Element, Related Element Properties, Find Element Usage, Options and Help. | Use each control. | P3 |
| FR-PUB-304 | The context menu shall offer Switch to Related Element, View Related Element Properties, Find in all Diagrams, Place element(s) in diagram (with children), View Source Code and Locate in Browser. | Use each command. | P3 |
| FR-PUB-305 | The system shall provide a Relationships window (Ctrl+Shift+2) listing connectors of the selected element(s) with columns including Source, Target, Type, Direction, Stereotype, Name, View (Visible or Hidden on the current diagram) and Notes, with column chooser, reordering and sorting. | Select an element; its connectors are listed. | P3 |
| FR-PUB-306 | The Relationships window shall offer connector Properties, Target Role and Source Role properties, show child relationships (Ports and Parts), Hide or Show connector on the current diagram, Appearance for selected connectors, source and target element properties and features, Find in Browser, and add the related element to the current diagram. | Use each command. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 29. Relationship Matrix

The Relationship Matrix shows source elements as rows and target elements as columns and marks cells where a relationship of the chosen type and direction exists. It supports editing, overlays, profiles, CRUD display and export.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-307 | The system shall open the Relationship Matrix with Alt+9 and from a Package context menu "As Source", "As Target" or "As Both". | Use each entry; the Package fills the chosen axis. | P3 |
| FR-PUB-308 | The matrix shall set Source and Target scope by Package (drag from the Browser, multi-select drag of two Packages, or browse) or by Model Search (searches without <Search Term>), independently per axis. | Set source by search and target by Package. | P3 |
| FR-PUB-309 | The matrix shall filter source and target element Type, defaulting to all types available in the current Perspective. | Choose Requirement as source type; only requirements are rows. | P3 |
| FR-PUB-310 | The matrix shall select the Link Type (filtered by Perspective) and Direction (Source -> Target, Target -> Source, Both). | Change direction; arrows in cells change. | P3 |
| FR-PUB-311 | Cells shall show a direction arrow where a relationship exists, and cell fill colours shall distinguish existing relationships, implied relationships of child elements and cells in locked Packages. [unverified colour semantics] | Lock the target Package; cells show the locked colour. | P3 |
| FR-PUB-312 | Right-clicking an empty cell, or a multi-cell selection, shall create a relationship of the Link Type, offering a source or target choice when Direction is Both and any sub-type variants; creation shall respect locks when "Apply Locks to Connectors" is on. | Create a Realization from a cell; the connector exists in the model. | P3 |
| FR-PUB-313 | Right-clicking a populated cell shall offer relationship Properties, source and target properties and Delete relationship (confirmed), the latter unavailable when locks forbid it. | Delete from a cell; the connector is removed. | P3 |
| FR-PUB-314 | When an axis has a specific element type, the matrix shall allow creating new elements of that type in the axis Package from the matrix. | Add a Requirement from the matrix; it appears in the Package and as a row. | P3 |
| FR-PUB-315 | The matrix shall provide Overlays: user-defined overlays with allowed single-character values (for example CRUD) and a Mutually Exclusive option, stored as Tagged Value Types with the property "MatrixOverlay=true"; cells show overlay values instead of arrows when an overlay is selected. | Create overlay CRUD, apply C and R to a cell; the cell shows "CR". | P3 |
| FR-PUB-316 | Overlay cell commands shall be Apply overlay, Create new relationship with overlay, Edit overlay and Remove overlay. | Use each. | P3 |
| FR-PUB-317 | The matrix options shall include showing the Package hierarchy, including child Packages, sorting elements alphabetically, showing only elements with relationships, showing element types and stereotypes, and highlighting source and target. [unverified list] | Toggle each. | P3 |
| FR-PUB-318 | The matrix shall export to CSV, save as PNG and Metafile, print, print preview and scale printouts to fit a number of pages. | Export to CSV; it opens in a spreadsheet with row and column labels. | P3 |
| FR-PUB-319 | Matrix Profiles (names up to 12 characters) shall save the full configuration, be selectable from a Profile drop-down, be deletable, and be listed under Resources > Matrix Profiles where double-click opens them. | Save a profile and reopen it from Resources. | P3 |
| FR-PUB-320 | Row and column header context menus shall offer Properties, Find in Diagrams, Locate in Project Browser and Set Context Item; clicking a header shall highlight its whole row or column. | Use each command. | P3 |
| FR-PUB-321 | The matrix shall be reportable through the Package > Relationship Matrix template section and Matrix Specification Artifacts. | Generate a document; the matrix image appears. | P3 |
| FR-PUB-322 | The matrix shall open from the Specification Manager (Open Relationship Matrix, Create Matrix Profile). | Open from the Specification Manager. | P3 |
| FR-PUB-323 | The automation interface shall return the Relationship Matrix and Gap Analysis Matrix as data (Repository.GetRelationshipMatrix, Repository.GetGapAnalysisMatrix). | Call both from a script; data is returned. | P4 |
| FR-PUB-324 | The matrix shall change the active Perspective from its options to widen or narrow the element and link types offered. | Switch Perspective; the Link Type list changes. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/specification-manager.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 30. Gap Analysis Matrix

The Gap Analysis Matrix compares two architectures (for example baseline and target) and identifies elements present in only one, recording gap notes against them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-325 | The system shall provide a Gap Analysis Matrix that takes a baseline Package and a target Package, lists baseline elements as rows and target elements as columns, and shows which elements are new, eliminated or carried forward. | Compare two Packages with one added element; it appears as new. | P3 |
| FR-PUB-326 | The Gap Analysis Matrix shall filter by element type and optionally include child Packages. | Filter to one element type. | P3 |
| FR-PUB-327 | The user shall create and edit gap notes on cells and rows (Edit Gap Notes), stored as Gap elements related to the compared elements. [unverified storage] | Add a gap note; it persists after reopening. | P3 |
| FR-PUB-328 | The Gap Analysis Matrix shall export to CSV and print. | Export; the CSV contains the gap notes. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 31. Specification Manager

The Specification Manager presents the elements of one Package as a document-like list with editable names, notes and properties, intended for requirements and other text-centric elements. It has its own Specify command set.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-329 | The system shall open a Package in the Specification Manager showing each element as a row with Name, Notes (rich text) and configurable property columns, in a document-like layout. | Open a requirements Package; rows show name and notes. | P3 |
| FR-PUB-330 | The Specification Manager shall select the specification Package (browse or recent list) and the specification type (element type and stereotype, including MDG types) used for new elements and for filtering. | Select Requirement; new rows are requirements. | P3 |
| FR-PUB-331 | Appearance options shall include showing notes, notes preview length, level numbering, hierarchy indentation, font size and alternate row colours. [unverified list] | Toggle each. | P3 |
| FR-PUB-332 | Model options shall set auto naming and numbering of new elements (Auto Names and Counters) and editing behaviour. [unverified] | Enable auto naming; new items get REQ001, REQ002. | P3 |
| FR-PUB-333 | Package options shall include showing elements of child Packages and the sort order (tree order or alphabetic). [unverified] | Enable child Packages; their elements are listed. | P3 |
| FR-PUB-334 | The user shall customize columns by adding, removing and ordering property columns, including Tagged Value columns. | Add a "Risk" tag column. | P3 |
| FR-PUB-335 | The user shall add elements as a new sibling, a new child, before or after the current row, or by pressing Enter on the last row, with inline editing of name and notes. | Create five requirements by typing. | P3 |
| FR-PUB-336 | The user shall delete elements from the model after confirmation. | Delete an element; it is removed from the Package. | P3 |
| FR-PUB-337 | The user shall edit names, notes and property columns in place, notes in a rich text editor. | Bold a word in notes. | P3 |
| FR-PUB-338 | Indicator columns shall show, per element, the presence of Linked Documents, relationships, discussions, reviews, tests and maintenance items, and clicking an indicator shall open the related window. [unverified indicator list] | Add a discussion; the indicator appears. | P3 |
| FR-PUB-339 | The Specification Manager shall show traceability of the selected element. | Select a row; the Traceability window follows. | P3 |
| FR-PUB-340 | The Specification Manager shall support reviewing elements by creating a review document listing the elements with a review status per element, and by viewing that document. | Create a review document; review status per element is recorded. | P4 |
| FR-PUB-341 | The Specification Manager shall support managing changes by showing and creating change records against elements. | Create a change from the Specification Manager. | P4 |
| FR-PUB-342 | The Specification Manager shall generate documents (DOCX, PDF, RTF) and HTML reports of the current specification, and export or import the list through CSV. | Publish as HTML from the Specification Manager. | P3 |
| FR-PUB-343 | The Specify command set shall provide new, delete, indent, outdent, move up and move down and display options. | Indent an item; it becomes a child of the previous one. | P3 |
| FR-PUB-344 | Find in Browser, Properties and Find in Diagrams shall be available for any row. | Use each. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/specification-manager.pdf

## 32. Package Browser, List view and Gantt view

The Package Browser shows the elements of a Package (or diagram) as an editable list, with a Gantt view variant showing resource allocations along a timeline.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-345 | The system shall show the elements of the selected Package or diagram as a list (Package Browser, also called List view) with configurable columns, header options, sorting, grouping and Filter Bar. | Open the list for a Package; elements appear. | P3 |
| FR-PUB-346 | The list shall support in-place editing of name, alias, stereotype, status, phase, version, author, notes and Tagged Value columns. | Edit a status in the list; the element's status changes. | P3 |
| FR-PUB-347 | List options shall include showing element features (attributes and operations), child Packages, notes and hierarchy indentation, and following the Browser selection. [unverified list] | Toggle each. | P3 |
| FR-PUB-348 | The list shall support creating and deleting elements, reordering in tree order, Generate Documentation for the selection and printing. | Create an element from the list. | P3 |
| FR-PUB-349 | The Gantt view of a Package or diagram shall show each element's resource allocations as bars from start to end date with percent complete, editable by dragging bar ends, grouped by element or resource. | Drag a bar end one day; the allocation end date changes. | P4 |
| FR-PUB-350 | A diagram shall be viewable as a list or as a Gantt view and switched back to the graphical view. | Switch a diagram to list and back. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf

## 33. Model Views, favourites and slideshows

The Model Views window holds user-defined views: favourites folders of links, search-based views refreshed on demand, technology views, recent items and diagram slideshows.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-351 | The system shall provide Model Views with a Recent folder listing recently opened diagrams and recently modified elements, diagrams and Packages. | Open three diagrams; they are listed under Recent. | P3 |
| FR-PUB-352 | The user shall create view folders and favourites folders, add links to elements, diagrams and Packages by drag and drop, and rename and delete them; links shall not move model items. | Drag a diagram into a favourites folder; it is linked, not moved. | P3 |
| FR-PUB-353 | A search-based view shall run a stored Model Search (with optional search term) and show the results under the view, refreshed on demand or at an interval, with an optional notification when the results change. | Create a view on "Recently Modified Elements"; refresh updates the list. | P3 |
| FR-PUB-354 | MDG Technologies shall add Technology views to Model Views. | Load a technology with views; its views appear. | P3 |
| FR-PUB-355 | Model Views shall be stored per user or shared in the model, chosen when created. | Create a shared view; another user sees it. | P3 |
| FR-PUB-356 | Model Views context menus shall offer Add view, Add search view, Add slideshow, Rename, Delete, Properties, Refresh, Open, Find in Browser and export and import of views as XML. [unverified for export] | Use each. | P3 |
| FR-PUB-357 | The system shall provide Diagram Slideshows: an ordered list of diagram links played full screen, advanced manually (arrow keys, mouse click) or automatically at a set interval in seconds, with optional looping. | Create a slideshow of three diagrams at 5 s; it advances automatically. | P3 |
| FR-PUB-358 | Slideshow diagrams shall be reordered by drag and drop, and a running show shall stop with Esc. | Press Esc; the show ends. | P3 |
| FR-PUB-359 | The system shall provide Working Sets that save a named set of open diagrams and windows and reopen them as a group. | Save a working set, close all, open the set; the same views reopen. | P3 |
| FR-PUB-360 | The system shall provide a Revisit list of recently visited items in the Focus window. | Visit five items; all are listed. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 34. Summary, Inspector, Element Browser and output windows

These docked windows give compact views of the selection, and the System Output window collects messages from tools and scripts.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-361 | The system shall provide a Summary window showing a read-only summary of the selected element, connector, diagram or Package (type, name, stereotype, notes, key properties, features and relationships). | Select an element; its summary appears. | P3 |
| FR-PUB-362 | The system shall provide an Inspector window with Details (features, relationships, Tagged Values, constraints, requirements, files, maintenance and tests as an expandable tree), Status and Trace tabs. | Expand Details; all groups show the element's items. | P3 |
| FR-PUB-363 | The system shall provide an Element Browser listing all features and related items of the selected element and navigating to them. [unverified as a separate window in 17.2] | Select an element; its features are listed. | P3 |
| FR-PUB-364 | The system shall provide a System Output window with tabs for System messages, Script output, Build, Debug, Model Validation and add-in created tabs; items are copyable, clearable and navigable by double-click when they reference model items or file lines. | Run model validation; double-click an error selects the element. | P3 |
| FR-PUB-365 | The system shall provide a Document window that shows the Linked Document or notes of the selected element in a docked editor following the selection. [unverified name] | Select elements; the window follows. | P3 |
| FR-PUB-366 | The system shall provide Portals (Recent Places, Workspaces, Perspectives, Windows, Extend, Execute, Guidebook and Learning) as a navigation concept; their layout is owned by the user interface chapter. | Each portal lists its items. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 35. Roadmap overlays, legends and heat maps

Diagrams can carry Roadmap overlays (time segments behind elements) and Legends that colour elements by property, producing heat-map views of a model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-367 | The system shall provide a Roadmap diagram overlay with configurable segments (name, duration, colour), a start date, units (days, weeks, months, years) and a date ruler shown on the diagram. [unverified option list] | Add a roadmap with four quarterly segments; segments draw behind elements. | P3 |
| FR-PUB-368 | Elements placed over a Roadmap overlay shall expose their start and end dates as derived from their horizontal position, and moving them shall update bound date properties. [unverified] | Drag an element to the third quarter; its start date changes. | P3 |
| FR-PUB-369 | The system shall provide diagram Legend elements whose entries map a property value (Status, Stereotype, a Tagged Value and similar) to fill, line and text colours, automatically applied to the diagram's elements. | Legend Status=Approved maps to green; approved elements turn green. | P3 |
| FR-PUB-370 | Legends shall support value ranges for numeric properties to produce heat-map colouring and an option to apply to connectors. [unverified] | Map numeric tag ranges to a gradient. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/publish/charts.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 36. Impact analysis and Insert Related Elements

Impact analysis follows relationships from an element to find what a change would affect; Insert Related Elements adds connected elements to a diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-371 | The system shall provide Insert Related Elements for selected diagram elements with options for depth (levels), connector types, direction (incoming, outgoing, both), element types, limiting to elements in given Packages, and layout of inserted elements. | Insert related to depth 2 with Dependency only; only dependency-reached elements are added. | P3 |
| FR-PUB-372 | The system shall list, for impact analysis, all elements transitively reachable from a starting element through selected relationship types, with results exportable to CSV and reusable as a Model View. [unverified as a single command] | Run on a requirement; the realizing components and their tests are listed. | P3 |
| FR-PUB-373 | The Traceability window shall support impact analysis by expanding trace trees and by Place element(s) in diagram to build impact diagrams. | Place related elements into a new diagram. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 37. Decision tables hook

Decision Tables are DMN constructs specified in chapter 10; this chapter requires only their search and publishing hooks.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-PUB-374 | Decision Tables shall be found by the "Find Decision Tables" and "Recently Modified Decision Tables" searches and opened from the results in the decision table editor. | Double-click a result; the editor opens. | P4 |
| FR-PUB-375 | Decision Tables shall be rendered as tables in document and HTML reports when the owning element is reported. | Generate a report for a Decision; its table appears. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf
