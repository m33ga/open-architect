# 7. Element, feature and connector properties; profiles, MDG Technologies and model extension

Area code: `ELM`

Baseline: Sparx Systems Enterprise Architect User Guide, version 17.2 (User Guide Series PDF editions dated 28 May 2026: "Modeling Fundamentals", "MDG Technologies", "The Application Desktop", "UML Models" and "The Model Builder"). The HTML edition of the guide at https://sparxsystems.com/enterprise_architect_user_guide/ could not be read by automated tools during authoring (it is served behind a browser challenge), so the PDF editions of the same guide, published by Sparx at https://sparxsystems.com/resources/user-guides/17.2/, were used. The 18.x PDF paths returned "not found" at the time of writing, so 17.2 is taken as the current release. [unverified that no newer HTML-only release exists]

Scope of this chapter: every property page, window and dialog through which a user reads or edits the properties of an Element, a feature (attribute, operation, reception, part, interaction point) or a Connector; the extension mechanisms of the tool (Stereotypes, UML Profiles, Tagged Value Types, Shape Scripts, diagram and Toolbox profiles, Quick Linker definitions, metamodel views and constraints, MDG Technologies); Model Patterns; Linked Documents; model validation configuration; Glossary use on elements; auto naming; element templates; and translation of notes.

Out of scope (owned by other chapters): the catalogue of element and connector types per modeling language, diagram appearance values and diagram editing mechanics, code engineering, document and HTML reporting, project management processes, testing processes, security administration, version control.

Conventions used in this chapter:

- "Properties dialog" means the modal element, feature or connector property sheet. "Properties window" means the docked, non-modal window that follows the current selection. Open Architect may lay out both differently (shell freedom), but every field listed must be reachable from both where this chapter says so.
- Keyboard shortcuts are stated as the default binding. Users must be able to rebind them (see the user interface chapter).
- "Persisted" means stored in the Open Architect repository so that it round-trips through the EA repository file and XMI formats defined in the interchange chapter.

---

## 7.1 Properties window (docked)

The docked Properties window shows and edits the properties of whatever object is selected in the Browser, a diagram, the Features window or any list view: diagrams, elements, connectors, attributes, operations, receptions, responsibilities, maintenance, project and test items. It replaces opening and closing modal dialogs when stepping through many objects.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-001 | The application shall provide a dockable Properties window that, whenever the current selection changes in the Browser, a diagram, the Features window or a list view, immediately shows the properties of the newly selected object without requiring a confirmation. | Dock the window, click an element, then an attribute, then a connector, then a diagram background; the window content switches to each object in turn within 200 ms. | P1 |
| FR-ELM-002 | The Properties window shall be opened by the default shortcuts Ctrl+2 and Ctrl+Enter. | Press each shortcut with an element selected; the window opens focused on that element. | P1 |
| FR-ELM-003 | The Properties window shall present its content on tabs that depend on the selected object type; at minimum: Element, Tags and Translation for elements; Connector, Source, Target, Constraints and Tags for connectors; Attribute, Constraints and Tags for attributes; Operation, Parameters and Tags for operations; Diagram and Compartments for diagrams. | Select one object of each kind and check the listed tabs exist. | P1 |
| FR-ELM-004 | The Properties window shall show type-specific additional tabs: Property and Redefined/Subsetted for Ports and Parts; Run States for Objects; Behavior, Parameters and Partitions for Activities; Action, Trigger, Behavior, Arguments and Call for Action and Invocation elements according to their kind; Pin for Action Pins; Checklist for Checklist Artifacts; Boundary for System Boundaries. | Select one element of each listed type and verify its extra tabs. | P2 |
| FR-ELM-005 | On the Element tab, properties shall be organized in collapsible groups General, Technology (one group per applied Stereotype with its Tagged Values), Base Element Type and Project, and a "Show Groups" toggle shall switch between grouped display and one continuous list. | Apply a profile Stereotype with tags to a Class; its tags appear in a group named after the Stereotype; toggle Show Groups off and all fields appear in one list. | P1 |
| FR-ELM-006 | Each editable field in the Properties window shall offer the editor appropriate to its value: free text, a drop-down list, a browse button that opens a selection dialog, or a True/False toggle that also accepts typing "T" or "F". | Edit Name (text), Status (list), Classifier (browse) and Abstract (type "T") and confirm each persists. | P1 |
| FR-ELM-007 | When a field name is selected, a short description of that field shall be shown in an information area at the bottom of the window; a user preference ("Hide Properties Info Section") shall hide that area. | Click the Status field and read its description; set the preference and the area disappears. | P1 |
| FR-ELM-008 | The Properties window toolbar shall provide: Save; a menu with Find in Browser, Element Properties (opens the Properties dialog), Diagram Properties, Operations, Attributes and Receptions (open the Features window on that tab), Set Parents (opens the Set Parents and Interfaces dialog), Show Groups and Help; Switch Display (opens the Properties dialog); and Special Action (opens the type-specific special dialog or, if none exists, the Properties dialog). | Use each toolbar item with a Class selected and observe the documented result. | P1 |
| FR-ELM-009 | When the repository is connected to a web publishing server and an administrator has configured the model web address, the Element tab and the diagram tab shall show a read-only WebEA-style URL composed of the model URL, the model number and the object GUID. | Configure a model URL; the field shows `<url>/?m=<n>&o=<GUID>` style text that can be copied. [unverified exact URL format] | P5 |
| FR-ELM-010 | For an element linked to an external data item in a cloud-connected model, the Properties window shall show an External tab with the external item details. | Link an element to an external item; the External tab lists its fields. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (The Properties Window; Properties Window for Elements; Properties Window - Element)

## 7.2 Element general properties

Every element carries a common set of identification, management and classification properties, shown on the Main page of the General tab of the Properties dialog and on the Element tab of the Properties window. Some fields only apply to some element types.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-011 | The element Properties dialog shall open with the default shortcuts Alt+Enter and Shift+Enter, by double-click on an element (unless the type defines a different double-click action), and from the context menu Properties > Properties. | Use each access path on a Class. | P1 |
| FR-ELM-012 | The Properties dialog shall provide OK (save and close), Cancel (discard and close), Apply (save and stay open) and Help (topic for the current tab) buttons, and shall be resizable. | Edit a field, press Apply, then Cancel; the edit is kept. Resize the dialog. | P1 |
| FR-ELM-013 | The application shall offer, as a user preference, presenting property sheets either as tabs or as a page tree ("Property Sheets use Tree style"). | Toggle the preference and reopen the dialog in each style. | P1 |
| FR-ELM-014 | Element Name shall default, for an element created on a diagram, to `<element type><n>` where n is one more than the number of elements of that type already in the same Package (for example Class3), unless an auto-naming rule applies (section 7.21). | Create three Classes in an empty Package; they are named Class1, Class2, Class3. | P1 |
| FR-ELM-015 | The element shall have an editable Alias (alternative display name); for Object elements the same slot is presented as Role. | Set Alias on a Class and Role on an Object; both persist and appear in the Properties window. | P1 |
| FR-ELM-016 | The element shall display its Type (read-only in the field) and, through a browse button on Type, allow changing the type (section 7.19). | The Type field shows "Class"; the button opens the Select Element Type dialog. | P1 |
| FR-ELM-017 | The Stereotype field shall show all applied Stereotypes, each prefixed by its profile name (for example `SysML1.4::block`), one per line when several are applied, and a browse button shall open the Stereotype Selector (section 7.41). | Apply two Stereotypes; both are listed on separate lines with their profile prefixes. | P1 |
| FR-ELM-018 | The element shall have a Status chosen from the model's status-type reference data list; the default list shall be Approved, Implemented, Mandatory, Proposed, Validated. [unverified default list] | Open the Status drop-down on a new model and read the five values. | P1 |
| FR-ELM-019 | The element shall have Version and Phase text fields whose initial values come from the user's object defaults ("Objects" preferences, default 1.0 for both) and that accept any alphanumeric string. | Set the object default version to 2.3; create an element; its Version is 2.3. | P1 |
| FR-ELM-020 | The element shall have an Author field that defaults to the current user name and offers a drop-down of the model's Authors reference list. | Create an element; Author equals the current user; pick another author from the list. | P1 |
| FR-ELM-021 | The element shall have a Complexity drop-down with the values Easy, Medium, Difficult and, when enabled by a user preference, also Extreme and Unknown. | Enable the extended list and see five values. | P1 |
| FR-ELM-022 | Requirement, Change, Issue and Feature elements shall have Priority and Difficulty fields, each with the values Low, Medium, High. | Open a Requirement and set Priority High, Difficulty Low. | P1 |
| FR-ELM-023 | Requirement elements shall have a Type field (requirement type) chosen from the model's requirement-type reference list. | Set Type to Functional on a Requirement. | P1 |
| FR-ELM-024 | The element shall have a Keywords free-text field usable as a search filter. | Enter keywords; a model search filtered on keywords finds the element. | P1 |
| FR-ELM-025 | The element shall have a Language field that defaults to the model's default code generation language and offers every installed language plus `<none>`. | Set the default language to Java; a new Class shows Java; change to `<none>`. | P1 |
| FR-ELM-026 | Elements that can be generated to code shall have a Filename field with a browse button selecting the target file. | Set a file name; it persists. | P3 |
| FR-ELM-027 | The element shall show read-only Created and Modified date-time values, the parent Package name and the element GUID, and the GUID shall be selectable for copying. | Inspect a new element; Modified changes after an edit; copy the GUID. | P1 |
| FR-ELM-028 | The element shall have a Visibility (scope) value of Public, Private, Protected or Package. | Set each value and see it persisted. | P1 |
| FR-ELM-029 | The element shall have a Multiplicity (cardinality) value chosen from the model's Cardinality reference list or typed freely, and the value shall be displayed in the name compartment of the element on diagrams. | Set 0..* on a Class; it appears on the diagram shape. | P1 |
| FR-ELM-030 | The element shall have Abstract, Leaf (final), Is Root, Is Specification and Is Active flags. | Set each flag and see it persisted and exported. | P1 |
| FR-ELM-031 | The element shall have a Persistence value of blank, Persistent or Transient. | Set Persistent. | P1 |
| FR-ELM-032 | For an instance element (Object, Part, Port, Lifeline and similar) the Properties window shall show a Classifier field with a browse button. | Set a Class as classifier of an Object; the Object shows `name : Class`. | P1 |
| FR-ELM-033 | For an element that is an extension of another type (stereotyped base), the Properties window shall show the read-only Base Type. | A SysML Block shows Base Type Class. | P2 |
| FR-ELM-034 | A Package element shall have an "Exclude from Generated Reports" flag that excludes the Package and its content from reports generated on its parent. | Set the flag and generate a report on the parent; the Package is absent. | P3 |
| FR-ELM-035 | The General tab shall contain a Notes editor for the element (section 7.4). | Type formatted notes in the dialog; they appear in the Notes window. | P1 |
| FR-ELM-036 | The Properties dialog shall vary by element type: no Details tab for non-Class elements; Table and Stored Procedure elements use Table Details or Stored Procedure Details tabs; System Boundaries show a single Properties tab; Wireframe elements open on a Wireframe tab. | Open the dialog for a Use Case (no Details), a Table and a Boundary. | P2 |
| FR-ELM-037 | An Object element's Properties dialog shall show properties of its classifier that the instance may override. | Classify an Object; inherited attribute values appear for override. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Properties Dialog; General Settings), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window - Element)

## 7.3 Element details, advanced and custom properties

The Details tab of a Class-like element carries structural settings (cardinality, scope, concurrency, collection classes, classifier behavior) and shortcuts to its features. The Advanced tab and custom properties expose type-specific system-defined properties whose set is fixed by the element type.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-038 | The Details tab of a Class shall offer Persistence, Multiplicity, Scope, Abstract, Is Root, Is Leaf, Is Specification and Is Active controls bound to the same stored values as section 7.2. | Change Is Active on Details; the Properties window reflects it. | P1 |
| FR-ELM-039 | The Details tab shall offer Concurrency as one of Sequential, Guarded, Active or Synchronous. | Select Guarded and persist. | P1 |
| FR-ELM-040 | The Details tab shall offer a Collection Classes button that opens a dialog defining the collection classes used when generating code for Associations where this Class is source and the target multiplicity is greater than 1, overriding the language default. | Define `List<#TYPE#>`; generated code uses it. [unverified macro syntax] | P3 |
| FR-ELM-041 | The Details tab shall offer Attributes and Operations buttons that open the Features window on the corresponding tab; the buttons shall be absent when the dialog is launched from an MDG Technology special dialog. | Click Attributes; the Features window opens on Attributes. | P1 |
| FR-ELM-042 | For Class, SysML Block and Internal Block elements that own an Interaction, StateMachine or Activity, a Classifier Behavior field shall allow selecting one of those owned behaviors, and the element shall then show a classifier behavior compartment on diagrams. | Add a child StateMachine, select it as classifier behavior; the compartment appears. | P2 |
| FR-ELM-043 | The Advanced tab (and Advanced group of the Properties window) shall list the system-defined advanced properties of the element type, editable as free text, list selection or browse, without allowing properties to be added or removed. | Open Advanced on an Action and edit a listed property; no Add button exists. | P2 |
| FR-ELM-044 | Advanced properties that apply per element type (for example isSingleExecution for Activities, isLocallyReentrant for Actions, kind for Pseudostates) shall be stored as named custom properties of the element and be exported to XMI as the corresponding UML attributes. [unverified complete list per type] | Set isSingleExecution True on an Activity, export XMI and find the attribute. | P2 |
| FR-ELM-045 | Custom properties of an element shall be readable by Shape Scripts using the same `#name#` substitution and `HasProperty` queries as system properties (section 7.59). | A Shape Script printing `#isSingleExecution#` shows the value. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Details; Advanced Properties), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Display Element/Connector Properties)

## 7.4 Notes, rich text and Glossary highlighting

Notes are the primary textual description of every modeling object. They support limited rich text formatting, hyperlinks to model objects, Glossary term references and creation of new elements or Glossary entries from selected text. The Notes window follows the selection; the Quicknotes popup is a lightweight variant.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-046 | Every element, connector, diagram, attribute, operation, parameter, Tagged Value, constraint, requirement, scenario and assigned management item shall have a Notes text that is persisted with the object. | Set notes on each object kind, reopen the model, and confirm. | P1 |
| FR-ELM-047 | A dockable Notes window shall follow the current selection and edit the selected object's notes; default shortcut Ctrl+3. | Select objects in sequence; the Notes window shows each one's notes. | P1 |
| FR-ELM-048 | A Quicknotes popup shall open with Ctrl+Space, show the notes (or, for an assigned item, the Description text) of the selection without a toolbar, accept edits, and close when focus leaves it; Shift+Space shall open the History (or Results for tests) text of an assigned item. | Press Ctrl+Space on an element, edit, click away; the edit persists. | P1 |
| FR-ELM-049 | For assigned items (tests, maintenance items, project items, resource allocations) the Notes view shall show non-deletable headings for each text section (Description and History; for tests Description, Input, Acceptance Criteria and Results) mirroring the item dialog tabs. | Select a test item; four headed sections appear. | P4 |
| FR-ELM-050 | For ordinary objects the number of characters in the notes shall be shown in the status bar while editing. | Type ten characters; the count reads 10. | P1 |
| FR-ELM-051 | The notes editor toolbar shall provide bold (Ctrl+B), italic (Ctrl+I), underline (Ctrl+U), font colour, bulleted list (Ctrl+.), numbered list (Ctrl+0), superscript, subscript, insert hyperlink, and create/edit Linked Document. | Apply each format and confirm it renders and persists. | P1 |
| FR-ELM-052 | Notes formatting shall be stored in the EA-compatible inline markup subset (`<b>`, `<i>`, `<u>`, `<font color="#RRGGBB">`, `<ul>`, `<ol>`, `<li>`, `<sup>`, `<sub>`, `<a href="...">`) so that notes round-trip unchanged with EA repositories. [unverified exact tag set] | Format notes, save to an EA-format file, reopen in EA; formatting is identical. | P2 |
| FR-ELM-053 | The Insert Hyperlink action shall open a Hyperlink Details dialog that can target a web URL, a file, a model element, a diagram, a Package, a model search, a Glossary term, a Help topic or another supported hyperlink type, and the link shall be followed by Ctrl+click. | Insert an element hyperlink; Ctrl+click selects the element in the Browser. | P1 |
| FR-ELM-054 | When the notes toolbar is read-only (object locked or user lacks permission) it shall be shown disabled. | Lock an element; the toolbar greys out. | P1 |
| FR-ELM-055 | The notes context menu shall provide Create > Glossary Definition, which opens the Glossary Detail dialog with the selected text as Term, a Meaning field, a Type field and Apply, and creates a Project Glossary entry. | Select "ATM", create a definition; the term appears in the Glossary view. | P3 |
| FR-ELM-056 | The notes context menu shall provide Create > New Element from Selection, which opens the New Element dialog with the selection as Name, creates the element (optionally on the current diagram) and turns the selected text into a hyperlink to it. | Select "Customer", create a Class; the text becomes a link to the new Class. | P1 |
| FR-ELM-057 | The notes context menu shall provide Create > Element on Diagram, which shows the diagram's Toolbox shortcut menu and creates an element named from the selection at the cursor, without hyperlinking. | Use it on a diagram; a new element appears named from the text. | P1 |
| FR-ELM-058 | The notes context menu shall provide Create > Link to Existing Element, which opens the Select Classifier dialog and hyperlinks the selected text to the chosen element without renaming either. | Link "the account" to Class Account; Ctrl+click navigates to it. | P1 |
| FR-ELM-059 | Glossary terms that appear in notes text shall be recognized automatically, shown as Ctrl+click links, and display their category and meaning in a tooltip or in the status bar on hover, according to a user preference. | Define term "ATM"; type it in notes; hover shows the meaning. | P3 |
| FR-ELM-060 | Pressing Ctrl+Space inside a notes field at an insertion point shall open a Glossary term selection list; double-click inserts the term. | Insert a term via the list. | P3 |
| FR-ELM-061 | A global "Highlight Glossary Terms" toggle shall show or hide underlines on Glossary-defined terms in the Notes window, notes and description fields, discussion and chat tabs, the scenario editor, the Specification Manager and mail messages. | Toggle in one place; all listed editors change together. | P3 |
| FR-ELM-062 | The notes context menu shall offer Search for the selected text (using the code editor search functions), Undo, Cut, Copy, Paste, Delete, Select All and Print. | Use each command. | P1 |
| FR-ELM-063 | The notes context menu shall offer a Thesaurus showing meanings, synonyms and optionally antonyms of the selected word, with replacement of the word by a chosen synonym. [unverified dictionary source; Open Architect may use an open thesaurus] | Select "large", choose "big"; the text is replaced. | P4 |
| FR-ELM-064 | Notes editing shall support F5 (insert current date and time in the user's locale format), F7 (spell check), Ctrl+Z (undo), Ctrl+Y and Ctrl+Shift+Z (redo), Ctrl+C, Ctrl+V and Ctrl+X, and Ctrl+Shift with a left or right Ctrl key to switch paragraph direction. | Press F5; the date-time is inserted. Press F7; misspellings are reported. | P1 |
| FR-ELM-065 | In a Notes field of a dialog (not the Notes window), Ctrl+F shall search text with direction, F3 shall find next and Ctrl+F3 shall find previous. | Search a word in a long note. | P1 |
| FR-ELM-066 | A user preference shall set the font used by the notes editor and a default notes zoom (initially 110%). | Change the zoom to 150%; notes text enlarges. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (The Notes Window; Notes Toolbar), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Model Glossary)

## 7.5 Translation of notes and names

When translation is enabled for a model, notes, names and aliases can hold translations into one or more target languages, entered manually or produced by a pluggable machine translator guided by a translation Glossary.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-067 | Model options shall include a Translations page where an administrator enables translation, chooses the source language and one or more target languages, chooses manual and/or automatic translation, registers a translator plug-in and sets "Auto translate notes". | Enable translation with targets German and French. | P4 |
| FR-ELM-068 | When translation is enabled, the Notes window shall have a Local tab (source text) and a Translation tab with a Language selector; the translation for each language shall be stored separately with its own modified time. | Enter a German and a French translation; switching the language shows each. | P4 |
| FR-ELM-069 | The Translation tab shall show an asterisk in its caption whenever the source text was modified after the translation, or the translation was edited after automatic translation, and a Verify Translation command shall clear the flag. | Edit the source; the asterisk appears; Verify clears it. | P4 |
| FR-ELM-070 | The Translation tab menu shall offer Force Translate (translate the current object into the current language now) and Auto Translate toggle; a manually edited translation shall not be overwritten by further automatic translation until Force Translate is chosen. | Edit a machine translation; reopen; the edit is kept. | P5 |
| FR-ELM-071 | Automatic translation shall call a translator through a documented plug-in interface (with adapters for at least one online service) and shall be available only for repositories where the user has configured the plug-in. | Configure a test translator stub; Force Translate fills the tab with the stub's output. | P5 |
| FR-ELM-072 | Before machine translation, terms listed in the Translation section of the Glossary model shall be replaced by their defined translations or protected from translation, and the Local tab context menu shall offer Translate > Mark for Translation (associate the selected text with a Glossary category) and Translate > Do not Translate. | Mark "The Wood" as Do not Translate; the machine output keeps it verbatim. | P5 |
| FR-ELM-073 | The Properties window Translation tab shall allow entering translated Name and Alias for each enabled language, and diagrams shall be able to display names in a chosen language. [unverified diagram display option] | Enter a German name; switch the display language; the diagram shows it. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Text Translation), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Create a Translation Glossary Model; Translation Facilities)

## 7.6 Responsibilities window and internal requirements

The Responsibility window lists the rules that apply to an element: internal and external requirements, internal constraints, scenarios and associated files, each on its own tab, and links to the detailed property pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-074 | The application shall provide a dockable Responsibility window with tabs Requirements, Constraints, Scenarios and Files that follow the current element selection. | Select a Use Case; its responsibilities are listed on four tabs. | P1 |
| FR-ELM-075 | On the Requirements tab, typing over the "Add Requirement" row shall create an internal requirement with Status defaulting to Proposed and Priority defaulting to Medium, both editable in place. | Add one; check the defaults. | P1 |
| FR-ELM-076 | The Requirements tab context menu shall offer Add New and Modify Selected (open the Requirements page of the Properties dialog), Move External (prompt for a Package and convert the internal requirement into a Requirement element linked to the owner by a Realization) and Delete (with confirmation). | Move an internal requirement external; a Requirement element and a Realization appear. | P1 |
| FR-ELM-077 | The Requirements page of the Properties dialog (Shift+Alt+R) shall edit each internal requirement's name, Status, Difficulty, Priority, Stability, Type (for example Functional or Non-functional), formatted Notes and read-only Last Updated date, with New, Save and Delete buttons. | Create a requirement with all fields set; reopen and verify. | P1 |
| FR-ELM-078 | The Requirements list shall also show external Requirement elements connected by Realization from the element, marked "Yes" in an External column, with Find in Project Browser and Find in Diagrams context commands. | Draw a Realization to a Requirement; it appears as external. | P1 |
| FR-ELM-079 | Internal requirements, constraints and inherited requirements shall be displayable in element compartments on diagrams through compartment visibility. | Enable the requirements compartment; the requirement names show. | P1 |
| FR-ELM-080 | A requirement or constraint shall be movable from one element to another by dragging it from the Responsibility window (or Inspector details) onto a target element on a diagram. | Drag a requirement to another Class; it now belongs to that Class. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Responsibilities; Requirements; External Requirements)

## 7.7 Element constraints

Constraints state the rules under which an element exists and operates: pre-conditions, post-conditions, invariants, process rules and OCL expressions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-081 | The Constraints tab of the Responsibility window shall create a constraint by typing over "Add Constraint", with Type defaulting to Invariant and Status defaulting to Approved. | Add a constraint and check defaults. | P1 |
| FR-ELM-082 | The Constraints page of the Properties dialog (Shift+Alt+C) shall edit name or expression, Type (Pre-condition, Post-condition, Invariant, Process, OCL, plus any user-defined constraint types from reference data), Status, formatted Notes, with New, Save, Delete and move-up/move-down ordering. | Create three constraints and reorder them; the order persists. | P1 |
| FR-ELM-083 | Constraints of the element and inherited constraints shall be displayable in a constraints compartment on diagrams. | Enable the compartment. | P1 |
| FR-ELM-084 | A constraint of type OCL shall be syntax-checked when model validation runs with OCL conformance enabled (section 7.77). | Enter malformed OCL; validation reports an OCL syntax message. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Constraints; OCL Conformance)

## 7.8 Structured scenarios: editing

Scenarios describe step-by-step behaviour of an element (typically a Use Case) as a basic path with alternate and exception paths that branch from and rejoin its steps. They are edited at three levels: the Responsibility window list, the Scenarios page of the Properties dialog, and the Scenarios View structured editor.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-085 | Each element shall own an ordered list of scenarios, each with a name, a type (Basic Path, Alternate, Exception), formatted notes and an optional structured specification. | Create one scenario of each type. | P4 |
| FR-ELM-086 | On the Scenarios tab of the Responsibility window, the first scenario created shall default to Basic Path and later ones to Alternate; the tab shall show name, type, notes (full text on hover) and an Edit button that opens the Scenarios View. | Create two scenarios and check the types. | P4 |
| FR-ELM-087 | The Scenarios page of the Properties dialog shall allow choosing the type, renaming, editing notes, reordering with up/down controls, and deleting scenarios, and shall warn before changing a Basic Path into another type because its structured steps will be lost. | Change a Basic Path to Alternate; a warning appears. | P4 |
| FR-ELM-088 | A model search "Find Scenarios" shall list all elements that own scenarios. | Run it; only elements with scenarios appear. | P4 |
| FR-ELM-089 | The Scenarios View shall edit a scenario as a table of steps with columns Step number, Action, Uses, Results and State, with a responsible entity icon per step (User or System). | Enter three steps with values in each column. | P4 |
| FR-ELM-090 | New steps shall alternate between User and System by default, and a step whose Action text contains "User" or "Actor" (for User) or "System" (for System) within its first 15 characters shall take that entity; double-click on the icon or Set Step As 'User'/'System' shall change it. | Type "System validates" as step 1; it gets the System icon. | P4 |
| FR-ELM-091 | The Scenarios View toolbar shall provide Save, Add Alternate Path (from the selected basic-path step), Add Exception Path, Manage Uses Context List, Move Step Up, Move Step Down, Generate Diagram, Generate Test, Delete Step and Help; alternate and exception paths shall only be addable from basic-path steps. | Add an alternate from step 2; it appears in Entry Points as 2a. | P4 |
| FR-ELM-092 | An Entry Points tab shall list the basic path as step 0 and each alternate or exception path with the step it branches from and a Join column selecting the basic-path step at which it rejoins or End; one branch shall join at most one step, and duplicate branches shall follow join changes. | Set the join of 2a to step 4. | P4 |
| FR-ELM-093 | The step context menu shall provide: Create Structure From Clipboard Text (New Line Delimited or Sentence Delimited, replacing existing steps), Create Structure From Generated Activity Diagram, Add Alternate Path, Add Exception Path, Insert Step (above, below, at end; Shift+Insert, Insert, Ctrl+N), Set Step As User/System, Link Step to Use Case (Extend, Include, Invoke), Merge With Step, Move Step, Delete Step and Highlight Glossary Terms. | Paste three sentences with Sentence Delimited; three steps result. | P4 |
| FR-ELM-094 | Link Step to Use Case shall create an «include», «extend» or «invokes» stereotyped connector to the chosen Use Case; for include and extend the Action text is replaced by the link, and for invoke the text `(Invokes: <Use Case Name>)` is appended. | Include a Use Case; a connector is created and the step text becomes the link. | P4 |
| FR-ELM-095 | The selected-text context menu shall provide Create (Glossary definition or new element from the text), Link Step to Use Case, Link to existing Element (Uses and Results only; creates a Realization or Dependency to the chosen element), Insert context reference, Insert glossary definition, Manage Uses Context List, Split Step (new step from highlighted text), Search, Undo, Cut, Copy, Paste, Delete and Select All. | Split a step at highlighted text into two steps. | P4 |
| FR-ELM-096 | A Context References tab shall list elements connected to the owner by any connector plus manually added cross references with comments; names of these elements in step text shall be highlighted and underlined, and a Ctrl+double-click shall open their properties. | Connect a Class; its name in a step becomes highlighted. | P4 |
| FR-ELM-097 | The Manage Uses Context List dialog shall maintain, per step, an ordered list of context references for the Uses column, and a model-wide switch shall enable or disable the Uses Context List feature, hiding but not deleting list items when disabled. | Disable the feature; references disappear from Uses; re-enable restores them. | P4 |
| FR-ELM-098 | Hovering a referenced element in the Uses column shall show a floating toolbar with Properties, Find in Diagram and Find in Browser. | Hover and use each button. | P4 |
| FR-ELM-099 | A Constraints tab in the Scenarios View shall list the owner's constraints and redirect add/edit to the constraints page of the Properties dialog. | Add a constraint from the tab. | P4 |
| FR-ELM-100 | Alt+Q shall switch focus between the Entry Points tab and the step list. | Press Alt+Q. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Scenarios; Scenarios View and its toolbar and context menus; Import a Scenario File; Set Up Scenario Specification; Scenarios View - Context References; Scenarios View - Constraints)

## 7.9 Generating diagrams and tests from scenarios

A structured scenario can be turned into behavioural diagrams or test structures, and an Activity diagram previously generated from a scenario can be turned back into a scenario.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-101 | Generate Diagram > Activity shall create a child Activity under the owner containing an Activity diagram where each step is a CallBehaviorAction, decisions and merges model alternate and exception branches, and Uses, Results and State values become memo Tagged Values of the actions. [unverified decision/merge layout] | Generate from a 4-step scenario with one alternate; check actions and tags. | P4 |
| FR-ELM-102 | Generate Diagram shall also offer Activity with ActivityParameters (Uses and Results as Action Pins, ActivityParameters added to the Browser only, State as tag, parent is the owner), Activity with Action (steps as Actions, columns as tags) and Activity with ActionPin (steps as Actions, Uses and Results as Input and Output Pins in the Browser only, State as tag). | Generate each variant and inspect the result. | P4 |
| FR-ELM-103 | Generate Diagram > RuleFlow shall create a child Rule Flow Activity in which steps are RuleTasks with column values as Tagged Values. | Generate and inspect. | P4 |
| FR-ELM-104 | Generate Diagram > StateMachine shall create a child StateMachine in which State column values become States, steps become Transitions between them, and Uses and Results become Tagged Values of the Transitions. | Generate and inspect. | P4 |
| FR-ELM-105 | Generate Diagram > Sequence shall create a child Interaction with one Sequence diagram per path, mapping each Context Reference named in a step to a Lifeline, the first named reference to the message source and further references to targets, prefixing message names with the step number unless sequence numbering is shown, and storing column values as message Tagged Values. | Generate for a scenario mentioning two context references. | P4 |
| FR-ELM-106 | Generate Diagram > Robustness shall create a child Collaboration with a Robustness diagram where UI references become Boundaries (with a hidden Dependency to the UI element), Actors and Classes are dropped as links (Classes stereotyped as entities), System steps become Controllers (alternate/exception Controllers drawn with a red border) and User steps name the Associations between Controllers. [unverified exact stereotypes] | Generate and inspect. | P4 |
| FR-ELM-107 | When the target diagram already exists, generation shall offer Overwrite or Synchronize (not available for Sequence and Robustness), and Synchronize shall offer Preserve Diagram Layout. | Regenerate after adding a step with Synchronize; the new action appears. | P4 |
| FR-ELM-108 | Create Structure From Generated Activity Diagram shall let the user pick an Activity that was generated from a scenario, validate it (results in a Scenario Generation output tab) and regenerate the steps, replacing existing steps after confirmation; enhanced Activity variants shall be rejected. | Regenerate a scenario into another Use Case. | P4 |
| FR-ELM-109 | Generate Test shall offer Test Suite - Horizontal Layout, Test Suite - Vertical Layout, Internal Test Case and External Test Case: the suites create a container Test Case, one Test Case per path and one Test element per step (names truncated to 25 characters) on a matrix or single-column diagram; Internal adds scenario tests per path and per step with a Results value to the owner and a diagram with a Note; External creates a Test Case linked by Trace with those tests. | Generate each variant and count created elements and tests. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Generate Diagrams; Generate Activity, RuleFlow, StateMachine, Sequence, Robustness Diagram; Generate Scenario From Activity Diagram; Generate Test Cases)

## 7.10 Associated files

An element can reference any number of external files or web addresses that can be opened from the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-110 | The Files page of the Properties dialog (Shift+Alt+F) shall maintain a list of file links per element, each with Path/URL (browse button), Type (Local File or Web Address), read-only Size and Last Write for local files, and Notes, with New, Save, Launch and Delete. | Add a local file and a URL; Launch opens each in the system default handler. | P1 |
| FR-ELM-111 | The Files tab of the Responsibility window shall list the files with Add New, Modify Selected, Launch File and Delete. | Launch a file from the window. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Associated Files)

## 7.11 Links, relationships and traceability hooks

The Links page of the Properties dialog and the Relationships window list every connector the element participates in and give access to related elements. Full traceability tooling belongs to the traceability chapter; this section covers the element-level hooks.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-112 | The Links page (Shift+Alt+L) shall list every connector the element is source or target of, with related element name, related element stereotype and type, connector type and connector stereotype. | Connect a Class three ways; three rows appear. | P1 |
| FR-ELM-113 | The Links page context menu shall offer Relationship Properties, Locate Related Element, Delete Relationship (with confirmation, from the model and all diagrams) and, when opened from a diagram, Hide Relation and Show Relation on that diagram. | Hide a relation; it disappears from the diagram only. | P1 |
| FR-ELM-114 | A dockable Relationships window shall list the relationships of the selected element and allow locating related elements and hiding or showing connectors on the current diagram. [details in traceability chapter] | Select an element; its connectors are listed. | P1 |
| FR-ELM-115 | Every element shall expose a "Traceability" command that opens the Traceability window rooted at that element, and a Find submenu with Find in Browser, Find in all Diagrams and Set Up Cross References (custom references to other elements with a comment). | Add a cross reference; it is listed under the element's custom references. | P3 |
| FR-ELM-116 | Stereotyped connectors whose profile defines `_MeaningForwards` and `_MeaningBackwards` shall show those phrases instead of the connector type in traceability views and relationship lists. | Define a Flow stereotype with "Flows to"/"Flows from"; the Traceability window shows the phrases. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Links; Set Up Cross References), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (The Relationships Window), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Special Attributes)

## 7.12 Tagged Values: window and management

Tagged Values are user-defined name-value properties on elements, attributes, operations, parameters, connectors and connector ends. Profiles predefine them; users can add them ad hoc. Values may be inherited from parents, classifiers, realized interfaces and applied Stereotypes, and can be overridden locally.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-117 | Elements, object instances, Ports, Parts, attributes, operations, operation parameters, connectors and each connector end (source role, target role) shall each own an ordered list of Tagged Values, each with a name, a value, notes and, for typed tags, a type reference. | Add tags to each owner kind and reload. | P1 |
| FR-ELM-118 | A Tags tab in the Properties window and a Tags tab in the Properties dialog shall list Tagged Values grouped by owner (for operations, the operation then each parameter; for connectors, the connector then Source then Target). | Add tags to an operation and its parameter; both groups show. | P1 |
| FR-ELM-119 | Tagged Values contributed by an applied Stereotype shall be shown in a group named after the Stereotype (Properties window main page and a separate profile-named tab in the dialog), not among the free tags. | Apply a profile Stereotype; its tags appear in its own group. | P2 |
| FR-ELM-120 | The Tags toolbar shall provide: Show in Compartments; Sort Alphabetically; New Tagged Value (Ctrl+N); Edit Tagged Value Notes (Ctrl+E); Delete; Default Tagged Value Types (opens Tagged Value Types reference data); Options (show fully qualified tag names, show duplicate tags); Help. | Use each button. | P1 |
| FR-ELM-121 | The New Tagged Value dialog shall have a Tag field (free text or drop-down of known tag types, filtered by the active Perspective) and a Value field; the Value field shall be disabled for tag types whose value can only be edited in the Tags list. | Choose a Spin type tag; Value is disabled and the tag is edited in the list afterwards. | P1 |
| FR-ELM-122 | A "Add Tagged Value" command shall add one named tag with one value to all currently selected diagram elements in a single operation. | Select three elements and add tag Owner=Joe; all three have it. | P1 |
| FR-ELM-123 | Tag notes shall be shown in the info area at the bottom of the Properties window when the tag is selected. | Select a tag with notes. | P1 |
| FR-ELM-124 | The Tags list shall show inherited Tagged Values from parent Classes, realized Interfaces, applied Stereotypes and, for instances, the classifier and its hierarchy, in "from <owner>" groups; editing an inherited value shall copy the tag into the element with the new value, leaving the source unchanged; deleting the local override shall re-expose the inherited value. | Override a parent's tag in a child, then delete the override. | P2 |
| FR-ELM-125 | Duplicate tag display shall default to hidden and be switchable per Tags list option or by the "Show Duplicate Tags" object preference. | Add two tags with the same name; enable duplicates and both show. | P1 |
| FR-ELM-126 | For a RefGUID tag, the context menu shall offer Find in Project Browser to locate the referenced object. | Use it on a RefGUID tag. | P2 |
| FR-ELM-127 | The Tags list editor for each tag shall match its type: open text, structured (expandable component tags whose composite value updates on commit), drop-down, spin, checklist (dialog of checkboxes yielding Complete or Incomplete), or further-detail button opening a dialog (memo, classifier, file, colour and similar). | Create one tag of each type and edit it in the list. | P2 |
| FR-ELM-128 | Tagged Values shall be displayable in a tags compartment on elements and, when the parent element shows features, beneath attributes and operations. | Enable the tags compartment. | P1 |
| FR-ELM-129 | Tags with type Memo shall store unbounded text separately from the 255-character value field and show `<memo>` in the value column. [unverified display token] | Enter 10 000 characters into a memo tag and reload. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Tagged Values; Quick Start; Assign; Assign Notes; Modify Tagged Values; Show Duplicate Tags; Advanced Tag Management), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Connector Tagged Values)

## 7.13 Tagged Value Types: predefined structured types

A Tagged Value Type defines the editor and constraints for tags of a given name. Types are defined either globally in reference data (Settings > Reference Data > UML Types > Tagged Value Types) or locally in a profile through a Data Type element whose notes contain the definition. The definition is a case-sensitive semicolon-separated list of `Key=Value;` pairs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-130 | The application shall maintain a model-level list of Tagged Value Types, each with Tag Name, Description and Detail (definition text), with Save, New and Delete, exportable and importable as reference data (exported as Property Types). | Define a type, export reference data, import into another model. | P2 |
| FR-ELM-131 | The definition parser shall accept `Key=Value;` pairs separated by semicolons or line breaks, treat keys and type names case-sensitively, and ignore unknown keys with a warning. [unverified handling of unknown keys] | Parse a definition with mixed line breaks. | P2 |
| FR-ELM-132 | `Type=AddinBroadcast;Values=<AddinName>;` shall delegate editing of the tag to the named add-in, which shows its own dialog for value and notes. | Register a test add-in; editing the tag calls it. | P4 |
| FR-ELM-133 | `Type=Boolean;Default=<True or False>;` shall present a True/False choice with the given default. | Create the tag; it defaults correctly. | P2 |
| FR-ELM-134 | `Type=CheckList;Values=<item1>,<item2>,...;` shall present a checklist dialog; the tag value shall read Incomplete until every item is checked and Complete afterwards; reports shall list each item with True or False. | Check all items; value becomes Complete. | P2 |
| FR-ELM-135 | `Type=Classifier;Values=<types>;Stereotypes=<stereotypes>;` shall be accepted as a deprecated alias of RefGUID behaviour. | Use a Classifier tag; it behaves like RefGUID. | P2 |
| FR-ELM-136 | `Type=Color;Default=<val>;` shall present a colour chooser and store the colour as its hexadecimal RGB value (for example 0000FF for blue). | Pick blue; value 0000FF is stored. [unverified byte order] | P2 |
| FR-ELM-137 | `Type=Const;Default=<val>;` shall present a read-only constant value. | Value cannot be edited. | P2 |
| FR-ELM-138 | `Type=Custom;Mask=<mask>;Template=<text>;` shall present a masked input (section 7.14). | See FR-ELM-153. | P2 |
| FR-ELM-139 | `Type=Date;` shall present a calendar date picker; `Type=DateTime;` shall be accepted as a deprecated alias; `Type=Timestamp;` shall present date and time; `Type=Time;` shall present a time input. | Edit one tag of each. | P2 |
| FR-ELM-140 | `Type=DiagramRef;` shall present a selector of a diagram in the model and store the diagram's GUID. | Select a diagram. | P2 |
| FR-ELM-141 | `Type=Directory;Default=<path>;` shall present a folder browser; `Type=File;Default=<path>;` shall present a file browser and allow launching the file in its default application. | Pick a file and launch it. | P2 |
| FR-ELM-142 | `Type=Enum;Values=<v1>,<v2>,...;Default=<v>;` shall present a drop-down list with the given default. | Create the tag; drop-down shows the values. | P2 |
| FR-ELM-143 | `Type=Float;`, `Type=Decimal;` and `Type=Double;` (each with optional `Default=`) shall accept only real numbers; `Type=Integer;Default=<n>;` shall accept only integers. | Typing "abc" is rejected. | P2 |
| FR-ELM-144 | `Type=ImageRef;` shall link to an image stored in the model Image Manager. | Select an image. | P2 |
| FR-ELM-145 | `Type=Memo;` shall present a multi-line text dialog. | Enter multi-line text. | P2 |
| FR-ELM-146 | `Type=ProgressBar;` with optional `Compartment=<name>;`, `Text=<text with #VALUE#>;`, `MinVal=<int>;` and `MaxVal=<int>;` shall draw a progress bar in the named compartment of the element on diagrams when tag compartments are enabled, with defaults 0 and 100, MaxVal defaulting to MinVal+100 when only MinVal is set, MinVal defaulting to 0 when only MaxVal is set, and MinVal required to be lower than MaxVal; several tags may share a compartment. | Set Progress=65 with `Text=#VALUE#%;`; the bar is 65% full labelled "65%". | P2 |
| FR-ELM-147 | `Type=RefGUID;` with `Values=<types>;` and/or `Stereotypes=<stereotypes>;`, or with `Metatype=Classifier;` or `Metatype=Property;`, shall present a selection dialog filtered to the allowed element types (including attributes and operations), stereotypes, all classifier types or all Ports, Parts and attributes respectively, store the GUID, and display the referenced object's name in lists, compartments and Shape Script output. | Restrict to Stereotype Node; only «Node» elements are offered. | P2 |
| FR-ELM-148 | `Type=RefGUIDList;` with the same keys shall store an ordered list of GUIDs selected through a multi-selection dialog. | Select three elements. | P2 |
| FR-ELM-149 | `Type=Spin;LowerBound=<x>;UpperBound=<y>;Default=<v>;` shall present a spin control limited to the range. | Spin beyond UpperBound is blocked. | P2 |
| FR-ELM-150 | `Type=String;Default=<v>;` shall accept up to 255 characters. | The 256th character is rejected. | P2 |
| FR-ELM-151 | `Type=URL;Default=<v>;` shall accept a web address beginning with `http://`, `https://` or `www.` and offer to open it. | Enter a URL and open it. | P2 |
| FR-ELM-152 | The filters `AppliesTo=<t1>,<t2>;` (element types, connector types, Attribute, Operation, OperationParameter) and `BaseStereotype=<s1>,<s2>;` shall restrict where the tag type is offered; a BaseStereotype naming a non-existent Stereotype shall hide the tag from the add-tag drop-down while keeping it defined. | Set `BaseStereotype=NotAvailable;`; the tag is not offered for manual addition. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Tagged Value Types; Create Tagged Value Type from Predefined Types; Predefined Structured Types)

## 7.14 Masked and reference-data Tagged Value Types

Masked types format user input against a character mask and a template. Reference-data types return drop-down lists populated from model reference tables.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-153 | A masked type `Type=Custom;Mask=<mask>;Template=<text>;` shall present an input where each mask character constrains one position: D digit; d digit or space; C plus, minus or space; c letter or space; A letter or space [unverified distinction between c and A]; a any alphanumeric; `.` or space any alphanumeric or space; positions not editable by the user are filled from the Template text. | Define a phone mask and type into it; only allowed characters are accepted. | P2 |
| FR-ELM-154 | Reference-data types shall be defined as `Type=Enum;List=<table>;` where table is one of Authors, Cardinality, Clients, ComplexityTypes, ConstraintTypes, EffortTypes, MaintenanceTypes, ObjectTypes, Phases, ProblemTypes, RoleTypes, RequirementTypes, Resources, RiskTypes, RTFTemplates, ScenarioTypes, TestTypes, and shall offer the current entries of that table. | Define a tag with List=Authors; the drop-down lists model authors. | P2 |
| FR-ELM-155 | Changes to reference data shall be reflected in reference-data tag lists after the model is reloaded. | Add an author, reload; the tag offers it. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create Custom Masked Tagged Value Type; Create Reference Data Tagged Values; Predefined Reference Data Types)

## 7.15 Attached management items, discussions and learning hooks

Elements carry lists of management items (changes, defects, issues, tasks, events, features, tests, resource allocations, risks, metrics, efforts). Their processes are defined in the management and testing chapters; this chapter requires only that element property views list them. Discussions, reviews and Learning Center content are referenced from the element.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-156 | For each element, the property views shall list the attached maintenance items (Change, Defect, Issue, Task, Event, Feature), project items (Resource allocation, Risk, Metric, Effort) and test items (Unit, Integration, System, Acceptance, Scenario, Inspection), with name, type and status, and open the owning management window on double-click. [unverified exact host tab] | Attach one item of each kind; all are listed. | P4 |
| FR-ELM-157 | Diagrams shall be able to show element compartments for Maintenance, Testing, Resources, Project, Discussions and Reviews items. | Enable each compartment on a diagram. | P4 |
| FR-ELM-158 | Each element shall expose a Collaborate menu giving access to its Discussions, Reviews, Comments, Chats and Model Mail (process defined in the collaboration chapter), and diagrams with Support Collaboration set shall flag elements with unread monitored discussions. | Post a discussion on an element; the diagram shows the indicator. | P4 |
| FR-ELM-159 | Every property page shall provide context-sensitive help, and an element's type information command shall open help or Learning Center content for that element type (content defined in the user assistance chapter). | Invoke Type Information on a Class. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Element Context Menu Operations; Insert Maintenance Feature; Insert Project Features; Insert Testing Features), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window - Diagram, Support Collaboration)

## 7.16 Element locking, bookmarks and diagram behaviour flags

Elements can be locked against editing, marked with bookmarks, and given per-diagram behaviour flags (selectable, dockable, printable).

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-160 | In a model without user security, a Lock Element toggle shall make an element read-only (properties, notes, features, Linked Document) until toggled off. | Lock a Class; attempts to rename are refused; unlock restores editing. | P1 |
| FR-ELM-161 | In a model with user security, element locks shall follow the security model (user and group locks; details in the security chapter), and diagrams with Element Lock Status set shall draw a lock indicator at the top-left of locked elements: red when fully locked or locked by another user, blue when locked by the current user or the user's group. | Lock as user A; user B sees a red indicator. | P5 |
| FR-ELM-162 | A Set Bookmark Value dialog shall enable a bookmark on an element with a numeric or text value displayed in a red circle or ellipse (depending on length) above the element; diagram commands Hide All Bookmark Values and Show All Bookmark Values shall toggle all bookmarks. | Bookmark "A12"; the ellipse shows above the element. | P1 |
| FR-ELM-163 | A diagram option Standard Bookmarks shall show or hide standard bookmarks on all elements of that diagram, and Shape Scripts shall expose `bookmark` and `bookmarkvalue` properties. | Toggle the option. | P1 |
| FR-ELM-164 | Per element occurrence on a diagram, the Selectable flag shall prevent moving and all context commands except re-enabling selection while not affecting double-click; the Dockable flag shall snap edges of two dockable elements together (default on for Activity Partitions); the Printable flag (default on) shall exclude the element and its connectors from reports, printing, PDF and image export when cleared. | Clear Printable; the element is absent from an exported image. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Element Context Menu Operations; Selectable, Dockable and Printable Options), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window - Diagram)

## 7.17 Template parameters and bindings

Parameterized classifiers declare template parameters; bound classifiers and Template Binding connectors substitute actual arguments.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-165 | A Templates dialog (Design > Element > Template Parameters) shall list template parameters of a classifier with Add, Edit and Delete; each parameter shall have Name, Type (for example class, int or a classifier), Default value and Notes, plus constraint information where applicable. [unverified exact parameter field list] | Add parameters T:class and N:int=10. | P2 |
| FR-ELM-166 | The same dialog shall list binding expressions with Add (choosing the relationship type to generate from a menu), Edit and Delete. | Add a binding; a Template Binding connector is created. | P2 |
| FR-ELM-167 | Template Binding, Generalization, Realization and Association connectors shall have a Binding tab that defines parameter substitutions (formal parameter, actual argument) for the connector. | Bind T to Customer on a Template Binding. | P2 |
| FR-ELM-168 | A parameterized classifier shall be drawn with a dashed template-parameter box at its top-right corner listing its parameters. | Add parameters; the box appears. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Template Classes), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Binding)

## 7.18 Parents, interfaces, overrides and implementations

The Set Parents and Interfaces dialog creates Generalization and Realization relationships, including to classifiers not yet in the model. The Overrides and Implementations dialog copies inherited operations into a specializing classifier.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-169 | A Set Parents and Interfaces dialog (Ctrl+I; context Advanced > Parent) shall let the user choose the relationship type (Generalizes or Implements), type a classifier name or Choose one from the model (creating the relationship immediately), Add a typed name, list existing relationships in Type Details and Delete selected ones. | Add a parent by name and by Choose; delete one. | P1 |
| FR-ELM-170 | An "Accept classifier even if not in model" option shall allow a parent or interface name that does not resolve to a model element, stored as a name-only reference; without it an Unknown Classifier error shall be shown. | Add "FutureBase" with the option set. | P2 |
| FR-ELM-171 | When a typed name matches several elements, the dialog shall list the candidates with their Packages for selection. | Create two Classes named Base in different Packages and add "Base". | P1 |
| FR-ELM-172 | When the Show Hidden Parents diagram behaviour preference is on and a parent is not on the same diagram, the parent name shall be drawn at the top-right of the child; selecting that name shall offer context commands to reopen the dialog, open the parent's properties, find it in the Browser or in diagrams. | Hide the parent from the diagram; its name appears on the child. | P1 |
| FR-ELM-173 | An Overrides and Implementations dialog shall list the operations of parent classes and realized interfaces that the element does not yet override, with a checkbox per operation and an All selector, and generate the selected operations in the element. | Realize an interface with three operations; select two; two operations are created. | P2 |
| FR-ELM-174 | The dialog shall offer Enforce Synchronization per operation; an enforced override shall have a read-only signature that follows later signature changes of the base operation, shall still be deletable, and deleting the base operation shall prompt whether to delete the overrides too. | Rename a parameter in the base; the override updates. | P2 |
| FR-ELM-175 | A Links preference "Show Override Operation dialog on new connector" shall open the dialog automatically when a Generalization or Realization is drawn. | Draw a Realization with the preference on. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Set Element Parent; Override Parent Operations)

## 7.19 Type changes, instances and local copies

Users can change an element's type, convert classifiers into instances, set run-time state, and break links to elements shown from other Packages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-176 | Change Type shall open a Select Element Type dialog listing element types and transform the element into the chosen type, preserving name, notes, Tagged Values, features the new type supports and connectors that remain legal. [unverified handling of illegal connectors] | Change a Class into a Component; name and attributes are kept. | P1 |
| FR-ELM-177 | Convert to Instance shall convert a classifier on the current diagram into an instance, a property or an invocation as appropriate for its type (SysML classifiers always become properties) and set the classifier link. | Convert a Class into an Object typed by it. | P2 |
| FR-ELM-178 | Instance Classifier (Ctrl+L) shall set or change the classifier of an Object or other instance through the Select Classifier dialog, and Classifier Properties (Ctrl+Alt+Enter) shall open the classifier's Properties dialog. | Press Ctrl+L on an Object. | P1 |
| FR-ELM-179 | For a classified instance, Features > Attributes and Features > Operations shall show the classifier's features, and Message operation lists on Sequence diagrams shall be drawn from the target's classifier, optionally including inherited operations. | Classify a Lifeline; the Message drop-down lists its operations. | P1 |
| FR-ELM-180 | When an Association is drawn from a classified Object to another instance, a Choose an Association Connector dialog shall list the Associations of the source classifier (anonymous ones as `<anonymous>`) with their target classifiers and source and target roles (role choice offered when multiplicity allows), plus `<none>`, and set the target classifier and roles accordingly. | Draw from Object of ClassA; choose ClassB association; the target becomes `: ClassB`. | P2 |
| FR-ELM-181 | Set Run State (Ctrl+Shift+R) on an Object shall list classifier attributes as inactive variables and allow activating variables or adding new ones with an Operator (blank, `=`, `!=`, `<`, `<=`, `<>`, `>`, `>=`), Value and Note, displayed in the Object's run-state compartment, with a Hide Inherited Variables option and an `_Runstate` profile switch to hide run state. | Set balance = 100; the Object shows it. | P1 |
| FR-ELM-182 | Set Object State (Ctrl+Shift+S) shall set the state of an instance from the States of its classifier's StateMachine, shown as `name : Class [State]`. | Choose state Open. | P2 |
| FR-ELM-183 | Set Property Values on a Part shall define property value variables with Variable, Operator, Value and Note. | Set a value on a Part. | P2 |
| FR-ELM-184 | Instances shall be able to receive Property slots copied from their classifier's Ports, Parts and exposed interfaces, chosen through checkboxes on the Parts/Properties tab of the Features window, shown prefixed with "/". | Select two Ports; they appear on the instance. | P2 |
| FR-ELM-185 | Convert Linked Element to Local Copy shall, for an element shown on a diagram of a different Package, create a copy in the diagram's Package and replace the diagram occurrence with the copy; the command shall be unavailable when element and diagram share a Package. | Convert; a copy appears in the diagram's Package. | P1 |
| FR-ELM-186 | Clone Element as New Version shall copy an element and its content into a chosen Package or element with a user-entered version number. | Clone with version 2.0. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Change Element Type; Make Linked Element a Local Copy; Advanced Operations on Elements; Classifiers and Instances; Add Property Slots; Classify Object Via Classifier Associations), https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Run States; Part)

## 7.20 Merging and synchronizing elements

Elements are merged or synchronized in several places: Pattern application in Merge mode, synchronization of profile tags and constraints, and scenario diagram synchronization. This section lists the element-level merge behaviours that are not covered elsewhere.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-187 | Merging a Pattern element into an existing element (section 7.71) shall add the Pattern element's attributes, operations, Tagged Values, constraints and connectors to the existing element without duplicating features that already exist with the same name and signature. [unverified duplicate rule] | Merge a Pattern role into a Class that already has one of its operations; it appears once. | P2 |
| FR-ELM-188 | Dragging a profiled Toolbox item onto an existing element shall offer "Apply <stereotype>", which applies the Stereotype and adds its missing Tagged Values and constraints. | Drag «block» onto a plain Class. | P2 |
| FR-ELM-189 | Removing a Stereotype from an object shall remove the Tagged Values that Stereotype contributed. | Remove «block»; its tags disappear. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Use a Pattern; Synchronize Tagged Values and Constraints)

## 7.21 Auto names and counters

Auto naming generates element names and aliases from a prefix, a zero-padded counter and a suffix, per element type and optionally per Stereotype.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-190 | An Auto Name Counters dialog shall define, per element type and optionally per Stereotype of that type, Name Prefix, Name Counter (zero-padded to the number of digits entered), Name Suffix, Name Apply on creation, Alias Prefix, Alias Counter, Alias Suffix and Alias Apply on creation, with Save, Save & Close and Close. | Define REQ-0001 for Requirements. | P2 |
| FR-ELM-191 | When Apply on creation is set, elements of that type created on a diagram (Toolbox, Quick Linker) shall receive the generated name and/or alias and the counter shall increment. | Create two Requirements: REQ-0001, REQ-0002. | P2 |
| FR-ELM-192 | In the New Element dialog, an Auto button next to Name and Alias shall fill the field from the counter, overwriting existing text. | Click Auto. | P2 |
| FR-ELM-193 | A rule for a Stereotype shall take precedence over the rule for its base type. | Set rules for Class and for «block»; a Block uses its own rule. | P2 |
| FR-ELM-194 | When no rule applies (or Apply on creation is clear), naming shall fall back to `<type><n>`; default numbering shall be per Package and shall not consider elements in child Packages. | Create Actor1 in A and an Actor in child B; it is Actor1. | P1 |
| FR-ELM-195 | An Apply Auto Naming to Elements dialog on a Package shall list, grouped by type, the elements that have rules (newest first), with Name Preview and Alias Preview per element, All and Clear, name options (Prefix Auto Name to Current Name, Overwrite current Name with Auto Name, Move current Name to Notes, No change), the same four alias options, Include sub packages, and Configure Auto Naming; Packages locked under version control shall be skipped. | Apply "Move current Name to Notes"; notes start with the old name. | P2 |
| FR-ELM-196 | If no rule exists in the model, the dialog shall show "There are no configured auto naming elements contained in the selected package" and offer Configure Auto Naming. | Open it on a fresh model. | P2 |
| FR-ELM-197 | The diagram option "Use Alias if Available" shall display aliases in place of names for elements, features and connectors that have one, and Shape Script `actualname` shall still return the real name. | Enable the option; aliases display. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Auto Names and Counters; Apply Auto Naming to Existing Elements)

## 7.22 Element templates Package

One Package can be designated as the Templates Package. New elements and diagrams copy settings from a template element or diagram of the same type found there.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-198 | The model shall have at most one Templates Package, set through Settings > Reference Data > Project Template Package with a Package finder that also offers `<none>`. | Set and then clear the Templates Package. | P2 |
| FR-ELM-199 | When a diagram is created, the display options of a diagram of the same type in the Templates Package shall be copied to it. | Template Class diagram hides operations; a new Class diagram hides them too. | P2 |
| FR-ELM-200 | When an element is created from the Toolbox, the application shall look for an element of the same type and Stereotype in the Templates Package (each appearing on exactly one template diagram) and copy its size, default appearance, notes, version, Tagged Values and other properties, and its appearance on the template diagram to the new diagram occurrence. | Make the template Class red on the template diagram; new Classes appear red. | P2 |
| FR-ELM-201 | Layout > Default Style (Reset Local Element Appearance) shall revert a templated occurrence to the element's default appearance, and an element dropped from the Browser shall use the template element's default appearance. | Reset style on a templated element. | P2 |
| FR-ELM-202 | A Shape Script fill colour of an applied Stereotype shall take precedence over the template fill colour. | Apply a Stereotype with a script fill. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Set Up Templates Package)

## 7.23 Features window

The Features window creates and edits the features of the selected element on tabs: Attributes, Operations (Behavior for States), Receptions, Internal Triggers (States), Parts/Properties, Interaction Points and Connection Points (States). It works together with the Properties and Notes windows, all following the selection.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-203 | A dockable Features window shall open with Ctrl+5 (all features), F9 (Attributes tab) and F10 (Operations tab), and from the context menu Features > Attributes, Operations, Receptions, Interaction Points and All Features. | Use each shortcut on a Class. | P1 |
| FR-ELM-204 | The Features window shall show only the tabs the selected element type supports: Attributes, Operations, Receptions, Parts/Properties, Interaction Points; for State elements Behavior (entry, do, exit), Internal Triggers and Connection Points (Entry and Exit Points); for Database Tables a Constraints/Indexes tab instead of Operations. | Select a Class, a State and a Table and compare tabs. | P1 |
| FR-ELM-205 | Each tab shall be a grid with an editable "New <feature>..." row; typing a name there and committing shall create the feature. | Create three attributes by typing. | P1 |
| FR-ELM-206 | Each grid shall support a context menu with Add New (Ctrl+N), Copy as New (prompts for a name), Properties (opens the feature Properties dialog), Properties Window, Restore Sort Order, Move Up (Ctrl+Up), Move Down (Ctrl+Down), Field Chooser, Enable Group Box, Toggle Filter Bar, Delete and Help. | Use each command. | P1 |
| FR-ELM-207 | Features shall be listed alphabetically by default; manual ordering with Move Up/Down shall require the "Sort Features Alphabetically" preference to be off, and the window shall offer to switch it off. | Attempt Move Up with sorting on; a prompt offers to disable sorting. | P1 |
| FR-ELM-208 | The Field Chooser shall let the user add hidden columns by dragging them into the header and remove columns by dragging them out; the Group Box shall group rows by dragged columns; the Filter Bar shall filter rows by per-column text. | Group attributes by Scope. | P1 |
| FR-ELM-209 | A user preference "After save, re-select edited item" shall, when off, clear the entry row after each new feature so that many features can be entered quickly. | Disable it and add five attributes in a row. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (The Features Window; Create and Manage Attributes; Define Properties of Operations)

## 7.24 Attributes

Attributes are structural features of classifiers. Their properties map to UML Property and to code-engineering flags.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-210 | The Attributes grid shall edit Name, Type (default int; drop-down of the element language's data types, `<none>`, and Select Type to browse for a classifier that may also be created there), Scope (Public, Protected, Private, Package), Stereotype (one or more via the Stereotype Selector), Alias and Initial Value (simple text or a button opening a default-value builder). | Create `balance : Money = 0` with type picked via Select Type. | P1 |
| FR-ELM-211 | Attributes of Interface elements shall be forced to Public scope. | Try Private on an Interface attribute; it is rejected or reset. [unverified exact behaviour] | P1 |
| FR-ELM-212 | The attribute Properties window shall provide, in an Advanced or Details group: Containment (Not Specified, Reference, Value), Static, Property (opens Create Property Implementation), Const, Is Literal (for Enumerations), Transient, Derived, Derived Union, Is ID, Multiplicity (dialog), Is Collection and Container Type. | Set each value and reload. | P1 |
| FR-ELM-213 | The Multiplicity dialog shall edit Lower Bound, Upper Bound, Allow Duplicates (stored as isUnique = false) and Multiplicity is Ordered. | Set 1..* ordered non-unique; XMI shows isOrdered true and isUnique false. | P1 |
| FR-ELM-214 | The attribute Properties dialog shall have a Constraints tab (name, Type, notes, New, Save, Delete, list) and a Redefines tab listing Redefined Properties and Subsetted Properties, each added through a Select Property dialog. | Add a subsetted property; the attribute label shows `{subsets ...}`. | P2 |
| FR-ELM-215 | Attribute Qualifiers shall be editable through a Qualifiers dialog reached from the grid context menu. | Add a qualifier. | P2 |
| FR-ELM-216 | Static attributes shall render underlined in compartments, derived attributes prefixed with "/", and multiplicity, initial values, stereotypes and property strings shall render according to diagram feature options. [rendering in diagram chapter] | Set Static; the attribute is underlined. | P1 |
| FR-ELM-217 | The Browser shall list attributes under their element, each with a distinct attribute icon, and double-click on an attribute in the Browser shall locate the parent element on a diagram. | Double-click an attribute. | P1 |
| FR-ELM-218 | Attributes typed by a classifier whose role matches an Association end shall be validated for name and type consistency with that end (Attribute/AssociationEnd mismatch rule). | Create mismatching attribute and role; validation reports it. | P3 |
| FR-ELM-219 | Dragging an attribute from the Browser onto an Activity diagram shall create an Object element named and typed after the attribute. | Drag `invoice`; an Object `invoice` appears. | P2 |
| FR-ELM-220 | A Profile stereotype extending Attribute may set `_defaultAttributeType`; attributes created from that Toolbox item shall use that type instead of int. | Define the special attribute; created attributes use it. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Attributes; Create and Manage Attributes; Attribute Tagged Values; Create Object From Attribute), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window for Attributes; Attribute Constraints)

## 7.25 Attribute property implementations

An attribute can be given property accessor implementations generated per programming language.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-221 | A Create Property Implementation dialog, opened from the attribute Property field, shall require the attribute to have a Type, default the Language to the owning element's language, allow another language, default the Name to the attribute name, and enable per language the fields By Ref, Stereotype, Get Scope, Set Scope, Published, Read, Write and Abstract. | Open for a C# attribute; set Read and Write. | P3 |
| FR-ELM-222 | On OK, the dialog shall generate get and set operations for Java and C++, property operations for C# and VB.NET, and get/set operations plus a property Tagged Value for Delphi; generated operations shall carry the «property get» and «property set» stereotypes. | Generate for Java; getX and setX appear stereotyped. | P3 |
| FR-ELM-223 | A diagram Features option "Property Methods" shall hide or show operations stereotyped «property get» and «property set». | Clear the option; accessors disappear. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Create Properties)

## 7.26 Operations

Operations are behavioural features. Their properties map to UML Operation plus code-engineering modifiers.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-224 | The Operations grid shall edit Name, Parameters (read-only list or quick entry such as `age:int, max:int`), Return Type (default void; language types, `<none>`, Select Type), Scope (Public, Protected, Private, Package), Stereotype (multiple) and Alias. | Create `getAge(): int` and enter parameters inline. | P1 |
| FR-ELM-225 | The operation Properties window and the Operation tab of the dialog shall additionally edit Concurrency (Sequential, Guarded, Synchronous), Abstract, Static, Leaf, Native and Modifiers. | Set each and reload. | P1 |
| FR-ELM-226 | The Modifiers dialog shall set Pure (pure virtual), Const (constant return), Is Query (does not modify the object), Return Array and Synchronized (Java multithreading flag). | Set Pure; C++ generation emits `= 0`. | P1 |
| FR-ELM-227 | The operation dialog shall have Parameters, Behavior, Code, Pre-Conditions, Post-Conditions, Redefines and Tagged Values tabs. | Open the dialog and see all tabs. | P1 |
| FR-ELM-228 | Static operations shall render underlined and abstract operations italic in compartments, with text colour from the Standard Colors preference. | Mark an operation abstract; it renders italic. | P1 |
| FR-ELM-229 | The Browser shall list operations under their element with a distinct operation icon. | Inspect the Browser. | P1 |
| FR-ELM-230 | For State elements, the Behavior tab shall manage the entry, do and exit operations, each opening the operation dialog for its behaviour. | Define an entry behaviour on a State. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Operations; Define Properties of Operations), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window for Operations)

## 7.27 Operation behaviour, code, conditions, redefinition and exceptions

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-231 | The Behavior tab shall accept free text or pseudo-code, or a reference chosen with an Element button to an Activity, Interaction, StateMachine or another operation (stored as the operation's method/specification link and shown fully qualified), with a `<none>` choice to clear it. | Link an operation to an Activity; the field shows its qualified name. | P1 |
| FR-ELM-232 | A "Show Behavior in Diagram" option shall display the behaviour text or reference with the operation on diagrams. | Enable it on a State entry behaviour. | P1 |
| FR-ELM-233 | When an operation references a behavioural element, code generation shall render that element's behaviour as the operation body. | Generate Java for an operation linked to an Activity. | P3 |
| FR-ELM-234 | Behaviour text of State entry, do and exit operations shall be usable as JavaScript during interpreted and executable StateMachine simulation. | Simulate a StateMachine whose entry script sets a variable. | P4 |
| FR-ELM-235 | The Code tab shall hold the operation's initial body code, editable in place with paste support and through a button that opens the full code editor (after prompting to save). | Enter body code and regenerate. | P3 |
| FR-ELM-236 | Pre-Conditions and Post-Conditions tabs shall each maintain a list of conditions with name, Type, notes, New, Save and Delete. | Add one pre and one post condition. | P1 |
| FR-ELM-237 | The Redefines tab shall add Redefined Operations from the target of a Generalization (multi-select), shown as `<Package>::<Element>.<Operation>` and rendered on diagrams as `<op> {redefines <Package>::<Element>.<Operation>}`. | Redefine a parent operation; the label appears. | P2 |
| FR-ELM-238 | The Redefines tab shall add Raised Exceptions as classifiers selected through the Select Classifier dialog; the same values shall be editable from the Properties window fields Raised Exceptions and Redefined Operation. | Add an exception classifier. | P2 |
| FR-ELM-239 | Global options shall allow highlighting parameters of kind inout or out on diagrams with a user-defined prefix or suffix character (for example `&`). | Set prefix `&`; inout parameters display `&strName`. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Operation Behavior; Behavior Code; Redefine Operation and Check for Exceptions; Operation Constraints; Operation Parameters by Reference)

## 7.28 Parameters

Operations, Activities and Interactions own ordered parameters.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-240 | The Parameters tab shall edit an ordered list of parameters, each with Name, Type (language types, `<none>`, Select Type), Default Value, Stereotype (multiple), Alias, Direction (in, out, inout, return), Fixed (const) flag, Multiplicity (Lower, Upper, Allow Duplicates, Ordered) and Notes. [unverified label of Fixed flag] | Create `in name: string = "x"` and reload. | P1 |
| FR-ELM-241 | Parameter order shall be changeable with the same context commands as the Features grids and shall be reproduced in generated code and diagram labels. | Reorder two parameters; the signature changes. | P1 |
| FR-ELM-242 | Each parameter shall own Tagged Values, edited in a Parameters section of the operation's Tags tab. | Add a tag to a parameter. | P1 |
| FR-ELM-243 | Creating a parameter on an Activity shall create an Activity Parameter Node; creating one on an Interaction shall create an Interaction parameter; the Behavior tab of Activities and Interactions shall also edit a Return type and show a read-only Specification when an operation is associated. | Add a parameter on an Activity; an Activity Parameter node appears. | P2 |
| FR-ELM-244 | A diagram option "Show Parameter Detail" shall control how much parameter information is displayed (default type only). | Change to full detail. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Behavior Parameters; Define Parameters; Parameter Tagged Values; Interactions and Activities)

## 7.29 Behaviour calls and arguments

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-245 | CallOperation Actions, CallBehavior Actions and Interaction Occurrences shall have a Behavior tab that associates the call with an operation, Activity or Interaction (or removes the association), and an Arguments tab where each argument is related to a parameter of the associated behaviour. | Associate a CallBehavior Action and add arguments. | P2 |
| FR-ELM-246 | A Synchronize Arguments command shall create, rename or remove arguments to match the associated behaviour's parameters. | Add a parameter to the Activity and synchronize. | P2 |
| FR-ELM-247 | Interaction Occurrences shall additionally show an Interaction Occurrence panel for return value and assignment details. [unverified panel fields] | Open the tab on an Interaction Occurrence. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Behavior Calls; Associate with Different Behaviors; Behavior Call Arguments; Synchronize Arguments)

## 7.30 Receptions

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-248 | Classes and Interfaces shall own Receptions, each bound to a Signal; the Reception name shall come from the Signal and its parameters from the Signal's attributes, and later changes to the Signal shall be reflected in the Reception. | Rename the Signal; the Reception renames. | P2 |
| FR-ELM-249 | A Reception shall be created either by dropping a Signal from the Browser onto the Class or Interface, or from the Receptions tab via a Select Signal dialog that can also create a new Signal. | Create one each way. | P2 |
| FR-ELM-250 | Receptions shall be shown in their own compartment when element compartments are displayed. | Enable the Receptions compartment. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Reception)

## 7.31 Parts, properties and interaction points

Structural features that are shown as nested or edge-mounted elements: Parts and Properties, Ports, Action Pins, Expansion Nodes, Activity Parameters, Entry and Exit Points, and Gates.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-251 | The Parts/Properties tab shall list the Parts and Properties owned by the element, allow creating them, and for instances allow choosing which classifier Properties are reproduced as slots (FR-ELM-184). | Add a Part on the tab. | P2 |
| FR-ELM-252 | Parts and Ports shall have a Property tab defining type (classifier), multiplicity in the form `[x..y]` (initial and maximum instances), aggregation kind (composite or shared, rendered solid or dashed outline), isReadOnly, isDerived, default value and an option to show the type; and a Redefined/Subsetted tab. [unverified complete field list] | Type a Part and set multiplicity 2..4. | P2 |
| FR-ELM-253 | The Interaction Points tab shall list edge-mounted elements (Ports, Action Pins, Expansion Nodes, Activity Parameters, Entry and Exit Points) owned by the element, allow creating them, and offer a "Show Owned/Inherited" checkbox listing inherited Ports with their owners. | Show inherited Ports of a Component whose parent has Ports. | P2 |
| FR-ELM-254 | An inherited Port shall be either exposed (read-only copy shown on the child) or redefined (context command Redefine creating an editable copy that redefines the inherited Port). | Redefine an inherited Port and rename it. | P2 |
| FR-ELM-255 | Ports shall be creatable from the Toolbox, from New Child Element > Port on a Class, Part or composite element, or by dropping a classifier onto a Class or Part with the option of a typed Port or Part. | Drop a classifier on a Class and choose Port. | P2 |
| FR-ELM-256 | Ports shall have a "Port Size Customizable" option allowing resizing beyond the default size and a "Show Element Type" toggle. | Enable resizing and enlarge the Port. | P2 |
| FR-ELM-257 | The Connection Points tab of a State or StateMachine shall create and list Entry Points and Exit Points. | Add one entry and one exit point. | P2 |
| FR-ELM-258 | Gates on Interaction fragments and on Interaction Occurrences shall be listed and creatable as interaction points. [unverified that Gates appear on the tab] | Add a Gate to a fragment. | P2 |
| FR-ELM-259 | A diagram option "Collapse Embedded Elements" shall draw edge-mounted structural elements as black dots on the owner border (one per element or hierarchy), still movable but not usable for new connectors while collapsed, with an optional label display. | Enable the option on a diagram with Ports. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (The Features Window; Manage Structural Elements), https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Part; Port; Entry Point; Exit Point; Gate; Action Pin; Expansion Region), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window - Diagram)

## 7.32 Inherited feature display and initializer overrides

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-260 | Compartment visibility shall include Inherited Attributes, Inherited Operations, Inherited Constraints, Inherited Requirements and Inherited Tags; when enabled, the element shall show the merged features of all ancestors in its type hierarchy, labelled with their owning element. | Enable inherited attributes on a grandchild Class. | P1 |
| FR-ELM-261 | An Override Attribute Initializers dialog shall list inherited attributes with Variable, Operator, Value and Note so that a child can redefine initial values, and the inherited attribute display shall apply these overrides. | Override `limit = 100` in a child; it displays 100. | P2 |
| FR-ELM-262 | Profile metaclass special attributes `_AttInh`, `_OpInh`, `_ConInh`, `_ResInh` and `_TagInh` set to 1 shall pre-select the corresponding inherited-feature visibility on new stereotyped elements. | Define `_OpInh=1`; new elements show inherited operations. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Display Inherited Attributes; Display Inherited Operations), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Special Attributes)

## 7.33 Copying and moving features

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-263 | Dragging an attribute or operation from the Browser or the Features window onto another element shall move it; holding Ctrl while dragging shall copy it; both shall be refused when the target type does not support that feature kind. | Ctrl+drag an operation to another Class; both have it. | P1 |
| FR-ELM-264 | Copy and paste of features between elements shall be supported through the Browser copy/paste commands. | Copy an attribute and paste it into another Class. | P1 |
| FR-ELM-265 | A connector end shall be attachable to a specific attribute or operation of its source or target element (Link to Element Feature) when the connector type has roles, and the binding shall be shown as an arrow to that feature. | Link an Association end to attribute `id`. | P2 |
| FR-ELM-266 | A Feature Quick Linker and a Feature Matrix shall allow creating and reviewing feature-level connectors. [detailed in diagram editing and traceability chapters] | Create a feature-to-feature Dependency. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Copy Features Between Elements; Move Features Between Elements; Connect to Element Feature; Feature Quick Linker; The Feature Matrix)

## 7.34 Connector properties: general

Every connector has general properties edited on the Connector tab of the Properties window or the General > Main page of the connector Properties dialog.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-267 | The connector Properties dialog shall open by double-click on the connector or context Properties; the Properties window shall show connector properties when a connector is selected. | Double-click an Association. | P1 |
| FR-ELM-268 | The connector general properties shall be Name, Alias, Notes (formatted), Type (read-only), Stereotype (multiple, via the Stereotype Selector; the Stereotype replaces the type name in documentation), Source (read-only), Target (read-only) and Direction (Unspecified, Source -> Destination, Destination -> Source, Bi-Directional). | Set every field and reload. | P1 |
| FR-ELM-269 | The connector general properties shall include Style: Direct, Auto Routing, Custom, Tree Vertical, Tree Horizontal, Lateral Vertical, Lateral Horizontal, Orthogonal Square, Orthogonal Rounded, and Bezier for connector types and diagram types that allow it. | Set each style and observe the routing change. | P1 |
| FR-ELM-270 | Generalization connectors shall additionally have Virtual Inheritance (True/False) and, when the child is a C++ class, a Scope used for the inheritance. | Set virtual public inheritance; C++ generation emits `virtual public`. | P3 |
| FR-ELM-271 | Connector property pages shall be: General (Main and Advanced), Source Role and Target Role for connectors with roles, Constraints, Binding (for Template Binding, Generalization, Realization and Association), and Tags; type-specific properties shall appear on the Connector tab of the Properties window. | Open each page on an Association. | P1 |
| FR-ELM-272 | The connector Advanced page shall list the system-defined advanced properties of the connector type (for example isDerived on Associations, guard and weight on activity edges, kind on Transitions) editable as text, list or browse, without adding or removing properties. [unverified per-type list] | Edit an advanced property of a Control Flow. | P2 |
| FR-ELM-273 | Reverse Direction shall swap the connector's source and target, while Change Direction shall cycle the Direction value without swapping ends. | Reverse a Generalization; parent and child swap. | P1 |
| FR-ELM-274 | Change Type shall convert a connector to another legal connector type, and Set Source and Target shall reattach either end to another element. | Change a Dependency into a Realization. | P1 |
| FR-ELM-275 | Connector labels shall be editable in place (F2 or Edit Label) for the name, roles, multiplicities and stereotype; Enter saves and Esc cancels. | Edit a role name in place. | P1 |
| FR-ELM-276 | Right-clicking a role-bearing connector within 60 pixels of an end shall show a role menu with Source/Target Role (opens the role page), Multiplicity (submenu of values) and Link to Element Feature. | Right-click near the target end. | P1 |
| FR-ELM-277 | Connector context commands shall include, where applicable: Find Association Class, Set Aggregation to Composite / Shared, Find Information Items Conveyed, Find Triggers Associated, Locate in State Table (Transitions), Set Message (Transitions), Dependency Stereotypes (Dependency, Trace, Role Binding, Occurrence and similar), Extension Points (Extend connectors, including showing the extension point Note), and Attach Note or Constraint. | Use Find Association Class on an Association Class. | P2 |
| FR-ELM-278 | A Links preference shall show arrowheads on Use connectors in Use Case diagrams (default off), and a Links preference shall make Tree Style the default for new Generalizations. | Enable "Show Uses arrowheads". | P1 |
| FR-ELM-279 | A Sequence Message shall support Set Source and Target to move either end to a different Lifeline. | Move a message target. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Properties Window and Dialog for Connectors; Connector Advanced), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Connector Management Options; Connector Type-Specific Options; Advanced Connector Management Options; Reverse Connector; Change Sequence Message Scope; Show Uses Arrow Head; Tree Style Hierarchy)

## 7.35 Connector roles

Association-like connectors define a source role and a target role, each with the full set of UML association-end properties.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-280 | Each role shall have a Role name that can be typed or chosen from the attributes of the opposite element, and Role notes. | Pick an attribute name as role. | P1 |
| FR-ELM-281 | Each role shall have a Multiplicity chosen from the model's Cardinality list (editable in reference data) or typed in forms `*`, `0..*`, `0..n`, `n`, `n..*`, `n..m`. | Set 1..* on the target. | P1 |
| FR-ELM-282 | Each role shall have Ordered (True/False) and Allow Duplicates (True/False, stored as isUnique = not AllowDuplicates). | Set Ordered True; the role label shows `{ordered}`. | P1 |
| FR-ELM-283 | Each role shall have Stereotype (via selector), Alias, Access (Public, Private, Protected, Package), Navigability (Navigable, Non-Navigable, Unspecified) and Aggregation (none, shared, composite). | Set target Non-Navigable; with Show Non-Navigable Ends on, an X appears. | P1 |
| FR-ELM-284 | Each role shall have Scope (instance or classifier), Constraints (free text), Qualifier(s) (semicolon-separated text or Qualifiers dialog; typed qualifiers are added to the dialog), Member Type (collection type for code generation when multiplicity is greater than 1), Changeable (none, frozen, addOnly) [unverified value list] and Containment (Unspecified, Reference, Value). | Add qualifier `id: int`; a qualifier box appears at that end. | P1 |
| FR-ELM-285 | Each role shall have Derived, Derived Union and Owned flags; Owned = True shall mark the end as owned by the opposite classifier and draw the ownership dot at that end. | Set Owned on the target end; the dot appears. | P1 |
| FR-ELM-286 | Each role shall own Tagged Values (Connector Source and Connector Target groups on the Tags tab). | Add a tag to the target role. | P1 |
| FR-ELM-287 | Source role details shall be drawn at the source end and target role details at the target end. | Inspect a labelled Association. | P1 |
| FR-ELM-288 | Role multiplicity and attribute multiplicity of a matching attribute shall be editable from either place. [unverified synchronization] | Change the role multiplicity and inspect the attribute. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Source and Target Role)

## 7.36 Connector constraints, Tagged Values and binding

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-289 | Connectors shall own a list of constraints, each with name, Type (for example Pre-condition, Post-condition, Invariant, OCL), notes (line breaks with Ctrl+Enter), with New, Save and Delete on the Constraints page. | Add a pre-condition to an Association. | P1 |
| FR-ELM-290 | A diagram option "Show Property String" shall show connector constraints as property strings on the connector. | Enable it. | P1 |
| FR-ELM-291 | The Tags page shall let the user select the connector, Connector Source or Connector Target node and add a tag there with the New Tagged Value dialog (Ctrl+N). | Add a tag to the source end. | P1 |
| FR-ELM-292 | The Binding page shall maintain parameter substitutions (formal template parameter and actual value) for Template Binding connectors and role bindings for Generalization, Realization and Association connectors. | Add a substitution. | P2 |
| FR-ELM-293 | A Note element shall be attachable to connectors and display, on request, the connector's constraints (Link to Connector Constraints), notes (Link to Connector Notes) or Tagged Values (Link to Connector Tagged Values), staying current with changes. | Link a Note to connector notes and edit the notes. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Connector Constraints; Connector Tagged Values; Binding), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Advanced Operations on Elements)

## 7.37 Association classes, n-ary associations, generalization sets and association specialization

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-294 | Drawing an Association Class connector shall create an Association plus a Class sharing its name, joined by a dashed line that cannot be moved or deleted separately; hiding or deleting the Association shall hide or delete the Class too. | Draw one and delete the Association. | P1 |
| FR-ELM-295 | Advanced > Association Class on an existing Class shall open a Create Association Class dialog to attach the Class to an existing Association. | Attach a Class to an Association. | P1 |
| FR-ELM-296 | A Shape Script on an Association Class Stereotype shall apply to both parts: `shape main` to both, `shape source`/`shape target` only to the Association, decorations only to the Class. | Apply a script and test each part. | P2 |
| FR-ELM-297 | An N-Ary Association element (diamond) shall connect three or more classifiers through Association connectors, each connector carrying role properties. | Connect Company, Employee and Salary. | P1 |
| FR-ELM-298 | Advanced > Generalization Set > New on a Generalization shall open a Generalization Set dialog with Name, Power Type (typed or selected), Is Covering (shows `{complete}`, otherwise incomplete), Is Disjoint (shows `{disjoint}`, otherwise overlapping) and an Is Member checkbox per child subtype. | Create set "Gender" disjoint complete with two members; labels show `{complete, disjoint}`. | P2 |
| FR-ELM-299 | Advanced > Specialize Associations shall list all Associations between the same two classifiers' hierarchies, with two columns each for source and target role, so that the user marks which ends of other Associations this Association's ends redefine or subset; the relationship shall be drawn at the matching end on all diagrams. | Mark a role as subsetting another; `{subsets x}` appears. | P2 |
| FR-ELM-300 | Profiles may set `compositionKind` on an Association metaclass to None, Aggregate at Source, Aggregate at Target, Composite at Source or Composite at Target; `_SourceAggregation` and `_TargetAggregation` shall be accepted as deprecated aliases. | Define compositionKind = Composite at Target; new connectors are compositions. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Association Class; N-Ary Association), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Creating Generalization Sets; Set Association Specializations), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Special Attributes)

## 7.38 Information items conveyed and realized

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-301 | Drawing an Information Flow shall open an Information Items Conveyed dialog where Information Items or classifiers are added and removed; the list shall remain editable later from Advanced > Information Items Conveyed. | Add two items to a flow. | P2 |
| FR-ELM-302 | For flows between two classifiers or between Ports/Parts, an "Add Realizing Relationship" option shall create a realizing Association (classifiers) or Connector (Ports/Parts) and record it as realizing the flow. | Use the option between two Classes. | P2 |
| FR-ELM-303 | Advanced > Information Flows Realized on an Association, Connector, Message or activity edge shall select existing Information Flows that the connector realizes, optionally creating a new flow. | Realize a flow from a Message. | P2 |
| FR-ELM-304 | Conveyed items shall be shown as labels with a filled triangle on the connector, and Find Information Items Conveyed shall locate the item (Element Usage dialog when several). | Inspect the label and find the item. | P2 |
| FR-ELM-305 | When a diagram is published as a Pattern, conveyed and realized Information Flow data shall not be copied into the Pattern. | Publish a diagram with conveyed items; the Pattern lacks them. | P2 |
| FR-ELM-306 | A metaconstraint with umlRole conveyed (section 7.52) shall restrict the items that can be conveyed on flows of the source Stereotype. | Restrict and try to convey a wrong element; it is not offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Information Flow; Information Item; Publish a Pattern), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Advanced Connector Management Options)

## 7.39 Message properties on Sequence and Communication diagrams

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-307 | A Message shall have a Message name that can be typed or chosen from the operations of the target Lifeline's classifier, with "Show Inherited Methods" adding inherited operations, and an Operations button to create a new operation in the target classifier. | Pick an operation; the message mirrors its name. | P1 |
| FR-ELM-308 | A Message shall have Parameters (comma-separated list), Argument(s) (comma-separated actual values), Return Value, Assign To (an attribute of the source classifier chosen from a list or typed), Stereotype, Alias, Condition (guard) and Constraints. | Set `x := calc(a, b)`; the label reads accordingly. | P1 |
| FR-ELM-309 | A Message shall have Synch (Synchronous or Asynchronous), Kind (Call or Signal; enabled only when Asynchronous), Lifecycle (`<none>`, New, Delete), Is Return and Is Iteration (prefixes the condition with `*`); setting Asynchronous Signal shall disable Return Value, Assign To and the Operations button and turn it into a Signal button. | Make an asynchronous signal; check disabled fields. | P1 |
| FR-ELM-310 | On Communication diagrams a Message shall have a "New group" option that restarts numbering for it and all subsequent messages. | Set New group; numbering restarts. | P1 |
| FR-ELM-311 | A Message shall store timing details (duration and time constraints, editable in a Timing Details dialog) and activation adjustments (start new activation, end activation, raise or lower activation level), and a "Suppress Activations" diagram command shall hide activation bars. [details in diagram chapter] | Lower an activation level. | P1 |
| FR-ELM-312 | A Message shall be usable as an Information Flow realization (FR-ELM-303). | Realize a flow on a Message. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Message; Denote Lifecycle of an Element; Asynchronous Signal Message; Sequence Element Activations)

## 7.40 Stereotype definitions in reference data

Stereotypes can be defined without a profile, as model reference data, to label objects or to change their appearance with a metafile image, default colours or a Shape Script.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-313 | A Stereotypes page in UML Types reference data shall list stereotype definitions and edit Stereotype name, Group name (plural heading used to group stereotyped attributes and operations in compartments), Base Class (the object type the Stereotype applies to, including Diagram), Notes, with New, Save and Delete. | Define «entity» on Class with group name "entities". | P2 |
| FR-ELM-314 | Each definition shall offer Override Appearance as None, Metafile or Shape Script, with an Assign button that opens a file browser for `.emf` or `.wmf` metafiles or the Shape Editor, and a Clear button. | Assign a Shape Script. | P2 |
| FR-ELM-315 | Each definition shall offer default Fill, Border and Font colours and a Reset to the base element colours; colour changes shall apply immediately to all objects bearing the Stereotype, subject to higher-priority local colours. | Set red fill; all existing «entity» elements turn red. | P2 |
| FR-ELM-316 | An element whose Stereotype has a metafile shall be drawn using the metafile image instead of its UML shape, except for elements with Lifelines (Sequence diagram elements), which keep their standard notation. | Apply a metafile Stereotype to a Node. | P2 |
| FR-ELM-317 | Stereotype definitions (with colours, metafiles and Shape Scripts) shall be exportable and importable as reference data. | Transfer a Stereotype between models. | P2 |
| FR-ELM-318 | Shape Scripts and appearance of Stereotypes defined in an MDG Technology shall not be modifiable or overridable through UML Types. | Try to edit a SysML Stereotype's script; editing is refused. | P2 |
| FR-ELM-319 | A Stereotype with Base Class Diagram shall be selectable in the Stereotype field of diagrams. | Create one and apply it to a diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (UML Stereotypes; Stereotypes with Alternative Images; Custom Stereotypes), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Getting Started With Shape Scripts)

## 7.41 Applying stereotypes

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-320 | The Stereotype Selector ("Stereotypes for <object>") shall show a Perspective field (defaulting to the active Perspective, with All and Active choices, not changing the global Perspective), a Profile field (any enabled technology profile, the base EAUML profile, or blank for model-defined Stereotypes, defaulting to the last-used or current profile), a checkbox list of Stereotypes valid for the object type, an Apply To column showing their base types, and New (creates a new name-only Stereotype) and OK. | Apply two Stereotypes from different profiles. | P1 |
| FR-ELM-321 | Any number of Stereotypes shall be applicable to one object, subject to `_strictness` rules (section 7.44); typing a new name in the Stereotype field shall create a label-only Stereotype. | Apply three Stereotypes. | P1 |
| FR-ELM-322 | Stereotypes shall display on diagrams as `«name1, name2»` above the object name; built-in icon Stereotypes shall show their icon at top right; diagram options shall control element stereotype visibility (Show Element Stereotypes), Use Stereotype Icons, and feature stereotype visibility. | Toggle each option. | P1 |
| FR-ELM-323 | The Browser shall prefix object names with the first Stereotype in guillemets, followed by an ellipsis when several exist, and a preference shall hide Browser stereotypes. | Check a doubly stereotyped element in the Browser. | P1 |
| FR-ELM-324 | Profile items in the Resources tab shall be applicable by dragging: elements onto the diagram (new stereotyped element) or onto an existing element (apply), attributes and operations onto a host element (new stereotyped feature), connectors by selecting then drawing between elements, and association-end Stereotypes onto an Association end. | Drag a profile attribute onto a Class. | P2 |
| FR-ELM-325 | A user preference shall choose plain `<<` `>>` or guillemet characters for displayed Stereotypes ("Use extended << and >> characters"), exposed to Shape Scripts as `SS` and `ES`. [unverified preference label] | Toggle the preference. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Apply Stereotypes; Stereotype Selector; Stereotype Visibility; Using UML Profiles), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Browser - UML Profiles in Resources; Display Element/Connector Properties)

## 7.42 UML Profile authoring

Profiles are modeled as Packages stereotyped «profile» containing Stereotype and Metaclass elements joined by Extension connectors, then saved to an XML profile file.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-326 | The Toolbox shall provide a Profile page with Profile (Package), Stereotype, Metaclass, Enumeration, Data Type, Extension, Generalization, Redefines, Tagged Value connector, Removed Attribute, and the Metamodel page items View Specification, Exposes, metarelationship, metaconstraint and stereotyped relationship. [unverified exact page split] | Open the Profile Toolbox pages. | P2 |
| FR-ELM-327 | Dropping a Profile item shall create a Package with Stereotype «profile» and optionally a child Class diagram; a Profile Package shall not contain nested Packages. | Create a Profile and try to add a child Package; a warning is given. [unverified enforcement] | P2 |
| FR-ELM-328 | Dropping a Metaclass item shall open an Extend Metaclass dialog with tabs Core Elements (UML element types, attribute and operation, with "Include Extended" adding system-extended types such as ActivityRegion, Change and User), abstract metatypes (Action kinds, ConnectorEnd, Gate and similar), Connectors, and Stereotypes (choose a technology then its Stereotypes), with All selection; one Metaclass element shall be created per checked type. | Extend Class and Association in one step. | P2 |
| FR-ELM-329 | Several Metaclass elements may share a name (for example several Action Metaclasses distinguished by an ActionKind attribute), while Stereotype names must be unique within a profile. | Create two Action Metaclasses. | P2 |
| FR-ELM-330 | A Stereotype element shall extend one or more Metaclasses through Extension connectors; one Stereotype with several Extensions shall apply to all those base types. | Extend Class and Component from one Stereotype. | P2 |
| FR-ELM-331 | A Stereotype element may be marked Abstract; an abstract Stereotype shall not be exported as a usable Stereotype but may serve as a Generalization parent or as a reference to an external Stereotype. | Mark a reference Stereotype abstract. | P2 |
| FR-ELM-332 | A Stereotype element may generalize another Stereotype in the same profile and inherit its Tagged Values, constraints and Shape Script. [unverified Shape Script inheritance beyond drawparentshape] | Child Stereotype shows parent tags. | P2 |
| FR-ELM-333 | Each Stereotype element may define a default appearance (fill, border, font colour, border width, size) through the Default Appearance dialog, exported when the "Color and Appearance" save option is set (diagram saves only). | Set appearance and save with the option. | P2 |
| FR-ELM-334 | The Model Builder shall provide an "MDG Technology Builder" pattern that creates a technology development structure with a «profile» Package and diagrams. [unverified exact pattern content] | Create from the pattern. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Developing Profiles; Create Stereotype Profiles; Create a Profile Package; Add Stereotypes and Metaclasses; Set Default Appearance)

## 7.43 Profile Tagged Values, enumerations, structured tags and constraints

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-335 | Each attribute of a Stereotype element (that is not a special attribute) shall define a Tagged Value: name from the attribute name, default from the Initial Value, description from the attribute notes; elements created with the Stereotype shall receive these tags. | Add attribute `owner` to a Stereotype and create an element. | P2 |
| FR-ELM-336 | An attribute typed by an Enumeration element in the profile shall define an Enum tag whose values are the Enumeration literals and whose default is the attribute's Initial Value. | Type `myTag : Color` with Yellow, Red, Green; the tag offers them. | P2 |
| FR-ELM-337 | An attribute typed by an unstereotyped Class in the profile shall define a Structured Tagged Value whose components are that Class's attributes (simple types only, no Memo); the composite value shall be displayed as one string and expand into component tags in the Tags list. | Define HomeAddress with Street, Town, AreaCode. | P2 |
| FR-ELM-338 | An attribute typed by a Data Type element whose notes contain a Tagged Value Type definition (section 7.13) shall define a tag of that type local to the profile, so that two profiles may define different types with the same tag name without conflict. | Two profiles define StartDate as Date and as Timestamp. | P2 |
| FR-ELM-339 | Legacy profiles shall also be able to type tags by name through global Tagged Value Types in reference data; profile tag defaults shall override reference-data defaults, and a blank profile default shall produce a blank value. | Import a legacy profile. | P2 |
| FR-ELM-340 | A Tagged Value connector from a source Stereotype to a target Stereotype or Metaclass shall define a RefGUID tag on the source named after the target role, restricted to elements with the target Stereotype, the target base type, all classifier types (target Metaclass Classifier) or Ports, Parts and attributes (target Metaclass Property). | Model Collection --rootNode--> Node; the tag offers only «Node» elements. | P2 |
| FR-ELM-341 | Constraints defined on a Stereotype element (name, Type, Status, notes) shall be copied to elements created from it. | Add an invariant to the Stereotype; created elements carry it. | P2 |
| FR-ELM-342 | Attributes of a Stereotype element stereotyped «diagram property» shall define per-diagram-occurrence boolean options shown on the element's context menu (attribute name as menu text, alias as stored property name, initial value 1 meaning initially set) and readable by `HasProperty`. | Define "Is Red"; toggle it on one diagram only. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Define Stereotype Tagged Values; Add an Enumeration to a Stereotype; Define a Structured Tagged Value; Use the Tagged Value Connector; With Predefined Tag Types; Define Stereotype Constraints; Query Methods)

## 7.44 Stereotype special attributes

Attributes whose names begin with an underscore (and a few others) configure the behaviour of a Stereotype rather than defining tags.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-343 | `_defaultAttributeType` on a Stereotype extending Attribute shall set the type of attributes created from its Toolbox item (otherwise int). | See FR-ELM-220. | P2 |
| FR-ELM-344 | `icon` shall give the path of a 16x16 bitmap shown beside elements of the Stereotype in the Browser (not Packages) and in the Toolbox, with RGB(192,192,192) treated as transparent; it requires `_metatype` to be set. | Define an icon; the Browser shows it. | P2 |
| FR-ELM-345 | `_image` shall hold a Shape Script in its Initial Value, edited through the Shape Editor; it takes effect when the profile is saved with "Alternate Image". | Define a script via `_image`. | P2 |
| FR-ELM-346 | `_metatype` shall make elements of the Stereotype present as a distinct type name (dialog titles, default names such as Block1, element type lists including the Relationship Matrix) while remaining the base type internally. | Set `_metatype = Block`; new elements are named Block1. | P2 |
| FR-ELM-347 | `_scriptlet` shall hold a script that styles and customizes elements of the Stereotype before the diagram is displayed. [behaviour detailed in the diagram chapter under Scriptlets] | Define a scriptlet that changes fill colour. | P4 |
| FR-ELM-348 | `_sizeX` and `_sizeY` shall set the initial width and height in pixels at 100% zoom (not below the type minimum), effective when saved with "Element Size". | Set 200x60; new elements have that size. | P2 |
| FR-ELM-349 | `_strictness` (type StereotypeStrictnessKind) shall restrict multiple stereotypes: profile (no second Stereotype from the same profile), technology (none from the same technology), all (no other Stereotype at all), none (default, no restriction). | Set all on «flowPort»; applying a second Stereotype is refused. | P2 |
| FR-ELM-350 | `_instanceType` shall change the second option of the Paste As dialog (shown when dragging the stereotyped classifier from the Browser) to "as Instance of Element (Profile::«stereotype»)" and create the instance with the profile Stereotype whose `_metatype` matches the value, also used by Convert to Instance; `_instanceMode` and `_instanceOwner` shall be accepted as deprecated. | Drag a SysML Block; instance is created as «property». | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Special Attributes; Define a Stereotype as a Metatype; Define Multiple-Stereotype Level; Define Creation of Instance)

## 7.45 Metaclass special attributes

Special attributes on the Metaclass element apply to all Stereotypes extending it in that profile.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-351 | Visibility pre-sets: `_AttPub`, `_AttPro`, `_AttPri`, `_AttPkg` (attribute visibility filters), `_OpPub`, `_OpPro`, `_OpPri`, `_OpPkg` (operation visibility filters), `_AttInh`, `_OpInh`, `_ConInh`, `_ResInh`, `_TagInh` (inherited compartments), `_Constraint`, `_Responsibility`, `_Tag` (constraints, requirements and tags compartments), `_PType` (show Port or Part type) shall each, when 1, select the corresponding option on new stereotyped elements, and when 0 clear it. | Set `_Tag=1`; the tags compartment shows on new elements. | P2 |
| FR-ELM-352 | `_HideStype` (comma-separated Stereotype names) shall hide features with those Stereotypes on new elements; `_Runstate` (any non-blank value) shall hide the object run state. | Set `_Runstate=1`. | P2 |
| FR-ELM-353 | `_HideMetaclassIcon` = True shall suppress the metaclass icon at top right of rectangle-notation elements (Requirements, Components, Use Cases and similar); `_UCRect` = 1 or 0 shall initially display the element in rectangle or standard notation. | Set `_UCRect=1` on Use Case; new Use Cases are rectangles. | P2 |
| FR-ELM-354 | `_isVertical` = True on a stereotyped ActivityPartition shall make it vertical by default. | Create one; it is vertical. | P2 |
| FR-ELM-355 | `_makeComposite` shall make each new element composite with a child diagram; `_defaultDiagramType` shall set the child diagram type using `UML Behavioral::Use Case`, `UML Behavioral::Activity`, `UML Behavioral::StateMachine`, `UML Behavioral::Communication`, `UML Behavioral::Sequence`, `UML Behavioral::Timing`, `UML Behavioral::Interaction Overview`, `UML Structural::Package`, `UML Structural::Class`, `UML Structural::Object`, `UML Structural::Composite Structure`, `UML Structural::Component`, `UML Structural::Deployment`, `Extended::Custom`, `Extended::Requirements`, `Extended::Maintenance`, `Extended::Analysis`, `Extended::User Interface`, `Extended::Data Modeling`, `Extended::ModelDocument`, or `<DiagramProfile>::<DiagramType>` for custom types; it also applies to Package metaclasses. | Make «BusinessProcess» composite with a BPMN child diagram. | P2 |
| FR-ELM-356 | `_dbtype` shall set the default database for elements whose Stereotype extends database Stereotypes (for example `EAUML::table`), and `_gentype` the default code language for other elements. | Set `_gentype=Java`. | P3 |
| FR-ELM-357 | For connector Metaclasses: `direction` (created automatically when a connector Metaclass is dropped), `_SourceNavigability`/`_TargetNavigability` (Non-Navigable or other values), `_SourceMultiplicity`/`_TargetMultiplicity`, `compositionKind`, `_lineStyle` (direct, auto, custom, bezier, treeH, treeV, treeLH, treeLV, orthogonalS, orthogonalR), `_MeaningForwards` and `_MeaningBackwards` shall initialize new stereotyped connectors accordingly. | Set `_lineStyle=orthogonalR`; new connectors are rounded orthogonal. | P2 |
| FR-ELM-358 | `_HideUmlLinks` = True shall exclude inherited UML Quick Linker entries from the Stereotype's Quick Linker when metamodel definitions are used; `_IsCommon` = True on a relationship shall prevent it from being offered by the Quick Linker when creating the target element. | Set `_HideUmlLinks`; only metamodel links are offered. | P2 |
| FR-ELM-359 | `_subtypeProperty` (fully qualified tag name, for example `BPMN2.0::Activity::taskType`) shall, when an element is created from the Toolbox, show a popup submenu of that enumeration's literals and initialize the tag with the chosen literal (default if dismissed). | Create a BPMN Activity; a task type submenu appears. | P2 |
| FR-ELM-360 | `_tagGroups` (ordered comma-separated group names), `_tagGroupings` (`tag=group;` pairs) and `_tagGroupStates` (`group=open;` or `group=closed;` pairs) shall group the Stereotype's tags into ordered, initially expanded or collapsed groups on the Tags list; applicable to element types only. | Define three groups; the Tags list shows them in order with the defined states. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Special Attributes; Define Composite Elements; Define Child Diagram Type; Define Tag Groupings)

## 7.46 Extending non-UML Stereotypes and redefining Stereotypes

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-361 | A profile Stereotype shall be able to specialize (Generalization) a Stereotype from another technology (for example SysML Block), added through the Stereotypes tab of the Extend Metaclass dialog, inheriting its tags, constraints and appearance; the specializing Stereotype must also extend the same UML Metaclass for Toolbox and helper use. | Create «hardwareBlock» specializing SysML Block; it is accepted wherever a Block is. | P2 |
| FR-ELM-362 | A Shape Script of such a Stereotype shall be able to call `drawparentshape()` to draw the parent Stereotype's shape. | Call it and see the Block shape. | P2 |
| FR-ELM-363 | A Redefines connector from a Stereotype to an abstract Stereotype named with the fully qualified name of an external Stereotype (for example `TOGAF::Principle`) shall make the redefining Stereotype behave as the original while adding tags, removing tags (via «removed» attributes created from the Removed Attribute item) and changing tag types or enumeration literals. | Redefine Principle removing "Implications" and adding "Application". | P2 |
| FR-ELM-364 | When the redefining technology is Active, elements created through the original technology's tools shall be created using the redefinition. | Set the technology Active and create a TOGAF Principle. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create Stereotypes Extending non-UML Objects; Redefine Stereotypes in Another Profile)

## 7.47 Saving, exporting and importing profiles

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-365 | Save as Profile shall save either a Profile Package (all diagrams; profile takes the Package name and notes; slower; no diagram appearance) or a single Profile diagram (profile takes the diagram name and notes; may take default size, appearance and alternate image from diagram objects). | Save a Package and a diagram and compare results. | P2 |
| FR-ELM-366 | The Save UML Profile dialog shall have target file path (`.xml`), Profile Type (EA (UML)2.X, disabled unless the Package is «profile»), and options Element Size, Color and Appearance (diagram saves only), Alternate Image and Code Templates. | Save with each option. | P2 |
| FR-ELM-367 | The profile ID shall derive from the GUID of the saved diagram or Package; on start-up or technology enabling, duplicate profile names or IDs shall produce a warning in the system output. | Load two technologies with the same profile name; a warning appears. | P2 |
| FR-ELM-368 | The saved profile shall be an XML document compatible with EA's UML profile format (root `UMLProfile` with `Documentation` and `Content` containing `Stereotypes`, each `Stereotype` with name, metatype, notes, size and colour attributes, `AppliesTo/Apply` entries with special `Property` values, `TaggedValues/Tag` entries with name, type, description, values and default, `Constraints`, optional `Image` and metafile data, plus `TaggedValueTypes` and `QuickLink` data), so that profiles exported by EA import into Open Architect and vice versa. [unverified element and attribute names] | Import an EA-exported profile and re-export; EA imports the result unchanged. | P2 |
| FR-ELM-369 | The Resources tab shall have a UML Profiles folder; Import Profile shall take a file name and options Element Size, Color and Appearance, Alternate Image, Code Templates and Overwrite Existing Templates, prompting before overwriting an existing profile; referenced metafiles shall be read from the profile's folder. | Import a profile. | P2 |
| FR-ELM-370 | A profile imported into Resources shall be usable for testing before packaging into an MDG Technology. | Use a Stereotype from an imported profile. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Export a Profile; Save Profile Options; Browser - UML Profiles in Resources; Browser - Import UML Profiles Into Resources)

## 7.48 Synchronizing Tagged Values and constraints

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-371 | Right-clicking a profiled element, connector or feature item on a technology Toolbox page shall offer Synchronize Stereotype, which opens a Synch Profiled Elements dialog and, on OK, adds missing Tagged Values (with their notes) and constraints from the current profile definition to every model object having that Stereotype, listing the changes in an Actions field. | Add a tag to a Stereotype, synchronize; existing elements gain it. | P2 |
| FR-ELM-372 | The command shall not appear for plain UML Toolbox items. | Right-click a UML Class item. | P2 |
| FR-ELM-373 | When the Manage Technologies dialog reloads a technology whose Stereotype tags changed, it shall offer synchronization for those Stereotypes. [unverified automatic prompt] | Change a technology file and reload. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Synchronize Tagged Values and Constraints), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Diagram Toolbox notes)

## 7.49 Diagram profiles (custom diagram types)

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-374 | A Diagram Profile shall define custom diagram types as Stereotype elements extending Metaclass elements named `Diagram_<built-in type>`, where the built-in names include Logical (Class), Use Case, Activity, Analysis, Component, Custom, Deployment, Package, Sequence, Statechart, Collaboration (Communication), Object, CompositeStructure, Timing, InteractionOverview, Requirements, Maintenance, User Interface and Data Modeling. [unverified complete name list beyond Logical and Use Case] | Define a DFD type extending Diagram_Analysis. | P2 |
| FR-ELM-375 | The Stereotype notes shall be shown as the description in the New Diagram dialog. | Create a diagram of the custom type. | P2 |
| FR-ELM-376 | Attributes on the `Diagram_xxx` Metaclass shall set: alias (text shown before "Diagram" in the title), diagramID (frame label type), toolbox (qualified Toolbox profile opened with the diagram), toolboxPage (`PageName=1;` pairs to expand those pages and collapse others), frameString (frame title with substitution macros), swimlanes (`Lanes=n;Orientation=Horizontal;Lane1=...;`), styleex, pdata and showForeign (0 hides element namespaces). | Define each attribute and verify its effect. | P2 |
| FR-ELM-377 | styleex and pdata strings shall accept the keys: AdvancedConnectorProps, AdvancedElementProps, AdvancedFeatureProps, AttPkg, DefaultLang, ExcludeRTF, HandDraw, HideConnStereotype, HideQuals, NoFullScope, SeqTopMargin, ShowAsList (1 list, 2 Gantt, 3 Specification Manager, 4 Relationship Matrix), ShowMaint, ShowNotes, ShowOpRetType, ShowTests, SuppConnectorLabels, SuppressBrackets, TConnectorNotation (UML 2.1, IDEF1X, Information Engineering), TExplicitNavigability, VisibleAttributeDetail, Whiteboard, HideAtts, HideEStereo, HideOps, HideParents, HideProps, HideRel, HideStereo, OpParams, ShowCons, ShowIcons, ShowReqs, ShowSN, ShowTags, SuppCN, UseAlias, each as `Key=value;`. | Set `ShowAsList=1;`; the diagram opens as a list. | P2 |
| FR-ELM-378 | Custom diagram types shall be referable as `<DiagramProfile>::<Type>` in `_defaultDiagramType`, Quick Linker diagram filters and View Specifications. | Reference a custom type in a filter. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create Custom Diagram Profiles; Built-In Diagram Types; Attribute Values - styleex & pdata)

## 7.50 Toolbox profiles

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-379 | A Toolbox Profile shall be a profile diagram whose notes hold `Alias=<name>;Notes=<description>;` and optionally `RedefinedToolbox=<UML::page>;`, containing a Metaclass named ToolboxPage and one Stereotype per Toolbox page extending it, with the page caption in the Stereotype Alias and the page tooltip in its Notes; "elements" shall be a reserved alias word not shown in the title. | Create a profile with two pages. | P2 |
| FR-ELM-380 | Each attribute of a page Stereotype shall define one Toolbox item: the name is the namespaced type (`UML::Class`, or `<Profile>::<Stereotype>(UML::<Base>)` for profiled items), the Initial Value is the caption, and attribute order defines item order. | Add `SysML1.4::Block(UML::Class) = Block`. | P2 |
| FR-ELM-381 | Item names of the form `<TechnologyID>::<Pattern>(UMLPattern)` shall drop that Pattern with the Add Pattern dialog, `(UMLPatternSilent)` without it, and `<Category>::<Pattern>(UMLPattern)` shall drop model-based Patterns. | Add a Pattern item and drop it. | P2 |
| FR-ELM-382 | Page Stereotypes may define attributes Icon, ImagesOnly (no labels), isCollapsed (initially collapsed), isCommon (shown whenever another page of the same technology is current) and isHidden (hidden sub-menu page). | Set ImagesOnly; labels disappear. | P2 |
| FR-ELM-383 | A hidden sub-menu shall be a Stereotype named with the profile prefix, with isHidden=True and attributes `<Profile>::<Stereo>(UML::<Base>) = <label>` for each variant; a visible item whose attribute name equals the sub-menu Stereotype name shall show the sub-menu when dropped and create the chosen variant. | Drop "Class Object" and choose Interface. | P2 |
| FR-ELM-384 | Toolbox item icons shall come from the Stereotype's `icon` special attribute or, overriding it, from a Stereotype named like the item extending a ToolboxItemImage Metaclass with an Icon attribute (required for hidden sub-menu variants); otherwise the base type icon or a generic item icon is used; 16x16 bitmaps with RGB(192,192,192) transparent. | Assign a ToolboxItemImage icon. | P2 |
| FR-ELM-385 | Page order shall follow Z-order of the page Stereotypes when saved from a diagram (lower Z-order further down), or Browser order when saved from a Package. | Change Z-order and re-save; pages reorder. | P2 |
| FR-ELM-386 | `RedefinedToolbox=UML::<page>` shall replace that built-in page with the custom page when the technology is Active. | Redefine UML::Class and set Active. | P2 |
| FR-ELM-387 | Toolbox item names shall accept the UML element keys including ActivityInitial, ActivityPartition, AssociationElement, Boundary, CentralBufferNode, CollaborationOccurrence, DeploymentSpecification, DiagramLegend, DiagramNotes, DocumentArtifact, ExceptionHandler, ExecutionEnvironment, FlowFinalNode, ForkJoinH, ForkJoinV, InformationItem, InteractionFragment, InteractionState, InterruptibleActivityRegion, MessageEndPoint, MessageLabel, ObjectBoundary, ProvidedInterface, RobustBoundary, SequenceBoundary, SequenceControl, StateMachine, StateTimeLine, StructuredActivity, ValueTimeLine, every other UML element type name, and connector keys including AssociationClass, CallFromRecursion, CommunicationPath, ControlFlow, Generalization, InformationFlow, InterruptFlow, ObjectFlow, PackageImport, PackageMerge, ProfileApplication, Realization, RoleBinding, SelfMessage, TagValAssociation, TemplateBinding and every other UML connector type name. | Build a page using each listed key; each drops the right type. | P2 |
| FR-ELM-388 | Errors in Toolbox definitions shall be reported with the messages "Missing base type", "No profile found with id", "No stereotype ... found in profile" and "Unknown/Illegal base type". | Reference a non-existent Stereotype. | P2 |
| FR-ELM-389 | Users shall be able to pin technology Toolbox pages to the Toolbox (collapsed beneath the current pages) and unpin them, and an Active technology's pages shall replace the equivalent pinned built-in pages. | Pin a page. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create Toolbox Profiles; Toolbox Page Attributes; Create Hidden Sub-Menus; Assign Icons To Toolbox Items; Override Default Toolboxes; Elements Used in Toolbox pages; Connectors Used in Toolbox pages), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Diagram Toolbox)

## 7.51 Metamodel views

Metamodel views restrict a diagram's Toolbox and Quick Linker to a defined subset of elements and connectors.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-390 | Diagrams shall have an Applied Metamodel property selecting one of the views available for the diagram type (built-in or custom); the Toolbox and Quick Linker shall then offer only the view's exposed elements and connectors. | Apply "SysML 1.4 Views::Basic Blocks"; the Toolbox narrows. | P2 |
| FR-ELM-391 | A diagram option "Filter to Metamodel" shall fade elements not part of the applied view. | Enable it with a non-member element present. | P2 |
| FR-ELM-392 | Custom views shall be modeled in a profile as a View Specification element extending either a Class named after a built-in diagram type (for example Logical) or an abstract Stereotype named with the fully qualified profiled diagram type, with Exposes connectors to Metaclass elements (UML types) or Stereotype elements (profiled types; abstract when defined elsewhere). | Define MyProfile::MyView exposing Generalization, SysML Block and MyStereo. | P2 |
| FR-ELM-393 | Custom views shall appear in the New Diagram dialog under their base diagram type and be included in an MDG Technology through its profile. | Create a diagram from MyView. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Introducing the Metamodel Views; Built-in Metamodel Diagram View; Custom Metamodel Diagram View)

## 7.52 Metamodel constraints and the metamodel-based Quick Linker

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-394 | A «metarelationship» connector between two Stereotypes with tag `metaclass` naming a UML connector type shall make that connector type valid (and offered by the Quick Linker) between elements of those Stereotypes. | Model ServiceSpecification -> ServiceInterface with metaclass Usage. | P2 |
| FR-ELM-395 | A «stereotyped relationship» connector between Stereotypes or Metaclasses with tag `stereotype` (unqualified when defined in the same profile, fully qualified otherwise) shall make that stereotyped connector valid and offered by the Quick Linker between them. | Model ApplicationComponent -> ApplicationEvent with ArchiMate Assignment. | P2 |
| FR-ELM-396 | A «metaconstraint» connector with tag `umlRole` shall restrict the source Stereotype; supported values (case-sensitive): classifier, type (Ctrl+drop instance options), behavior, conveyed, slot (instance specification Properties stereotyped as the target), client, source, `end[0].role`, informationSource (connector source restriction for validation), supplier, target, `end[1].role`, informationTarget, realizingConnector, realizingActivityEdge, realizingMessage, typedElement, instanceSpecification, owner, class, activity, owningInstance (container restriction used for embedding and validation), ownedElement, ownedAttribute, ownedOperation, ownedParameter, ownedPort, annotatedElement and constrainedElement. | Constrain ActualCondition classifier to Condition; the Select dialog offers only «Condition». | P2 |
| FR-ELM-397 | Special Metaclass names in metamodel connectors shall be supported: `source` (target must match the source's exact Stereotype), `source.metatype`, `source.metatype.general`, `source.metatype.specific` and `source.metatype.both` (also allowing concrete generalized and/or specialized Stereotypes), `<profile_name>` (all concrete Stereotypes of a profile) and `<none>` (block inheritance of a connector from supertypes). [unverified exact semantics of each source.metatype variant] | Use `<none>` to suppress an inherited link. | P2 |
| FR-ELM-398 | Metaconstraint client and supplier restrictions shall be checked by model validation and reported as errors. | Draw an invalid FunctionControlFlow; validation flags it. | P3 |
| FR-ELM-399 | Metaconstraints defining instance creation shall list multiple instance Stereotypes in the Paste As dialog, but shall not affect Convert to Instance. | Define two type constraints; both are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Define Metamodel Constraints; Constraints on Meta-Constraint Connector; Metamodel Constraints and the Quick Linker)

## 7.53 Quick Linker definition (CSV format)

A Quick Linker definition is a CSV text stored in a Document Artifact named `QuickLink` inside a profile, listing the connectors and target elements offered when dragging the Quick Linker arrow from stereotyped elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-400 | The parser shall read records of 23 comma-separated fields in order A to W: Source Element Type, Source Stereotype Filter, Target Element Type, Target Stereotype Filter, Diagram Filter, New Element Type, New Element Stereotype, New Link Type, New Link Stereotype, New Link Direction, New Link Caption, New Link & Element Caption, Create Link, Create Element, Disallow Self Connector, Exclusive to Stereotype Filter + No Inherit from Metatype, Menu Group, Complexity Level, Target Must Be Parent, Embed Element, Precedes Separator (Leaf), Precedes Separator (Group), and a trailing filler column; lines starting with `//` shall be comments and quotes shall not be required. | Load the eight-record example from the guide and obtain the documented menus. | P2 |
| FR-ELM-401 | Source and target types may be prefixed `link:` to denote a connector as source or target, and a target may be `@<abstract Metaclass>` (for example `@Classifier`, `@NamedElement`) to match any specialization; a blank target matches dragging onto empty space. | Define a `link:ControlFlow` source row. | P2 |
| FR-ELM-402 | Stereotype filters may be fully qualified or local; a blank target Stereotype filter matches only unstereotyped targets. | Test both cases. | P2 |
| FR-ELM-403 | The Diagram Filter shall be a list of diagram type names each terminated by `;`, accept `<Profile>::<Type>`, `<Profile>::*` wildcards and `!<Type>` exclusions, and override the default "Filter to Toolbox" behaviour. | Exclude a diagram type; the entry disappears there. | P2 |
| FR-ELM-404 | New Link Direction shall accept directed, from, undirected, bidirectional and to, with to honouring the Association direction default; illegal combinations (for example bidirectional Generalization) shall be ignored. | Create links with each value. | P2 |
| FR-ELM-405 | Create Link and Create Element (True or blank) shall control creation of the connector and of a new element when dropped on empty space; Create Element overrides the target filters. | Toggle Create Element. | P2 |
| FR-ELM-406 | Exclusive to Stereotype Filter (True) shall suppress the unstereotyped type's Quick Linker entries for that source Stereotype, and a record with New Link Type `<none>` and this flag shall hide default entries without adding any. | Add `Class,quick,Interface,,,,,<none>,,,,,,,,TRUE,,0,,,,,`; default Class-Interface links disappear. | P2 |
| FR-ELM-407 | Complexity Level shall be a bitmask: 0 none; 4 skip unless source has no Stereotype; 8 skip unless target has no Stereotype; 16 treat source filter as a name filter; 32 treat target filter as a name filter and use New Element Stereotype as the new element's name; 64 treat source filter as a classifier name filter; 128 treat target filter as a classifier name filter and use New Element Stereotype as the classifier name of the new element, creating that classifier if absent; values add. | Use 192 and verify combined behaviour. | P2 |
| FR-ELM-408 | Menu Group shall place a new-element entry into the named submenu; Target Must Be Parent shall show the entry only when dragging from a child to its parent; Embed Element shall embed the new element in the target; the two separator flags shall add a separator after the entry in the menu or group. | Create an embedded Port via the Quick Linker. | P2 |
| FR-ELM-409 | Quick Linker definitions of all profiles in enabled technologies shall be merged, and definitions defined by metamodel constraints (section 7.52) shall be combined with CSV definitions. | Enable two technologies and see combined menus. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Quick Linker; Quick Linker Definition Format; Quick Linker Example; Hide Default Quick Linker Settings; Quick Linker Object Names; Add Quick Linker Definition To Profile)

## 7.54 Relationship table

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-410 | A Document Artifact named `relationship table` in a profile shall be parsed as an ArchiMate-style matrix: row 1 single-letter connector aliases (`a=Profile::Stereo;...`), row 2 element aliases (`Name=Profile::Stereo;...`), row 3 source element column headers, column 1 from row 4 target element row headers, and cells listing allowed connector letters; the result shall behave like equivalent stereotyped-relationship definitions. | Load a small table and test the Quick Linker. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Relationship Table)

## 7.55 Shape Scripts: language, editor and structure

A Shape Script is a small declarative drawing program attached to a Stereotype that replaces or decorates the notation of elements and connectors bearing it. Open Architect shall implement a fully compatible interpreter: every script accepted by EA 17.2 shall parse and render identically, so that MDG Technologies authored for EA display the same in Open Architect.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-411 | Open Architect shall implement a Shape Script interpreter for the language version labelled "EAShapeScript 1.0", stored per Stereotype in reference data and in profile `_image` attributes, in both plain text and the binary/base64 form used in EA profile and technology files. [unverified storage encoding] | Load a technology containing scripts; all decode and render. | P2 |
| FR-ELM-412 | The language shall be case-insensitive for keywords, shape names, attribute names, method names and query names, and shall accept `//` line comments and `/* */` block comments. | Write `SHAPE MAIN { RECTANGLE(0,0,100,100); }`; it renders. | P2 |
| FR-ELM-413 | The interpreter shall accept this grammar (alternatives written as "or"): Script ::= Shape*; Shape ::= ShapeType ShapeName ShapeBody; ShapeType ::= `shape` or `decoration` or `label`; ShapeBody ::= `{` AttributeAssignment* DrawingStatement* SubShape* `}`; AttributeAssignment ::= Attribute `=` Value `;`; DrawingStatement ::= IfElse or Method; IfElse ::= `if (` Query `)` `{` DrawingStatement* `}` followed optionally by `else` `{` DrawingStatement* `}`; Method ::= Name `(` Parameters `)` `;`. Attribute assignments must precede methods, and sub-shape definitions must come last. | Feed scripts violating the order; each is rejected with a parse error naming the line. | P2 |
| FR-ELM-414 | `else if` chains shall be accepted. | A three-way `if/else if/else` script renders the right branch. | P2 |
| FR-ELM-415 | A `return;` statement shall stop execution of the current shape. | Draw after `return`; nothing after it is drawn. | P2 |
| FR-ELM-416 | Element scripts shall recognise reserved shapes `shape main`, `shape label` (floating label), `decoration <identifier>` (16x16-unit decoration inside the element), `shape ChildElement` and `shape RelatedElement` (custom compartments); connector scripts shall recognise `shape main` (the line), `shape source`, `shape target`, and label shapes `shape lefttoplabel`, `middletoplabel`, `righttoplabel`, `leftbottomlabel`, `middlebottomlabel`, `rightbottomlabel` (also as `label <position>`). | Define each reserved shape and verify where it is drawn. | P2 |
| FR-ELM-417 | Any part not defined by the script shall be drawn with the default notation; a script containing only a decoration shall decorate the normal shape; an empty reserved shape shall suppress that part (for example an empty label shape removes the floating label). | Define only a decoration; the UML shape plus decoration is drawn. | P2 |
| FR-ELM-418 | Scripts shall not support loops, string manipulation, arithmetic or variables; such constructs shall be parse errors. | `x = 1 + 2;` is rejected. | P2 |
| FR-ELM-419 | A Shape Editor shall provide Format (EAShapeScript 1.0), Import from and Export to `.txt`, a code editor with completion of attributes, methods and queries (Ctrl+Space), a Preview panel, Refresh (parse and preview), Next Shape (cycle through main, decorations, labels, source and target in the preview) and OK. | Import a script, preview it and cycle shapes. | P2 |
| FR-ELM-420 | Using a Shape Script shall disable appearance commands made redundant by it; scripts shall not select fonts; scripts shall not apply to connectors drawn with the Bezier style; a diagram option shall turn off Shape Script rendering for that diagram. | Turn off scripts on one diagram; native notation returns. | P2 |
| FR-ELM-421 | Coordinates in drawing methods shall be percentages of the shape's bounding box (0 to 100) for scalable shapes and absolute pixels for non-scalable shapes and fixed regions, so that a scaled shape is pixel-identical to EA at every size and zoom. | Render a reference script at 100x100, 300x80 and 150% zoom and compare with EA screenshots. | P2 |
| FR-ELM-422 | Connector main-shape coordinates shall be laid out along the connector line, with x running from source (0) to target (100) and y perpendicular to the line, and segment line styles applied as described in FR-ELM-458. [unverified coordinate convention] | Render a reference connector script and compare with EA. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Shape Scripts; Getting Started With Shape Scripts; Shape Editor; Write Scripts; Reserved Names; Syntax Grammar)

## 7.56 Shape Script attributes

Attributes are assignments at the start of a shape body.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-423 | `bold` and `italic` (True/False, default False) shall render all print output of the shape in bold or italic. | Set bold; text renders bold. | P2 |
| FR-ELM-424 | `topAnchorOffset`, `bottomAnchorOffset`, `leftAnchorOffset` and `rightAnchorOffset` (int,int) shall offset an embedded element (such as a Port) from the corresponding edge of its parent by the given pixels. | `leftAnchorOffset=(10,0);` moves the Port 10 px right. | P2 |
| FR-ELM-425 | `dockable` (standard or off) shall make the shape dockable by default, not reversible from the Appearance menu. | Set dockable; elements snap. | P2 |
| FR-ELM-426 | `editableField` (alias, name, note, stereotype) shall make the current shape or sub-shape an in-place editable region for that property; for elements only. | Double-click the region to edit the name. | P2 |
| FR-ELM-427 | `endPointX` and `endPointY` (integers, default 0) shall define, for source and target shapes, the point where the connector line joins the end shape. | Offset the join point. | P2 |
| FR-ELM-428 | `fixedAspectRatio` (True) shall keep the shape's aspect ratio during resizing. | Resize; ratio is kept. | P2 |
| FR-ELM-429 | `h_align` (left, center, right) and `v_align` (top, center, bottom) shall position printed text and sub-shapes according to the layout type. | Set h_align center. | P2 |
| FR-ELM-430 | `layoutType` (leftright, topdown, border) shall control sub-shape layout (section 7.60). | See FR-ELM-471. | P2 |
| FR-ELM-431 | `noShadow` (True/False, default False) shall suppress the shape's shadow. | Set True; no shadow. | P2 |
| FR-ELM-432 | `orientation` (NW, N, NE, E, SE, S, SW, W) shall position a decoration within the element. | Place a decoration at SE. | P2 |
| FR-ELM-433 | `preferredHeight` and `preferredWidth` shall give the static size of border-layout N/S and E/W sub-shapes, the width of source and target connector shapes, and the space occupied by non-scalable leftright sub-shapes. | Set preferredHeight=20 for an N sub-shape. | P2 |
| FR-ELM-434 | `rotatable` (True/False, default True) shall control whether connector source and target shapes rotate with the line direction. | Set False; the end shape stays upright. | P2 |
| FR-ELM-435 | `scalable` (True/False, default True) shall control whether the shape scales with the glyph size or uses absolute pixel coordinates. | Set False; the shape keeps its pixel size. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Shape Attributes)

## 7.57 Shape Script drawing methods

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-436 | `addsubshape(name)`, `addsubshape(name, width, height)`, `addsubshape(name, width, height, xOffset, yOffset)` and `addsubshape(name, region)` (region N, E, S, W, CENTER for border layout) shall draw a sub-shape defined in the current shape. | Run the guide's four-ellipse topdown example and compare with EA. | P2 |
| FR-ELM-437 | `appendcompartmenttext(string)` shall append a line to the compartment named by the last `setcompartmentname`, and the compartment shall only be shown if text was appended. | Append two names; a compartment with two lines appears. | P2 |
| FR-ELM-438 | `arc(left, top, right, bottom, startX, startY, endX, endY)` shall draw an anticlockwise elliptical arc between the radial intersections of the start and end points. | `Arc(0,0,100,100,95,0,5,0)` matches EA. | P2 |
| FR-ELM-439 | `arcto(...)` with the same parameters shall draw a line from the current pen position to the arc start, draw the arc and move the pen to the arc end. | Path with arcto matches EA. | P2 |
| FR-ELM-440 | `bezierto(cp1x, cp1y, cp2x, cp2y, endX, endY)` shall draw a cubic Bezier curve from the pen position and update the pen. | Compare with EA. | P2 |
| FR-ELM-441 | `defsize(width, height)` (minimum 10 each) shall set the default element size, may differ between if/else branches, shall resize the element automatically when the evaluated value changes, and shall be used by Alt+Z (autosize). | Toggle a tag driving two defsize branches; the element resizes. | P2 |
| FR-ELM-442 | `drawnativeshape()` shall draw the element's normal notation, with later commands drawn on top; element scripts only. | Draw native then a decoration. | P2 |
| FR-ELM-443 | `drawparentshape()` shall draw the shape defined by the parent Stereotype, or behave as drawnativeshape when none exists. | See FR-ELM-362. | P2 |
| FR-ELM-444 | `drawcomposeddiagram()` shall draw the element's composite child diagram at natural size inside a CENTER border sub-shape chain (section 7.60). | Show a composed diagram. | P2 |
| FR-ELM-445 | `ellipse(left, top, right, bottom)` shall draw an ellipse filled with the fill colour and outlined with the pen. | Compare with EA. | P2 |
| FR-ELM-446 | `startpath()`, `endpath()`, `fillpath()`, `strokepath()` and `fillandstrokepath()` shall define a path from moveto/lineto/arcto/bezierto commands and fill, stroke, or fill then stroke it. | Draw the guide's triangle decoration. | P2 |
| FR-ELM-447 | `startcloudpath(puffWidth = 30, puffHeight = 15, noise = 1.0)` shall start a path whose segments are drawn as cloud-like puffs with the given spacing and randomization, deterministic per element so that redraws are stable. [unverified determinism in EA] | Draw a cloud and compare shape style with EA. | P2 |
| FR-ELM-448 | `getdefaultfillcolor()` and `getdefaultlinecolor()` shall return the default fill and line colours for the element (type-specific when "Use Element Group Style" is set). | Use as setfillcolor arguments. | P2 |
| FR-ELM-449 | `hidelabel(label)` and `showlabel(label)` shall hide or reveal connector labels lefttoplabel, leftbottomlabel, middletoplabel, middlebottomlabel, righttoplabel, rightbottomlabel. | Hide middletoplabel. | P2 |
| FR-ELM-450 | `image(imageId, left, top, right, bottom)` shall draw an image from the model Image Manager by name; names of the form `<TechnologyID>::<name>.<ext>` shall resolve to images supplied by a technology. | Draw a technology image. | P2 |
| FR-ELM-451 | `moveto(x, y)` shall move the pen; `lineto(x, y)` shall draw from the pen to the point and move the pen. | Draw a line. | P2 |
| FR-ELM-452 | `polygon(centerX, centerY, sides, radius, rotation)` shall draw a regular polygon. | `Polygon(50,50,3,50,0)` matches EA. | P2 |
| FR-ELM-453 | `print(text)`, `println(text)` (adds a line break) and `printwrapped(text)` (wraps to the shape width) shall print text with property substitution (section 7.59) in the user-chosen font; `printifdefined(property, truePart[, falsePart])` shall print truePart when the property exists and is non-empty, otherwise falsePart. | Print `#NAME#` wrapped. | P2 |
| FR-ELM-454 | `rectangle(left, top, right, bottom)` shall draw a rectangle; `roundrect(left, top, right, bottom, cornerWidth, cornerHeight)` shall draw a rounded rectangle whose corner size is absolute and does not scale. | Compare with EA. | P2 |
| FR-ELM-455 | `setattachmentmode(mode)` shall make connectors attach anywhere on the edge ("normal") or at edge mid-points ("diamond") depending on rectangle notation. | Use "diamond"; connectors attach at mid-points. | P2 |
| FR-ELM-456 | `setcompartmentname(name)` shall set the current custom compartment name (punctuation stripped when saved; newlines not allowed) and, if called after text was appended, clear that text. | Set the name after appending; text is cleared. | P2 |
| FR-ELM-457 | `setdefaultcolors()` shall reset brush and pen to defaults or user-defined colours. | Change colours then reset. | P2 |
| FR-ELM-458 | `setfillcolor(r, g, b)` or `setfillcolor(color)`, `setpencolor(r, g, b)` or `setpencolor(color)`, `setpen(r, g, b, width)` or `setpen(color, width)`, `setpenwidth(width)` (1 to 5) and `setlinestyle(style)` (solid, dash, dot, dashdot, dashdotdot, double for connectors) shall set drawing state; pen settings shall not affect text; setfillcolor shall override all other colour definitions of the element; on multi-segment connectors the first used line style shall apply to all segments except the centre segment, which uses the second. | Run the guide's three-style Dependency script and compare with EA. | P2 |
| FR-ELM-459 | `setfixedregion(xStart, yStart, xEnd, yEnd)` shall define a connector region whose sub-shape is not rescaled with the connector length or orientation. | Draw a fixed annotation on a long connector. | P2 |
| FR-ELM-460 | `setfontcolor(r, g, b)` or `setfontcolor(color)` shall set the text colour for subsequent print commands. | Print red text. | P2 |
| FR-ELM-461 | `setorigin(relativeTo, xOffset, yOffset)` shall position a floating label relative to the main shape, relativeTo being N, NE, E, SE, S, SW, W, NW or CENTER and offsets in pixels (may be negative). | Place a label at SW. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Drawing Methods; Example Scripts; Show Composite Diagram)

## 7.58 Shape Script colour queries and conditional queries

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-462 | Colour queries usable wherever a colour argument is accepted shall be: `getUserFillColor()`, `getUserBorderColor()`, `getUserFontColor()`, `getUserPenSize()` (the values the base object would have from, in decreasing precedence, format toolbar, Appearance (F4) and preferences), `getDefaultFillColor()`, `getDefaultLineColor()` and `getStatusColor()` (status colour, or user fill colour when none applies); user colours shall not be shown in the editor preview. | `setfillcolor(getuserfillcolor())` keeps the user's fill. | P2 |
| FR-ELM-463 | `HasTag(name)` shall be true when the tag exists with a non-empty value; `HasTag(name, value)` shall be true when the tag's value equals value, and also when the tag is missing and value is empty. | Test all three cases. | P2 |
| FR-ELM-464 | `HasProperty(name)` shall be true when the property exists; `HasProperty(name, value)` shall be true when it equals value, where value may be a comma-separated list of alternatives; names include system properties, custom properties, «diagram property» options and `#ADDIN:...#` expressions. | `HasProperty("Type","Class,Action,Activity,Interface")` is true for an Action. | P2 |
| FR-ELM-465 | Inside `shape ChildElement`, queries and substitutions shall evaluate against each child element in turn; inside `shape RelatedElement` against each connector and the element at its other end, with properties `Connector.Type`, `Element.IsTarget`, `Element.IsSource`, `Element.Type`, `Element.Name`, `Element.Stereotype` and the other element properties prefixed `Element.`. [unverified full prefix list] | Run the guide's realizedInterfaces example. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Color Queries; Conditional Branching; Query Methods; Add Custom Compartments to Element)

## 7.59 Shape Script property substitution

Print commands substitute `#property#` macros. Tagged Values are read as `#TAG:<name>#`; custom properties by name.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-466 | Print commands shall substitute `#<property>#` with the property value, `#TAG:<name>#` with a Tagged Value (RefGUID tags printing the referenced name), and `#<custom property>#` with a custom property, case-insensitively. | Print `#TAG:condition#`. | P2 |
| FR-ELM-467 | `#ADDIN:<addin>,<function>,<param>[,<param>...]#` shall call the named add-in function and substitute its returned string, also usable inside HasProperty. | A test add-in returns "OK"; it is printed. | P4 |
| FR-ELM-468 | Element scripts shall support the properties: actualname, alias, author, bookmark, bookmarkvalue, cardinality, classifier, classifier.actualname, classifier.alias, classifier.metatype, classifier.name, classifier.stereotype, classifier.type, complexity, concurrency, datecreated, datemodified, diagram.author, diagram.handdrawn, diagram.mdgtype, diagram.mdgview, diagram.name, diagram.stereotype, diagram.type, diagram.version, ES, haslinkeddocument, hiddenparents, incomingedge (none, left, right, top, bottom, multiple), isabstract, isactive, iscomposite, isdrawcompositelinkicon, isembedded, isinparent, isleaf, islocked, isroot, isspec, istagged, isvisible, keywords, language, metatype, multiplicity, name, notes, notesvisible, outgoingedge, packagename, packagepath, package.stereotype, parentedge (left, right, top, bottom), parent.metatype, partition (vertical, horizontal), persistence, phase, priority, propertytype, propertytype.alias, propertytype.metatype, propertytype.name, propertytype.stereotype, qualifiedname, rectanglenotation, scope, showcomposeddiagram (True/False), SS, status, stereotype, stereotypehidden, subtype, type, version, visibility. | A test script prints each property for a prepared element and the output matches the expected values table. | P2 |
| FR-ELM-469 | `name` shall honour "Use Alias if Available" while `actualname` shall not; `SS` and `ES` shall return the configured start and end stereotype delimiters. | Enable aliases and print both. | P2 |
| FR-ELM-470 | Connector scripts shall support the properties: actualname, alias, diagram.author, diagram.connectornotation, diagram.handdrawn, diagram.mdgtype, diagram.mdgview, diagram.name, diagram.stereotype, diagram.type, diagram.version, direction, effect, ES, guard, isroot, isleaf, name, rotationdirection (up, down, left, right), source.actualname, source.aggregation, source.alias, source.changeable, source.constraints, source.element.name, source.element.stereotype, source.metatype, source.metatype.general, source.metatype.specific, source.metatype.both, source.multiplicity, source.multiplicityisordered, source.name, source.qualifiers, source.rectanglenotation, source.stereotype, source.targetscope, SS, stereotype, the same target.* set, triggers, type, weight. | A test connector script prints each property and the output matches the expected table. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Display Element/Connector Properties)

## 7.60 Sub-shapes, custom compartments and composed diagrams

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-471 | layoutType leftright shall place sub-shapes side by side from left; topdown shall stack them from top; border shall place each sub-shape in one of the regions N, E, S, W, CENTER (one per region), E/W sub-shapes requiring preferredWidth and N/S sub-shapes preferredHeight, those sizes being static. | Render the guide's border example with padding and compare with EA. | P2 |
| FR-ELM-472 | Sub-shapes shall be nestable to any depth and each may set its own attributes, layout and drawing. | Render a three-level nested script. | P2 |
| FR-ELM-473 | `shape ChildElement` shall add custom compartments built from child elements (visible by default, hideable through compartment visibility), including children not on the diagram, and `IsVisible` shall allow listing only children not shown on the diagram. | Run guide examples 1 to 3. | P2 |
| FR-ELM-474 | `shape RelatedElement` shall add custom compartments built from connected elements that are not on the same diagram (hidden by default, enabled through compartment visibility). | Run guide examples 4 and 5. | P2 |
| FR-ELM-475 | When `shape main` is kept alongside ChildElement or RelatedElement, it shall call drawnativeshape() to draw the element normally. | Colour the parent red and keep compartments. | P2 |
| FR-ELM-476 | Each custom compartment shall be linkable to a Note through "Create Linked Note" on a compartment entry (closes the compartment and adds a Note) or by linking a Note to the element feature type named after the compartment; the Note shall update when the compartment content changes. | Create a linked Note for "Parts". | P2 |
| FR-ELM-477 | When the element's "Show Composite Diagram in Compartment" option is selected, `HasProperty("ShowComposedDiagram","true")` shall be true and `drawcomposeddiagram()` shall draw the child diagram, but only when every enclosing sub-shape is placed in the CENTER region; otherwise the diagram shall not be drawn; the element shall not be resizable below the composed diagram size. | Run the guide's valid and invalid nesting examples. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Sub-Shapes; Add Custom Compartments to Element; Show Composite Diagram)

## 7.61 Shape Script conformance testing

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-478 | The project shall maintain a Shape Script conformance suite containing every example script in the 17.2 guide (basic shapes, decorations, labels, connectors, rotation direction, return statement, editable fields, attachment mode, cloud path, custom compartments, composed diagram) plus scripts from the technologies shipped with Open Architect, each with reference renderings produced independently from public EA output; every script shall render within a per-pixel tolerance defined in the rendering chapter. [reference renderings must be produced without copying Sparx assets] | Run the suite in CI; all cases pass. | P2 |
| FR-ELM-479 | Scripts that EA rejects shall be rejected with an error message naming the line and the offending token, and an element with an invalid script shall fall back to its native notation. | Load a broken script; the element is drawn natively and an error is logged. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Example Scripts)

## 7.62 MDG Technology Wizard and MTS files

An MDG Technology bundles profiles, diagram and Toolbox profiles, Patterns, Tagged Value Types, code modules, transforms, templates, scripts, images, layouts, views and searches into one XML file. The MDG Technology Wizard builds it, optionally recording the choices in an MDG Technology Selection (`.mts`) file for regeneration.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-480 | A Generate MDG Technology File command (Specialize > Technologies > Publish Technology) shall start a wizard whose first choice is: create without an MTS file, create a new MTS file, or open an existing MTS file; when an existing MTS file is used, the user shall be asked whether to save changes to it or to a new MTS file. | Run the wizard with a new MTS file. | P2 |
| FR-ELM-481 | The Create page shall collect Filename (target `.xml`), ID (unique, at most 12 characters), Version, optional Icon (16x16 bitmap, 16 or 24-bit), optional Logo (64x64 or 100x100 bitmap), optional URL, optional Support address and Notes. | Enter a 13-character ID; it is rejected. | P2 |
| FR-ELM-482 | The Contents page shall offer checkboxes for Profiles, Patterns, Diagram Types, Toolboxes, Tagged Value Types, Code Modules, MDA Transforms, Document Report (RTF) Templates, Linked Document Templates, Images, Scripts, Workspace Layouts, Model Views and Model Searches, and for each checked item run its selection page. | Check all and step through every page. | P2 |
| FR-ELM-483 | Profile, Pattern, Diagram Profile and Toolbox Profile pages shall each choose a directory and move files between Available Files and Selected Files with single and all-move buttons; the Profiles page shall warn not to select diagram or Toolbox profiles there. | Select two profiles. | P2 |
| FR-ELM-484 | The Tagged Value Types page shall move model Tagged Value Types between Available and Selected lists, showing the name, description and definition of the highlighted type. | Select a type. | P2 |
| FR-ELM-485 | The Code Modules page shall list each code language defined in the model with checkboxes Product, Data Types, Code Grammar and Code Templates and a Code Options button selecting an XML options file. | Include a custom language. | P3 |
| FR-ELM-486 | The DDL page shall list database products with a DDL checkbox and a Datatypes checkbox each; the Transform Modules page shall list MDA transformation templates; the RTF Report Templates, Linked Document Templates, Images (with preview), Scripts, Workspace Layouts, Model Views and Model Searches pages shall list the model's user-defined items with checkboxes. | Include one item of each kind. | P3 |
| FR-ELM-487 | The Finish page shall summarise the content and offer "Save to MTS" when an MTS file is in use; Finish shall write the technology file. | Finish and inspect the generated file. | P2 |
| FR-ELM-488 | The MTS file shall be XML with root `MDG.Selections`, recording every wizard choice, and shall be hand-editable to add `ModelValidation` and `ModelTemplates` blocks (section 7.64) that the wizard carries into the technology on regeneration. | Add a ModelTemplates block and regenerate; templates appear in the Model Builder. | P2 |
| FR-ELM-489 | Included Model Views shall not store Favorite Packages; Model Searches defined in SQL shall be required to select `ea_guid AS CLASSGUID` and the object type, and searches used by included views shall be flagged if not also included. [unverified flagging] | Include a view without its search; a warning appears. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create MDG Technology File; Add a Profile; Add a Pattern; Add a Diagram Profile; Add a Toolbox Profile; Add Tagged Value Types; Add Code Modules; Add Database Datatypes; Add MDA Transforms; Add Document Report Templates; Add Linked Document Templates; Add Images; Add Scripts; Add Workspace Layouts; Add Model Views; Add Model Searches; Working with MTS Files)

## 7.63 MDG Technology file structure

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-490 | Open Architect shall read and write MDG Technology XML files compatible with EA: root `MDG.Technology` (version attribute) with `Documentation` (id, name, version, notes, infoURI, supportURI, icon, logo) and sections `UMLProfiles`, `DiagramProfile`, `UIToolboxes`, `TaggedValueTypes`, `CodeModules`, `ModelTemplates`, `Patterns`, `Scripts`, `ModelSearches`, `ModelViews`, `Images`, `RTFTemplates`, `LinkedDocumentTemplates`, `WorkspaceLayouts`, `Transforms`, `DDLs` and `ModelValidation`, embedding binary content (images, scripts, templates) in base64 (`dt:dt="bin.base64"`). [unverified exact element names other than those quoted in the guide] | Round-trip three EA-published technologies; EA loads the output and behaves identically. | P2 |
| FR-ELM-491 | A technology file shall be able to carry perspectives (workspace perspectives) and model frameworks when produced from a modeled MDG Technology. [unverified] | Import a modeled technology with a perspective. | P2 |
| FR-ELM-492 | Technologies may embed code options as an XML document with root `CodeOptions` and `CodeOption name="..."` children, supporting at least ConstructorName, CopyConstructorName, DefaultExtension, DefaultSourceDirectory, DestructorName, Editor, HasImplementation, ImplementationExtension, ImplementationPath and PackagePathSeparator; the options shall be shown and editable in preferences once the language is active. [unverified names ConstructorName, DestructorName, PackagePathSeparator] | Load a language with `DefaultExtension=.h` and `HasImplementation=true`; generation writes .h and .cpp. | P3 |
| FR-ELM-493 | Technology content (profiles, Toolboxes, diagram types, Quick Linker data, Tagged Value Types, Patterns, images, scripts, templates, searches, views, layouts, model templates, validation configuration) shall become available when the technology is enabled and disappear when it is disabled, without restarting. | Disable a technology; its diagram types vanish from New Diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Create MDG Technology File; Define Code Options; Add Import/Export Scripts; Manage MDG Technologies)

## 7.64 Advanced technology content: validation, model templates, import and export scripts

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-494 | An MTS `ModelValidation` block containing `RuleSet name="..."` entries (rule-set IDs without spaces, including built-in IDs such as `MVR7F0001`) shall act as a white-list of enabled rule sets, or as a black-list when `isBlackList="true"`; the configuration shall apply while the technology is Active, and the default (no active technology) shall enable all rules. | Activate a technology that black-lists a rule; validation skips it. | P3 |
| FR-ELM-495 | An MTS `ModelTemplates` block with `Model` entries (`name`, `location` relative to the ModelPatterns folder, in a subfolder, beside the technology file, or absolute; `icon` index; `isFramework` true (never strip GUIDs), optional (prompt) or false (always strip, default); `groupName`) shall add model templates to the Model Builder, each with a same-named `.rtf` description file. | Add a template; it appears with its description. | P2 |
| FR-ELM-496 | The `Technology` element of an MTS file shall accept `categoryList` (custom category names or one built-in category such as Business) and `categoryMappings` (`Group=Category;` pairs) to place model templates in Model Builder categories. | Map two groups to two categories. | P2 |
| FR-ELM-497 | Technologies shall be able to carry Publish and Import scripts: scripts whose `type` is `Publish-<format>` or `Import-<format>` containing an XSLT 1.0 stylesheet, exposed as named options in the model exchange commands, transforming exported XMI into another format or an external format into importable XMI. | Add a Publish script; the export menu offers it and produces transformed output. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Define Validation Configuration; Incorporate Model Builder Templates; Add Import/Export Scripts)

## 7.65 Deploying and managing technologies

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-498 | On start-up the application shall load technologies from: built-in technologies (Basic UML 2, Core Extensions and the technologies shipped with Open Architect), the installation `MDGTechnologies` folder, the per-user application data `MDGTechnologies` folder, technologies imported into the model's Resources tab, user-registered folder paths and URLs, and add-ins that supply technologies. | Place a file in each location; all load. | P2 |
| FR-ELM-499 | A Manage Technologies dialog shall list all available technologies alphabetically with an Enabled checkbox each, show for the selected technology its version, location (internal, install folder file name, or file name followed by "(in APPDATA)") and description, and provide All, None, Set Active, Advanced, Remove (model-imported only), OK and Cancel, plus an option to hide disabled technologies (default hide). | Disable and re-enable a technology. | P2 |
| FR-ELM-500 | Enabling a technology shall add its profile to the profile selector, add its Toolbox pages to Toolbox search, and add its diagram types to the New Diagram dialog; disabling shall remove its pages, diagram types and Quick Linker entries. | Enable SysML; SysML diagram types appear. | P2 |
| FR-ELM-501 | Exactly one technology may be Active (marked with an asterisk; Set Active also enables it); the Active technology's validation configuration shall apply, its Toolbox pages shall override parallel built-in pages, and its Stereotype redefinitions shall be used. | Set ICONIX Active; its pages replace UML Class pages. | P2 |
| FR-ELM-502 | Users shall be able to disable Basic UML 2 and Core Extensions to work only with selected technologies; None shall warn that these must be re-enabled for UML pages and diagram types. | Disable Basic UML 2; UML diagram types disappear. | P2 |
| FR-ELM-503 | The Advanced dialog shall list remote technology locations and support Add Path (folder browser), Add URL (text entry) and Remove. | Add a URL serving a technology file; it loads. | P2 |
| FR-ELM-504 | Import Technology (Resources tab > MDG Technologies) shall read a technology file showing its name, version and notes, and import it either To User (application data folder; prompt to overwrite; restart required) or To Model (stored in the repository for all users); metafiles referenced by the technology shall be read from its folder, and Model Patterns shall require their XML and RTF files in the ModelPatterns folder. | Import To Model; another user of the repository sees it. | P2 |
| FR-ELM-505 | Changing enablement or paths shall reload technologies on OK without restarting the application. | Disable a technology and see immediate effect. | P2 |
| FR-ELM-506 | Remove Technology on a model-imported technology shall delete it from the Resources tab and the model. | Remove it. | P2 |
| FR-ELM-507 | Loading large technologies shall not block the user interface; load progress and errors (duplicate IDs, malformed XML) shall be reported in the system output. | Load a 20 MB technology. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (MDG Technologies; Work with MDG Technologies; Manage MDG Technologies; Access Remote MDG Technologies; Import MDG Technologies to Model; Deploy An MDG Technology)

## 7.66 Required technologies per model

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-508 | Model options shall have an MDG Technologies page listing all accessible technologies alphabetically with Required and Disabled checkboxes (default clear) and All and None buttons for Required. | Mark one technology Required. | P2 |
| FR-ELM-509 | When opening a model, a Required technology that is not installed shall prevent opening with a message naming it; a Required technology that is installed but disabled shall be enabled for this model only; a Disabled technology shall be disabled for this model only. | Open the model on a machine lacking the technology; opening is refused. | P2 |
| FR-ELM-510 | With security enabled, changing Required and Disabled shall need the "Configure Project Requisites" permission. | Try as an unprivileged user. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Specify Required MDG Technologies)

## 7.67 Viewpoint files and modeled technologies

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-511 | A Package stereotyped «mdg technology» containing profile Packages shall be generatable into an MDG Technology inside the model without the wizard (modeled MDG Technology). [unverified generation trigger] | Generate a technology from a modeled Package. | P2 |
| FR-ELM-512 | Exporting a Package or View containing «mdg technology» and/or «workspace perspective» Packages, model frameworks and model add-ins shall write a Viewpoint file (`.ssviewpt`, XML). | Export a viewpoint. | P2 |
| FR-ELM-513 | Importing a Viewpoint file into a model, Package or View that contains no such Packages shall recreate the Package structure, generate and activate the modeled technologies, and make the perspectives and model add-ins available. | Import into a fresh model; the technology is active. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Viewpoint Files - Export and Import of Modeled MDG Technologies)

## 7.68 Profile helpers

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-514 | A Profile Helpers Toolbox page shall provide Add Stereotype, Add Diagram Extension, Create Custom Toolbox, Add Toolbox Page and hidden sub-menu helpers, each opening a dialog that creates the Stereotype, Metaclass, Extension, attributes and notes required by sections 7.42 to 7.50 without manual modeling. | Create a Stereotype, a diagram type and a Toolbox with the helpers and publish them; the technology works. | P2 |
| FR-ELM-515 | An Edit with Profile Helper context command on Stereotype elements shall reopen the helper dialog populated from the existing model, and edits shall update the Stereotype and its Metaclass. | Edit a helper-created Stereotype. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Using the Profile Helpers; Create Stereotype Profiles using Profile Helpers; Edit a Stereotype Element; Create Diagram Profiles using the Profile Helpers; Create Toolbox Profiles using the Profile Helpers; Create Hidden Sub-Menus using the Profile Helpers)

## 7.69 Add-in hooks related to model extension (reference)

The add-in interface is specified in the automation chapter. This section lists the hooks this chapter depends on.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-516 | An add-in shall be able to supply technologies through an `EA_OnInitializeTechnologies` broadcast returning technology XML. | A test add-in returns a technology; it is listed as add-in supplied. | P4 |
| FR-ELM-517 | AddinBroadcast tags shall call the add-in's tag edit broadcast for elements, attributes and connectors (EA_OnElementTagEdit, EA_OnAttributeTagEdit, EA_OnConnectorTagEdit) passing the tag value and notes for editing. [unverified broadcast names] | Edit an AddinBroadcast tag; the add-in receives the call. | P4 |
| FR-ELM-518 | Model validation shall call add-in rule categories and rules defined through `Project.DefineRuleCategory` and `Project.DefineRule`, listing them on the validation configuration dialog. [unverified method names except DefineRuleCategory] | Register a rule; it appears and runs. | P4 |
| FR-ELM-519 | The automation interface shall expose Linked Document operations GetLinkedDocument, SaveLinkedDocument(filename), LoadLinkedDocument(filename) and DeleteLinkedDocument on elements. | Call each from a script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Deploy An MDG Technology; Predefined Structured Types; Define Validation Configuration), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Linked Documents)

## 7.70 Model Patterns: publishing

A Pattern is a reusable group of elements and connectors saved from a diagram as an XML file, or into a DiagramPattern Artifact inside the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-520 | Publish Diagram as Pattern shall open a dialog with Pattern Name, Filename (`.xml` path), Category (required), Version, Notes and, per element, Actions checkboxes Create, Merge, Instance and Type, and a per-element Edit dialog to rename the element and add comments describing its role. | Publish a 3-element diagram with Merge allowed on one element. | P2 |
| FR-ELM-521 | Publishing shall be refused for Sequence diagrams, shall omit conveyed and realized Information Flow data, and shall require "Manage Diagrams" permission when security is enabled. | Try to publish a Sequence diagram. | P2 |
| FR-ELM-522 | Save Selected Elements as Pattern shall save the selected diagram elements into a «DiagramPattern» Artifact, with Save Using (New Artifact, Existing Artifact, Selected Artifact), Name (default `<diagram name>_Pattern`) and Save To Package. | Save three elements into a new Artifact. | P2 |
| FR-ELM-523 | Pattern XML files shall be compatible with EA's pattern file format, so that Patterns published by EA apply in Open Architect and vice versa. [unverified format details] | Apply an EA-published Pattern. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Design Patterns; Publish a Pattern; Save a Pattern as an Artifact)

## 7.71 Model Patterns: importing and applying

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-524 | Resources tab > Patterns > Import Model Pattern shall import a Pattern XML file either into the model or into the user application data location, placing it in the category named in the file (creating the category if needed). | Import a Pattern into the model. | P2 |
| FR-ELM-525 | Patterns shall be applied by dragging from the Resources tab onto a diagram, by Add Pattern to Diagram on the Pattern, or by a Toolbox Pattern item, and View Pattern Details shall show the Pattern read-only. | Apply by each method. | P2 |
| FR-ELM-526 | The Add Pattern dialog shall list Pattern Elements with an Action per element (Create, Merge, Instance or Type as permitted) and a Default value editable through an Edit button (for Create a new name, for Merge an existing element chosen through Select Classifier, optionally limited to a namespace), a Preview, a Use Auto Names option and an Element Notes panel. | Apply with one element merged into an existing Class. | P2 |
| FR-ELM-527 | Create shall add a new copy of the Pattern element; Merge shall merge the Pattern element into a chosen existing element (FR-ELM-187); Instance shall create an Object classified by a chosen element; Type shall type a Port or Part by a chosen element. | Apply with each action and verify the result. | P2 |
| FR-ELM-528 | Import as Package Fragment shall disable element editing and Use Auto Names, and create a new Package and diagram named after the Pattern under the selected Package, importing the Pattern there. | Apply as fragment. | P2 |
| FR-ELM-529 | Applying a Pattern shall create new GUIDs for created elements and diagram objects and preserve their layout relative to the drop point. | Apply twice; GUIDs differ. | P2 |
| FR-ELM-530 | Dragging a «DiagramPattern» Artifact onto a diagram in graphical view (not specification, Gantt or list view) shall generate its elements and connectors, requiring "Update Diagrams" permission when security is enabled. | Drag the Artifact onto a diagram. | P2 |
| FR-ELM-531 | Operation behaviour code stored in Pattern elements shall be carried into created operations. | Apply a Pattern with behaviour code; generated code contains it. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Import a Model Pattern; Use a Pattern; Add Pattern Dialog; Save a Pattern as an Artifact), https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Behavior Code)

## 7.72 Gang of Four Patterns and technology Patterns

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-532 | Open Architect shall ship a Gang of Four Patterns technology, enabled through Manage Technologies, providing the 23 design patterns (creational: Abstract Factory, Builder, Factory Method, Prototype, Singleton; structural: Adapter, Bridge, Composite, Decorator, Facade, Flyweight, Proxy; behavioural: Chain of Responsibility, Command, Interpreter, Iterator, Mediator, Memento, Observer, State, Strategy, Template Method, Visitor) as Patterns in the Resources tab and on technology Toolbox pages, authored originally from the public pattern literature. | Enable it and apply Observer. | P2 |
| FR-ELM-533 | Any technology may provide Patterns that appear in the Resources tab and its Toolbox pages when it is enabled. | Enable a technology with Patterns. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf (Import a Model Pattern - Patterns in MDG Technologies), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Add a Pattern)

## 7.73 Model Builder (model wizard) mechanics

The Model Builder creates model structures from model template Patterns, grouped by Perspective. The catalogue of templates is defined per language in other chapters; this section covers the mechanism.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-534 | A Model Builder (Ctrl+Shift+M; also from a Package context menu and the Browser caption menu) shall be displayable as a dialog or a main-view page, optionally on start-up. | Open it each way. | P2 |
| FR-ELM-535 | The builder shall list Pattern groups and Patterns for the selected Perspective (default the active Perspective, with All and Active choices, not changing the global Perspective), filterable by a text filter, and show the Pattern's description (from its paired RTF file) and diagram preview. | Filter on "Glossary". | P2 |
| FR-ELM-536 | Create Model shall import the selected Pattern(s) (multi-select with Ctrl) under the chosen parent Package, reporting problems in the system output; options shall be Parent (change via navigator), Combine with Parent (import content into the Package instead of a new child Package, not allowed for root nodes) and Customize Pattern on import (Select Packages dialog with checkboxes, where clearing a Package clears its children and selecting one selects its ancestors). | Create a model with only two of five Packages. | P2 |
| FR-ELM-537 | Model templates shall respect isFramework when stripping GUIDs (FR-ELM-495). | Apply a framework template twice; GUIDs are kept per the setting. | P2 |
| FR-ELM-538 | Technologies shall add their model templates under a Specialized category or their own categories. | Enable a technology with templates. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/model-wizard.pdf (The Model Builder; Customize Model Content), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Incorporate Model Builder Templates)

## 7.74 Linked Documents and Document Artifacts

A Linked Document is a rich text document attached to an element (at most one per element). Document Artifacts are elements whose purpose is to host one Linked Document so that one element can be associated with several documents.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-539 | Every element shall be able to own at most one Linked Document, created from a blank page based on the Normal style template or from a Linked Document template, and an element owning one shall display a document marker at its bottom-right on diagrams (diagram option "Linked Document Icon"). | Create one; the marker appears. | P3 |
| FR-ELM-540 | A Document Artifact element (Documents Toolbox page) shall open its Linked Document on double-click; several Document Artifacts may be connected to or nested under one element. | Attach two Document Artifacts to one Class. | P3 |
| FR-ELM-541 | A Linked Document shall be editable in a Linked Document Editor main view (opens in edit mode) and in a dockable Document window that follows the selection in read mode and locks to its element while in edit mode. | Switch elements while editing; the Document window stays on the edited element. | P3 |
| FR-ELM-542 | The Document window menu shall offer Edit Mode, Lock Element, Reload, Find in Project Browser, Find in Diagrams, Fixed Zoom (75%, 100%, 125%, 150%, 200%, custom 10% to 500%, remembered), Toggle Page Border, Find Elements with Linked Documents, Find Elements with Linked Documents Modified Recently (default seven days), Delete Linked Document (with confirmation) and Print; the menu caption shall show "[Locked]" for locked elements and an asterisk for unsaved changes. | Use each command. | P3 |
| FR-ELM-543 | Clear Document (New from Template) shall show a New Linked Document from Template dialog with a Template list and an option to show it on every document creation. | Create from a template. | P3 |
| FR-ELM-544 | Linked Documents shall be importable from and exportable to RTF and DOCX files (Save as / Export to File), and replaceable by import after deleting. [unverified DOCX support in EA] | Import an RTF file into a Linked Document. | P3 |
| FR-ELM-545 | Linked Documents shall be includable in generated reports when the report template enables Linked Documents, and model searches shall find elements with Linked Documents. | Generate a report including a Linked Document. | P3 |
| FR-ELM-546 | An Artifact linked to a report Package or Model Document shall offer "Create Document" to generate a virtual document as its Linked Document. | Generate it. | P3 |
| FR-ELM-547 | Creating and editing Linked Documents shall be available in every edition-equivalent configuration of Open Architect. | Verify in the default build. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Linked Documents; Create Document Artifact; Create Linked Document on an Element; Edit Linked Documents; Linked Documents in the Document Window; Replace or Delete Linked Documents)

## 7.75 Linked Document editor

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-548 | The editor shall support character formatting (font face, size, bold, italic, underline variants, strike-through, colour, highlight, superscript, subscript, small caps), paragraph formatting (alignment, indents, spacing, borders, shading, bullets and numbering, tab stops, keep-together and page-break control) and named styles from the Normal style template, with a style sheet editor. | Apply each format and save. | P3 |
| FR-ELM-549 | The editor shall support tables (insert, merge and split cells, borders, shading, column widths, header rows), section and column breaks, page breaks, repagination, headers and footers, footnotes and endnotes, a table of contents, frames, drawing objects, images and embedded OLE-style objects where supported by the platform. | Build a document with each construct and round-trip it. | P3 |
| FR-ELM-550 | The editor shall insert hyperlinks to model elements, diagrams and Packages, web addresses and files, and following a model hyperlink shall select the target; it shall also create a new element or diagram from selected text and link to it. | Link text to a diagram and follow it. | P3 |
| FR-ELM-551 | The editor shall support Glossary term creation and highlighting as in section 7.4. | Create a term from document text. | P3 |
| FR-ELM-552 | The editor shall support find and replace, spell checking, track changes (accept and reject), document protection against accidental change, page set-up and printing, and undo/redo (Ctrl+Z, Ctrl+Y) that remains available after saving. | Track a change and reject it. | P3 |
| FR-ELM-553 | Create Element From Document shall create a model element from selected text in a Linked Document and hyperlink the text to it. | Create a Requirement from document text. | P3 |
| FR-ELM-554 | Linked Document content shall be stored in a format that round-trips with EA repositories (EA stores RTF). [unverified internal storage] | Edit in Open Architect, open in EA; formatting is preserved. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Edit Linked Documents; Hyperlink From Linked Document; Create Element From Document), https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf (Document - Edit Ribbon)

## 7.76 Linked Document templates

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-555 | The Resources tab shall contain a Linked Documents folder of template groups; Create Template shall open a New Document Template dialog (template type Linked Document Template) with a name and an optional template to copy, then open the template in a Linked Document Template Editor. | Create a template copied from another. | P3 |
| FR-ELM-556 | Templates shall be editable, deletable and usable in the New Linked Document from Template list, which also contains Open Architect's own system templates for common project document types. | Use a user template. | P3 |
| FR-ELM-557 | Linked Document templates shall be packageable into MDG Technologies (FR-ELM-486). | Include a template in a technology. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Create Linked Document Templates; Edit Linked Document Templates)

## 7.77 Model validation configuration

Model validation applies rule groups to an element, diagram or Package. The UML rules themselves are specified in the UML chapter; this section specifies the mechanism.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-558 | Validation shall be runnable on an element (with its children, features and connectors), a diagram (the diagram and its content) or a Package (recursively), with a progress window, a Cancel Validation button and a Cancel Current Validation command. | Validate a Package and cancel midway. | P3 |
| FR-ELM-559 | A Model Validation Configuration dialog shall list rule groups with checkboxes, at least Element/Relationship/Feature/Diagram Well-Formedness, Element Composition, Element/Relationship/Feature Property Validity and Element/Relationship/Feature OCL Conformance, plus rule categories added by add-ins and technologies. | Disable Composition; composition messages stop. | P3 |
| FR-ELM-560 | Results shall be listed in a Model Validation tab of the system output, each with an identifier `MVR<xx><nnnn>` (xx the hexadecimal rule position, nnnn the message number), a severity (Error, Warning, Information) and text; double-clicking a result shall select the offending object on a diagram. | Validate a self-generalization; MVR message appears and selects the Class. | P3 |
| FR-ELM-561 | The active technology's validation configuration shall replace the user's configuration while it is Active (FR-ELM-494). | Activate BPMN; its rule set is applied. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Model Validation; Configure Model Validation; Run Validation; Rules Reference), https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf (Define Validation Configuration)

## 7.78 Glossary definitions on elements

The Project Glossary defines terms that are recognised in notes and documents. Terms may be simple list entries or modeled Glossary Entry elements in Glossary Category Packages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ELM-562 | The Glossary dialog shall maintain terms with Term, Type (mandatory; user-defined types created with a New button) and Meaning (formatted), with New, Save, Delete, a type filter (with `<All>`) and a report command. | Create two types and three terms. | P3 |
| FR-ELM-563 | A Glossary view shall list all terms (dialog terms and modeled terms) with Add New, Modify Selected, Assign Markup Styles, Field Chooser, Group Box, Filter Bar, Rename Type, Set and Remove term filter, Print List, Find in Project Browser (modeled terms), Reload and Delete (dialog terms), and copying selected rows as CSV. | Copy rows and paste into a spreadsheet. | P3 |
| FR-ELM-564 | Packages stereotyped «GlossaryCategory» containing «GlossaryEntry» elements anywhere in the model shall be loaded as Glossary terms (name as term, notes as meaning, Package as category) after Reload Glossary, and may have relationships, Tagged Values, status and discussions like any element. | Model a term; after reload it is highlighted in notes. | P3 |
| FR-ELM-565 | The Model Builder shall provide a Structured Model Glossary template creating a Glossary Package, a Glossary diagram and an initial Glossary Category with an entry. | Create from the template. | P3 |
| FR-ELM-566 | Markup styles assigned to term types or categories shall be applied to terms in generated documents, and term substitution (replacing terms of one type with their description in a document report) shall be supported. | Substitute abbreviations in a report. | P3 |
| FR-ELM-567 | Glossary terms and markup styles shall transfer between models as reference data, and with security enabled glossary changes shall require "Manage Glossary" permission. | Export and import the Glossary. | P3 |
| FR-ELM-568 | A Translation section of the Glossary model shall hold term translations per target language and terms to protect from translation, used by FR-ELM-072. | Define a translation and translate a note. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf (Model Glossary; Project Glossary View; The Glossary Dialog; Create a Glossary as a Package Structure; Create a Translation Glossary Model; Glossary Styles)
