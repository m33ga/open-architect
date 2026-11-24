# 4 Non-UML modeling languages and built-in MDG Technologies

Area code: `LANG`

Baseline: Sparx Systems Enterprise Architect 17.2, Ultimate edition, as described by the Enterprise Architect User Guide version 17.2 (PDF User Guide Series dated 28 May 2026, published under https://sparxsystems.com/resources/user-guides/17.2/). No later version of the guide was publicly available when this chapter was written.

This chapter catalogues every modeling language, framework and notation that EA ships in addition to plain UML, packaged as built-in MDG Technologies. For each language it states the diagram types, the Toolbox pages with their exact element and connector items, the Stereotypes and Tagged Values that carry meaning, and the special behaviour that the language adds to the modeling core (containment, generated ports, derivation, compartments, validation, Model Builder patterns).

Out of scope here and owned by other chapters:

- Visual appearance details (shapes, colours, fonts, line styles). This chapter only states that each notation follows its governing standard and EA's rendering, and names EA-specific icons, decorations and alternate notations.
- Engines that consume these languages: code, DDL, schema and BPEL generation, XMI and exchange formats, simulation (BPSim, DMN, SysML parametrics, executable StateMachines), document generation, requirements management, project management and testing. Where a language exposes a hook into one of those engines, this chapter records the hook only, with the phase of the owning chapter.
- Authoring of new technologies (Profiles, MDG Technology Builder, Shape Scripts, metamodel constraints), which belongs to the profiles and extensibility chapter.

Requirement IDs in this chapter are `FR-LANG-001` upward in document order. Because the catalogue exceeds 999 requirements, IDs after `FR-LANG-999` continue with four digits (`FR-LANG-1000` onward). Tagged Value names, Stereotype names, Toolbox page names and item names are given exactly as EA presents them so that EA users recognise them; all explanatory wording is original.

## 4.1 Built-in MDG Technologies: catalogue and enablement

EA packages every modeling language other than plain UML as an MDG Technology: a bundle of UML Profiles (Stereotypes and Tagged Values), diagram types, Toolbox pages, Quick Linker rules, validation rules, Model Patterns, images and templates. EA itself contains two core technologies, "Basic UML 2" (UML 2.5) and "Core Extensions" (the Extended diagram and Toolbox set for requirements, user interface, data modeling and similar), and ships a large set of further built-in technologies that are present after installation without any download. This section fixes the catalogue of built-in technologies that Open Architect must ship and the behaviour that is common to all of them. The authoring of new technologies (MDG Technology Builder, Profile Helpers, Shape Scripts, metamodel constraints) is specified in the profiles and extensibility chapter; this chapter covers only the technologies that EA ships.

### 4.1.1 Catalogue of built-in technologies

Each row names one built-in technology or technology family that must be present after a fresh installation. The detailed content of each is specified in the language sections of this chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-001 | The system shall ship a "Basic UML 2" technology implementing UML 2.5 structural and behavioral diagram types and Toolbox pages, and shall allow it to be disabled per user like any other technology. | Open the technology manager on a fresh install; "Basic UML 2" is listed and enabled; clear it and confirm the UML Toolbox pages and UML diagram types disappear from the new-diagram list after confirming the dialog. | P1 |
| FR-LANG-002 | The system shall ship a "Core Extensions" technology that provides the Extended diagram types and Toolbox pages (Requirements, Custom, Maintenance, User Interface, Data Modeling, Analysis and similar) and shall allow it to be disabled independently of "Basic UML 2". | Disable only "Core Extensions"; the Extended diagram category disappears from the new-diagram list while UML diagrams remain; re-enable and both return. | P2 |
| FR-LANG-003 | The system shall ship, enabled by default, built-in technologies for at least: ArchiMate, BPEL, BPMN 1.1, BPMN 2.0, BPSim, Business Motivation Model, CMMN, Data Flow Diagrams, DMN, Eriksson-Penker Extensions, ICONIX, Mind Mapping, SoaML, SOMF 2.1, Strategic Modeling, SysML, TOGAF, Zachman Framework, UPDM, UAF, GML, ArcGIS, NIEM, UPCC, UMM, ODM, XSD, WSDL, Wireframing, IFML, Win32 UI, SPEM, MARTE, VDML, Archetype Modeling Language, Model Perspectives and the MDG Technology Builder. | On a fresh install open the technology manager; every named technology is listed; for each, create one diagram of one of its diagram types and confirm its Toolbox pages appear. | P2 |
| FR-LANG-004 | The system shall provide the cloud provider icon sets (Amazon Web Services, Microsoft Azure, Google Cloud Platform) as built-in content obtainable through the Model Builder without network access. | Disconnect the network; open the Model Builder Analysis perspective; import the AWS, Azure and GCP patterns; diagrams with provider icons are created. | P2 |
| FR-LANG-005 | The system shall ship the framework and pattern libraries that EA offers through the Model Builder for BABOK, BIZBOK, GRA-UML, The Essential Architecture (TEA), FEAF, Gang of Four Patterns, Data Warehouse Architecture and Data Warehouse Schema. | Open the Model Builder with the "All" perspective selected and filter by each name; at least one pattern per name is listed and imports without error. | P2 |
| FR-LANG-006 | The system shall ship technologies for the legacy Sparx MDG products CORBA, Java Beans and Data Distribution Service (DDS) as optional technologies that are disabled by default. [unverified] | Open the technology manager with "Hide disabled technologies" cleared; CORBA, Java Beans and DDS are listed and can be enabled; each then contributes at least one Toolbox page. | P2 |
| FR-LANG-007 | The system shall ship a Testing technology providing test-modeling stereotypes, corresponding to the free Sparx "MDG Technology for Testing". [unverified] | Enable the Testing technology; its Toolbox page appears and its stereotypes can be applied to elements. | P4 |
| FR-LANG-008 | The system shall ship the AUTOSAR technology patterns attributed to the LieberLieber AUTOSAR Engineer in the Systems Engineering perspective set, as stereotypes and patterns only, without the LieberLieber add-in behaviour. | Open Model Builder > Systems Engineering > AUTOSAR; the patterns are listed and import into a Package with AUTOSAR stereotyped elements. | P2 |
| FR-LANG-009 | The system shall record for every built-in technology its name, version number, optional logo, description and location kind, where location kind is one of internal, extension, install directory, user application data folder, or model. | Select each built-in technology in the technology manager; the detail panel shows name, version, description and location "internal". | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/architecture-frameworks.pdf

### 4.1.2 Enabling, disabling and activating technologies

Technologies are switched on or off per user and per model. When a technology is enabled its diagram types, Toolbox pages and Quick Linker definitions become available; an "Active" technology additionally overrides parallel Toolbox pages and may redefine Stereotypes of other profiles.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-010 | The system shall provide a technology manager that lists all accessible technologies in alphabetical order, each with an "Enabled" checkbox, and buttons "All", "None", "Set Active", "Advanced" and "Remove". | Open the technology manager; verify ordering and the presence and function of each control. | P2 |
| FR-LANG-011 | When a technology is enabled, the system shall add its diagram types to the new-diagram dialog, its Toolbox pages to the Toolbox and the Toolbox search, and its name to the list of selectable profiles. | Enable SysML; the SysML diagram category appears in the new-diagram dialog and searching the Toolbox for "Block" finds the SysML Block item. | P2 |
| FR-LANG-012 | When a technology that is in use is disabled, the system shall remove its Toolbox pages, diagram types and Quick Linker entries from the user interface while leaving existing elements, connectors and diagrams of that technology intact and still rendered with their stereotype notation. [unverified] | Create a BPMN diagram, disable BPMN 2.0, reopen the diagram; shapes are unchanged and the BPMN pages are no longer offered for new diagrams. | P2 |
| FR-LANG-013 | The system shall allow exactly one technology to be marked Active at a time, mark it with an asterisk in the list, enable it if it was disabled, and let its Toolbox pages override parallel pages of other technologies (for example the ICONIX "Class" pages overriding the UML "Class" pages). | Set ICONIX active; open a Class diagram; the Toolbox shows the ICONIX version of the page; set another technology active and the asterisk moves. | P2 |
| FR-LANG-014 | When a technology is Active, the system shall apply Stereotype redefinitions it declares, so that a redefined Stereotype gains or loses Tagged Values while otherwise behaving as the original Stereotype. | Set active a technology that redefines a SysML Stereotype; create an element of that Stereotype; the added Tagged Values are present. | P2 |
| FR-LANG-015 | The system shall apply enable/disable changes after the manager dialog is confirmed without requiring an application restart. | Toggle a technology and press OK; the Toolbox changes immediately. | P2 |
| FR-LANG-016 | The system shall hide disabled technologies in the manager by default and show them when "Hide disabled technologies" is cleared. | Disable a technology; it disappears from the list; clear the option and it reappears unchecked. | P2 |
| FR-LANG-017 | The system shall let a model administrator mark each technology as Required or Disabled for a model, refuse to open the model when a Required technology is not installed, automatically enable an installed but disabled Required technology for that model only, and automatically disable a Disabled technology for that model only. | Mark SysML Required in model A; on a machine without SysML opening model A fails with a message naming SysML; on a machine with SysML disabled the model opens with SysML enabled, and model B still has SysML disabled. | P5 |
| FR-LANG-018 | The system shall let users bookmark technologies located in remote folders or at URLs ("Add Path", "Add URL") and remove those bookmarks. | Add a folder containing a technology file; it appears in the manager; remove the path and it disappears. | P2 |
| FR-LANG-019 | The system shall let users import a technology file either into the model (shared with all model users through the Browser "Resources" tab) or into the per-user application data folder, prompting before overwriting an existing technology of the same name. | Import a technology to Model; it appears under Resources > MDG Technologies; import again and confirm the overwrite prompt. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.1.3 Perspectives and Perspective Sets

A Perspective is a named selection of technologies with their Model Patterns. Selecting a Perspective narrows the Model Builder, new-diagram dialog, Toolbox and Stereotype selection to those technologies, while diagrams that use other technologies still open and render normally. EA groups more than eighty built-in Perspectives into Perspective Sets. The window chrome used to pick a Perspective is free to differ; the content of the sets is not.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-020 | The system shall provide the built-in Perspective Sets UML, Strategy, Analysis, Requirements, UX Design, Business Modeling, Software Engineering, Systems Engineering, Simulation, Database Engineering, Enterprise Architecture, Information Exchange, Publishing, Construction and Custom Technologies, plus the pseudo-sets "All", "Personal Sets", "Shared Sets" and "Specialized" (Perspectives contributed by imported user technologies). | Open the Perspective selector; every listed set is present. | P2 |
| FR-LANG-021 | The UML set shall contain the Perspectives "All UML Modeling", "UML Structural Models" (Package, Class, Object, Composite Structure, Component, Deployment) and "UML Behavioral Models" (Use Case, Sequence, Communication, Timing, Interaction Overview, Activity, StateMachine). | Select each Perspective; the new-diagram dialog offers only the listed diagram types for the UML technology. | P2 |
| FR-LANG-022 | The Strategy set shall contain "All Strategy", "Mind Mapping", a strategy modeling Perspective covering Organizational Chart, Value Chain, Strategy Map, Balanced Scorecard, one-level and two-level Flow Charts, Decision Tree and Decision Model analyses and SWOT analysis, and "Risk Analysis" (Risk Taxonomy - Threat Community). | Select each; the Model Builder lists matching patterns. | P2 |
| FR-LANG-023 | The Analysis set shall contain "All Analysis", "Custom Diagram Style" (Simple Style), "Amazon Web Services", "Google Cloud Platform Icons", "Microsoft Azure", "Whiteboards", "Simple Analysis", "CMMN" (patterns: Claims Management example, Basic 5-Task Plan, Three Choice Tasks Pattern, Two Phase Case Plan), "Eriksson-Penker Business Extensions", "Web Stereotypes" and "Threat Modeling". | Select each Perspective; the named patterns are listed in the Model Builder. | P2 |
| FR-LANG-024 | The Requirements set shall contain "All Requirements", requirement hierarchy and Requirement Specification View patterns, DMN (simple Decision diagram with Decision Table, Business Knowledge Model, Decision), "Modeling Business Rules" and one-level and two-level Data Flow Diagram patterns. | Select each; patterns listed. | P2 |
| FR-LANG-025 | The UX Design set shall contain "All UX Design", "User Interaction & Experience" (phone and tablet wireframes, wireframe interaction, information entry and search patterns), a basic user interface model with lists and combo boxes, an alternative simple user interface, and "Win32 User Interface Dialogs". | Select each; patterns listed. | P2 |
| FR-LANG-026 | The Business Modeling set shall contain "All Business Modeling", "BPMN" (BPMN 2.0 patterns and a BPEL 2.0 starter model), "BPSim Business Simulations" (BPMN 2.0, BPEL 2.0, BPSim construct patterns and BPSim case studies), "Business Motivation Model", Business Use Case and Use Case Realization patterns, "Business Modeling/Interaction", "BABOK" (strategy, collaboration, analysis, business process, project management and standard business document patterns), "BIZBOK" and "VDML". | Select each; patterns listed. | P2 |
| FR-LANG-027 | The Software Engineering set shall contain "All Software Engineering", "Code Engineering", "SOMF 2.1", "SoaML", "XSLT", "WSDL" (complete WSDL template model), "XML Schema", "ICONIX" and "GoF Patterns" (Creational, Structural, Behavioral). | Select each; patterns listed. | P2 |
| FR-LANG-028 | The Systems Engineering set shall contain "All Systems Engineering", "SysML" (project structure, Requirements, Use Case, Activity, Block Definition, Internal Block, Parametric, StateMachine, library, model element and OpenModelica case study patterns), "UAF" (St, Op, Sv, Pr, Rs, Sc, Pj, Sd, Ar, Dc, Rq, SmOv, If, Pm view patterns plus the SysML 1.5 sets), "UPDM" (DoDAF AV, CV, DIV, OV, PV, SvcV, StdV, SV and MODAF AV, AcV, OV, SOV, StV, SV, TV viewpoint patterns), "Executable StateMachines", "Matlab/Octave Solvers", "AUTOSAR" and "MARTE". | Select each; patterns listed. | P2 |
| FR-LANG-029 | The Simulation set shall contain "All Simulation", "SysML with Modelica", "UML Behavioral", "Executable StateMachines", "Matlab/Octave Solvers", "BPSim", "Decision Modeling", "Executable Business States" and "Win 32 UI Models". | Select each; patterns listed. | P4 |
| FR-LANG-030 | The Database Engineering set shall contain "All Database Engineering", starter model and model structure patterns for each supported DBMS, "Data Warehouse Architecture", "Data Warehouse Schema", simple Entity Relationship Diagram patterns and simple ArcGIS geodatabase project and workspace patterns. | Select each; patterns listed. | P2 |
| FR-LANG-031 | The Enterprise Architecture set shall contain "All Enterprise Architecture", "ArchiMate" (basic, motivation, strategy, and implementation and migration viewpoint patterns), "TOGAF" (Starter Model, Architecture Development Method, Enterprise Continuum, Technical Reference Model, Catalogs), "Zachman Framework", "GRA-UML" (annotations library and starter model) and "The Essential Architecture (TEA)". | Select each; patterns listed. | P2 |
| FR-LANG-032 | The Information Exchange set shall contain "All Information Exchange", "Ontology Definition Metamodel", "GML", "Archetype Modeling Language", "NIEM" (3.0, 3.1, 3.2 and 4.0 reference models and NIEM 3 and 4 starter models), "SIMF", "UBL", "UPCC" and "UMM 2.0". | Select each; patterns listed. | P2 |
| FR-LANG-033 | The Publishing set shall contain "All Publishing", "Document Generation", "Standard Charts", "Dynamic Charts", "Diagram Legends", "Model Glossary", "Help Authoring" and "Process Guidance". | Select each; patterns listed. | P3 |
| FR-LANG-034 | The Construction set shall contain "All Construction", "Project Management" (including Roadmap diagrams), "Kanban", "Reviews and Discussions", "Construction View", "Test Management", "Change Management", "Scriptlets", "Data Miner" and "SPEM". | Select each; patterns listed. | P4 |
| FR-LANG-035 | The Custom Technologies set shall contain "All Management", "MDG Technology Builder", "Model Perspectives" and "Model Add-Ins". | Select each; patterns listed. | P2 |
| FR-LANG-036 | When a Perspective is selected, the system shall restrict the Model Builder, new-diagram dialog, Toolbox and Stereotype selection dialog to the technologies of that Perspective. | Select the BPMN Perspective; the new-diagram dialog offers only BPMN diagram types and the Stereotype dialog offers only BPMN Stereotypes. | P2 |
| FR-LANG-037 | While a Perspective hides a technology, the system shall still open diagrams of that technology with their own Toolbox pages and property pages available. | Under the BPMN Perspective open an existing SysML diagram; the SysML Toolbox pages appear for that diagram. | P2 |
| FR-LANG-038 | The system shall let users hide whole Perspective Sets or individual Perspectives from selection lists and restore all with a "Reset All" action. | Hide the CMMN Perspective; it is absent from the selector; Reset All restores it. | P2 |
| FR-LANG-039 | The system shall let users create custom Perspectives at personal level (stored per user) and shared level (stored in the model), each selecting any set of enabled technologies, and move, copy, delete, export and import them as a set through a file. | Create a personal Perspective with BPMN and ArchiMate; export to a file; import in another model under Shared Sets; it offers only those technologies. | P2 |
| FR-LANG-040 | The system shall support a "Strict" flag on a custom Perspective with a restrictions editor that lists, per technology, the diagram types, element types, connector types, link rules and patterns, and permits only the checked constructs to be created. | Make a strict Perspective allowing only BPMN Activity and Sequence Flow; attempting to create a Pool from the Toolbox or Quick Linker is not offered. | P2 |
| FR-LANG-041 | The system shall let an administrator assign Perspectives to security groups so that group members can only select those Perspectives. | Assign the BPMN Perspective to group G; a member of G sees only BPMN in the selector. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.1.4 Model Builder patterns

The Model Builder (Model Wizard in older EA versions) offers Model Patterns grouped by Perspective. A Model Pattern is a packaged model fragment (Packages, Elements, Diagrams) with a description that is imported under a chosen parent Package. Each language section of this chapter lists the patterns of its technology; this section fixes the common behaviour.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-042 | The system shall provide a Model Builder listing Pattern groups and Patterns for the selected Perspective, with an "Active" choice that resets to the global Perspective and an "All" choice that lists every Pattern of every Perspective. | Open the Model Builder (default shortcut Ctrl+Shift+M); switch to "All"; patterns from every set are listed; choose "Active" to return. | P2 |
| FR-LANG-043 | Selecting a Perspective inside the Model Builder shall not change the global Perspective. | Change Perspective in the Model Builder; the global Perspective indicator is unchanged. | P2 |
| FR-LANG-044 | The system shall show, for the highlighted Pattern, a description with an optional sample diagram image supplied with the Pattern. | Highlight the BPMN 2.0 Business Process pattern; a description and image appear. | P2 |
| FR-LANG-045 | The system shall provide a filter field that restricts the Pattern list to Patterns whose name contains the typed text. | Type "Scorecard"; only Patterns with that text are listed. | P2 |
| FR-LANG-046 | The system shall allow multi-selection of Patterns (Ctrl+click) and import all selected Patterns under the chosen parent Package in one "Create Model" action, reporting problems to the System Output window. | Select two patterns and create; both appear under the parent Package. | P2 |
| FR-LANG-047 | The system shall support a "Combine with Parent" option that imports a Pattern's contents directly into the selected Package instead of creating a new Package, except when the selected Package is a root node. | Enable the option, import into a child Package; no wrapper Package is created. | P2 |
| FR-LANG-048 | The system shall support a "Customize on import" option that shows the Package hierarchy of the Pattern with checkboxes, where clearing a Package clears its descendants and checking a Package checks its ancestors, and imports only checked Packages. | Import the TOGAF pattern with the option, clear one sub-Package; it is not created; re-check a leaf and its ancestors become checked. | P2 |
| FR-LANG-049 | The system shall let technologies contribute Model Patterns that appear under the "Specialized" set using the technology name. | Import a custom technology with patterns; they appear under Specialized. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/model-wizard.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.1.5 Common notation rule for all technologies

All shapes of built-in technologies follow the governing standard and EA's rendering of it. The detailed visual specification is in the rendering chapter; this section states the obligations that apply to every language in this chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-050 | For every built-in technology, the system shall render each Stereotyped element and connector with the notation defined by the governing standard as rendered by EA 17.2, including the alternate notations EA offers for that technology. | For each technology, compare a reference diagram drawn in EA 17.2 with the same diagram in Open Architect; shapes match pixel for pixel within the tolerance set by the rendering chapter. | P2 |
| FR-LANG-051 | The system shall provide original artwork for every icon, Toolbox image and decoration that a built-in technology uses and shall not ship any Sparx or vendor-supplied image files. | Inspect the installation; no image asset originates from Sparx or the cloud vendors' redistributable packs unless their licence permits redistribution. | P2 |
| FR-LANG-052 | The system shall allow any element of a built-in technology to be shown with its technology icon decoration in the top-right corner when the stereotype defines one, and with the stereotype label in guillemets unless the technology suppresses it. | Create a SysML Block and a BPMN Activity; the Block shows its label and the Activity does not show a stereotype label. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

## 4.2 SysML (Systems Modeling Language)

SysML is the OMG profile of UML for systems engineering. EA 17.2 implements SysML 1.1, 1.2, 1.3, 1.4 and 1.5 as built-in MDG Technologies named "SysML 1.1" to "SysML 1.5"; 1.5 is handled as functionally identical to 1.4. The technology is exposed through the "SysML" Perspective and the "All Systems Engineering" Perspective of the Systems Engineering Perspective Set, through the "SysML with Modelica" Perspective of the Simulation set, and its 1.5 pattern sets are reused by the UAF Perspective. Later OMG releases (SysML 1.6, 1.7 and SysML v2) are not documented as supported in EA 17.2.

### 4.2.1 Technology and enablement

Each SysML version is a separate MDG Technology that the user enables, disables or sets active. Several versions may coexist in one repository so that models can be migrated between consecutive versions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-053 | The system shall provide five built-in SysML MDG Technologies, one each for SysML 1.1, 1.2, 1.3, 1.4 and 1.5, each defining its own profile, diagram types, Toolbox pages and Quick Linker rules. | Open the MDG Technologies management dialog; verify five entries "SysML 1.1" to "SysML 1.5" are listed and each can be enabled independently. | P2 |
| FR-LANG-054 | The system shall allow each SysML technology to be enabled or disabled independently, and shall allow two consecutive SysML versions to be enabled at the same time. | Enable SysML 1.3 and SysML 1.4 together; verify both technologies' diagram types appear in the New Diagram dialog; disable 1.3 and verify its diagram types disappear while existing 1.3 diagrams still open and render. | P2 |
| FR-LANG-055 | The system shall treat SysML 1.5 as functionally identical to SysML 1.4, so that a model created under SysML 1.4 opens and is edited under the SysML 1.5 technology without any conversion step. | Open a model with SysML 1.4 Blocks and Requirements while only SysML 1.5 is enabled; verify all stereotypes, tagged values, compartments and Toolbox items resolve without migration. | P2 |
| FR-LANG-056 | The system shall allow a SysML technology to be set as the active technology, after which the "SysML Common" Toolbox page is appended to every Diagram Toolbox regardless of the open diagram type. | Set SysML 1.5 active; open a plain UML Class diagram; verify the SysML Common page (Comment, Requirement, Allocate, etc.) is present in the Toolbox. | P2 |
| FR-LANG-057 | The system shall provide a "SysML" Perspective in the Systems Engineering Perspective Set that exposes only the SysML 1.5 technology, and an "All Systems Engineering" Perspective that also exposes SysML 1.1, 1.2 and 1.3. | Select the SysML Perspective; verify only SysML 1.5 diagram types and patterns are offered; select All Systems Engineering; verify SysML 1.1 to 1.3 Toolbox pages are reachable. | P2 |
| FR-LANG-058 | The system shall keep rendering and editing existing SysML diagrams with their own Toolbox pages and property pages even when the current Perspective hides the SysML technology. | Switch to a BPMN Perspective; open a SysML Block Definition diagram; verify the SysML Block Definition Toolbox pages and SysML property pages are shown. | P2 |
| FR-LANG-059 | The system shall make all SysML Toolbox pages reachable through the "Find Toolbox Item" dialog using the names "SysML n.n Block Definition", "SysML n.n Internal Block", "SysML n.n Activity", "SysML n.n Interaction", "SysML n.n Model Elements", "SysML n.n Parametrics", "SysML n.n Requirements", "SysML n.n StateMachine" and "SysML n.n Use Cases", where n.n is the version. | Open Find Toolbox Item; type "SysML 1.3 Parametrics"; verify the SysML 1.3 Parametrics page opens. | P2 |
| FR-LANG-060 | The system shall provide a SysML-specific Glossary that is installed with the SysML technology. [unverified] | Enable SysML 1.5; open the Glossary; verify SysML terms (Block, ValueType, Allocate, etc.) are available from the technology. | P2 |
| FR-LANG-061 | The system shall declare conformance to OMG SysML 1.5 (OMG document formal/2017-05-01) for the SysML 1.5 technology. | Inspect the SysML 1.5 technology description; verify it references formal/2017-05-01; verify all stereotypes of the SysML 1.5 profile are present. | P2 |
| FR-LANG-062 | The system shall be evaluated for SysML v2 / KerML support as a candidate future capability; EA 17.2 does not document SysML v2 support and Sparx develops SysML v2 in a separate product (Trechoro) that links to classic EA models through a "SysML v2 reference object". [unverified] | Project decision record exists stating whether SysML v2 textual and graphical notation, KerML and the SysML v2 standard library are in scope, and whether a SysML v2 reference element type is provided. | P2 |
| FR-LANG-063 | The system shall be evaluated for SysML 1.6 and SysML 1.7 profile support as a candidate extension beyond the EA 17.2 baseline, which stops at SysML 1.5. [unverified] | Project decision record exists stating whether SysML 1.6/1.7 profile differences are implemented. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-based-systems-engineering.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/SysML/1.5/, https://sparxsystems.com/mbse/sysml2/, https://sparxsystems.com/press/newsletter/2025-08.html

### 4.2.2 Diagram types

SysML defines nine diagram types. Each is created from the New Diagram dialog (Perspective = Systems Engineering > SysML, Select From = "SysML 1.5 Diagram Types") or from the Diagram Builder tab of the Model Builder, and each opens its own SysML Toolbox pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-064 | The system shall provide, for each enabled SysML version, the nine SysML diagram types: Requirements, Block Definition, Internal Block, Parametric, Package, Activity, Sequence, State Machine and Use Case. | Open New Diagram with SysML 1.5 selected; verify exactly these nine diagram types are listed under "SysML 1.5 Diagram Types". | P2 |
| FR-LANG-065 | The system shall open the matching SysML Toolbox page set by default when a SysML diagram is opened: Requirements -> SysML Requirements, Block Definition -> SysML Block Definition, Internal Block -> SysML Block Internal, Parametric -> SysML Parametrics, Package -> SysML Model Elements, Activity -> SysML Activity, Sequence -> SysML Interaction, State Machine -> SysML StateMachine, Use Case -> SysML Use Cases. | Create one diagram of each type; verify the listed Toolbox pages are shown for each. | P2 |
| FR-LANG-066 | The system shall allow an Internal Block diagram or Parametric diagram to be created as a child diagram of a Block via the context menu "New Child Diagram > Internal Block Diagram" or "New Child Diagram > Parametric Diagram". | Right-click a Block; choose New Child Diagram > Internal Block Diagram; verify the diagram is created under the Block in the Browser and the Block becomes its classifier. | P2 |
| FR-LANG-067 | The system shall allow more than one Internal Block diagram per Block and shall let the user designate which one is the Block's active composite child diagram. | Create two IBDs under one Block; set the second as composite child; double-click the Block; verify the second IBD opens. | P2 |
| FR-LANG-068 | The system shall draw Internal Block, Parametric, Activity and State Machine diagrams with a diagram frame representing the owning element, labelled with the owner's name. | Create an IBD under Block "PowerSubsystem"; verify a frame labelled with "PowerSubsystem" encloses the diagram content. | P2 |
| FR-LANG-069 | The system shall provide "Hide Diagram Frame" and "Show Diagram Frame" commands on the diagram context menu of SysML diagrams that have a frame, and shall ignore the global Diagram Frame preference while the SysML frame is shown. | Right-click IBD background; choose Hide Diagram Frame; verify frame disappears; choose Show Diagram Frame; verify it returns. | P2 |
| FR-LANG-070 | The system shall provide a "Selectable" toggle on a SysML diagram frame; when not selectable, the frame shall auto-grow to fit the diagram content but never shrink below its default size, and when selectable it can be moved and resized. | Toggle Selectable off; drag an element beyond the frame; verify the frame grows; move the element back; verify the frame does not shrink below default. | P2 |
| FR-LANG-071 | The system shall allow Ports and Parts to be created on a SysML diagram frame and connected to internal elements. | Drop a Port onto the IBD frame edge; draw a Connector to an internal Part; verify the Port is owned by the frame's Block and the connector is saved. | P2 |
| FR-LANG-072 | The system shall provide a "Set Diagram Flow Direction" command on SysML Activity diagrams with values None (default), Horizontal and Vertical, where Horizontal and Vertical make Partitions span the full diagram width or height respectively. | Set Vertical on a SysML Activity diagram with two Partitions; verify partitions occupy full diagram height. | P2 |
| FR-LANG-073 | The system shall, when a SysML Activity diagram is created as a child of an Activity that owns Activity Parameters, place those parameters on the diagram frame automatically. | Create Activity with two Parameters; add child Activity diagram; verify two parameter nodes appear on the frame edge. | P2 |
| FR-LANG-074 | The system shall offer the Block Definition diagram, like any diagram, in alternate views (Element List) and presentation styles (hand-drawn, whiteboard) per diagram properties. | Switch a BDD to Element List view; verify Blocks are listed with editable properties. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.3 Toolbox: SysML Block Definition

The Block Definition pages hold structural element definitions, their relationships, two Toolbox patterns and two deprecated items.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-075 | The system shall provide a "SysML Block Definition" Toolbox page with exactly these element items in order: Block, Actor, Interface Block, Constraint Block, ValueType, Enumeration, Interface, Signal, Instance Specification, Unit, QuantityKind, Property, Flow Property, Directed Feature, Port, Proxy Port, Full Port. | Open a SysML 1.5 BDD; verify the page lists the 17 items in this order. | P2 |
| FR-LANG-076 | The system shall provide a "SysML Block Definition Relationships" Toolbox page with exactly: Item Flow, Dependency, Generalization, Containment, Part Association, Reference Association, Shared Association, Association Block, Allocate, Connector. | Verify the relationships page lists these 10 items. | P2 |
| FR-LANG-077 | The system shall provide a "SysML Patterns" section on the Block Definition Toolbox with items "Composite Block" (creates a composite Block made of Blocks related by aggregation) and "Block with Properties" (creates a composite Block with nested parts). | Drag Composite Block onto a BDD; verify a whole Block plus part Blocks with composite associations are created. | P2 |
| FR-LANG-078 | The system shall provide a "SysML Deprecated" Toolbox section on the Block Definition and Internal Block pages with items "Flow Port" and "Flow Specification", retained for older models. | Verify both items exist and create elements stereotyped flowPort and flowSpecification respectively. | P2 |
| FR-LANG-079 | The system shall, when the Directed Feature item is dropped on a Block, create an Operation stereotyped DirectedFeature on that Block, and when dropped on the diagram background, create a Property element stereotyped DirectedFeature. | Drop Directed Feature on a Block; verify a new operation; drop on empty canvas; verify a Property element. | P2 |
| FR-LANG-080 | The system shall create a Port or Property as a child of a Block when its Toolbox item is dropped inside the Block, rendered initially as a graphical object on the Block. | Drop Property inside a Block; verify Browser shows it under the Block and the diagram shows it as a nested shape. | P2 |
| FR-LANG-081 | The system shall, when a Port or Property shown graphically on a BDD is removed from the diagram (Delete key), keep the model element and immediately list it as text in the appropriate Block compartment. | Delete the Property shape; verify it remains in the Browser and appears in the "parts" or "values" compartment. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.4 Toolbox: SysML Internal Block

Internal Block pages hold property kinds used inside a Block's frame and the connectors that join them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-082 | The system shall provide a "SysML Block Internal" Toolbox page with exactly: Property, Connector Property, Distributed Property, Flow Property, Participant Property, Directed Feature, Adjunct Property, Bound Reference, End Path Multiplicity, Classifier Behavior Property, Signal, Port. | Open an IBD; verify the page lists these 12 items. | P2 |
| FR-LANG-083 | The system shall provide a "SysML Block Internal Relationships" Toolbox page with exactly: Dependency, Item Flow, Connector, Binding Connector. | Verify the relationships page lists these four items. | P2 |
| FR-LANG-084 | The system shall create Property elements with the stereotypes ConnectorProperty, DistributedProperty, FlowProperty, ParticipantProperty, DirectedFeature, AdjunctProperty, BoundReference, EndPathMultiplicity and ClassifierBehaviorProperty respectively from the corresponding Toolbox items. | Drop each item; open Properties; verify the applied stereotype. | P2 |
| FR-LANG-085 | The system shall, when a Binding Connector is drawn between two Parts whose types differ, offer the user an option to synchronize the two Parts. [unverified] | Draw a Binding Connector between Parts typed Real and Integer; verify a synchronize prompt appears. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.5 Toolbox: SysML Activity

Activity pages extend the UML Activity Toolbox with SysML continuous/discrete, probability, optional and buffering stereotypes and with EFFBD and streaming activity extensions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-086 | The system shall provide a "SysML Activities" Toolbox page with exactly: Activity, Structured Activity, Action, Action (call behavior), Action (accept event), Action (accept event timer), Action (send signal), Action Pin, Partition, Control Operator, Parameter, Parameter (continuous), Parameter (discrete), Parameter (optional), Parameter (probability), Object Node, Object Node (no buffer), Object Node (overwrite), Central Buffer Node, Datastore, Decision, Merge, Synch, Initial, Final, Flow Final, Interruptible Region, Exception, Fork/Join. | Open a SysML Activity diagram; verify these 29 items. | P2 |
| FR-LANG-087 | The system shall provide a "SysML Activity Relationships" Toolbox page with exactly: Control Flow, Control Flow (Continuous), Control Flow (Discrete), Control Flow (Probability), Object Flow, Object Flow (Continuous), Object Flow (Discrete), Object Flow (Probability), Interrupt Flow. | Verify these nine items. | P2 |
| FR-LANG-088 | The system shall provide a "SysML Activity Extensions" Toolbox page with exactly: Enhanced Functional Flow Block Diagrams (an Activity intended to hold an EFFBD), Streaming Activity, Non-Streaming Activity. [unverified] | Drop Streaming Activity; verify an Activity whose isStreaming semantics/tag is set to true. | P2 |
| FR-LANG-089 | The system shall apply the SysML stereotypes continuous, discrete, optional and probability to Parameters and to Control/Object Flows, and noBuffer and overwrite to Object Nodes, when created from the respectively named Toolbox items. | Drop Parameter (continuous) and Object Node (overwrite); verify the stereotypes continuous and overwrite are applied. | P2 |
| FR-LANG-090 | The system shall store the probability value of a Parameter (probability), Control Flow (Probability) or Object Flow (Probability) in a "probability" tagged value. | Create Control Flow (Probability); verify a probability tag is editable on the connector. | P2 |
| FR-LANG-091 | The system shall create a Control Operator item as an Action/Behavior stereotyped controlOperator. | Drop Control Operator; verify stereotype controlOperator. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.6 Toolbox: SysML Interaction

Interaction pages support SysML Sequence diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-092 | The system shall provide a "SysML Interaction Objects" Toolbox page with exactly: Interaction, Sequence, Fragment, Endpoint, Diagram Gate, State/Continuation. | Open a SysML Sequence diagram; verify these six items. | P2 |
| FR-LANG-093 | The system shall provide a "SysML Interaction Relationships" Toolbox page with exactly: Message, Self-Message, Recursion, Call from Recursion. | Verify these four items. | P2 |
| FR-LANG-094 | The system shall, when a Block is dragged from the Browser onto a SysML Sequence diagram, offer the Paste option "as Instance of Element (Object)", which creates a new Object (instance of the Block) in the diagram's parent Package and uses it as the Lifeline. | Drag a Block onto a Sequence diagram; choose the instance option; verify a new Object classified by the Block is created in the Package. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.7 Toolbox: SysML Model Elements

The Model pages hold model organization, view and viewpoint constructs, plus the SysML Common page that can be added to every Toolbox.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-095 | The system shall provide a "SysML Model Element Objects" Toolbox page with exactly: Model, Model Library, Package, View, View Point, Stakeholder. | Open a SysML Package diagram; verify these six items. | P2 |
| FR-LANG-096 | The system shall provide a "SysML Model Relationships" Toolbox page with exactly: Conform, Dependency, Import, Containment, Realization, Refine, Expose. | Verify these seven items. | P2 |
| FR-LANG-097 | The system shall provide a "SysML Common" Toolbox page with exactly: Comment, Document Artifact, Element Group, Problem, Rationale, Boundary, Allocate Partition, Requirement, Allocated, Allocate, Containment, Dependency, Binding Connector, Item Flow. | Verify these 14 items on the SysML Common page. | P2 |
| FR-LANG-098 | The system shall create Model and Model Library items as Packages stereotyped model and modelLibrary, and View, View Point and Stakeholder as Classes stereotyped view, viewpoint and stakeholder. | Drop each item; verify element type and stereotype. | P2 |
| FR-LANG-099 | The system shall create Problem and Rationale as Comments stereotyped problem and rationale, Allocated as a Comment stereotyped allocated, and Allocate Partition as an Activity Partition stereotyped AllocateActivityPartition. | Drop each item; verify base type and stereotype. | P2 |
| FR-LANG-100 | The system shall create an Element Group as a Comment that displays the count of model elements it is attached to. | Attach an Element Group to three elements; verify it displays 3. | P2 |
| FR-LANG-101 | The system shall create a Document Artifact that attaches a Linked Document to the diagram. | Drop Document Artifact; verify a Linked Document editor opens for it. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.8 Toolbox: SysML Parametrics

Parametrics pages populate Parametric diagrams with constraint usages and MOE extensions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-102 | The system shall provide a "SysML Parametrics Objects" Toolbox page with exactly: ConstraintProperty, Property. | Open a Parametric diagram; verify these two items. | P2 |
| FR-LANG-103 | The system shall provide a "SysML Parametrics Extensions" Toolbox page with exactly: Objective Function (a Constraint Block used to evaluate Measures of Effectiveness) and Measure of Effectiveness (a Property used as an MOE). | Verify both items; drop each; verify stereotypes objectiveFunction and moe. | P2 |
| FR-LANG-104 | The system shall also show, on Parametric diagrams, a "SysML Block Internal" page with exactly: Property, Connector Property, Distributed Property, Flow Property, Participant Property, and a "SysML Block Internal Relationships" page with exactly: Dependency, Item Flow, Connector, Binding Connector. | Open a Parametric diagram; verify both pages and their items. | P2 |
| FR-LANG-105 | The system shall, when a Constraint Block is dragged from the Toolbox or the Browser onto a Parametric diagram, create a ConstraintProperty typed by that Constraint Block with all its parameters shown as edge-mounted ports. | Drag Constraint Block "FMA" with parameters F, M, A onto a Parametric diagram; verify a ConstraintProperty with three parameter ports. | P2 |
| FR-LANG-106 | The system shall provide a "Port Size Customizable" option (Advanced context menu) on Ports in Parametric diagrams so a Port can be resized to fit its text. | Enable the option; resize a Port; verify the size persists after reload. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.9 Toolbox: SysML Requirements

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-107 | The system shall provide a "SysML Requirement Objects" Toolbox page with exactly: Requirement, Test Case. | Open a SysML Requirements diagram; verify both items. | P2 |
| FR-LANG-108 | The system shall provide a "SysML Requirement Relationships" Toolbox page with exactly: Containment, Trace, Copy, Derive, Verify, Refine, Satisfy. | Verify these seven items. | P2 |
| FR-LANG-109 | The system shall provide a "SysML Requirement Extensions" Toolbox page with exactly: Extended Requirement, Functional Requirement, Interface Requirement, Performance Requirement, Physical Requirement, Design Requirement. | Verify these six items; drop each; verify stereotypes extendedRequirement, functionalRequirement, interfaceRequirement, performanceRequirement, physicalRequirement, designConstraint. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.10 Toolbox: SysML StateMachine and Use Case

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-110 | The system shall provide a "SysML StateMachine Objects" Toolbox page with exactly: State, StateMachine, Initial, Final, Choice, History, Junction, Entry, Exit, Terminate, Fork/Join. | Open a SysML State Machine diagram; verify these 11 items. | P2 |
| FR-LANG-111 | The system shall provide a "SysML State Relationships" Toolbox page containing Transition. | Verify Transition is present. | P2 |
| FR-LANG-112 | The system shall provide an "Additional" Toolbox section on SysML State Machine diagrams with exactly: Send, Event (Signal), Trigger. [unverified] | Verify these items exist and create the corresponding UML elements. | P2 |
| FR-LANG-113 | The system shall provide a "SysML Use Case Objects" Toolbox page with exactly: Actor, Use Case, Boundary. | Open a SysML Use Case diagram; verify these three items. | P2 |
| FR-LANG-114 | The system shall provide a "SysML Use Case Relationships" Toolbox page with exactly: Communication Path, Generalize, Include, Extend. | Verify these four items. | P2 |
| FR-LANG-115 | The system shall provide a "SysML Patterns" section on the Use Case Toolbox with item "Basic Use Case", which creates an Actor, a Use Case and a System Boundary connected together. | Drag Basic Use Case onto the diagram; verify three elements and a Communication Path are created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.11 Blocks, value types, units and quantity kinds

Blocks are the main structural unit. Their structural features are parts, references and values; their behavioral features are operations and receptions. Value Types carry a quantity kind and a unit.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-116 | The system shall model a SysML Block as a Class stereotyped block with a Boolean tagged value isEncapsulated (default false). | Create a Block; verify the stereotype and the isEncapsulated tag with value false. | P2 |
| FR-LANG-117 | The system shall allow a Block to own Parts, References, Values, Ports, Constraint Properties, Operations and Receptions. | Add one feature of each kind to a Block via the Features window; verify each is stored and listed in the appropriate compartment. | P2 |
| FR-LANG-118 | The system shall allow the Classifier Behavior of a Block to be set to an owned Activity, StateMachine or Interaction from the Block's properties. | Set an owned Activity as classifier behavior; verify the "classifier behavior" compartment shows it. | P2 |
| FR-LANG-119 | The system shall model ValueType as a DataType stereotyped valueType with tagged values quantityKind (reference to an InstanceSpecification stereotyped QuantityKind) and unit (reference to an InstanceSpecification stereotyped Unit). | Create a ValueType "Viscosity"; set unit and quantityKind; verify both tags reference the chosen elements. | P2 |
| FR-LANG-120 | The system shall model Unit and QuantityKind as InstanceSpecifications stereotyped Unit and QuantityKind (SysML 1.4/1.5) with tagged values symbol, description and definitionURI, and Unit additionally with quantityKind. | Create a Unit; verify the tags symbol, description, definitionURI and quantityKind exist. | P2 |
| FR-LANG-121 | The system shall support the SysML 1.1 "dimension" stereotype and tag in SysML 1.1 models, corresponding to quantityKind in SysML 1.2 and later. | Open a SysML 1.1 model with a dimension element; verify it is recognised and displayed. | P2 |
| FR-LANG-122 | The system shall allow Block properties to be typed by the SysML primitive value types Number, Integer, Real, Complex, Boolean and String. | Type a value property as Real; verify it is listed in the "values" compartment. | P2 |
| FR-LANG-123 | The system shall provide or allow import of reusable model libraries of SI quantity kinds, units and SI Value Types for use in Value Type definitions. [unverified] | Open the SI library (from Model Builder or Reusable Asset Service); type a value property by an SI Value Type. | P2 |
| FR-LANG-124 | The system shall support Enumeration elements on BDDs as value types listing literal values. | Create Enumeration with three literals; type a value property by it; verify it shows in values compartment. | P2 |
| FR-LANG-125 | The system shall allow a Port or Part type to be set through a "Select Property Type" dialog opened by Ctrl+L or the context command "Advanced > Set Property Type...". | Select a Part; press Ctrl+L; choose a Block; verify the Part's type label updates. | P2 |
| FR-LANG-126 | The system shall, when a Block is Ctrl-dragged from the Browser onto another Block on a diagram, offer a Paste dialog with a "Drop as" choice including Part (Property) and Port, and create a feature typed by the dragged Block. | Ctrl-drag Block B onto Block A; choose Port; verify a Port typed B is created under A. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.12 Ports, interface blocks and flows

SysML 1.3 and later use Full Ports and Proxy Ports typed by Blocks or Interface Blocks that own Flow Properties; SysML 1.1/1.2 used Flow Ports and Flow Specifications, which remain available as deprecated items.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-127 | The system shall model Full Port and Proxy Port as Ports stereotyped FullPort and ProxyPort, and Interface Block as a Block stereotyped InterfaceBlock that cannot own behaviors or internal parts. | Create each; verify stereotypes; attempt to add a Part to an Interface Block; verify it is rejected or flagged by validation. | P2 |
| FR-LANG-128 | The system shall model Flow Property as a Property stereotyped FlowProperty with tag direction of enumeration FlowDirection (in, out, inout; default inout). | Create a Flow Property; verify the direction tag and its three allowed values. | P2 |
| FR-LANG-129 | The system shall model Directed Feature with tag featureDirection of enumeration FeatureDirection (provided, required, providedrequired), editable from a "SysML1.n" tab or "Tags" tab of the Properties window. | Create a Directed Feature; set featureDirection to required; verify persistence. | P2 |
| FR-LANG-130 | The system shall support deprecated Flow Port (stereotype flowPort, with direction tag and isAtomic/isConjugated semantics) and Flow Specification (Interface stereotyped flowSpecification owning flow properties). | Open a SysML 1.2 model with Flow Ports; verify they render and their direction is editable. | P2 |
| FR-LANG-131 | The system shall provide a "Conjugated" checkbox in the Property section of a Port's properties; when checked, the Port inverts the directions of its type's Flow Properties and the type label on the diagram is prefixed with "~". | Check Conjugated on a Port typed "Camera Interface"; verify label "~Camera Interface" and inverted arrows. | P2 |
| FR-LANG-132 | The system shall display direction arrows on Ports, Full Ports and Proxy Ports derived from the direction tags of the Flow Properties owned by the Port's type: in-only shows an inward arrow, out-only an outward arrow, mixed shows both, and none shows no arrow. | Type a Port by an Interface Block with one in and one out Flow Property; verify both arrowheads; set all to none; verify no arrows. | P2 |
| FR-LANG-133 | The system shall propagate the Port direction arrows to the same Port shown on the owning Block's Internal Block and Parametric diagrams. | Open the Block's IBD; verify the Port shows the same arrows. | P2 |
| FR-LANG-134 | The system shall support nested Ports: a Port typed by a Block that owns Ports can display those Ports nested on its own edge, selected via "Features > Interaction Points" with "Show Owned/Inherited" checked. | Type Port "Equation" by Block ComplexNumber (Ports Real, Imaginary); tick both in Interaction Points; verify they appear on the edge of "Equation". | P2 |
| FR-LANG-135 | The system shall keep nested Ports attached to the edge of their parent Port when the parent is moved or resized. | Move and resize the parent Port; verify child Ports stay on its border. | P2 |
| FR-LANG-136 | The system shall support nested Ports for every SysML version and for UML Ports. | Repeat nested port test in a SysML 1.3 model and on a UML Component; verify it works. | P2 |
| FR-LANG-137 | The system shall allow IBD Ports to show compartments (tagged values, constraints, attributes) via "Advanced > Show Compartments" and "Compartment Visibility". | Enable compartments on a Port; verify its tagged values are listed in a compartment on the Port. | P2 |
| FR-LANG-138 | The system shall model Item Flow as an Information Flow stereotyped ItemFlow carrying conveyed items and an optional itemProperty tag referencing a Property of the enclosing Block. | Draw Item Flow between two Ports; set conveyed item and itemProperty; verify both stored and conveyed item name shown on the connector. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.13 Block compartments

SysML Blocks and Constraint Blocks show compartments listing child elements (visible by default) and related elements via connectors (hidden by default). A compartment appears only when at least one matching element exists and is not already drawn on the diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-139 | The system shall provide these child-element compartments on SysML Blocks: adjunct (AdjunctProperty parts), bound reference (BoundReference parts), classifier behavior, constraints (constraintProperty parts), directed features (DirectedFeature parts), flow ports (flowPort ports), flow properties (flowProperty parts), full ports (fullPort ports), owned behaviors, parameters (constraintParameter ports/parts), participants (participantProperty parts), parts (properties from Part Association), ports (ports not matched by other compartments), properties (unstereotyped parts), proxy ports (proxyPort ports), references (parts with isReference true), values (parts typed by valueType), and one compartment per other stereotype named after that stereotype. | Create a Block owning one feature of each kind, none drawn; verify each named compartment appears listing the right feature. | P2 |
| FR-LANG-140 | The system shall provide these related-element compartments on SysML Blocks: allocatedFrom, allocatedTo, derived, derivedFrom, master, refinedBy, satisfiedBy, tracedTo, verifiedBy, refines, satisfies, tracedFrom, verifies, derived from the allocate, deriveReqt, copy, refine, satisfy, trace and verify connectors. | Connect a Block by satisfy to a Requirement not on the diagram; enable satisfies; verify the Requirement name is listed. | P2 |
| FR-LANG-141 | The system shall show child-element compartments by default and hide related-element compartments by default. | Create a fresh Block with a part and a satisfy link; verify parts shown and satisfies hidden. | P2 |
| FR-LANG-142 | The system shall hide a compartment when no matching element exists or all matching elements are drawn on the diagram. | Drag the only flowPort onto the diagram; verify "flow ports" compartment disappears. | P2 |
| FR-LANG-143 | The system shall allow compartment visibility to be toggled via a Compartment Visibility dialog (Ctrl+Shift+Y), the Compartments tab of the diagram Properties window, and the diagram Properties dialog Element page. | Toggle "allocatedTo" in each of the three places; verify the diagram updates. | P2 |
| FR-LANG-144 | The system shall show on Constraint Blocks, in addition to Block compartments, a "parameters" compartment listing unstereotyped parts, with constraintProperty and objectiveFunction parts listed in compartments named after their stereotypes. | Create a Constraint Block with three parameters; verify "parameters" compartment lists them. | P2 |
| FR-LANG-145 | The system shall allow a Note linked by a Notelink to a Block to display its AllocatedTo or AllocatedFrom elements via "Link this Note to an Element feature" with Feature Type AllocatedTo or AllocatedFrom. | Link a Note; choose AllocatedTo; verify Note shows names of allocation targets. | P2 |
| FR-LANG-146 | The system shall allow "Create Linked Note" on a SysML relationship to produce a callout note showing the relationship name (for example satisfiedBy, satisfies, allocatedTo) and the related element. | Right-click a satisfy connector; Create Linked Note; verify note shows "satisfiedBy" with Block name. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf

### 4.2.14 Associations and parts generation

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-147 | The system shall create an anonymous Part property on the target Block when a Part Association is drawn between two Blocks, bound to the association end. | Draw Part Association A->B; verify a part typed by A (anonymous) is created on B, per guide semantics. | P2 |
| FR-LANG-148 | The system shall create an anonymous Reference property on the source Block when a directed Reference Association (or a Quick Linker Association with "Association default = source --> target") is drawn. | Draw Reference Association A->B; verify a reference property on A. | P2 |
| FR-LANG-149 | The system shall keep a property and its bound association end synchronized both ways: role name, multiplicity and aggregation on the association update the part's name, multiplicity and isReference, and vice versa. | Rename the association role; verify the part name changes; change part multiplicity; verify the role multiplicity changes. | P2 |
| FR-LANG-150 | The system shall provide "Bind to Connector Role" (Browser: Add > Bind to Connector Role; IBD: Advanced > Bind to Connector Role) to bind an existing property to an association end chosen from the parent Block's associations. | Bind an unbound part to an association; verify bidirectional sync then works. | P2 |
| FR-LANG-151 | The system shall, when an association bound to a property is deleted and the diagram is saved, ask whether to also delete the property or keep it unbound; a locked property shall not be deleted. | Delete such an association; save; verify the prompt and both outcomes; lock the property and verify it survives. | P2 |
| FR-LANG-152 | The system shall model Association Block as an Association Class stereotyped block, and Shared Association as an association with shared aggregation. | Create each; verify element and aggregation kinds. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.15 Synchronize Structural Elements

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-153 | The system shall provide a "Synchronize Structural Elements" command on the background context menu (outside the frame) of an Internal Block or Parametric diagram that adds to the frame every structural feature owned by the Block, properties derived from its associations, and edge-mounted Ports for all its Ports. | Define parts, ports and an association on a Block; create its IBD; run the command; verify all appear, ports on the frame edge. | P2 |
| FR-LANG-154 | The system shall, when Synchronize Structural Elements is run on an IBD and an association end of the Block has a role name with no bound property, create the property on the Block and place it on the IBD. | Name an association role; run the command; verify a new part on Block and diagram. | P2 |
| FR-LANG-155 | The system shall provide "Synchronize Structural Elements" on a SysML Activity diagram child of an Activity, adding missing Activity Parameters (edge mounted), properties from associations, and Action Pins. | Add a parameter to the Activity after creating its diagram; run the command; verify the new parameter is placed on the frame. | P2 |
| FR-LANG-156 | The system shall not duplicate elements already shown when Synchronize Structural Elements is run repeatedly. | Run the command twice; verify element count unchanged. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.16 Constraint blocks, parametrics and binding

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-157 | The system shall model Constraint Block as a Class stereotyped ConstraintBlock whose constraints are equations and whose parameters are Properties/Ports stereotyped constraintParameter. | Create a Constraint Block with equation "f = m * a"; verify stereotype and three parameters. | P2 |
| FR-LANG-158 | The system shall provide an "Edit ConstraintBlock" dialog (context command on a Constraint Block) where the user types one or more equations and the system parses them and lists extracted parameters, marking not-yet-existing ones with "+". | Enter "v_rel = der(s_rel)", "f = d * v_rel"; verify parameters v_rel, s_rel, f, d listed with "+". | P2 |
| FR-LANG-159 | The system shall create new parameters on close after a confirmation prompt, or individually via the "Create Parameter" context command. | Close the dialog; answer Yes; verify parameters created. | P2 |
| FR-LANG-160 | The system shall, when a constraint is deleted in the dialog, list parameters used only by it under "Not Required Parameters", offering "Delete Parameter" and "Delete All Not-Required Parameters". | Delete a constraint; verify its unique parameter moves to Not Required; delete it. | P2 |
| FR-LANG-161 | The system shall, when an equation edit replaces one symbol with another, offer a "Rename 'old' to 'new'" command that renames the existing parameter preserving its binding connectors. | Change "d" to "dampingCoefficient"; choose Rename; verify the parameter keeps its binding connector. | P2 |
| FR-LANG-162 | The system shall parse function calls in equations (no space before "("), extracting arguments as parameters but not the function name. | Enter "r = cos(x)"; verify r and x extracted, not cos. | P2 |
| FR-LANG-163 | The system shall provide an "Edit Built-In Variables..." list (comma-separated) of names never extracted as parameters, for example "time". | Add "time"; enter "r = cos(time)"; verify only r is extracted. | P2 |
| FR-LANG-164 | The system shall support composite Constraint Blocks whose parameters and constraints come from component Constraint Blocks (constraint properties), evaluating component constraints in dependency order. | Build K from K1, K2, K1TimesK2; verify K shows inherited parameters a, b, c, d, K. | P2 |
| FR-LANG-165 | The system shall provide an "Edit Constraint Property..." command opening a "SysML ConstraintProperty Parameter Binding" dialog listing each parameter with a button that opens a "Hierarchy Properties Picker". | Right-click a ConstraintProperty; open the dialog; verify parameters listed. | P2 |
| FR-LANG-166 | The system shall, in the Hierarchy Properties Picker, show the property tree of the context Block including properties nested inside Ports and Parts, with checkboxes only on type-compatible properties. | Open the picker for parameter c of type Real; verify only Real-typed properties are selectable, including cIn.val. | P2 |
| FR-LANG-167 | The system shall, on binding a parameter, place the chosen (possibly nested) property on the diagram and draw a Binding Connector between it and the parameter, and shall display the equation with bound property names substituted. | Bind F, M, A to Property2, Property3, Property1; verify connectors and the equation shown as "Property2 = Property3 * Property1". | P2 |
| FR-LANG-168 | The system shall provide a navigation button in the binding dialog that opens the Edit ConstraintBlock dialog for the typing Constraint Block. | Click the button; verify Edit ConstraintBlock opens for the type. | P2 |
| FR-LANG-169 | The system shall model Binding Connector as a Connector stereotyped BindingConnector. | Draw one; verify stereotype. | P2 |
| FR-LANG-170 | The system shall provide a "SysML > Simulate Diagram" context command on Parametric diagrams as a hook to the simple script-based parametric simulation, and Parametric diagrams as input to OpenModelica, MATLAB Simulink and Octave simulation per SysPhS; the engines are specified in the simulation chapter. | Verify the command exists and opens the Simulation Configuration dialog (see simulation chapter). | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.17 Requirements and requirement relationships

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-171 | The system shall model a SysML Requirement as a Requirement element with tagged values "id" (string) and "text" (string, multi-line), displayable via the Tags compartment (Ctrl+Shift+Y > Show Element Compartments > Tags) and visible in the Summary window. | Create a Requirement; set id and text; enable Tags compartment; verify both displayed. | P2 |
| FR-LANG-172 | The system shall treat EA standard Requirements and SysML Requirements as interchangeable for Specification Manager, Traceability window and Relationship Matrix. | Open SysML Requirements in the Specification Manager; verify they are listed and editable. | P2 |
| FR-LANG-173 | The system shall model Extended Requirement with tagged values source (string), risk (RiskKind: High, Medium, Low) and verifyMethod (VerificationMethodKind: Analysis, Demonstration, Inspection, Test). | Create an Extended Requirement; verify the three tags and allowed values. | P2 |
| FR-LANG-174 | The system shall model Functional, Interface, Performance, Physical and Design requirements as specializations of Extended Requirement inheriting its tags. | Create a Performance Requirement; verify source, risk, verifyMethod present. | P2 |
| FR-LANG-175 | The system shall model Test Case with a verdict tag of VerdictKind (pass, fail, inconclusive, error) that also accepts user-defined values and can be shown or hidden per diagram. | Set verdict to inconclusive; show the tag on one diagram and hide on another; verify. | P2 |
| FR-LANG-176 | The system shall model the requirement relationships as Abstractions/Dependencies stereotyped trace, copy, deriveReqt, verify, refine and satisfy, drawn as dashed lines with open arrowheads from client to supplier and the stereotype keyword. | Draw each; verify stereotype and direction (e.g. satisfy from Block to Requirement, verify from Test Case to Requirement). | P2 |
| FR-LANG-177 | The system shall model the Containment relationship as namespace containment drawn with a circled-plus at the container end, independent of Browser nesting. | Draw Containment from parent to two children; verify the notation; confirm Browser nesting is not changed. | P2 |
| FR-LANG-178 | The system shall, when a Copy connector is drawn from a Requirement to a master Requirement whose text is set, copy the master text into the client's "text" tag and make it read-only. | Draw copy; verify client text equals master text and cannot be edited. | P2 |
| FR-LANG-179 | The system shall allow a Rationale comment to be attached to a requirement relationship such as satisfy. | Attach a Rationale to a satisfy connector; verify it is stored. | P2 |
| FR-LANG-180 | The system shall restrict copy and deriveReqt to Requirement-to-Requirement and verify sources to Test Case or other named behaviours, and offer these via the Quick Linker from Requirements. [unverified] | Use Quick Linker from a Requirement to a Block; verify copy is not offered; to another Requirement, verify copy and deriveReqt offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.18 Allocations, views and other stereotypes

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-181 | The system shall model Allocate as an Abstraction stereotyped allocate pointing from the allocated element to the allocation target. | Draw Allocate from Activity to Block; verify stereotype and direction. | P2 |
| FR-LANG-182 | The system shall provide an "Allocations" Model Search under the "SysML 1.5" search category that lists all allocate abstractions with From and To elements. | Run the search; verify each allocation row lists its From and To. | P3 |
| FR-LANG-183 | The system shall model View (Class stereotyped view) with tags viewpoint and stakeholder, Viewpoint (stereotyped viewpoint) with tags concern, concernList, language, method, presentation, purpose and stakeholder, and Stakeholder (stereotyped stakeholder) with tag concern. [unverified] | Create each; verify the tags. | P2 |
| FR-LANG-184 | The system shall model Conform as a Generalization/Dependency stereotyped conform from a View to a Viewpoint and Expose as a Dependency stereotyped expose from a View to any element. | Draw each; verify stereotype and allowed ends. | P2 |
| FR-LANG-185 | The system shall model Element Group as a Comment stereotyped ElementGroup with tags criterion, name, size and member. [unverified] | Create one; verify tags. | P2 |
| FR-LANG-186 | The system shall model Participant Property (tag end), Connector Property (tag connector), Bound Reference (tag boundEnd), Adjunct Property (tag principal), End Path Multiplicity (tags lower, upper, isOrdered, isUnique) and Distributed Property per the SysML 1.5 profile. | Create each; verify the tags. | P2 |
| FR-LANG-187 | The system shall model Rate, Continuous, Discrete, Probability, Optional, ControlOperator, NoBuffer and Overwrite stereotypes per the SysML 1.5 Activities profile, with the rate tag on Rate. | Apply Rate to a Parameter; verify rate tag. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

### 4.2.19 Model patterns and reusable libraries

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-188 | The system shall provide in the Model Builder for the SysML Perspective pattern groups for: Project Structures, Requirements diagrams, Use Case diagrams, Activity diagrams, Block Definition diagrams, Internal Block diagrams, Parametric diagrams, StateMachine diagrams, Libraries, Model elements and OpenModelica Case Studies. | Open Model Builder (Ctrl+Shift+M); choose SysML; verify these groups. | P2 |
| FR-LANG-189 | The system shall provide a "Basic MBSE Project" pattern in the "SysML 1.n Project Structures" group that creates a standard MBSE package structure. | Apply the pattern; verify the package tree is created. | P2 |
| FR-LANG-190 | The system shall provide in the "SysML 1.5 Requirements Diagrams" group the patterns One Level Requirement Hierarchy, Two Level Requirement Hierarchy, Composite Requirement Hierarchy and Requirements Traceability, each with a description panel. | Select each pattern; verify description shown; create; verify diagram. | P2 |
| FR-LANG-191 | The system shall provide StateMachine patterns including "State with Regions". | Apply the pattern; verify a composite state with two regions. | P2 |
| FR-LANG-192 | The system shall provide a Diagram Builder pattern for each of the nine SysML diagram types. | Open Diagram Builder (Ctrl+Insert); verify a SysML pattern per diagram type. | P2 |
| FR-LANG-193 | The system shall support modeling reusable libraries as Model Library packages containing Blocks, Constraint Blocks, Value Types, units, quantity kinds, Data Types and Flow Specifications, and shall provide the SI Definitions and SI Value Types libraries. [unverified] | Create a modelLibrary package; reuse a Block from it in another model; verify typing across packages. | P2 |
| FR-LANG-194 | The system shall include a SysML 1.5 example model (HSUV) accessible as a pattern or example. [unverified] | Open the example; verify HSUV structure diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf

### 4.2.20 Migration to later SysML version

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-195 | The system shall provide an automation API operation Project.Migrate(guid, fromTechnology, toTechnology) that updates stereotypes and tagged values of all elements, attributes, connectors and diagrams under a Package or element from one SysML version to the next. | Call Migrate with "SysML1.1", "SysML1.2" on a package; verify updated stereotypes. | P4 |
| FR-LANG-196 | The system shall provide built-in "Migrate" scripts in the SysML 1.3 and SysML 1.4 script groups for migrating 1.2 to 1.3 and 1.3 to 1.4, requiring both source and target technologies enabled. | Enable 1.3 and 1.4; select a 1.3 package; run the SysML 1.4 Migrate script; verify elements now use 1.4 profile. | P4 |
| FR-LANG-197 | The system shall, migrating 1.1 to 1.2, rename stereotype dimension to quantitykind, remove stereotype dataType, migrate tag dimension to quantitykind on unit and valueType, and move isConjugated on flowPort to custom properties. | Migrate a 1.1 model; verify each change. | P4 |
| FR-LANG-198 | The system shall not provide or require migration from SysML 1.4 to 1.5. | Verify no 1.4->1.5 migration command exists; 1.4 model works under 1.5. | P2 |
| FR-LANG-199 | The system shall support 1.1 to 1.3 migration by chaining 1.1->1.2 and 1.2->1.3. | Migrate a 1.1 package twice; verify 1.3 result. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

### 4.2.21 Notation and EA-specific rendering

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-200 | The system shall render all SysML elements and connectors per the OMG SysML 1.x notation and EA's SysML rendering (owned by the rendering chapter), including stereotype keywords in guillemets and the SysML diagram frame header. | Compare rendered diagrams against reference images; pixel diff within tolerance. | P2 |
| FR-LANG-201 | The system shall show the "oo" composite indicator on States and Blocks with child diagrams and support diagram preview from that indicator. | Give a State a child diagram; verify indicator and preview. | P2 |
| FR-LANG-202 | The system shall render diagram frames applied in this version so older readers (EA earlier than 14.0) see the parent object drawn on the diagram (compatibility). [unverified] | Open a framed diagram in compatibility mode; verify fallback rendering. | P2 |
| FR-LANG-203 | The system shall provide Package contents compartment on SysML Packages and allow showing elements nested graphically within Packages. | Enable Package Contents compartment; verify listing. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://www.omg.org/spec/SysML/1.5/

## 4.3 BPMN (Business Process Model and Notation)

BPMN is the OMG notation for business processes, collaborations, choreographies and conversations. EA 17.2 ships it as two MDG Technologies: "BPMN 2.0" (current, aligned with OMG BPMN 2.0.2, also used as the graphical front-end for BPEL 2.0) and the legacy "BPMN 1.1" (with BPMN 1.0 toolboxes kept for old models). The BPMN 2.0 facilities are available through the Business Modeling > BPMN Perspective; the BPMN 1.0/1.1 toolboxes are reached only through Business Modeling > All Business Modeling or a custom Perspective. The technology also contributes a BPMN-specific Glossary, Quick Linker entries and Toolbox Shortcut menu entries.

### 4.3.1 Technology and enablement

The BPMN technologies are built-in MDG Technologies that can be enabled, disabled and selected as the active technology, and are surfaced through Perspectives.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-204 | The system shall provide a built-in MDG Technology named "BPMN 2.0" that contributes the BPMN 2.0 profile (stereotypes and Tagged Value definitions), diagram types, Toolbox pages, Quick Linker rules and Model Builder patterns. | Open the MDG Technologies manager; verify "BPMN 2.0" is listed, can be enabled and disabled, and that disabling it hides the BPMN 2.0 diagram types from the New Diagram dialog. | P2 |
| FR-LANG-205 | The system shall provide a built-in MDG Technology for BPMN 1.1 (including the BPMN 1.0 toolbox set) so that models created with the older profile open, render and remain editable. [unverified] | Open a model containing BPMN 1.1 stereotyped elements; verify the elements show their BPMN 1.1 notation and their Tagged Values are listed and editable. | P2 |
| FR-LANG-206 | The system shall provide a Perspective "BPMN" under the Business Modeling Perspective group that restricts New Diagram choices, Toolbox pages and Model Builder patterns to BPMN 2.0 (and BPEL 2.0). | Select Business Modeling > BPMN; open the New Diagram dialog and Model Builder; verify only BPMN 2.0 diagram types and BPMN/BPEL patterns are offered. | P2 |
| FR-LANG-207 | The system shall expose the BPMN 1.0 and BPMN 1.1 Toolbox pages only when the Business Modeling > All Business Modeling Perspective (or a custom Perspective that includes them) is selected. | Select the BPMN Perspective and search the Toolbox for "BPMN 1.1": no result. Select All Business Modeling: the BPMN 1.1 pages are found. | P2 |
| FR-LANG-208 | The system shall allow BPMN 2.0 to be set as the active default technology so that its Toolbox pages are shown directly without searching. | Set BPMN 2.0 as active technology; open any diagram; verify the BPMN 2.0 Toolbox pages are listed in the Toolbox. | P2 |
| FR-LANG-209 | The system shall let the user locate every BPMN 2.0 Toolbox page through the "Find Toolbox Item" dialog by entering "BPMN 2.0" or a page name such as "BPMN 2.0 Collaboration". | Press Ctrl+Shift+3, open Find Toolbox Item, type "BPMN 2.0 Choreography"; verify that page opens in the Toolbox. | P2 |
| FR-LANG-210 | The system shall provide a technology-specific Glossary for BPMN that lists BPMN terms and their definitions. | Open the Glossary with the BPMN Perspective active; verify BPMN terms (for example "Pool", "Gateway", "Sequence Flow") are present with definitions. | P2 |
| FR-LANG-211 | The system shall offer BPMN element and connector entries in the Quick Linker and in the Toolbox Shortcut (diagram background) menu of BPMN diagrams. | On a BPMN 2.0 Business Process diagram, drag the Quick Linker arrow from an Activity to empty space; verify BPMN element types and Sequence Flow are offered. Right-click the background; verify BPMN items in the shortcut menu. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.2 Diagram types

BPMN 2.0 in EA offers four standard diagram types plus a BPEL diagram. When a diagram is created the user is asked whether to create an encapsulating container element appropriate to the diagram type.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-212 | The system shall provide a BPMN 2.0 "Business Process" diagram type for modeling the flow of Activities, Events and Gateways inside one process. | New Diagram > BPMN 2.0 > Business Process; verify the diagram opens with the "BPMN 2.0 Business Process" Toolbox pages. | P2 |
| FR-LANG-213 | The system shall provide a BPMN 2.0 "Choreography" diagram type for modeling ordered message exchanges between Participants. | New Diagram > BPMN 2.0 > Choreography; verify the "BPMN 2.0 Choreography" Toolbox pages are shown. | P2 |
| FR-LANG-214 | The system shall provide a BPMN 2.0 "Collaboration" diagram type for modeling Pools (Participants) and the Message Flows between them, in both black-box and white-box form. | New Diagram > BPMN 2.0 > Collaboration; verify the "BPMN 2.0 Collaboration" Toolbox pages are shown. | P2 |
| FR-LANG-215 | The system shall provide a BPMN 2.0 "Conversation" diagram type for modeling Conversations (groups of message exchanges) linked to Participants. | New Diagram > BPMN 2.0 > Conversation; verify the "BPMN 2.0 Conversation" Toolbox pages are shown. | P2 |
| FR-LANG-216 | The system shall provide a BPMN 2.0 "BPEL" diagram type used to capture BPEL 2.0 process descriptions with BPMN 2.0 constructs. | New Diagram, Select From "BPMN 2.0", Diagram Types "BPEL"; verify a BPEL diagram is created and the Business Process Toolbox pages are shown. | P2 |
| FR-LANG-217 | The system shall provide a BPMN 1.1 Business Process diagram type for legacy models. [unverified] | With All Business Modeling selected, create a BPMN 1.1 Business Process diagram; verify it opens with the BPMN 1.1 Toolbox. | P2 |
| FR-LANG-218 | The system shall, on creation of a BPMN 2.0 diagram, prompt whether to create an encapsulating element: a Business Process for a Business Process diagram, a Choreography Model for a Choreography diagram, a Collaboration Model for a Collaboration or BPEL diagram, and a Conversation Model for a Conversation diagram. | Create each of the four diagram types and a BPEL diagram, answer Yes; verify the stated container element is created in the Browser and the diagram is nested under it. | P2 |
| FR-LANG-219 | The system shall support a diagram flow direction setting on BPMN 2.0 diagrams with values None (default), Horizontal and Vertical, set from the diagram background context menu "Set Diagram Flow Direction". | Right-click a BPMN 2.0 diagram background > Set Diagram Flow Direction > Vertical; verify the setting is stored and shown as checked when the menu is reopened. | P2 |
| FR-LANG-220 | The system shall, when the flow direction is Horizontal, make Pool and Lane elements span the full diagram width, and when Vertical, span the full diagram height. | Set Horizontal; add a Pool; verify its width equals the diagram width. Switch to Vertical; verify the Pool takes the full height. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.3 BPMN 2.0 Toolbox pages

Each BPMN 2.0 diagram type has its own element page and connector page, and all of them share the "BPMN 2.0 Types" page of non-graphical elements. Item names below are exact Toolbox captions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-221 | The system shall provide a Toolbox page "BPMN 2.0 Business Process" containing exactly these element items: Business Process, BPEL, Activity, Global Task, Data Object, Data Store, Start Event, Intermediate Event, End Event, Gateway, Pool, Lane, Message, Group, Text Annotation. | Open a Business Process diagram; compare the element page items, in order, with the list. | P2 |
| FR-LANG-222 | The system shall provide a Toolbox page "BPMN 2.0 Business Process Connectors" containing these connector items: Sequence Flow, Association, Message Flow, Data Association, Conversation Link. | Open a Business Process diagram; verify the connector page lists the five items. | P2 |
| FR-LANG-223 | The system shall provide a Toolbox element page for "BPMN 2.0 Choreography" containing: Choreography Model, Choreography, Start Event, Intermediate Event, End Event, Gateway, Message, Pool, Text Annotation. | Open a Choreography diagram; compare the element items with the list. | P2 |
| FR-LANG-224 | The system shall provide a Toolbox connector page for BPMN 2.0 Choreography containing: Sequence Flow, Association, Message Flow. | Open a Choreography diagram; verify the three connector items. | P2 |
| FR-LANG-225 | The system shall provide a Toolbox element page "BPMN 2.0 Collaboration" containing: Collaboration Model, Pool, Lane, Conversation, Start Event, Intermediate Event, End Event, Gateway, Activity, Data Object, Data Store, Choreography, Group, Text Annotation. | Open a Collaboration diagram; compare the element items with the list. | P2 |
| FR-LANG-226 | The system shall provide a Toolbox connector page for BPMN 2.0 Collaboration containing: Message Flow, Conversation Link, Sequence Flow, Association. | Open a Collaboration diagram; verify the four connector items. | P2 |
| FR-LANG-227 | The system shall provide a Toolbox element page "BPMN 2.0 Conversation" containing: Conversation Model, Conversation, Pool, Activity, Start Event, Intermediate Event, End Event, Gateway, Text Annotation. | Open a Conversation diagram; compare the element items with the list. | P2 |
| FR-LANG-228 | The system shall provide a Toolbox connector page for BPMN 2.0 Conversation containing: Conversation Link, Message Flow, Sequence Flow, Association. | Open a Conversation diagram; verify the four connector items. | P2 |
| FR-LANG-229 | The system shall provide a Toolbox page "BPMN 2.0 Types", shown with every BPMN 2.0 diagram type, containing these items: Assignment, CorrelationKey, CorrelationProperty, CorrelationPropertyBinding, CorrelationPropertyRetrievalExpression, CorrelationSubscription, Category, CategoryValue, ComplexBehaviorDefinition, ItemDefinition, Error, Escalation, Signal, IOSpecification, InputSet, OutputSet, InputOutputBinding, Interface, Endpoint, Operation, Participant (created as a Pool element), Resource, ResourceRole, ResourceParameter, Property, ConversationAssociation, PartnerEntity, PartnerRole. | Open each of the four BPMN 2.0 diagram types; verify the BPMN 2.0 Types page is present and lists all 28 items. | P2 |
| FR-LANG-230 | The system shall create a Pool element (stereotype for Participant) when the Participant item of the BPMN 2.0 Types page is used. | Drag "Participant" from BPMN 2.0 Types onto a Collaboration diagram; verify a Pool element is created. | P2 |
| FR-LANG-231 | The system shall provide the BPMN 1.1 Toolbox pages, including core flow objects (Business Process, Activity, Start Event, Intermediate Event, End Event, Gateway), swimlanes (Pool, Lane), artifacts (Data Object, Group, Text Annotation) and connectors (Sequence Flow, Message Flow, Association), plus a BPMN 1.1 types page with supporting elements (for example Transaction, WebService, Condition) referenced by BPMN 1.1 tags. [unverified] | With All Business Modeling active, open the BPMN 1.1 pages; verify each listed item exists and creates a BPMN 1.1 stereotyped element or connector. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/, https://www.omg.org/spec/BPMN/1.1/

### 4.3.4 Element kinds and type selection

In EA most BPMN 2.0 variants (task kinds, sub-process kinds, event triggers, gateway kinds) are not separate Toolbox items but are chosen on one element through a 'Type' field, instant menus at drop time and Tagged Values.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-232 | The system shall let a BPMN 2.0 Activity be typed as a Task or a Sub-Process, and, as a Task, as one of: Abstract, Business Rule, Manual, Receive, Script, Send, Service, User. | Open an Activity's properties, set Type to Task and taskType to each value in turn; verify each value is accepted and stored. | P2 |
| FR-LANG-233 | The system shall let a BPMN 2.0 Sub-Process be typed as one of: Ad-Hoc, Call Activity, Compensation, Embedded, Event, Transaction. | Set an Activity to Sub-Process and select each sub-process type; verify each value is stored. | P2 |
| FR-LANG-234 | The system shall provide a 'Type' selector on the BPMN2.0 tab of an Activity's properties that includes, at minimum, abstractTask, subProcess and callProcessActivity. | Open an Activity, BPMN2.0 tab, open the Type drop-down; verify those three values are offered. | P2 |
| FR-LANG-235 | The system shall support the Start Event triggers Compensation, Conditional, Error, Escalation, Message, Multiple, None, Parallel Multiple, Signal and Timer through the eventDefinition Tagged Value. | Create a Start Event; set eventDefinition to each value; verify each is accepted and the notation marker changes accordingly. | P2 |
| FR-LANG-236 | The system shall support the Intermediate Event triggers Cancel, Compensation, Conditional, Error, Escalation, Link, Message, Multiple, None, Parallel Multiple, Signal and Timer. | Create an Intermediate Event; set each trigger; verify each is accepted and the marker updates. | P2 |
| FR-LANG-237 | The system shall support the End Event results Cancel, Compensation, Error, Escalation, Message, Multiple, None, Signal and Terminate. | Create an End Event; set each result; verify each is accepted and the marker updates. | P2 |
| FR-LANG-238 | The system shall provide Event 'Type' values that combine position and behaviour, including "Throwing > <trigger>", "Boundary Non-Interrupting > <trigger>" and, for Start Events, "Event Sub-Process Interrupting > <trigger>" and "Event Sub-Process Non-Interrupting > <trigger>". | Open an Intermediate Event's properties and select "Throwing > Escalation"; open a Start Event and select "Event Sub-Process Non-Interrupting > Timer"; verify both are stored and the notation (thrown filled marker, dashed outline for non-interrupting) matches BPMN 2.0.2. | P2 |
| FR-LANG-239 | The system shall store the interrupting behaviour of Start Events of Event Sub-Processes and of boundary events in an isInterrupting property. | Set a Start Event to "Event Sub-Process Interrupting > Timer"; verify isInterrupting is true; change to Non-Interrupting; verify it is false. | P2 |
| FR-LANG-240 | The system shall support Gateway kinds Exclusive, Inclusive, Parallel, Complex and Event (event-based), with an Event-based gateway offering an exclusive or parallel event gateway setting. | Drop a Gateway; from the instant menu or the 'Type' field select each kind; verify the inner marker changes for each and an Event gateway exposes the exclusive/parallel setting. | P2 |
| FR-LANG-241 | The system shall show an instant menu when a Gateway is dropped from the Toolbox, letting the user choose the gateway kind (for example 'Exclusive') immediately. | Drag Gateway onto a diagram; verify a menu of gateway kinds appears; pick Exclusive; verify the element is created as an exclusive gateway. | P2 |
| FR-LANG-242 | The system shall let a Choreography element represent a Choreography Task, a Sub-Choreography or a Call Choreography through its type property. [unverified] | Create a Choreography; switch its type among the three; verify the notation changes (plus marker for a collapsed Sub-Choreography, thick border for a call). | P2 |
| FR-LANG-243 | The system shall let a Conversation element represent a Conversation, Sub-Conversation or Call Conversation through its type property. [unverified] | Create a Conversation; switch its type; verify the hexagon gains a plus marker or thick border as per BPMN 2.0.2. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.5 Stereotypes and Tagged Values

BPMN 2.0 semantics are carried by stereotypes from the BPMN2.0 profile (for example BPMN2.0::Activity, BPMN2.0::DataObject, BPMN2.0::Resource, BPMN2.0::ResourceRole) and their Tagged Values. The Tagged Values drive both the specification and the appearance of the elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-244 | The system shall apply fully qualified BPMN2.0 profile stereotypes (for example BPMN2.0::Activity, BPMN2.0::DataObject, BPMN2.0::Operation, BPMN2.0::Resource, BPMN2.0::ResourceRole) to every BPMN 2.0 element created from the Toolbox. | Create one element from each BPMN 2.0 page; verify its stereotype is the matching BPMN2.0 stereotype. | P2 |
| FR-LANG-245 | The system shall provide on Activities the Tagged Values taskType, loopType (None, Standard, MultiInstance), isForCompensation (Boolean, default false), calledActivityRef, operationRef, transactionMethod and transactionProtocol. [unverified] | Create an Activity; open the Tags tab; verify each tag is present with the stated value lists. | P2 |
| FR-LANG-246 | The system shall provide the loop settings of a Standard loop (test before or after, loop condition, loop maximum) and of a MultiInstance loop (loop cardinality or condition, ordering Parallel or Sequential) on Activities. | Set loopType Standard and enter a condition and maximum; set MultiInstance with Sequential ordering; verify the values persist and the loop markers (circular arrow, three bars horizontal or vertical) display. | P2 |
| FR-LANG-247 | The system shall provide on Events the Tagged Value eventDefinition and the reference tags errorRef, escalationRef and signalRef that point to Error, Escalation and Signal elements of the BPMN 2.0 Types page. | Set eventDefinition=Error; set errorRef to an Error element via the browse button; verify the reference is stored as the element GUID and shown by name. | P2 |
| FR-LANG-248 | The system shall provide on Sequence Flows the Tagged Values conditionType (None, Default, Expression) and conditionExpression (memo), and shall display a non-empty conditionExpression as a connector label. | Set conditionType=Expression and conditionExpression "sim.status=="Hold""; verify the text appears as a label on the connector. | P2 |
| FR-LANG-249 | The system shall show a Default Sequence Flow (conditionType=Default) with the BPMN default-flow slash marker at its source end, and a conditional flow from an Activity with the mini-diamond marker. | Set conditionType=Default on a flow from a Gateway; verify the slash marker; set Expression on a flow leaving a Task; verify the diamond marker. | P2 |
| FR-LANG-250 | The system shall provide on Pools the Tagged Values processRef, partnerEntity and partnerRole, and on Collaboration Models the Tagged Value mainPool. | Create a Pool and Collaboration Model; verify these tags exist and accept references to Business Process, PartnerEntity, PartnerRole and Pool elements respectively. | P2 |
| FR-LANG-251 | The system shall provide on Lanes the Tagged Value partitionElementRef. | Create a Lane; verify partitionElementRef exists and accepts an element reference. | P2 |
| FR-LANG-252 | The system shall provide on ResourceRole elements the Tagged Value resourceRef referencing a BPMN2.0 Resource element. | Create a ResourceRole inside an Activity; set resourceRef to a Resource; verify the reference persists. | P2 |
| FR-LANG-253 | The system shall provide on Data Objects a collection indicator (isCollection) and a data state property, and render the collection marker and the state name in brackets beneath the name. [unverified] | Set isCollection=true and dataState "approved"; verify the three-bar marker and "[approved]" label appear. | P2 |
| FR-LANG-254 | The system shall allow the BPMN 2.0 element type to be changed after creation by editing the 'Type' field, updating the stereotype-specific Tagged Values to match the new type without losing the element's name, notes and connectors. | Change an Activity from abstractTask to subProcess; verify name, notes and connectors remain and sub-process tags appear. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.6 Pools, Lanes and containment

Pools represent Participants and may encapsulate a Business Process; Lanes subdivide Pools. EA applies containment and sizing rules and supports re-use of processes through encapsulation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-255 | The system shall nest a Lane dropped onto a Pool inside that Pool, and size the first Lane to half the Pool with each subsequent Lane filling the remaining space. | Drop a Pool, then two Lanes into it; verify the first Lane occupies half and the second the remainder, and both are children of the Pool in the Browser. | P2 |
| FR-LANG-256 | The system shall move and resize contained flow objects and Lanes together with their Pool when the Pool is moved. | Place three Tasks in a Lane of a Pool; move the Pool; verify all contents move with it and keep relative positions. | P2 |
| FR-LANG-257 | The system shall support making Pools and Lanes non-selectable from the element context menu (Behavior) so that objects inside them can be moved freely, and making them selectable again. | Set a Pool non-selectable; click inside it; verify the Pool is not selected and inner Tasks can be dragged; reset to selectable. | P2 |
| FR-LANG-258 | The system shall display the values of partnerEntity and partnerRole as the label of a Pool whose name is empty. | Clear a Pool's name and set partnerEntity and partnerRole; verify the Pool caption shows those values. | P2 |
| FR-LANG-259 | The system shall display the value of partitionElementRef as the label of a Lane whose name is empty. | Clear a Lane's name and set partitionElementRef; verify the Lane caption shows the referenced element. | P2 |
| FR-LANG-260 | The system shall provide an "Encapsulate Process" command on a BPMN diagram, Pool or Collaboration Model in the Browser that moves all nested elements into a new Business Process referenced by the Pool's processRef. | Right-click a Pool containing Tasks > Encapsulate Process; verify a Business Process is created, processRef points to it and the Tasks are now its children. | P2 |
| FR-LANG-261 | The system shall, when a diagram or Collaboration/Choreography Model is encapsulated, create a main Pool referenced by the Collaboration Model's mainPool tag, create a Business Process referenced by that Pool's processRef, and move all nested content except Pools and diagrams into the Business Process. | Encapsulate a Collaboration Model; verify the main Pool, mainPool tag, Business Process, processRef tag and the moved elements. | P2 |
| FR-LANG-262 | The system shall place elements newly dropped inside an encapsulated Pool into the Business Process that the Pool references, including when the Pool is a link on another Collaboration diagram. | Drop a new Task inside an encapsulated Pool on a second diagram; verify the Task is created under the referenced Business Process. | P2 |
| FR-LANG-263 | The system shall, when a Pool is dropped on a BPMN diagram that sits directly under a Package, prompt whether to create a Collaboration Model for it. | Drop a Pool on a diagram under a Package; verify the prompt; answer Yes; verify a Collaboration Model is created. | P2 |
| FR-LANG-264 | The system shall give the encapsulation prompts a "Do not show this message again" checkbox that remembers the chosen answer, and provide a "Reset BPMN Prompts" button on the Diagram > Behavior page of Preferences. | Tick the checkbox and answer No; create another diagram: no prompt and no container. Press Reset BPMN Prompts; verify the prompt returns. | P2 |
| FR-LANG-265 | The system shall treat a Pool as the BPMN Participant on interchange: export a Pool as a participant, and import a participant as a Pool. | Export a Collaboration with two Pools to BPMN 2.0 XML; verify two participant entries; re-import; verify two Pools. | P2 |
| FR-LANG-266 | The system shall allow setting a fill opacity of 100%, 75%, 50%, 25% or 0% on a filled Pool from the element pop-up toolbar. | Select a filled Pool, choose 50% opacity; verify underlying grid and elements become partly visible. | P2 |
| FR-LANG-267 | The system shall allow Data Objects, Data Stores and Groups to be placed inside or across Pools and Lanes without changing their semantic owner unless dropped wholly inside a Pool. [unverified] | Drop a Group spanning two Lanes; verify it is not nested under either Lane in the Browser. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.7 Activities, sub-processes, call activities and boundary events

Activities may be composite, linking to child diagrams; Call Activities reference Business Processes or Global Tasks; Intermediate Events may be mounted on Activity borders.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-268 | The system shall allow a Sub-Process Activity to be made a composite element linked to a child diagram that holds its internal BPMN flow. | Make a Sub-Process composite; double-click it; verify a child BPMN diagram opens and its elements are nested under the Sub-Process. | P2 |
| FR-LANG-269 | The system shall display a new Activity's name centred at the top, automatically move the name to the top-left corner when elements are dragged inside it, and provide an "Is Expanded" context menu toggle to control this manually. | Drop an Activity, drag a Task into it; verify the name moves to the top-left. Toggle Is Expanded; verify the name position flips. | P2 |
| FR-LANG-270 | The system shall allow an Activity to be turned into a Call Activity by setting Type to callProcessActivity and choosing the called Business Process through calledActivityRef. | Set Type=callProcessActivity, browse calledActivityRef to a Business Process; verify the reference persists and the Activity renders with the thick call border. | P2 |
| FR-LANG-271 | The system shall nest elements dropped onto a Call Activity into the Business Process that the Call Activity references. | Drop a Task onto a Call Activity; verify the Task is created under the referenced Business Process. | P2 |
| FR-LANG-272 | The system shall create a Call Activity, with calledActivityRef preset, when a Global Task or Business Process element is dragged from the Browser onto a BPMN diagram (paste as Invocation). | Drag a Global Task from the Browser onto a diagram; verify a Call Activity referencing it is created. | P2 |
| FR-LANG-273 | The system shall, when an Intermediate Event is dropped onto an Activity, show an instant menu offering 'Edge Mounted' placement and the trigger type, and attach the event to the Activity border. | Drag Intermediate Event onto a Task; choose Edge Mounted and Error; verify the event snaps to the border and moves with the Task. | P2 |
| FR-LANG-274 | The system shall allow edge-mounting of Intermediate Events only on Activity elements, and shall not allow Start Events or End Events to be edge-mounted. | Try to edge-mount a Start Event on a Task: not offered. Try to edge-mount an Intermediate Event on a Gateway: not offered. | P2 |
| FR-LANG-275 | The system shall allow an Activity with isForCompensation=true to be linked from a boundary Compensation Intermediate Event by an Association and render the compensation marker on the Activity. | Set isForCompensation=true; attach a Compensation boundary event; draw an Association; verify the rewind marker and the link. | P2 |
| FR-LANG-276 | The system shall support Event Sub-Processes whose Start Event is of an "Event Sub-Process Interrupting" or "Non-Interrupting" type and render the Sub-Process with a dotted border. | Set Sub-Process type Event; add a Start Event typed "Event Sub-Process Interrupting > Timer"; verify dotted border on the Sub-Process and solid Start Event outline. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.8 Connector rules

The BPMN 2.0 profile enforces the Sequence Flow and Message Flow rules of the specification when connectors are drawn.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-277 | The system shall refuse a Sequence Flow that crosses a Pool boundary or that connects directly to a Pool. | Try to draw a Sequence Flow from a Task in Pool A to a Task in Pool B, and to Pool B itself; verify both are rejected. | P2 |
| FR-LANG-278 | The system shall refuse a Sequence Flow whose source is an End Event or whose target is a Start Event. | Attempt both; verify both are rejected. | P2 |
| FR-LANG-279 | The system shall refuse incoming Sequence Flows to an Intermediate Event mounted on an Activity border, and refuse all Sequence Flows (in or out) for a border-mounted event with eventDefinition=Compensation. | Attempt an incoming flow to a boundary Timer event: rejected. Attempt an outgoing flow from a boundary Compensation event: rejected. | P2 |
| FR-LANG-280 | The system shall refuse a Sequence Flow between an object inside a Sub-Process and an object outside that Sub-Process. | Attempt such a flow on an expanded Sub-Process; verify rejection. | P2 |
| FR-LANG-281 | The system shall allow Message Flows only between objects in different Pools or directly to another Pool. | Draw a Message Flow between two Tasks of the same Pool: rejected. Between Tasks in different Pools: accepted. To a Pool edge: accepted. | P2 |
| FR-LANG-282 | The system shall allow a Message Flow to connect to a Start, Intermediate or End Event only when its eventDefinition is Message or Multiple, and refuse Start Events as Message Flow source and End Events as Message Flow target. | Attempt a Message Flow to a None Start Event: rejected; to a Message Start Event: accepted; from a Message Start Event: rejected. | P2 |
| FR-LANG-283 | The system shall require that one end of a Conversation Link is a Conversation node and the other a Pool. | Draw a Conversation Link between two Pools: rejected; between a Conversation and a Pool in either direction: accepted. | P2 |
| FR-LANG-284 | The system shall restrict Data Association connectors to links between Data Objects, Data Stores or Properties and Activities or Processes, and refuse Sequence Flows and Message Flows on Data Objects. | Draw a Sequence Flow to a Data Object: rejected. Draw a Data Association from a Data Object to a Task: accepted. | P2 |
| FR-LANG-285 | The system shall allow an Association to link a Text Annotation, Group, Data Object or compensation handler to any BPMN element. | Draw an Association from a Text Annotation to a Gateway; verify it is accepted and drawn dotted. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.9 Model patterns

The Model Builder provides BPMN starter patterns, each with documentation describing what it inserts.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-286 | The system shall provide Model Builder patterns for BPMN 2.0 modeling under the BPMN Perspective, including a basic Business Process diagram pattern that inserts a Start Event, several Activities linked by Sequence Flows, and an End Event, plus patterns for each BPMN 2.0 diagram type. | Open Model Builder with the BPMN Perspective; apply the basic Business Process pattern; verify the inserted elements and connectors. | P2 |
| FR-LANG-287 | The system shall provide a "BPEL 2.0 Model" pattern (BPMN 2.0 technology) that creates a BPEL Process (for example LoanApproval_Process) containing a BPEL diagram, and a SupportingElements Package with Assignments and Web Service Operations sub-Packages. | Model Builder > Technology BPMN 2.0 > check "BPEL 2.0 Model" > OK; verify the Package structure. | P2 |
| FR-LANG-288 | The system shall show, for every BPMN pattern, a description of the diagram and objects it will insert before the user applies it. | Select any BPMN pattern; verify a description panel explains its content. | P2 |
| FR-LANG-289 | The system shall provide BPSim Perspective patterns for BPMN 2.0 and BPEL 2.0 modeling, BPSim constructs and BPSim case studies (for example "BPMN Integrate with DMN Complete Example" and "BPMN Integrate with DMN - Delivery Cost Calculation"). | Select Business Modeling > BPSim; open Model Builder; verify the groups and the two named case studies. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf

### 4.3.10 BPEL 2.0 modeling

EA uses BPMN 2.0 as a graphical front-end for BPEL 2.0 based on the partial mapping in the BPMN 2.0 specification. The modeling side (dialogs, restrictions, Web Service Operations) belongs here; BPEL and WSDL file generation is owned by the engineering chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-290 | The system shall provide a BPEL element (stereotype BPELProcess) on the BPMN 2.0 Business Process page that acts as the top-level container of a BPEL diagram and the BPMN 2.0 constructs mapped to BPEL. | Drag BPEL onto a BPEL diagram; verify a <<BPELProcess>> element with a child BPEL diagram. | P2 |
| FR-LANG-291 | The system shall provide a "BPEL 2.0 Properties" dialog (double-click or context menu BPEL > BPEL 2.0 Properties) for BPEL Process, Start Event, Intermediate Event, Activity, Gateway, End Event, Data Object, Property, Sequence Flow, Pool and Assignment, each with OK, Cancel, Help and General (open UML Properties) buttons. | Double-click each of the listed items on a BPEL diagram; verify the specialised dialog opens and General opens the standard properties. | P2 |
| FR-LANG-292 | The system shall provide on the BPEL Process dialog a Query Language field defaulting to "XPath 1.0". | Open BPEL 2.0 Properties on a BPEL Process; verify the default. | P2 |
| FR-LANG-293 | The system shall provide event dialogs whose Details tab adapts to the trigger: Message (Pool Package and Operation selection), Timer (Time Cycle or Time Date, mutually exclusive), Error (Error element), Link (target Link Event) and Compensation (Activity), plus an Assignments tab listing Assignment elements from the SupportingElements Package. | Set a Start Event to Timer; enter Time Cycle; verify Time Date is disabled. Set Message; verify Pool Package and Operation lists. | P2 |
| FR-LANG-294 | The system shall provide on the Activity BPEL dialog a Loop Details tab with Loop Type (Standard or MultiInstance), "Evaluate condition at the beginning of loop", Loop Condition, Loop Maximum and Loop Ordering (Parallel or Sequential). | Open an Activity's BPEL 2.0 Properties; verify the Loop Details fields and their enablement per Loop Type. | P2 |
| FR-LANG-295 | The system shall provide on the Sequence Flow BPEL dialog a Condition Type (None, Default, Expression), and enable the Expression and Ordering (numeric evaluation order) fields only when Condition Type is Expression. | Open the dialog; switch Condition Type; verify the enablement of Expression and Ordering. | P2 |
| FR-LANG-296 | The system shall provide an Assignment dialog with Copy From (Type Literal, Expression, Message with Part, or Variable) and Copy To (Message with Part, or Variable), where variables are Data Objects or Properties under the BPEL Process. | Create an Assignment; configure Copy From Message/Part and Copy To Variable; verify the choices are drawn from SupportingElements and the BPEL Process. | P2 |
| FR-LANG-297 | The system shall allow a Data Object or Property in a BPEL model to be typed with an XML Schema basic type or with an XML Schema ComplexType, SimpleType, Union or Enumeration selected from the model. | Open a Data Object's BPEL dialog; choose "xs:string"; then browse to a ComplexType; verify both persist. | P2 |
| FR-LANG-298 | The system shall provide a "Create WebService" command on BPEL Process and Pool elements that creates a one-way (Asynchronous) or request-response (Synchronous) Web Service Operation, either new or from an existing WSDL PortType Operation, with partnerLink Name and Role (myRole or partnerRole), PortType, Operation and Input/Output message definitions. | Run BPEL > Create WebService on a Pool, choose Create New, Synchronous; fill fields; verify a Package named after the Pool under SupportingElements containing the Operation and Messages. Choose Asynchronous; verify the Output tab is disabled. | P2 |
| FR-LANG-299 | The system shall flag BPEL modeling violations, including: trigger types that cannot map to BPEL (for example Signal Start, Cancel End), Pools containing children or Sequence Flows, Message Flows inside one process, Sequence Flows from End Events, upstream or looping Sequence Flows, and Assignments on unsupported elements. | Build a BPEL model with a Signal Start Event and a Cancel End Event; validate; verify both are reported in the "BPEL Progress" tab of the System Output window and double-clicking a message selects the element in the Browser. | P2 |
| FR-LANG-300 | The system shall provide a "Generate BPEL 2.0" command on BPEL Process elements that validates the model and generates BPEL 2.0 plus WSDL 1.1 files; the generation engine is specified in the engineering chapter. | Right-click a BPEL Process > BPEL > Generate BPEL 2.0; verify the dialog (File Name, Namespace Details with DefaultPool entry, Generate BPEL, View BPEL) opens. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, http://docs.oasis-open.org/wsbpel/2.0/OS/wsbpel-v2.0-OS.html

### 4.3.11 Validation, interchange, migration and simulation hooks

BPMN models can be validated, exchanged as BPMN 2.0 XML, migrated from BPMN 1.1 and simulated. Only the language-level hooks are specified here.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-301 | The system shall validate BPMN 2.0 models against the BPMN 2.0 profile rules (connector rules above, required start and end events, well-formed gateways) through the model validation command and report results in the System Output window. [unverified] | Build a process with a Sequence Flow from an End Event (created by bypassing the check via import); run model validation; verify an error naming the connector. | P2 |
| FR-LANG-302 | The system shall export a selected Package to BPMN 2.0 XML (semantic model plus diagram interchange) through the Publish Model Package dialog with XML Type "BPMN 2.0 XML", considering only the selected Package's direct contents and ignoring child Packages; full behaviour is specified in the interchange chapter. | Publish > Model Exchange > Export > BPMN 2.0 XML on a Package with a child Package; verify the file contains process and BPMNDiagram sections and excludes the child Package content. | P3 |
| FR-LANG-303 | The system shall import a BPMN 2.0 XML file into a selected Package through an "Import Package from BPMN 2.0" dialog, recreating elements, connectors and diagrams. | Publish > Model Exchange > Import > BPMN 2.0; select an OMG sample file; verify elements and diagrams are created. | P3 |
| FR-LANG-304 | The system shall not serialize InputOutputBinding and ConversationAssociation items to BPMN 2.0 XML, and shall warn when they are present. [unverified] | Export a Package containing an InputOutputBinding; verify it is absent from the XML and a warning is reported. | P3 |
| FR-LANG-305 | The system shall provide a migration function, callable through the automation interface as Migrate(guid, "BPMN1.1", "BPMN2.0"), that converts all elements, attributes, connectors and diagrams under a Package or element from BPMN 1.1 to BPMN 2.0 stereotypes and Tagged Values. | Run the migration script on a BPMN 1.1 Package; verify stereotypes become BPMN2.0 ones and tags are renamed. | P4 |
| FR-LANG-306 | The system shall, during BPMN 1.1 to 2.0 migration, normalize the tags Activity::InMessageRef, OutMessageRef, IORules, InputSets, OutputSets, ComplexMI_FlowCondition, Performers, BusinessProcess::InputSets, OutputSets, Performers, EndEvent::ErrorCode and IntermediateEvent::ErrorCode into bridging elements (for example a new BPMN2.0::Operation referenced by Activity::operationRef). | Migrate an Activity with InMessageRef set; verify a BPMN2.0::Operation is created, operationRef references it and InMessageRef moved to the Operation. | P4 |
| FR-LANG-307 | The system shall, during migration, denormalize values from referenced BPMN 1.1 Transaction (TransactionMethod, TransactionProtocol), WebService (Operation, Interface, ParticipantRef) and Condition (ConditionExpression) elements into the referencing BPMN 2.0 element's tags (for example Activity::transactionMethod), and keep any discarded BPMN 1.1 tag that has a value. | Migrate an Activity with TransactionRef; verify transactionMethod and transactionProtocol are populated. | P4 |
| FR-LANG-308 | The system shall support the BPMN standard (no set-up) simulation of well-formed Business Process diagrams, driven by JavaScript in Tagged Values (taskType=Script with a script tag on Activities, conditionType and conditionExpression on Sequence Flows); the simulator is specified in the simulation chapter. | Set taskType=Script with "sim.loan=true;" on the first Activity and a condition on a Gateway branch; run BPMN simulation; verify the branch taken follows the condition. | P4 |
| FR-LANG-309 | The system shall support BPSim configuration of BPMN models (see the BPSim section) and execution through a BPSim engine specified in the simulation chapter. | Configure and execute a BPSim Artifact against a BPMN Package; verify results are produced. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/

### 4.3.12 Notation and EA-specific rendering

Shapes follow BPMN 2.0.2 notation as rendered by EA; visual details are owned by the rendering chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-310 | The system shall render all BPMN 2.0 elements and connectors with the BPMN 2.0.2 notation (event circles with single, double or thick borders and trigger markers, rounded-rectangle Activities with type and loop markers, diamond Gateways with kind markers, Pools and Lanes, Data Object page shapes, Data Store cylinders, hexagonal Conversations, banded Choreography shapes), identical to EA's rendering. | Compare a reference diagram containing every element kind with the EA rendering at 100% zoom; verify shapes and markers match. | P2 |
| FR-LANG-311 | The system shall update the rendered notation immediately when a type-defining Tagged Value (taskType, eventDefinition, loopType, isForCompensation, gateway kind, conditionType) changes. | Change taskType from Abstract to User; verify the user icon appears without reopening the diagram. | P2 |
| FR-LANG-312 | The system shall show the Choreography participant bands with the initiating participant unshaded and non-initiating participants shaded. [unverified] | Create a Choreography with two participants; mark one as initiating; verify shading. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://www.omg.org/spec/BPMN/2.0.2/

## 4.4 BPSim (Business Process Simulation) configuration

BPSim is the Workflow Management Coalition (WfMC) standard for attaching simulation parameters to BPMN models; EA bases its configuration tool on BPSim (cost parameters per BPSim 1.0, framework per BPSim 2.0). The configuration is held in a Business Process Simulation Artifact and edited in the Configure BPSim window. It appears under the Business Modeling > BPSim and Simulation > BPSim Perspectives. This section covers only the configuration artifacts and parameters; execution, stepping, reports and charts belong to the simulation chapter.

### 4.4.1 Configuration artifacts

A BPSim configuration is an Artifact bound to the Package holding a BPMN model; several Artifacts can share data through Generalization.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-313 | The system shall provide a "Business Process Simulation" item on the common "Simulation" Toolbox page that creates a BPSim configuration Artifact (BPSimConfiguration). | Press Ctrl+Shift+3, open the Simulation page, drag Business Process Simulation onto any diagram; verify the Artifact is created. | P2 |
| FR-LANG-314 | The system shall bind a BPSim Artifact to one Package (by default the Package containing the Artifact) and load all BPMN elements from that Package and its sub-Packages. | Create the Artifact in a Package with BPMN sub-Packages; open Configure BPSim; verify elements from all sub-Packages are listed. | P2 |
| FR-LANG-315 | The system shall allow a BPSim Artifact to inherit configuration data from another BPSim Artifact connected by a Generalization connector, with the specialised Artifact holding only overriding values. | Create Base and Variant Artifacts, Generalization from Variant to Base, set Quantity=3 only in Variant; verify Variant shows inherited Base parameters and its own override. | P2 |
| FR-LANG-316 | The system shall support copying a BPSim Artifact (copy then Ctrl+Shift+V paste as new) so that the copy carries all configured parameters. | Copy an Artifact and paste with Ctrl+Shift+V as "TwoSupport"; open it; verify all parameters are present. | P2 |
| FR-LANG-317 | The system shall include elements from external Packages in the configuration when the parent Package has a Package Import connector to the external Package or a Dependency connector to the external element. | Add a Package Import from the parent Package to an external Package with a Task; reload; verify the Task is listed. | P2 |
| FR-LANG-318 | The system shall provide Configure BPSim window toolbar commands to select or create a configuration Artifact, set the Package, reload BPMN elements, define Properties, define Calendars, toggle the 'Result Request' column, save to the Artifact, validate, and export. | Open Configure BPSim; exercise each button; verify each performs its stated action (for example Reload picks up a renamed Task). | P2 |
| FR-LANG-319 | The system shall make the Configure BPSim parameter list context sensitive: selecting a BPMN element in a diagram or the Browser shows that element's parameters and offers only parameters valid for its type, and selecting the Artifact shows the ScenarioParameters. | Click a Start Event; verify Control parameters such as InterTriggerTimer are offered; click a Task; verify Time parameters such as ProcessingTime are offered. | P2 |
| FR-LANG-320 | The system shall provide BPMN2.0 Resource and ResourceRole elements (with resourceRef) as the resources that BPSim Resource parameters refer to. | Create a Resource "Support" and a ResourceRole inside a Task referencing it; verify Support appears in the Edit Resource Selection dialog. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.bpsim.org/

### 4.4.2 Scenario parameters

Scenario parameters are global settings of the simulation scenario.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-321 | The system shall provide these ScenarioParameters on the BPSim Artifact: Start (date-time), Duration (required, format days hours:minutes:seconds), Time Unit, Cost Unit (currency), Replication (default 1), Seed, Expression Language (XPath 1.0 default, or Java), DMN Module (file), JRE Home, JDK Home, Port (default 1799), Created (read only) and Modified (read only). | Select the Artifact in Configure BPSim; add each ScenarioParameter; verify defaults (Replication 1, XPath 1.0, Port 1799) and that Created and Modified are read only. | P2 |
| FR-LANG-322 | The system shall stop offering further ScenarioParameters once all have been added. | Add all ScenarioParameters; open the Parameter drop-down; verify it is empty or disabled. | P2 |
| FR-LANG-323 | The system shall require JDK Home when the Expression Language is Java and report its absence during validation. | Set Expression Language to Java without JDK Home; validate; verify an error. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.bpsim.org/

### 4.4.3 Element parameters

Element parameters are grouped into categories and are attached to BPMN elements and connectors.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-324 | The system shall provide Control parameters InterTriggerTimer, TriggerCount, Probability and Condition, applicable to Events, Gateways' outgoing Sequence Flows and other elements per the BPSim specification. | On a Start Event add InterTriggerTimer=2 minutes and TriggerCount=7; on a Gateway's outgoing flows add Probability 0.67 and 0.33; verify they persist. | P2 |
| FR-LANG-325 | The system shall provide Time parameters on Activities, including ProcessingTime, and the other BPSim time parameters TransferTime, QueueTime, WaitTime, SetupTime, ValidationTime and ReworkTime. [unverified] | Select a Task, category Time; verify ProcessingTime and the listed time parameters are offered. | P2 |
| FR-LANG-326 | The system shall provide Resource parameters including Selection (on Activities) and Quantity (on Resource elements), plus Availability and Role per BPSim. [unverified] | Select a Resource element, category Resource; set Quantity=2; on a Task set Selection; verify both persist. | P2 |
| FR-LANG-327 | The system shall provide an 'Edit Resource Selection' dialog that lists Resources and Roles, adds them by Resource or by Role, sets 'Quantity Required' (default 1), combines entries with AND or OR, and composes an expression such as bpsim:getResource('Support',1). | Open the dialog from a Selection value; add Support with quantity 1; verify the generated expression text. | P2 |
| FR-LANG-328 | The system shall provide Cost parameters FixedCost (shown as Completion Cost) and UnitCost (shown as Time Cost) on Tasks, Processes, Sub-Processes, Call Activities and Resources. | Set FixedCost=100 and UnitCost=10 on a Task; verify both persist. | P2 |
| FR-LANG-329 | The system shall provide Priority parameters (Interruptible, Priority) per the BPSim specification. [unverified] | Select a Task, category Priority; verify both parameters are offered. | P2 |
| FR-LANG-330 | The system shall provide an 'Edit Property Parameters' dialog to add, rename, retype and delete user-defined Properties, and allow a Property parameter to be set on any BPMN element. | Define property "amount" of type numeric; set it on a Task; verify it is listed with its references. | P2 |
| FR-LANG-331 | The system shall provide a 'Result Request' column, shown or hidden from the toolbar, in which the user flags which results a customized simulation must report. | Toggle the column; tick a request on a Task's ProcessingTime; verify it persists. | P2 |
| FR-LANG-332 | The system shall allow only one instance of each parameter per element and category, disabling further selection once all valid parameters are set. | Add ProcessingTime to a Task; open the Parameter drop-down again; verify ProcessingTime is no longer offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.bpsim.org/

### 4.4.4 Parameter values and calendars

Parameter values may be constants, distributions, expressions or enumerations; calendars define recurring periods.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-333 | The system shall provide a 'Parameter Value' dialog, titled from the parameter and element names (for example Configure 'Processing' for 'Activity1'), with tabs Constant, Distribution, Expression and Enumeration, offering only value kinds valid for the parameter. | Open the dialog from a ProcessingTime value; verify the title and the four tabs. | P2 |
| FR-LANG-334 | The system shall support Constant values of type Floating, Numeric, String, DateTime, Boolean and Duration, with a unit where applicable. | Set Constant Numeric 10 with TimeUnit minutes; verify the value text in the list. | P2 |
| FR-LANG-335 | The system shall support the distributions Beta, Weibull, Gamma, Binomial, Erlang, Normal, LogNormal, Poisson, NegativeExponential, Triangular, TruncatedNormal and Uniform, each with its own parameter fields and a unit. | Select each distribution; verify its fields (for example Triangular shows mode, min and max) and that a unit is required. | P2 |
| FR-LANG-336 | The system shall support Expression values in XPath 1.0 (or Java) where property references are enclosed in braces, for example {a} + {b} + 10, and offer Ctrl+Space completion of properties and DMN module members. | Enter "{a} + {b} + 10"; verify it is accepted and validated. | P2 |
| FR-LANG-337 | The system shall support Enumeration values of type String, Floating, Numeric, Duration, DateTime and Boolean as an ordered list with Save and New buttons. | Add three Numeric entries; verify the list order persists. | P2 |
| FR-LANG-338 | The system shall provide an 'Edit BPSim Calendars' dialog to add, edit and delete Calendars, each composed of periods defined in an 'Event Recurrence' dialog with Start, End and Duration (Start anchored, End and Duration kept consistent), a recurrence pattern (daily, weekly, monthly, yearly with intervals and day or date choices) and a range of recurrence (start date and end never, after N occurrences, or by date). | Create a calendar period 9:00-17:00 weekly on weekdays ending after 10 occurrences; verify periods are listed by start time. | P2 |
| FR-LANG-339 | The system shall allow a Calendar to be selected for element parameters so a parameter applies only during that calendar's periods. | Set a Calendar on an InterTriggerTimer; verify the parameter row shows the calendar. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://www.bpsim.org/

### 4.4.5 Validation, export and execution hooks

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-340 | The system shall validate the BPMN model and BPSim configuration from the Configure BPSim toolbar and list errors and warnings in the System Output window. | Leave Duration empty; validate; verify an error. | P2 |
| FR-LANG-341 | The system shall export a BPSim configuration together with its BPMN 2.0 model as BPMN 2.0 XML carrying BPSim data (via "Export BPSim Configuration" or the toolbar Export icon) using the Publish Model Package dialog, with 'Format XML Output' selected by default. | Export; verify the XML contains BPMN process elements and a BPSimData extension; re-import into another project and verify the model is bound to the configuration. | P3 |
| FR-LANG-342 | The system shall allow a BPSim Artifact to declare Dependency connectors to DMN Simulation Configuration Artifacts so that DMN module decisions can be used in BPSim Property parameter expressions. | Draw a Dependency from the BPSim Artifact to a DMNSimConfiguration Artifact; verify DMN decisions are offered in expression completion. | P2 |
| FR-LANG-343 | The system shall execute, step and report BPSim simulations (standard and customized, producing <<BPSimReport>> and <<BPSimCustomReport>> Artifacts) and provide configuration comparison and BPSim Result Chart and BPSim Custom Result Chart items; these are specified in the simulation chapter. | Run a standard simulation; verify a <<BPSimReport>> Artifact is created. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/business-process-simulation-bpsim.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf

## 4.5 CMMN (Case Management Model and Notation)

CMMN is the OMG standard for modeling case management, where work is planned at run time from planned and discretionary items. EA 17.2 supports CMMN 1.1 through a built-in CMMN UML profile (MDG Technology "CMMN") with one diagram type and one Toolbox page; it is reached through the Analysis > CMMN Perspective.

### 4.5.1 Technology, diagram type and patterns

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-344 | The system shall provide a built-in CMMN MDG Technology implementing CMMN 1.1 as a UML profile of stereotyped elements. | Open the MDG Technologies manager; verify CMMN is listed and enabled. | P2 |
| FR-LANG-345 | The system shall provide a Perspective "CMMN" under the Analysis group that, when selected, opens the Model Builder with CMMN patterns and the Diagram Builder. | Select Perspective > Analysis > CMMN; verify Model Builder opens with CMMN content. | P2 |
| FR-LANG-346 | The system shall provide a "CMMN" diagram type, created from the New Diagram dialog or the Diagram Builder tab (CMMN > CMMN), that shows the CMMN Toolbox page. | Create a CMMN diagram via Diagram Builder; verify the empty diagram and the CMMN page. | P2 |
| FR-LANG-347 | The system shall provide CMMN Model Builder patterns: Claims Management example, Basic 5-Task Plan, Three Choice Tasks Pattern and Two Phase Case Plan. | Apply each pattern; verify each inserts a Case Plan Model with the described items. | P2 |
| FR-LANG-348 | The system shall offer CMMN elements and relationships in the Quick Linker and the Toolbox Shortcut menu on CMMN diagrams. | Use the Quick Linker from a Stage; verify CMMN items are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/cmmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/CMMN/1.1/

### 4.5.2 Toolbox page

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-349 | The system shall provide a Toolbox page "CMMN" with these items: Case Plan Model, Case File Item, Stage, Entry Criteria, Exit Criteria, Plan Fragment, Task, Human Task, Case Task, Process Task, Milestone, Timer Event Listener, User Event Listener, Planning Table, Connector. | Open a CMMN diagram; compare the page items with the list. | P2 |
| FR-LANG-350 | The system shall provide a Decision Task (CMMN 1.1 task invoking a DMN decision) and a generic Event Listener, either as Toolbox items or as type options of Task and Event Listener. [unverified] | Create a Task and change it to a Decision Task; verify the decision table marker and a decisionRef property. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/cmmn-models.pdf, https://www.omg.org/spec/CMMN/1.1/

### 4.5.3 Elements, Tagged Values and behaviour

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-351 | The system shall model a Case Plan Model as the outermost Stage of a Case, shown as a folder (Package-like) shape with the case name in the upper left tab, able to contain Stages, Tasks, Milestones, Event Listeners, Case File Items and Plan Fragments. | Drop a Case Plan Model and a Task inside it; verify the folder shape and that the Task is nested under it in the Browser. | P2 |
| FR-LANG-352 | The system shall model a Stage as a container of plan items that can be nested in a Case Plan Model or another Stage, with expand and collapse markers. [unverified] | Drop a Stage in a Case Plan Model; add a Task to the Stage; verify nesting and the collapse marker. | P2 |
| FR-LANG-353 | The system shall model a Case File Item to represent case content (documents, images, text files) using the CMMN document shape. | Drop a Case File Item; verify the shape. | P2 |
| FR-LANG-354 | The system shall model a Plan Fragment as a dashed, softly rounded rectangle with a "+" marker at bottom centre, able to contain plan items. | Drop a Plan Fragment; verify dashed border and marker. | P2 |
| FR-LANG-355 | The system shall model a Task as a rounded rectangle, and render any Task, Human Task, Case Task or Process Task with a dashed border when it is discretionary. | Set a Task discretionary; verify the dashed border; clear it; verify solid. | P2 |
| FR-LANG-356 | The system shall provide a Boolean Tagged Value isBlocking on Human Task and render a "User" symbol when true and a "Hand" symbol when false. | Toggle isBlocking on a Human Task; verify the symbol switches. | P2 |
| FR-LANG-357 | The system shall render a Case Task with a folder symbol and a Process Task with a chevron symbol in the upper left corner. | Drop both; verify the symbols. | P2 |
| FR-LANG-358 | The system shall provide references from a Case Task to the invoked Case and from a Process Task to the invoked process (for example a BPMN Business Process). [unverified] | Set a Process Task's process reference to a BPMN Business Process; verify it persists and navigation opens the process. | P2 |
| FR-LANG-359 | The system shall model a Milestone as an achievable target with no associated work, using the CMMN rounded-end shape. | Drop a Milestone; verify the shape. | P2 |
| FR-LANG-360 | The system shall model Timer Event Listener (catches elapsed time, with a timer expression) and User Event Listener (catches user-raised events) using the CMMN circle shapes with clock and user markers. | Drop both; verify the markers. | P2 |
| FR-LANG-361 | The system shall model Entry Criteria and Exit Criteria as sentries attached to the border of a Stage, Task or Milestone (Exit Criteria also on the Case Plan Model), shown as a hollow diamond for entry and a filled diamond for exit. [unverified] | Drop Entry Criteria onto a Task; verify it edge-mounts as a hollow diamond and moves with the Task; drop Exit Criteria; verify a filled diamond. | P2 |
| FR-LANG-362 | The system shall allow a sentry to hold an if-part condition and on-part references to the plan items or Case File Items whose events trigger it. [unverified] | Edit an Entry Criteria; set a condition and on-part to a Milestone; verify both persist. | P2 |
| FR-LANG-363 | The system shall model a Planning Table attached to a Stage, Case Plan Model or Human Task, defining which discretionary items can be planned in that context, rendered as the CMMN planning table marker. | Attach a Planning Table to a Stage; link two discretionary Tasks; verify the marker and the association. | P2 |
| FR-LANG-364 | The system shall provide plan item control properties from CMMN 1.1 (required rule, repetition rule, manual activation rule, autoComplete) as Tagged Values and render the corresponding decorators (bang, hash, play markers). [unverified] | Set the repetition rule on a Task; verify the "#" marker appears. | P2 |
| FR-LANG-365 | The system shall provide a CMMN Connector, a dashed visual-only link with no execution semantics, for showing dependencies between plan items and from sentries to the items they observe. | Draw a Connector from a Milestone to an Entry Criteria; verify it is dashed and has no semantic properties. | P2 |
| FR-LANG-366 | The system shall allow CMMN diagrams and elements to be linked to BPMN processes and other model elements through standard relationships. | Draw a Dependency from a Process Task to a BPMN Business Process; verify it is accepted. | P2 |
| FR-LANG-367 | The system shall import and export CMMN 1.1 XML (CMMN interchange format). [unverified] | Export a CMMN Package; verify a valid CMMN 1.1 XML file is produced; re-import it. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/cmmn-models.pdf, https://www.omg.org/spec/CMMN/1.1/

## 4.6 DMN (Decision Model and Notation)

DMN is the OMG standard for modeling decisions as Decision Requirements Graphs plus decision logic expressed in boxed expressions and FEEL. EA 17.2 provides it through the built-in DMN MDG Technology (DMN 1.1/1.2 interchange; concepts aligned with later DMN 1.x), with simulation, validation and code generation. It is reached through the Requirements > Decision Modeling Perspective and the Simulation > Decision Modeling Perspective, and through the Simulate > Decision Analysis > DMN ribbon.

### 4.6.1 Technology, Perspective and patterns

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-368 | The system shall provide a built-in DMN MDG Technology with a DMN diagram type (Decision Requirements Diagram) and a "DMN Components" Toolbox page. | Create a DMN diagram; verify the DMN Components page is shown. | P2 |
| FR-LANG-369 | The system shall provide the Perspective Requirements > Decision Modeling, which opens the Model Builder with DMN patterns. | Select the Perspective; verify the Model Builder lists DMN patterns. | P2 |
| FR-LANG-370 | The system shall provide DMN Model Builder patterns including a simple Decision diagram with a Decision Table, a DMN Business Knowledge Model set-up, a DMN Decision model, "DMN Decision > A Complete Example", "DMN Decision > Decision With BKM", "DMN Business Knowledge Model Examples > Business Knowledge Model Invocation" and "DMN Business Knowledge Model > Business Knowledge Model Literal Expression", each with documentation. | Apply each named pattern; verify the created Packages and diagrams. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.6.2 DMN Components Toolbox page and DRD elements

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-371 | The system shall provide on the "DMN Components" page the element items Decision, Business Knowledge Model, Input Data, Knowledge Source, Decision Service, Item Definition, Text Annotation and Simulation Configuration, and the connector items Information Requirement, Knowledge Requirement, Authority Requirement and Association. | Open a DMN diagram; verify all twelve items. | P2 |
| FR-LANG-372 | The system shall, when a Decision or Business Knowledge Model is dropped, show a pop-up menu to choose the value expression type: Decision Table, Literal Expression, Boxed Context, Invocation, List or Relation, and store it in the expressionType Tagged Value. | Drop a Decision; choose Relation; verify expressionType=Relation. | P2 |
| FR-LANG-373 | The system shall allow the expressionType Tagged Value of a Decision or BKM to be changed later, switching the DMN Expression editor to the new expression type. | Change expressionType from Decision Table to List; double-click; verify the List editor opens. | P2 |
| FR-LANG-374 | The system shall show an icon in the top-right corner of a Decision or BKM indicating its expression type (Decision Table, Literal Expression, Invocation, Boxed Context). | Create four Decisions with different types; verify the four icons. | P2 |
| FR-LANG-375 | The system shall model a Knowledge Source as an authority for a Decision or BKM using the DMN wavy-bottom document shape. | Drop a Knowledge Source; verify the shape. | P2 |
| FR-LANG-376 | The system shall model a Decision Service with expanded and collapsed forms, with [output] and [encapsulated] partitions toggled from the context menu, where [encapsulated] can be shown only while [output] is shown. | Toggle [output] on; toggle [encapsulated] on; verify the dividing line; turn [output] off; verify [encapsulated] is hidden and disabled. | P2 |
| FR-LANG-377 | The system shall provide an "Update DecisionService Interface" context command that recomputes the service's output decisions, encapsulated decisions, input decisions and input data from the partition contents and connectors. | Place Decision1 in [output] and Decision2 in [encapsulated] with InputData1 feeding Decision2; run the command; verify the interface lists Decision1 as output, Decision2 as encapsulated and InputData1 as input. | P2 |
| FR-LANG-378 | The system shall require Input Data names to be unique among Decisions, Input Data, BKMs, Decision Services and Imports in the decision model, and report duplicates during validation. | Create two Input Data named "Customer"; validate; verify an error. | P2 |
| FR-LANG-379 | The system shall allow an Input Data element to be typed by an Item Definition through the typeRef property, the DMN Expression toolbar button, or Ctrl+L. | Select an Input Data, press Ctrl+L, choose an Item Definition; verify typeRef. | P2 |
| FR-LANG-380 | The system shall provide a variableType property on Decisions for typing the decision output. | Set variableType=number; verify it persists. | P2 |
| FR-LANG-381 | The system shall provide the DMNSimConfiguration Artifact (Toolbox caption "Simulation Configuration") that binds a Package of decisions for simulation and stores the generated module path in its Filepath property. | Drop Simulation Configuration; double-click; verify the DMN Simulation window opens. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.3 Requirement connectors

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-382 | The system shall provide Information Requirement connectors from Input Data or Decision (source of information) to a Decision, drawn as a solid line with a filled arrowhead. | Connect Input Data to a Decision; verify acceptance and notation. | P2 |
| FR-LANG-383 | The system shall provide Knowledge Requirement connectors representing invocation of a BKM or Decision Service by a Decision, BKM or Decision Service, drawn as a dashed line with an open arrowhead. | Connect a BKM to a Decision; verify notation. | P2 |
| FR-LANG-384 | The system shall provide Authority Requirement connectors from a Knowledge Source, Input Data or Decision to a Decision, BKM or Knowledge Source, drawn as a dashed line ending in a filled circle. | Connect a Knowledge Source to a BKM; verify notation. | P2 |
| FR-LANG-385 | The system shall restrict DMN connector end-points to the combinations allowed by the DMN specification and refuse others (for example an Information Requirement into a BKM). | Attempt an Information Requirement from Input Data to a BKM; verify refusal. | P2 |
| FR-LANG-386 | The system shall provide an Association connector linking Text Annotations to DRD elements, drawn dotted. | Connect a Text Annotation to a Decision; verify the dotted line. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.4 DMN Expression editor and Decision Tables

The DMN Expression window edits the value expression of the selected Decision or BKM and the structure of Item Definitions and Input Data; it opens on double-click.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-387 | The system shall open a DMN Expression window on double-click of a Decision, BKM, Item Definition or Input Data, whose toolbar and layout depend on the element and expression type, and for BKMs also show an 'Input Parameter Values for Simulation' tab. | Double-click each element type; verify the matching editor variant. | P2 |
| FR-LANG-388 | The system shall create a new Decision Table with two input columns ('Input 1', 'Input 2', type number), one output column, a header row and three empty rule rows, and default Hit Policy 'U'. | Create a Decision Table; verify the default layout and hit policy. | P2 |
| FR-LANG-389 | The system shall support the hit policies Unique (U), Any (A), Priority (P), First (F), Output order (O), Rule order (R) and Collect (C) with the aggregators sum (C+), min (C<), max (C>) and count (C#), selectable by right-clicking the hit policy indicator. | Right-click the indicator; select C+; verify the cell shows "C+". | P2 |
| FR-LANG-390 | The system shall use the order of an output column's allowed values as the output priority for P and O hit policies. | Set allowed values "INELIGIBLE, ELIGIBLE" and hit policy P; simulate with two matching rules; verify INELIGIBLE is returned. | P2 |
| FR-LANG-391 | The system shall show input clause headings, output clause headings and annotation headings in distinct colours (blue, pink, green), and an optional allowed values row beneath the headings, toggled from the toolbar. | Open a Decision Table; verify heading colours; toggle allowed values; verify the row hides and shows. | P2 |
| FR-LANG-392 | The system shall provide toolbar commands to save, change rule format, sort by input or output, merge and split input entry cells, edit parameters, append input, output and annotation columns, append a rule, show or hide allowed values, validate, and run a BKM unit simulation. | Exercise each button; verify the effect (for example Merge joins equal adjacent input cells). | P2 |
| FR-LANG-393 | The system shall offer three rule formats: Rule-as-Row, Rule-as-Column and Rule-as-Crosstab (crosstab hides annotations and supports Add Input, Delete Input, Add Output, Delete Output, Select Input as Row Header, Add/Delete Input Entry Row/Column, Move Input Up/Down). | Switch to Crosstab; add an input entry column; verify layout; switch back to Row; verify rules preserved. | P2 |
| FR-LANG-394 | The system shall support editing input and output clause expressions in place (click or F2), setting each clause's data type from the header context menu, deleting columns from the context menu, and re-ordering columns by dragging the top cell. | Rename an input clause via F2; set type string; drag it to second position; verify. | P2 |
| FR-LANG-395 | The system shall accept number input entries as single values, comparisons (for example <10) and ranges using square brackets for inclusive and round brackets for exclusive bounds (for example [2..8)), and display typed string values in italics without requiring quotes. | Enter "[2..8)" and an unquoted string; verify acceptance and italic rendering. | P2 |
| FR-LANG-396 | The system shall support rule operations: append, delete ('Delete Rule Row'), copy and paste ('Copy Rules to Clipboard', 'Paste Rules from Clipboard'), and 'Move Rule Up' / 'Move Rule Down'. | Copy two rules and paste; move a rule up; delete a rule; verify numbering updates. | P2 |
| FR-LANG-397 | The system shall support annotation columns with editable titles, more than one per table, removable with 'Delete Annotation Column'. | Add two annotation columns; rename; delete one; verify. | P2 |
| FR-LANG-398 | The system shall provide fast-fill: pressing Spacebar in an allowed values cell offers values from a related Item Definition, and in a rule cell offers the column's allowed values. | Press Spacebar in a rule cell of a string column with allowed values; verify the list. | P2 |
| FR-LANG-399 | The system shall validate Decision Tables for entries outside allowed values, gaps (completeness) and, for hit policy U, overlapping rules, and report results in the DMN Validation tab of the System Output window. | Create rules with a gap and an overlap; validate; verify both are reported with rule numbers. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.5 Boxed expressions and FEEL support

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-400 | The system shall provide a Literal Expression editor with a Parameters row and an expression row, supporting single-line statements and if-else blocks. | Create a Literal Expression "if a > b then a else b"; validate; verify success. | P2 |
| FR-LANG-401 | The system shall provide an 'Edit DMN Expression' dialog (context menu 'Edit Expression') with a FEEL page and language override pages for JavaScript, Java, C# and C++, falling back to the FEEL text where no override exists. | Open the dialog; enter a Java override; verify it is stored separately from the FEEL text. | P2 |
| FR-LANG-402 | The system shall provide Ctrl+Space completion in expression editors listing, for a Decision, its required decisions and inputs; for a BKM, its parameters; and in a Boxed Context, only context variables defined before the current entry. | In the third context entry press Ctrl+Space; verify entries one and two are listed but not four. | P2 |
| FR-LANG-403 | The system shall allow parameter, variable and input names containing spaces (FEEL naming), and require " . " (spaces around the dot) to access components of a structured input, for example "Applicant data . Age". | Use "Applicant data . Age" in an expression; validate: success. Use "Applicant data.Age": validation error. | P2 |
| FR-LANG-404 | The system shall provide a Boxed Context editor with context entries (variable and value expression, where the value is a Literal Expression, If-Else or Invocation) and a final result expression, with toolbar commands to add, delete and move entries. | Add two entries and a result; move entry two up; verify order. | P2 |
| FR-LANG-405 | The system shall allow context entry variables to be typed through 'Show Variable Type' using the "name : type" syntax. | Enable Show Variable Type; enter "Monthly Fee : number"; verify the type is stored. | P2 |
| FR-LANG-406 | The system shall provide a Boxed List editor (expressionType List) with add, delete and move item commands and per-item type string, number, boolean or object. | Create a List with 4 string items; verify order and types. | P2 |
| FR-LANG-407 | The system shall provide a Relation editor (expressionType Relation) with named columns, column types string, number, boolean or object, row add, delete and move, and column re-ordering by dragging headers. | Create a Relation with four columns and two rows; drag a column; verify. | P2 |
| FR-LANG-408 | The system shall accept FEEL for-loop expressions over Lists and Relations, including multiple iteration contexts (for r in Rank, s in Suit return s+r) producing the cross product, and row field access by name (x.Loan) or by string key (x["Annual Rate"]). | Enter the poker example; simulate; verify a 52-item result. | P2 |
| FR-LANG-409 | The system shall provide an Invocation editor binding inputs to the parameters of a BKM or Decision Service, with Spacebar completion of inputs, commands to set or change the invoked BKM, open it, synchronise with it after it changes, and choose the requested output clause when the BKM's table has several outputs. | Bind three inputs; rename a BKM parameter; press synchronise; verify the binding row updates. | P2 |
| FR-LANG-410 | The system shall support the FEEL built-in types number, string, boolean, days and time duration, years and months duration, time, and date and time for typing, while simulation supports number, string and boolean. | Type an Item Definition leaf as "date and time"; verify it is accepted; simulate; verify a not-supported warning. | P2 |
| FR-LANG-411 | The system shall provide a customizable DMN Library template of functions (for example PMT, decimal, ceiling) usable in expressions. | Call PMT() in a Boxed Context; validate; verify success. | P2 |
| FR-LANG-412 | The system shall validate DMN expressions for typographical errors in variable names and operators, and for dependency errors such as a missing Information Requirement or a wrong connector type to an invoked BKM. | Reference Decision3 without an Information Requirement; validate; verify the missing connector is reported. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.6 Business Knowledge Models, Item Definitions and Data Sets

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-413 | The system shall create a BKM with two default parameters 'Input 1' and 'Input 2' and provide an 'Edit Parameters' dialog to add ('New Parameter...'), rename, re-order, delete and type parameters, including 'Select Type ...' to use an Item Definition, and for Literal Expressions a return type. | Open Edit Parameters; add a parameter; set type via Select Type; verify. | P2 |
| FR-LANG-414 | The system shall model Item Definitions as a tree of components where each leaf has a built-in type and composite nodes contain child components, with toolbar commands to add a child, add a sibling and delete. | Create tApplicantData with a composite "Monthly" of three leaves; verify the tree. | P2 |
| FR-LANG-415 | The system shall allow a leaf type to be set through the context menu, by typing ": type" after the name, or through the Item Definition's Type Tagged Value. | Use each method; verify all three set the type. | P2 |
| FR-LANG-416 | The system shall allow Allowed Value Enumerations on any leaf component and use them for completion (Spacebar or first letter) in Input Data values, parameters and Decision Table clauses. | Define "BUREAU, DECLINE, THROUGH"; in Input Data press Spacebar; verify the three values. | P2 |
| FR-LANG-417 | The system shall provide an 'Edit Data Set' dialog for Item Definitions and Input Data with new, delete, duplicate, save, reload, CSV import and CSV export commands, a non-deletable 'default' set, and discard of sets left without values. | Create, duplicate and export data sets; try to delete 'default': refused. | P2 |
| FR-LANG-418 | The system shall let an Input Data element select one of its Item Definition's data sets from the DMN Expression toolbar and edit item values in place. | Select "Income5000"; verify values update. | P2 |
| FR-LANG-419 | The system shall export a selected data set into the Notes of a BPMN 2.0 DataObject, either from the DMN Simulation window or manually via CSV. | Export a data set to a DataObject; verify its Notes contain the values. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.7 Interchange, simulation and code generation hooks

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-420 | The system shall import DMN 1.1 and DMN 1.2 XML files, including diagram interchange, into a selected Package through an 'Import Package from DMN 1.1 XML' dialog (Publish > Model Exchange > Import > DMN 1.1; Ctrl+Alt+I > Other XML Formats > DMN 1.1). | Import the OMG Chapter 11 example; verify four DRDs and two Decision Service diagrams are created. | P3 |
| FR-LANG-421 | The system shall import DMN 1.3 and 1.4 XML files and export DMN XML. [unverified] | Import a DMN 1.3 file; export the Package to DMN XML; verify it validates against the DMN schema. | P3 |
| FR-LANG-422 | The system shall simulate DMN models from a DMNSimConfiguration Artifact (select target Decision or Decision Service, choose data sets, run, step, validate) and unit-test BKMs from the 'Input Parameter Values for Simulation' tab; the simulator is specified in the simulation chapter. | Run a simulation; verify the fired rule is highlighted and results appear on the diagram. | P4 |
| FR-LANG-423 | The system shall provide a Find DMN Configuration Artifacts command (Simulate > Decision Analysis > DMN). | Run it; verify all DMNSimConfiguration Artifacts are listed and can be located in their diagrams. | P4 |
| FR-LANG-424 | The system shall generate DMN modules in Java, JavaScript, C++ and C# and provide a Test Module page using BPMN DataObjects; the generator is specified in the engineering chapter. | Generate a Java module; run Test Module; verify "Running completed successfully". | P3 |
| FR-LANG-425 | The system shall bind DMN modules to a UML Class operation by a Dependency from the Class to a DMNSimConfiguration Artifact, applying the stereotype dmnBinding to the chosen operation. | Draw the Dependency; choose an operation; verify the operation is stereotyped <<dmnBinding>>. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf, https://www.omg.org/spec/DMN/1.3/

### 4.6.8 Notation and EA-specific rendering

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-426 | The system shall render DRD elements with DMN notation (Decision rectangle, BKM clipped-corner rectangle, Input Data rounded oval, Knowledge Source wavy document, Decision Service rounded rectangle with partitions, Item Definition and Simulation Configuration with EA's own shapes), identical to EA's rendering. | Compare a reference DRD with EA's rendering; verify shapes. | P2 |
| FR-LANG-427 | The system shall display runtime simulation values as labels against elements on the diagram after a simulation or BKM unit test. | Run a BKM unit test; verify "return = ..." appears beside the element. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://www.omg.org/spec/DMN/1.3/

## 4.7 Business Modeling/Interaction (UML business extensions)

The Business Modeling/Interaction technology provides stereotyped UML elements for describing the structure and behavior of a business system, derived from the business modeling extensions defined for earlier UML versions. It contributes two diagram types that share one Toolbox page. It appears under the Business Modeling Perspective group ("Business Model Patterns for Business Use Case models and Use Case Realization" and "Business Modeling/Interaction model Patterns").

### 4.7.1 Diagram types

Two diagram types extend standard UML diagrams: one structural, one behavioral.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-428 | The system shall provide a "Business Modeling" diagram type that is a specialization of the UML Class diagram. | Create a Business Modeling diagram; verify that it is listed as a Class-based (structural) diagram and accepts Class, Object and Package content. | P2 |
| FR-LANG-429 | The system shall provide a "Business Interaction" diagram type that is a specialization of the UML Sequence diagram. | Create a Business Interaction diagram; verify that Lifelines and Messages can be placed and the diagram behaves as a Sequence diagram. | P2 |
| FR-LANG-430 | The system shall open the same default "Business Modeling" Toolbox page for both the Business Modeling and the Business Interaction diagram types. | Open each diagram type in turn; verify that the Toolbox shows the "Business Modeling" page as the default page in both cases. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

### 4.7.2 Toolbox pages

The Business Modeling page holds stereotyped Objects, Actors, Use Cases and Collaborations.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-431 | The "Business Modeling" Toolbox page shall offer a Business Actor item that creates a UML Actor with the stereotype «business actor». | Drag Business Actor onto a Business Modeling diagram; verify an Actor element with stereotype «business actor» is created. | P2 |
| FR-LANG-432 | The "Business Modeling" Toolbox page shall offer a Business Use Case item that creates a UML Use Case with the stereotype «business use case». | Drag the item; verify the element type is Use Case and the stereotype is «business use case». | P2 |
| FR-LANG-433 | The "Business Modeling" Toolbox page shall offer a Business Use Case Realization item that creates a UML Collaboration with the stereotype «business use case realization». | Drag the item; verify the element type is Collaboration with the stated stereotype. | P2 |
| FR-LANG-434 | The "Business Modeling" Toolbox page shall offer stereotyped Object items for business workers and entities: Worker («worker»), Case Worker («case worker»), Internal Worker («internal worker»), Business Entity («entity») and Business Control («control»). [unverified] | Drag each item; verify an Object element with the listed stereotype is created and shown with the business icon decoration. | P2 |
| FR-LANG-435 | The "Business Modeling" Toolbox page shall offer the UML relationships needed to link business elements, including Association, Generalization, Dependency, Realization and Include/Extend for Business Use Cases. [unverified] | From the Toolbox, connect a Business Actor to a Business Use Case with Association and a Business Use Case Realization to a Business Use Case with Realization; verify both connectors are created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

### 4.7.3 Model patterns and notation

Model Builder patterns seed business use case and realization models; rendering follows the UML business modeling icons.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-436 | The Model Builder shall provide, under the Business Modeling Perspective group, patterns for a Business Use Case model and a Use Case Realization model. | Open the Model Builder in the Business Modeling group; apply each pattern to an empty Package; verify a populated Package with a Business Modeling diagram is created. | P2 |
| FR-LANG-437 | The Model Builder shall provide Business Modeling/Interaction model patterns that create at least one Business Modeling diagram and one Business Interaction diagram. | Apply the pattern; verify both diagram types are present in the generated Package. | P2 |
| FR-LANG-438 | The system shall render business-stereotyped elements with the business variant icons of their base types (for example a Business Use Case ellipse with a diagonal stroke and a Business Actor with a diagonal stroke) and shall allow toggling between icon and rectangle notation where the base type allows it. [unverified] | Place a Business Use Case and a Business Actor; compare against the baseline rendering; toggle rectangle notation on the Actor and verify the shape switches. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

## 4.8 Strategic Modeling

Strategic Modeling is an MDG Technology integrated with the installer. It provides diagram types for executive-level strategy: Strategy Map, Value Chain, Balanced Scorecard, Organizational Chart (Org Chart), Flow Chart, Decision Tree and SWOT Analysis. Most are built from diagram Patterns on the "Strategic Modeling" Toolbox pages. The diagrams appear under the Strategy Perspective group ("All Strategy" and "Strategy modeling"). The diagram types are reached through New Diagram > Strategic Modeling > <type>.

### 4.8.1 Technology and diagram types

The technology registers one diagram type per strategic technique.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-439 | The system shall ship a built-in, always-available "Strategic Modeling" MDG Technology that can be enabled or disabled like other integrated technologies. | Open the MDG Technologies management dialog; verify Strategic Modeling is listed and can be disabled and re-enabled. | P2 |
| FR-LANG-440 | The Strategic Modeling technology shall provide a "Strategy Map" diagram type, reachable under the Strategic Modeling diagram category. | Use New Diagram > Strategic Modeling > Strategy Map; verify the diagram is created and the Strategy Map Toolbox page opens. | P2 |
| FR-LANG-441 | The Strategic Modeling technology shall provide a "Value Chain" diagram type. | Use New Diagram > Strategic Modeling > Value Chain; verify the diagram is created with its Toolbox page. | P2 |
| FR-LANG-442 | The Strategic Modeling technology shall provide a "Balanced Scorecard" diagram type. | Use New Diagram > Strategic Modeling > Balanced Scorecard; verify the diagram is created with its Toolbox page. | P2 |
| FR-LANG-443 | The Strategic Modeling technology shall provide an "Org Chart" (Organizational Chart) diagram type. | Use New Diagram > Strategic Modeling > Org Chart; verify the diagram is created with its Toolbox page. | P2 |
| FR-LANG-444 | The Strategic Modeling technology shall provide a "Flow Chart" diagram type. | Use New Diagram > Strategic Modeling > Flow Chart; verify the diagram is created with its Toolbox page. | P2 |
| FR-LANG-445 | The Strategic Modeling technology shall provide a "Decision Tree" diagram type. | Use New Diagram > Strategic Modeling > Decision Tree; verify the diagram is created and the "Decision Tree" Toolbox page opens. | P2 |
| FR-LANG-446 | The Strategy Perspective group shall offer a SWOT Analysis model (diagram or pattern) that produces a four-quadrant Strengths/Weaknesses/Opportunities/Threats layout. [unverified] | Select the Strategy Perspective; create a SWOT Analysis from the Model Builder; verify four labelled quadrants for Strengths, Weaknesses, Opportunities and Threats are created. | P2 |
| FR-LANG-447 | The Model Builder Strategy Perspective group shall offer patterns for: Organizational Chart, Value Chains, Strategy Maps, Balanced Scorecard, One-level Flow Chart, Two-level Flow Chart, Decision Analysis with Decision Tree, Decision Analysis with Decision Models, and SWOT Analysis. | Open the Model Builder, select the Strategy group; verify each listed pattern is present and applying it creates a Package with the corresponding diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.8.2 Strategy Map

A Strategy Map models strategic objectives in the four Kaplan-Norton perspectives linked by cause and effect.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-448 | The Strategy Map Toolbox shall provide three diagram Patterns named "Strategy Map 1", "Strategy Map 2" and "Strategy Map 3", ranging from one element per perspective to a fully worked map with many internal processes and intangible assets. ("Strategy Map 2" confirmed; others [unverified] by name) | Drag each pattern onto an empty Strategy Map diagram; verify each produces the four perspectives and that pattern 3 contains more elements than pattern 1. | P2 |
| FR-LANG-449 | Each Strategy Map pattern shall create the four perspectives Financial, Customer, Internal Business Process and Learning and Growth. | Apply "Strategy Map 2"; verify four perspective regions with these names are created. | P2 |
| FR-LANG-450 | The Strategy Map Toolbox page shall provide element items including Mission, Strategic Objective and Intangible Asset, and a cause-and-effect connector. (Mission and Intangible Asset confirmed; others [unverified]) | Drag each item onto a Strategy Map; connect two Strategic Objectives with the cause-and-effect connector; verify the elements and connector are created with their stereotypes. | P2 |
| FR-LANG-451 | The system shall render a strategic objective on a Strategy Map as an oval. | Place a strategic objective; verify it is drawn as an ellipse, matching the baseline. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf, https://www.sparxsystems.com/enterprise_architect_user_guide/15.0/guidebooks/tools_ea_strategy_map.html

### 4.8.3 Value Chain

A Value Chain (Porter) shows primary and support activities inside a gross-sales frame.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-452 | The Value Chain Toolbox shall provide a "Value Chain" Pattern that creates five connected Primary Activity elements (Inbound Logistics, Operations, Outbound Logistics, Marketing and Sales, Service) and four Support Activity elements (Firm Infrastructure, Human Resource Management, Technology Development, Procurement). (counts confirmed; names [unverified]) | Drag the Value Chain pattern onto an empty Value Chain diagram; verify five primary and four support activity elements with the listed names are created. | P2 |
| FR-LANG-453 | The Value Chain pattern shall create a "Gross Sales" element that acts as a frame enclosing the Primary Activity and Support Activity elements. | Apply the pattern; verify the Gross Sales element encloses all activity elements and that moving it moves the enclosed elements. | P2 |
| FR-LANG-454 | The Value Chain Toolbox page shall provide individual Gross Sales, Primary Activity and Support Activity items. [unverified] | Drag each item; verify each element is created with its Value Chain stereotype and shape. | P2 |
| FR-LANG-455 | Value Chain activity elements shall accept per-element fill and line color overrides. | Select an activity and change its fill color; verify only that element changes color and the change persists after reload. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.8.4 Balanced Scorecard

A Balanced Scorecard ties vision and strategy to four perspectives, each holding objectives, measures, targets and initiatives.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-456 | The Balanced Scorecard Toolbox shall provide a "Balanced Scorecard" Pattern in its Patterns section. Dragging it onto a diagram shall open an "Add Pattern Balanced Scorecards :: Balanced Scorecard to Diagram" dialog, then a confirmation prompt. | Drag the pattern; verify the add-pattern dialog opens, then a Yes/No confirmation; on Yes, verify the diagram is generated. | P2 |
| FR-LANG-457 | The Balanced Scorecard pattern shall generate four Perspective elements (Financial, Customer, Internal Business Process, Learning and Growth) connected to a central vision-and-strategy element. | Apply the pattern; verify four Perspective Classes with these names and their connectors to the central element. | P2 |
| FR-LANG-458 | Balanced Scorecard Perspective elements shall show their Notes text on the diagram, so that the objectives, measures, targets and initiatives typed into the Notes window appear inside the element. [unverified] | Type a four-line note into the Financial Perspective; verify the text appears inside the element on the diagram. | P2 |
| FR-LANG-459 | Balanced Scorecard Perspective elements shall be traceable to other elements such as Goals and Business Capabilities, and shall support Linked Documents. | Create a Trace from a Perspective to a Goal and add a Linked Document; verify both persist and appear in the Traceability view. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/business-modeling-techniques.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.8.5 Organizational Chart

An Org Chart models positions, people or departments and their reporting lines.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-460 | The Org Chart Toolbox shall provide an "Org Chart" Pattern that creates a starter hierarchy of role elements joined by reporting connectors. | Drag the Org Chart pattern onto an empty Org Chart diagram; verify a tree of role elements with reporting connectors is created. | P2 |
| FR-LANG-461 | The Org Chart Toolbox page shall provide role/position elements and the connectors "Reports to (Vertical Tree)" and "Reports to (Horizontal Tree)". ("Reports to (Vertical Tree)" confirmed; others [unverified]) | Connect two roles with "Reports to (Vertical Tree)"; verify the connector is drawn with vertical tree routing (subordinate below the superior, orthogonal bus line). | P2 |
| FR-LANG-462 | A "Reports to (Vertical Tree)" connector shall use the Tree Style - Vertical line style by default. A "Reports to (Horizontal Tree)" connector shall use Tree Style - Horizontal by default. [unverified] | Create each connector; open its line style; verify the default style. | P2 |
| FR-LANG-463 | The system shall allow additional named and stereotyped Associations (for example authority, influence, communication) between Org Chart roles, alongside the reporting lines. | Add a named Association "influences" between two roles; verify it coexists with the Reports to connectors. | P2 |
| FR-LANG-464 | Org Chart roles shall be able to hold Instances, so that the people occupying a role over time can be modeled as instances of the role Class. | Create two Instances of a role Class; verify each is classified by the role. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/business-modeling-techniques.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.8.6 Flow Chart

A Flow Chart represents a sequence of process steps, decisions, storage and outputs using classic geometric shapes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-465 | The Flow Chart Toolbox page shall provide Begin, End, Process and Decision items. | Drag each item onto a Flow Chart; verify the element is created with the flow chart shape (terminator, rectangle, diamond). | P2 |
| FR-LANG-466 | The Flow Chart Toolbox page shall also provide shapes for data/input-output, document, storage and predefined (sub-)process. [unverified] | Drag each item; verify the classic flow chart shape is drawn. | P2 |
| FR-LANG-467 | Flow Chart elements shall be connected with Control Flow connectors whose name (for example "Yes" or "No") is displayed as a label. | Connect a Decision to a Process with a Control Flow named "Yes"; verify the label appears on the diagram. | P2 |
| FR-LANG-468 | The Model Builder shall provide "One-level Flow Chart" and "Two-level Flow Chart" patterns. In the two-level pattern a top-level process shall be decomposed into a child Flow Chart. [unverified for the decomposition detail] | Apply the two-level pattern; double-click the composite process; verify the child Flow Chart opens. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.8.7 Decision Tree

A Decision Tree shows decisions, chance events with probabilities, and outcomes in a tree.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-469 | The "Decision Tree" Toolbox page shall provide two Patterns. One of them, "Decision Tree - Object", shall generate a sample tree named "Primate Decision Tree". (second pattern name [unverified]) | Drag "Decision Tree - Object" onto an empty Decision Tree diagram; verify a tree named "Primate Decision Tree" is created; verify a second pattern exists on the page. | P2 |
| FR-LANG-470 | The "Decision Tree" Toolbox page shall provide element items for decision nodes, chance (uncertainty) nodes and end (outcome) nodes, plus a connector carrying the option or branch label. [unverified] | Drag each node type and connect them; verify the shapes (square decision, circle chance, terminal outcome) and the branch labels. | P2 |
| FR-LANG-471 | Decision Tree branches and nodes shall be able to carry probability values and formula expressions with input parameters. [unverified] | Set a probability of 0.3 on a chance branch; verify it is stored and displayed. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.8.8 Other strategy techniques built from generic elements

The guidebook shows several BABOK and strategy techniques built from generic elements rather than dedicated profiles: SWOT matrix, Business Model Canvas, Onion stakeholder diagram, Business Capability, PEST/PESTLE, Five Forces and Fishbone. The system must support these constructions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-472 | The Boundary element shall support a configurable number of vertical and horizontal swimlanes, so that a 2x2 SWOT matrix can be built from one Boundary with two vertical and two horizontal swimlanes. | Create a Boundary; set 2 vertical and 2 horizontal swimlanes; verify four cells are drawn and labels can be set. | P2 |
| FR-LANG-473 | The system shall allow a Business Model Canvas to be laid out from juxtaposed, resizable Boundary elements, with Classes placed in each cell. | Create nine Boundaries arranged in the canvas layout; place Classes inside; verify the layout persists and Classes are visually contained. | P2 |
| FR-LANG-474 | The system shall allow nested Boundary elements to form an Onion diagram of stakeholder influence. | Nest three Boundaries concentrically; verify z-order and containment render as rings. | P2 |
| FR-LANG-475 | The Strategic Modeling or BABOK resources shall provide diagram Patterns for PEST/PESTLE analysis, Porter's Five Forces and Fishbone (Ishikawa) cause-and-effect analysis. [unverified] | Search the Model Builder and Toolbox Patterns for each technique; verify a pattern produces the expected structure (six PESTLE categories; five forces around the rivalry centre; fishbone spine with category ribs). | P2 |
| FR-LANG-476 | Where no dedicated pattern exists for a technique, the system shall allow the user to define a stereotype (for example «capability» or «performance measure») and apply it to a Class, so the technique can be modeled. | Define stereotype «capability» in a UML Profile; apply it to a Class; verify the stereotype is shown and is selectable in element properties. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/business-modeling-techniques.pdf

## 4.9 Mind Mapping

Mind Mapping is an MDG Technology integrated with the installer. It provides the MindMapping diagram for recording ideas radiating from a central theme. It appears under the Strategy Perspective group ("Mind Mapping - the basic Mind Map diagram"). The diagram type is reached through New Diagram > Mind Mapping > MindMapping Diagram.

### 4.9.1 Diagram type and Toolbox

The Mind Mapping Toolbox page offers four topic levels and one connector.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-477 | The system shall ship a built-in "Mind Mapping" MDG Technology providing a "MindMapping Diagram" diagram type. | Use New Diagram > Mind Mapping > MindMapping Diagram; verify the diagram is created and the Mind Mapping Toolbox page opens. | P2 |
| FR-LANG-478 | The "Mind Mapping" Toolbox page shall provide the element items Central Topic, Main Topic, Topic and Sub Topic, and the connector item Relationship. | Open the Mind Mapping page; verify these five items in this order; drag each element; verify each has its own stereotype and default shape. | P2 |
| FR-LANG-479 | The Quick Linker on a Mind Mapping topic shall offer creation of the next-level topic (Central Topic to Main Topic, Main Topic to Topic, Topic to Sub Topic) joined by a Relationship connector. | Select a Central Topic; use the Quick Linker to create a new element; verify Main Topic is offered and the new element is linked with a Relationship. | P2 |
| FR-LANG-480 | Mind Mapping Relationship connectors shall default to a curved (Bezier) line style. Each Relationship shall have three anchor points that can be moved to shape the curve. (three anchors [unverified] for 17.2) | Create a Relationship; verify it is drawn as a curve and its control points can be dragged. | P2 |
| FR-LANG-481 | The system shall allow Dependency connectors between topics, in addition to Relationship connectors, to express cross-links between ideas. | Draw a Dependency between two Sub Topics; verify it is created. | P2 |
| FR-LANG-482 | Mind Mapping topics shall accept alternative images, font color and fill color overrides, and file or URL attachments on the element's 'Files' page. | Attach a URL to a Central Topic and change a Sub Topic font color to blue; verify both persist after reload. | P2 |
| FR-LANG-483 | The Model Builder shall provide a starter Mind Map pattern under the Mind Mapping Perspective. | Apply the pattern to a Package; verify a MindMapping diagram with a Central Topic and branches is created. | P2 |
| FR-LANG-484 | The rendering of Central Topic, Main Topic, Topic and Sub Topic shall follow the baseline mind-map shapes, with decreasing emphasis from Central Topic to Sub Topic. [unverified] | Place one of each topic; compare size and outline against baseline screenshots. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/enterprise_architect_user_guide/13.5/model_domains/intro_mind_mapping.html, https://sparxsystems.com/enterprise_architect_user_guide/11/domain_based_models/mind_mapping.html

## 4.10 Data Flow Diagrams

Data Flow Diagrams (DFD) is an MDG Technology integrated with the installer. It provides the Structured Systems Analysis DFD notation for showing processes, external entities, data stores and the flows of data between them, without sequencing. It appears under the Requirements Perspective group ("one-level and two-level Data Flow Diagrams models"). It is also the basis on which Threat Modeling Trust diagrams are built.

### 4.10.1 Diagram types and Toolbox

The DFD Toolbox page offers three element types and one connector.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-485 | The system shall ship a built-in "Data Flow Diagrams" MDG Technology providing a "Data Flow Diagram" diagram type. | Create a Data Flow Diagram from the New Diagram dialog; verify the Data Flow Toolbox page opens. | P2 |
| FR-LANG-486 | The Data Flow Toolbox page shall provide the element items Process, External and Data Store, and the connector item Data Flow. | Open the page; verify these four items; drag each element and draw a Data Flow between Process and Data Store; verify each object is created with its DFD stereotype. | P2 |
| FR-LANG-487 | The system shall support a context diagram: a top-level DFD containing a single Process that represents the whole system, surrounded by Externals. [unverified] | Apply the one-level DFD pattern; verify the top diagram has one Process and Externals with Data Flows. | P2 |
| FR-LANG-488 | A DFD Process shall be able to own a child Data Flow Diagram, for click-through drill-down from a higher level to a lower level. | Add a child diagram to a Process; double-click the Process; verify the child diagram opens. | P2 |
| FR-LANG-489 | The Model Builder shall provide "One-level Data Flow Diagram" and "Two-level Data Flow Diagram" patterns. | Apply each pattern; verify the one-level pattern creates a single DFD and the two-level pattern creates a parent DFD whose Process drills down to a child DFD. | P2 |
| FR-LANG-490 | Data Flow connectors shall offer the Bezier (curved) line style directly in their line style options. | Select a Data Flow; open line styles; verify Bezier is available and renders a smooth curve. | P2 |
| FR-LANG-491 | DFD elements shall follow the baseline DFD notation: Process as a circle or rounded shape, External as a rectangle, Data Store as an open-ended rectangle. [unverified] | Place each element; compare against baseline rendering. | P2 |
| FR-LANG-492 | The system shall render Gane-Sarson style alternatives (rounded-rectangle Process, open-right Data Store) where the baseline provides them; otherwise DFDs use the single baseline notation. [unverified] | Check element display options for a notation toggle; verify the rendered shapes match the selected notation. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/business-modeling-techniques.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/enterprise_architect_user_guide/8.0/modeling_languages/data_flow_diagrams.html, https://sparxsystems.com/enterprise_architect_user_guide/16.0/data_flow_diagrams.htm

## 4.11 Risk Taxonomy

The UML Profile for Risk Taxonomy implements The Open Group Standard for Risk Taxonomy (O-RT), Version 2.0, for modeling risk scenarios and analyzing risk factors. It appears under the Strategy Perspective group as "Risk Analysis - the Risk Taxonomy - Threat Community diagram".

### 4.11.1 Diagram type

Risk Taxonomy content is drawn on a Threat Community diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-493 | The system shall provide a "Threat Community" diagram type that opens the "Risk Taxonomy" Toolbox page. | Select the Risk Analysis Perspective; create a Threat Community diagram; verify the Risk Taxonomy Toolbox page opens. | P2 |
| FR-LANG-494 | The Model Builder Risk Analysis Perspective shall provide a Risk Taxonomy starter pattern that creates a Threat Community diagram. [unverified] | Apply the pattern; verify a Package with a Threat Community diagram is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://publications.opengroup.org/c13k

### 4.11.2 Toolbox elements

The Risk Taxonomy page holds the O-RT risk factor elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-495 | The "Risk Taxonomy" Toolbox page shall provide the element items Asset Loss, Assumption, Contact Frequency, External Loss, Loss, Loss Event Frequency, Loss Magnitude, Organizational Loss and Probability of Action. | Open the page; verify each item is present; drag each; verify the element carries its Risk Taxonomy stereotype. | P2 |
| FR-LANG-496 | The "Risk Taxonomy" Toolbox page shall also provide the element items Resistance Strength, Risk Scenario, Risk, Risk Management Decision, Threat, Threat Agent, Threat Capability, Threat Community, Threat Event Frequency, Threat Response and Vulnerability. | Verify each item is present and creates a stereotyped element. | P2 |
| FR-LANG-497 | The "Risk Taxonomy" Toolbox page shall provide the relationship items Affect, Deny Access, Destruction, Disclose, Loss Flow, Misuse, Modify and Unauthorized Access. | Connect a Threat to an asset-related element with each relationship; verify each connector is created with its stereotype. | P2 |
| FR-LANG-498 | The Risk Taxonomy relationships shall carry these meanings: Affect = impact of a threat on an asset; Destruction = loss of a non-data asset; Disclose = illicit disclosure of sensitive information; Loss Flow = mapping between losses; Misuse = unauthorized use of assets; Modify = unauthorized change to an asset; Unauthorized Access = simple unauthorized access; Deny Access = denial of access to an asset. | Open each connector type's description or help text; verify the stated meaning. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

### 4.11.3 Tagged values

Each Risk Taxonomy element carries O-RT factor tags. Several tags use the enumerated scale Very High (VH), High (H), Moderate (M), Low (L), Very Low (VL), called the five-level rating scale below.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-499 | Asset Loss shall carry the tags Liability/Value, Volume, Cost, Criticality (five-level rating), LossFactor, LossForm (Productivity, Response, Replacements, Fines and Judgements, Competitive Advantage, Reputation), LossType (Primary, Secondary) and Sensitivity (Embarrassment/Reputation, Competitive Advantage, Legal Regulatory, General). | Create an Asset Loss; verify all tags exist and the enumerated tags offer exactly the listed values. | P2 |
| FR-LANG-500 | Loss shall carry the tags Cost, Criticality, LossFactor, LossForm, LossType and Sensitivity, with the same enumerations as Asset Loss. | Create a Loss; verify the tags and enumerations. | P2 |
| FR-LANG-501 | External Loss shall carry Factors (Event Detection, Legal and Regulatory, Competitors, Media, Other Stakeholders), Cost, Criticality, LossFactor, LossForm, LossType and Sensitivity. | Create an External Loss; verify the tags and the Factors enumeration. | P2 |
| FR-LANG-502 | Organizational Loss shall carry Factors (Timing, DueDiligence, Response, Detection), Cost, Criticality, LossFactor, LossForm (Productivity, Response, Replacement, Fines and Judgements, Competitive Advantage, Reputation), LossType and Sensitivity. | Create an Organizational Loss; verify the tags and enumerations. | P2 |
| FR-LANG-503 | Assumption shall carry the tag Rationale. | Create an Assumption; verify the Rationale tag. | P2 |
| FR-LANG-504 | Contact Frequency shall carry ConfidenceLevel (percentage), MaximumLikelyValue, MinimumLikelyValue and Type (Random, Regular, Intentional). | Create a Contact Frequency; verify tags and the Type enumeration. | P2 |
| FR-LANG-505 | Loss Event Frequency shall carry LossType, ProbableFrequency, Rating (five-level rating) and TimePeriod. | Create the element; verify tags. | P2 |
| FR-LANG-506 | Loss Magnitude shall carry LossType and Rating with the values Severe (SV), High (H), Significant (Sg), Moderate (M), Low (L), VeryLow (VL). | Create the element; verify the six-value Rating enumeration. | P2 |
| FR-LANG-507 | Probability of Action shall carry ConfidenceLevel, LevelOfEffort (five-level rating), MaximumLikelyValue, MinimumLikelyValue, MostLikelyValue and RiskOfDetection/Capture (five-level rating). | Create the element; verify tags. | P2 |
| FR-LANG-508 | Resistance Strength shall carry ConfidenceLevel, LevelOfEffort, MaximumLikelyValue, MinimumLikelyValue, MostLikelyValue and Rating (five-level rating). | Create the element; verify tags. | P2 |
| FR-LANG-509 | Risk shall carry Rating (five-level rating). Threat Event Frequency and Vulnerability shall each carry Rating (five-level rating). | Create each element; verify the Rating tag and its values. | P2 |
| FR-LANG-510 | Threat shall carry ThreatScenario (Malicious, Error, Failure, Natural) and ThreatType (External, Internal). | Create a Threat; verify both enumerations. | P2 |
| FR-LANG-511 | Threat Agent shall carry AccessMethod, DesiredVisibility, Motive, Objective, PersonalRiskTolerance, Resources, SkillRating, Sponsorship and ThreatType (External, Internal). | Create a Threat Agent; verify all tags. | P2 |
| FR-LANG-512 | Threat Capability shall carry ConfidenceLevel, MaximumLikelyValue, MinimumLikelyValue, MostLikelyValue and Rating (five-level rating). | Create the element; verify tags. | P2 |
| FR-LANG-513 | Threat Community shall carry ThreatType (External, Internal). | Create the element; verify the tag. | P2 |
| FR-LANG-514 | Threat Response shall carry ResponsePercentage and ResponseType (Containment, Remediation, Recovery). | Create the element; verify tags and enumeration. | P2 |
| FR-LANG-515 | Risk Scenario and Risk Management Decision shall be available as untagged descriptive elements, with no profile-defined tags required. | Create each; verify they are created without errors and accept notes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://publications.opengroup.org/c13k

## 4.12 Threat Modeling and Cybersecurity

The Threat Modeling facility supports cybersecurity analysis based on the STRIDE methodology. Threats and mitigations are overlaid on process models (UML Activities, BPMN Processes, ArchiMate Processes, Data Flow diagrams). The threat model is captured in a Trust diagram, which is a specialized Data Flow diagram. It appears under the Analysis Perspective group ("Threat Modeling"). The Model Builder also exposes it as Management > Threat Modeling.

### 4.12.1 Diagram type and model pattern

The technology provides the Trust diagram and one model pattern.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-516 | The system shall provide a "Trust diagram" diagram type under the "Threat Modeling Diagram" group of the Analysis > Threat Modeling Perspective in the Diagram Builder. | Open the Diagram Builder, choose Analysis > Threat Modeling, select Threat Modeling Diagram > Trust diagram, click Create Diagram; verify the diagram opens with the Trust Diagram Toolbox page. | P2 |
| FR-LANG-517 | The Model Builder shall provide, in the Threat Modeling Perspective, a "Threat Model with Multiple Trust Boundaries" pattern. The pattern shall create Packages for Trust diagram elements and for identified threats, with Trace relationships between threats and the elements they affect. | Apply the pattern; verify the two Packages, a Trust diagram with several Trust Boundaries, a list of Threat elements with evaluation tags, and Trace connectors from Threats to Trust diagram elements. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.12.2 Toolbox pages

Opening a Trust diagram shows a modeling page and a STRIDE "Threat Patterns" page.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-518 | The "Trust Diagram Modeling" Toolbox page shall provide the element items External System (external interactor), Human Actor (user), Data Store, Process, Trust Boundary, Threat and Mitigation Checklist. | Open a Trust diagram; verify each item; drag each; verify the element is created with its threat-modeling stereotype. | P2 |
| FR-LANG-519 | The "Trust Diagram Modeling" Toolbox page shall provide the connector items Data Flow (directional or bidirectional data flow), Mitigates (from a Mitigation Checklist countermeasure to a Threat) and Threat Trace (from a Threat to a threatened Trust diagram element). | Draw each connector between valid ends; verify creation and direction. | P2 |
| FR-LANG-520 | A Mitigation Checklist shall be a Checklist element holding predefined mitigation items for a Threat. | Create a Mitigation Checklist; verify it shows checkable items that can be ticked and the state persists. | P2 |
| FR-LANG-521 | Opening a Trust diagram shall also show a "Threat Patterns" Toolbox page. The page shall have one pattern for each STRIDE category: Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege. | Open a Trust diagram; verify the Threat Patterns page lists six patterns with these names. | P2 |
| FR-LANG-522 | Dragging a STRIDE pattern onto a diagram shall generate one Threat element and one Mitigation Checklist element for that category, joined by a Mitigates connector. Each Mitigation Checklist shall be pre-filled with that category's mitigations. (connector and pre-fill [unverified]) | Drag the Tampering pattern; verify a Threat and a Mitigation Checklist named for Tampering are created. | P2 |
| FR-LANG-523 | Each STRIDE Threat shall record its security property: Spoofing-Authentication, Tampering-Integrity, Repudiation-Non-repudiation, Information Disclosure-Confidentiality, Denial of Service-Availability, Elevation of Privilege-Authorization. Threat elements shall carry Tagged Values for threat evaluation. (tag names [unverified]) | Generate each STRIDE threat; verify the property value and the evaluation tags are present. | P2 |
| FR-LANG-524 | The Trust Diagram Toolbox page shall be pinnable alongside the UML, BPMN or ArchiMate Toolbox pages, so threats can be modeled on process diagrams of those languages. | Pin the Trust Diagram page while a BPMN diagram is open; drag a Threat onto the BPMN diagram; verify it is created. | P2 |
| FR-LANG-525 | Threat modeling relationships shall be creatable between arbitrary element types when the 'Strict Connector Syntax' preference (Links page) is turned off. When it is on, the normal connector validity rules shall apply. | With Strict Connector Syntax on, attempt a Threat Trace to a BPMN Activity and observe the validity result; turn it off and verify the connector is allowed. | P2 |
| FR-LANG-526 | A Trust Boundary shall render as a dashed container border and shall allow elements to be enclosed. A Data Flow that crosses a Trust Boundary edge shall remain a normal connector. [unverified for dashed style] | Enclose two Processes in separate Trust Boundaries and connect them; verify rendering against the baseline. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

## 4.13 Business Rules modeling

Business Rule modeling (Unified and Ultimate editions) captures business rules as elements and groups them under Rule Tasks. The Rule Tasks are sequenced in a Rule Flow Activity owned by a rules-processing Class in a Business Domain model. This section covers only the language and Toolbox level. The Rule Composer, rule validation, CSV export and code generation are referenced as hooks. The technology appears under the Requirements Perspective group ("Setting up a Modeling Business Rules model").

### 4.13.1 Diagram types, Toolbox and stereotypes

The technology defines the Rule Model diagram, the Rule Flow diagram, the Business Rule element and the RuleTask stereotype.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-527 | The system shall provide a "Rule Model" diagram type in the Diagram Builder under perspective Requirements > Business Rule Model, 'Select From' group "Business Rule Model". | In the Diagram Builder choose this path and click Create Diagram; verify a Rule Model diagram is created and the 'Rule Model' Toolbox pages display. | P2 |
| FR-LANG-528 | The 'Rule Model' Toolbox pages shall provide a Business Rule element item and the Rule Task item. The Business Rule's 'Short Description' field shall be shown as the element name on the diagram. | Drag a Business Rule; type text into Short Description; verify the text is displayed as the element name. | P2 |
| FR-LANG-529 | A Rule Task shall be a UML Action with the stereotype «RuleTask». It shall be creatable from the Toolbox or from New Element by choosing toolset UML::Activity, type Action, stereotype RuleTask. | Create a Rule Task both ways; verify both are Actions stereotyped «RuleTask». | P2 |
| FR-LANG-530 | A Business Rule shall be linked to a Rule Task with a Dependency connector, from the Business Rule to the Rule Task. One Business Rule may depend into several Rule Tasks. | Connect one Business Rule to two Rule Tasks with Dependency; verify both connectors are allowed and listed. | P2 |
| FR-LANG-531 | The Class context menu shall offer 'New Diagram > RuleFlow Activity'. This shall create an Activity under the Class as its behavior, together with a Rule Flow diagram that opens immediately. | Right-click a Class on a diagram, choose New Diagram > RuleFlow Activity; verify the Activity and the Rule Flow diagram are created and opened. | P2 |
| FR-LANG-532 | The Rule Flow diagram shall offer a "Rule Flow" Toolbox page with Rule Task, Start, End, Decision and Merge elements and the Control Flow connector. | Use 'Find Toolbox Item' for "Rule Flow"; verify the page and its items; build a flow Start > Rule Task > Decision > Merge > End. | P2 |
| FR-LANG-533 | An Operation shall be able to carry the stereotype «RuleTask». Dragging a «RuleTask» Operation onto a Rule Flow diagram shall create a Call Behavior Action that calls that Operation. | Set an Operation's stereotype to RuleTask; drag it onto a Rule Flow diagram; verify a Call Behavior Action referencing the Operation is created. | P2 |
| FR-LANG-534 | A RuleFlow Activity shall accept Activity Parameters with Type and Default values. Those parameters shall be available as variables to all Rule Tasks inside that Activity. | Add parameters m_rent and m_application to a RuleFlow Activity; verify they are listed and selectable from Rule Tasks in that Activity. | P2 |
| FR-LANG-535 | The system shall report a validation error when a Rule Flow diagram has a Decision node without a matching Merge node. It shall also report a Rule Task that is not owned by a RuleFlow Activity. [unverified as validation; stated by the baseline as a code generation precondition] | Build a Rule Flow with an unmatched Decision; run validation; verify an error naming the Decision is reported. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

### 4.13.2 Model pattern and engine hooks

A Model Builder pattern creates the rule model structure. The composer and generation engines are owned by other chapters.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-536 | The Model Builder shall provide a "Starter Business Rule Model" pattern under perspective Requirements > Business Rule Model. It shall generate a Business Rules Package and Rule Model diagram with two example Business Rules linked to an example Rule Task. It shall also generate a Business Domain Model Package with a Class diagram. | Apply the pattern; verify the generated Packages, diagrams and example elements. | P2 |
| FR-LANG-537 | The Rule Task context menu shall offer a 'Rule Composer' command that opens the Rule Composer view with Rule Statements, Decision (Rule Conditions, Rule Actions, Rule Bindings) and Computation Rule tables. The tables' behavior is specified in the management chapter. | Right-click a Rule Task; verify 'Rule Composer' opens a view with the three tables. | P4 |
| FR-LANG-538 | Dragging a Business Rule from the Browser into an empty Rule Statements row shall create the Dependency from that Business Rule to the Rule Task. | Drag a Business Rule into the Rule Composer; verify a new Dependency appears in the model. | P4 |
| FR-LANG-539 | The system shall provide hooks to validate composed rules, with output on a 'RuleComposer Validation' tab, and to export composed rules to CSV. Both features are specified in the management chapter. | Click Validation and Export to CSV in the Rule Composer; verify the output tab appears and a .csv file is written. | P4 |
| FR-LANG-540 | The system shall provide a hook to generate business rule code (C++, C#, Java, VB.Net) from the Class that owns RuleFlow Activities. The generator is specified in the engineering chapter. | Generate code for the rules-processing Class; verify a method per RuleFlow Activity containing the rule logic, with rule statements as comments. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

## 4.14 Business Motivation Model (BMM)

The Business Motivation Model technology implements the OMG Business Motivation Model specification (BMM 1.3) as a profile of stereotyped UML elements. It models Ends, Means, Influencers, Assessments, Directives and their relationships. It is integrated with the installer, available in the Corporate, Unified and Ultimate editions from release 15.0, and selected through the Perspective Business Modeling > Business Motivation.

### 4.14.1 Diagram type and Model Builder

One BMM diagram type and one example pattern are provided.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-541 | The system shall provide a "BMM" diagram type, reachable from New Diagram under Business Modeling > BMM and from the Diagram Builder as 'BMM > BMM Diagram'. | Create the diagram both ways; verify the 'BMM' Toolbox page displays. | P2 |
| FR-LANG-542 | Selecting the Business Modeling > Business Motivation Perspective shall open the Model Builder on the BMM patterns. | Select the Perspective; verify the Model Builder appears listing BMM patterns. | P2 |
| FR-LANG-543 | The Model Builder 'Business Motivation' page shall provide the pattern "BMM Example - Pizza Company". The pattern shall create a BMM diagram with a Vision, Goals, Objectives, a Mission, Strategies and Tactics, connected by Amplifies, Quantifies, Makes Operative, Channels Efforts Towards and Implements. | Apply the pattern; verify the elements and the listed connector types are present. | P2 |
| FR-LANG-544 | BMM elements and relationships shall be offered in the Toolbox Shortcut Menu and the Quick Linker on BMM diagrams. | Right-click empty diagram space; verify the BMM items are listed; use the Quick Linker from a Goal; verify BMM relationships to valid targets are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/business-motivation-model.pdf, https://www.omg.org/spec/BMM/1.3/

### 4.14.2 Toolbox elements

The 'BMM' page holds the BMM concepts as stereotyped UML elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-545 | The 'BMM' Toolbox page shall provide the element items Business Policy, Business Process, Business Rule, Course of Action, Directive, Influencer, Influencing Organization, Means, Mission, Organization Unit, Regulation, Strategy and Tactic. | Open the page; verify each item; drag each; verify a stereotyped element with the matching BMM stereotype. | P2 |
| FR-LANG-546 | The 'BMM' Toolbox page shall also provide the BMM 1.3 Ends and assessment concepts: End, Vision, Desired Result, Goal, Objective, Assessment, Potential Impact (with Risk and Potential Reward), Asset, Fixed Asset, Resource, Liability and Offering. [unverified as Toolbox items; required by the connector set] | Verify each item exists and creates a stereotyped element. | P2 |
| FR-LANG-547 | The BMM profile shall provide the BMM 1.3 Influencer categories: External Influencer (Competitor, Customer, Environment, Partner, Regulation, Supplier, Technology) and Internal Influencer (Assumption, Corporate Value, Habit, Infrastructure, Issue, Management Prerogative, Resource). These shall be either separate stereotypes or a category Tagged Value on Influencer. [unverified] | Create an Influencer; set its category to Competitor; verify the value is stored and shown. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/business-motivation-model.pdf, https://www.omg.org/spec/BMM/1.3/

### 4.14.3 Toolbox relationships

BMM defines named, directed relationships with fixed source and target types.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-548 | The 'BMM' Toolbox page shall provide these relationships, with the stated source and target: Acts As (Directive to Regulation), Affects Achievement Of (Assessment to End), Affects Employment Of (Assessment to Means), Amplifies (Goal to Vision), Categorizes (broader Influencer category to more specific Influencer), Channels Efforts Towards (Course of Action to Desired Result), Claims (Liability to Resource), Defines (Organization Unit to End). | Draw each connector between the stated types; verify it is created with its BMM stereotype and name label. | P2 |
| FR-LANG-549 | The 'BMM' Toolbox page shall provide: Delivers (Business Process to Offering), Deploys (Course of Action to Asset), Determines (Strategy to Organization Unit), Discharges (Course of Action to Liability), Effects Enforcement Level Of (Tactic to Business Rule), Enables (enabling Course of Action to enabled Course of Action), Establishes (Organization Unit to Means), Governs (Business Policy to Business Process). | Draw each connector; verify creation and direction. | P2 |
| FR-LANG-550 | The 'BMM' Toolbox page shall provide: Governs Use Of (Directive to Asset), Guides (Business Rule to Business Process), Identifies (Assessment to Potential Impact), Implements (Tactic to Strategy), Includes (broader Business Policy to more specific Business Policy), Is Formulated Based On (Course of Action to Directive), Is Judgment Of (Assessment to Influencer), Is Responsible For (Organization Unit to Asset). | Draw each connector; verify creation and direction. | P2 |
| FR-LANG-551 | The 'BMM' Toolbox page shall provide: Is Source Of (Influencing Organization to Influencer), Makes (Organization Unit to Assessment), Makes Operative (Mission to Vision), Manages (Business Process to Asset), Provides (Fixed Asset to Resource), Provides Impetus For (Potential Impact to Directive), Quantifies (Objective to Goal), Realizes (Business Process to Course of Action), Recognizes (Organization Unit to Influencer), Requires (Offering to Resource), Supports Achievement Of (Directive to Desired Result), Uses (using Assessment to used Assessment). | Draw each connector; verify creation and direction. | P2 |
| FR-LANG-552 | The Quick Linker shall offer each BMM relationship only between the source and target types listed above, including specializations (for example Strategy and Tactic as Course of Action; Goal and Objective as Desired Result). | From a Tactic, open the Quick Linker to a Strategy; verify Implements is offered; from a Goal to a Strategy, verify Implements is not offered. | P2 |
| FR-LANG-553 | BMM elements shall be traceable to downstream elements in other languages (for example BPMN processes, Requirements, Components) with standard trace relationships. | Create a Trace from a BPMN Activity to a BMM Business Rule; verify it appears in the Traceability window. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/business-motivation-model.pdf, https://www.omg.org/spec/BMM/1.3/

## 4.15 Eriksson-Penker Business Extensions (EPBE)

The Eriksson-Penker Business Extensions, defined by Hans-Erik Eriksson and Magnus Penker, extend UML for business process modeling. A process is drawn with its goal, triggering event, inputs, resources, information and outputs. It is integrated with the installer as an MDG Technology and selected through the Perspective Analysis > Eriksson-Penker Model.

### 4.15.1 Diagram type and Toolbox

The technology provides one diagram type and one Toolbox page.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-554 | The system shall provide an "Eriksson-Penker" diagram type in the New Diagram dialog. | Create the diagram; verify the "Eriksson-Penker Extensions" Toolbox page opens. | P2 |
| FR-LANG-555 | The Toolbox page shall be findable by the name "Eriksson-Penker Extensions" through the 'Find Toolbox Item' dialog. | Open Find Toolbox Item, type "Eriksson-Penker Extensions"; verify the page is shown. | P2 |
| FR-LANG-556 | The "Eriksson-Penker Extensions" Toolbox page shall provide the element items Process, Goal, Information, Resource, Event and Output. [unverified for exact item set] | Drag each item; verify the element is created with the matching EPBE stereotype. | P2 |
| FR-LANG-557 | The "Eriksson-Penker Extensions" Toolbox page shall provide the connector items Supply, Input, Output and Goal. Supply links a non-consumed object (for example information) to a Process. Input links a consumed object or resource to a Process. Output links a Process to an object it produces. Goal links a Process to the object describing its goal. | Draw each connector to or from a Process; verify the stereotype and direction. | P2 |
| FR-LANG-558 | An EPBE Process shall be able to contain Activity elements drawn inside it, to show its internal activities. | Drop an Activity inside a Process; verify it becomes a child of the Process and moves with it. | P2 |
| FR-LANG-559 | An EPBE Process shall support a child diagram for drill-down and drill-up through a process hierarchy. | Add a child Eriksson-Penker diagram to a Process; double-click the Process; verify navigation down, then back up. | P2 |
| FR-LANG-560 | EPBE elements and relationships shall be offered in the Toolbox Shortcut Menu and the Quick Linker. | Right-click an EPBE diagram background; verify the EPBE items; use the Quick Linker from a Process; verify Goal, Input, Supply and Output are offered. | P2 |
| FR-LANG-561 | The Model Builder shall provide an EPBE pattern for the basic business process. The pattern shall create a Process with a triggering Event to its left, an Output to its right, and Goal, Information and Resource objects. | Apply the pattern; verify these elements and their connectors. | P2 |
| FR-LANG-562 | The EPBE Process shall be drawn in the baseline Eriksson-Penker notation: an arrow-shaped (chevron) process symbol with left-to-right flow. [unverified for exact shape] | Place a Process; compare against baseline rendering. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/eriksson-penker.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

## 4.16 Value Delivery Modeling Language (VDML)

The VDML technology implements the OMG Value Delivery Modeling Language specification, version 1.0 (October 2015), as a UML Profile. It models how value is created and exchanged through collaborations, roles, activities, capabilities and measurements. It is available in the Unified and Ultimate editions from release 15.0 and is selected through the Perspective Business Modeling > VDML.

### 4.16.1 Diagram types and Model Builder

VDML has eight diagram types, each with its own Toolbox page, and Model Builder viewpoints and patterns.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-563 | The VDML technology shall provide the diagram types Role Collaboration, Value Proposition Exchange, Activity Network, Collaboration Structure, Capability Library, Capability Heatmap, Capability Management and Measurement Dependency. | Create each diagram type; verify it is created and opens its VDML Toolbox page. | P2 |
| FR-LANG-564 | Opening a VDML diagram shall automatically display the VDML Toolbox page that corresponds to its diagram type. | Open a Capability Library diagram, then an Activity Network diagram; verify the displayed Toolbox page changes accordingly. | P2 |
| FR-LANG-565 | The Model Builder (Design > Package > Model Builder, Business Modeling > VDML) shall list VDML Viewpoints, each with Model Patterns. Applying a pattern with 'Create Model' shall create it in the selected Package. (viewpoint and pattern names [unverified]) | Open the Model Builder on VDML; select a viewpoint and pattern; click Create Model; verify the Package content and diagram. | P2 |
| FR-LANG-566 | The Capability Heatmap diagram shall color Capability elements according to a measured value, using the baseline heat-map coloring. [unverified] | Set a measurement value on two Capabilities; open the Capability Heatmap; verify the fill colors differ according to value. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/vdml.pdf, https://www.omg.org/spec/VDML/1.0/

### 4.16.2 Toolbox elements and relationships

The VDML pages share one vocabulary of elements and relationships, distributed across the diagram-specific pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-567 | The VDML Toolbox pages shall provide the element items Activity, Business Network, Capability, Capability Method, Capability Offer, Collaboration, Community, Measured Characteristic, Org Unit, Pool, Port, Role, Role Swimlane, Store and Value Proposition. | Across the VDML pages, verify each item is present; drag each; verify it carries its VDML stereotype. | P2 |
| FR-LANG-568 | The VDML Toolbox pages shall provide the relationship items Capability Association, Capability Dependency, Deliverable Flow, Internal Port Delegation, Measurement Relationship, Role Assignment and Role Containment. | Draw each relationship between valid ends; verify creation and stereotype. | P2 |
| FR-LANG-569 | Each VDML diagram type's Toolbox page shall contain the subset of elements and relationships relevant to it. For example, the Value Proposition Exchange page contains Role, Value Proposition and Deliverable Flow. The Activity Network page contains Activity, Role Swimlane, Store, Port and Deliverable Flow. The Measurement Dependency page contains Measured Characteristic and Measurement Relationship. [unverified per-page distribution] | Open each diagram type; verify the listed items are on its page. | P2 |
| FR-LANG-570 | Ports shall attach to the boundary of Collaborations, Activities and Stores as their input and output connection points. Deliverable Flows shall connect Ports. | Add a Port to an Activity; verify it snaps to the border; connect two Ports with a Deliverable Flow; verify success. | P2 |
| FR-LANG-571 | Internal Port Delegation shall link a Port of a Collaboration to a Port of an Activity or Store nested inside that Collaboration. | Nest an Activity in a Collaboration; delegate a Collaboration Port to the Activity Port; verify the connector is allowed. | P2 |
| FR-LANG-572 | A Role Swimlane shall represent a Role as a lane on an Activity Network diagram. Activities placed in the lane shall be associated with that Role. [unverified for association behavior] | Place an Activity in a Role Swimlane; verify its performing Role is set to the lane's Role. | P2 |
| FR-LANG-573 | VDML elements shall be traceable to non-VDML elements such as Goals, Objectives, Requirements, Components and Interfaces. | Create a Trace from a VDML Capability to a Requirement; verify it is listed in the Traceability window. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/vdml.pdf, https://www.omg.org/spec/VDML/1.0/

## 4.17 BABOK and BIZBOK model patterns

The Business Modeling Perspective group includes a BABOK Perspective and a BIZBOK Perspective. These provide Model Builder patterns that support the business analysis techniques of the IIBA BABOK Guide v3 and the Business Architecture Guild's BIZBOK Guide. They do not define new element types. The patterns build on the techniques and generic elements described in the Business Modeling Techniques guidebook (fifty techniques in Strategy, Collaboration, Analysis, Modeling and Project Management groups).

### 4.17.1 Model patterns

The BABOK and BIZBOK patterns seed technique-specific model structures.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-574 | The Model Builder shall provide a "BABOK" Perspective with pattern groups for Strategies, Collaboration activities, Analyses, Business Processes, Project Management activities and Standard business documents. | Open the Model Builder, select Business Modeling > BABOK; verify the six groups are present and each contains at least one pattern. | P2 |
| FR-LANG-575 | The BABOK Strategy group shall contain patterns for Balanced Scorecard, Benchmarking and Market Analysis, Business Capability Analysis, Business Cases, Business Model Canvas, Organizational Modeling and SWOT Analysis. [unverified per-technique pattern] | Apply each pattern; verify each creates a Package with a diagram for the technique. | P2 |
| FR-LANG-576 | The BABOK Collaboration group shall contain patterns for Brainstorming, Collaborative Games, Focus Groups, Interviews, Mind Mapping and Workshops. [unverified per-technique pattern] | Apply each pattern; verify the generated content. | P2 |
| FR-LANG-577 | The BABOK Analysis group shall contain patterns for Acceptance and Evaluation Criteria, Business Rules Analysis, Data Mining, Decision Analysis, Document Analysis, Financial Analysis, Interface Analysis, Non-Functional Requirements Analysis, Observation, Process Analysis and Root Cause Analysis. [unverified per-technique pattern] | Apply each pattern; verify the generated content. | P2 |
| FR-LANG-578 | The BABOK patterns shall cover the Modeling techniques Concept Modeling, Data Dictionary, Data Flow Diagrams, Data Modeling, Decision Modeling, Functional Decomposition, Glossary, Process Modeling, Prototyping, Sequence Diagrams, State Modeling, Use Cases and Scenarios, and User Stories. [unverified per-technique pattern] | Apply each pattern; verify the generated content uses the matching diagram type. | P2 |
| FR-LANG-579 | The BABOK Project Management group shall contain patterns for Backlog Management, Estimation, Item Tracking, Lessons Learned, Metrics and KPIs, Prioritization, Reviews, Risk Analysis and Management, Roles and Permissions Matrix, Scope Modeling, Stakeholder List/Map/Personas, Survey or Questionnaire, and Vendor Assessment. [unverified per-technique pattern] | Apply each pattern; verify the generated content. | P2 |
| FR-LANG-580 | The system shall support defining the BABOK requirement types in the 'Requirements' section of the General Types dialog, and shall ship a BABOK-specific Glossary. Requirement type management itself is specified in the requirements chapter. | Inspect the shipped glossary; verify BABOK terms are present; add a BABOK requirement type; verify it is selectable on a Requirement. | P4 |
| FR-LANG-581 | The Model Builder shall provide a "BIZBOK" Perspective with patterns for BIZBOK business architecture activities, including capability mapping, value streams, information mapping and organization mapping. [unverified for pattern names] | Open Business Modeling > BIZBOK; verify patterns are listed and each creates a populated Package. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/business-modeling-techniques.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://www.iiba.org/career-resources/a-business-analysis-professionals-foundation-for-success/babok/

## 4.18 Feature element

The Feature is a non-UML element taken from Feature-Driven Development. It represents a small client-valued function that realizes Requirements. It is provided on the 'Requirements' Toolbox page. It is described here only as an extended element type; requirements management behavior belongs to the requirements chapter.

### 4.18.1 Element definition

A Feature is a distinct element type with its own marker.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-582 | The 'Requirements' Toolbox page shall provide a Feature element. The Feature shall be a distinct non-UML element type, unrelated to UML BehavioralFeature or StructuralFeature. | Drag a Feature onto a Requirements diagram; verify its type is reported as Feature, not as an operation, attribute or port. | P2 |
| FR-LANG-583 | A Feature shall be able to realize one or more Requirements, and a Requirement shall be realizable by several Features. | Draw Realization from one Feature to two Requirements and from a second Feature to the first Requirement; verify all are allowed. | P2 |
| FR-LANG-584 | A Feature shall show an "F" marker in its top-right corner. The marker shall be toggled together with the Requirement "E" marker by the 'Show stereotype icon for requirements' option on the Objects page of Preferences. | Toggle the option; verify the F marker on Features and the E marker on external Requirements appear and disappear together. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf

## 4.19 ArchiMate

ArchiMate is The Open Group's enterprise architecture modeling language, rooted in the IEEE 42010 (formerly IEEE 1471) concepts of views and viewpoints. EA 17.2 states support for ArchiMate 3.2 with its full syntax, semantics and viewpoints through the ArchiMate 3 MDG Technology (profile name prefix `ArchiMate3`), and keeps the legacy ArchiMate 2 (ArchiMate 2.1) and original ArchiMate (1.x) technologies for older models. The ArchiMate Perspective is listed under the "Enterprise Architecture" Perspective group as "ArchiMate"; choosing it limits diagram types and Toolbox pages to ArchiMate 3 and opens the Model Builder. ArchiMate 1 and 2 are reachable through the "All Enterprise Architecture" Perspective or a custom Perspective.

### 4.19.1 Technology and enablement

The ArchiMate support is delivered as built-in MDG Technologies, one per language generation, and surfaced through a Perspective that filters the user interface.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-585 | The system shall provide a built-in ArchiMate 3 MDG Technology implementing ArchiMate 3.2 elements, relationships, relationship connectors and example viewpoints, enabled by default in the Ultimate edition baseline. | On a fresh install, open the MDG Technologies list; "ArchiMate 3" (or equivalent) is present and enabled; its Toolbox pages and diagram types are available. | P2 |
| FR-LANG-586 | The system shall provide a legacy ArchiMate 2 MDG Technology implementing ArchiMate 2.1 so that existing ArchiMate 2 models open and remain editable. | Open a repository containing ArchiMate 2 elements; elements render with ArchiMate 2 notation and the 'ArchiMate 2::Technology' and sibling Toolbox pages are available when that technology is enabled. | P2 |
| FR-LANG-587 | The system shall provide a legacy ArchiMate (version 1) MDG Technology whose generic elements (Collaboration, Object, Interface, Function, Interaction, Service, Process, Event, Actor, Role, Component, Software, Node, Junction) carry the Tagged Values 'collaborationtype', 'objecttype', 'interfacetype', 'functiontype', 'interactiontype', 'servicetype' and 'iconstyle' as used by the migration to ArchiMate 2. | Load a model containing ArchiMate 1 elements; each generic element shows its type-selecting Tagged Value in the Properties window. | P2 |
| FR-LANG-588 | The system shall provide an "ArchiMate" Perspective in the "Enterprise Architecture" Perspective group that restricts available diagram types, Toolbox pages and language features to ArchiMate 3. | Select Enterprise Architecture > ArchiMate as Perspective; the New Diagram dialog lists only ArchiMate 3 diagram types and the Toolbox shows only ArchiMate pages plus common pages. | P2 |
| FR-LANG-589 | The system shall open the Model Builder with the ArchiMate pattern groups when the ArchiMate Perspective is selected. | Switch to the ArchiMate Perspective; the Model Builder opens showing the Basic, Motivation, Strategy and Implementation and Migration Viewpoints groups. | P2 |
| FR-LANG-590 | The system shall make ArchiMate 1 and ArchiMate 2 diagram types and Toolbox pages available when the "All Enterprise Architecture" Perspective (or a custom Perspective that includes those technologies) is active. | Select All Enterprise Architecture; the New Diagram dialog offers ArchiMate 2 and ArchiMate diagram types in addition to ArchiMate 3. | P2 |
| FR-LANG-591 | The system shall name ArchiMate 3 element and connector stereotypes using the fully qualified pattern `ArchiMate3::ArchiMate_<ConceptName>` (for example `ArchiMate3::ArchiMate_Access`, `ArchiMate3::ArchiMate_Composition`, `ArchiMate3::ArchiMate_Assessment`, `ArchiMate3::ArchiMate_Constraint`). | Create an Access relationship and an Assessment element; their fully qualified stereotypes read `ArchiMate3::ArchiMate_Access` and `ArchiMate3::ArchiMate_Assessment`. | P2 |
| FR-LANG-592 | The system shall form the stereotype name of multi-word ArchiMate 3 concepts by removing spaces from the concept name (for example `ArchiMate3::ArchiMate_BusinessActor`, `ArchiMate3::ArchiMate_ApplicationComponent`). [unverified] | Create a Business Actor; its fully qualified stereotype is `ArchiMate3::ArchiMate_BusinessActor`. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.19.2 Diagram types

ArchiMate 3 diagrams are grouped per layer; example viewpoints are offered as views applied to these layer diagram types (for example "ArchiMate 3 Business Layer Application Usage"). The stereotypes that identify the extensible diagram types are given by the guide.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-593 | The system shall provide the ArchiMate 3 diagram types identified by the metatypes `ArchiMate3::Business`, `ArchiMate3::Application`, `ArchiMate3::Technology`, `ArchiMate3::Motivation` and `ArchiMate3::Implementation`. | Open the New Diagram dialog under the ArchiMate Perspective; Business, Application, Technology, Motivation and Implementation and Migration diagram types are listed; each created diagram reports the matching metatype through the automation interface. | P2 |
| FR-LANG-594 | The system shall provide ArchiMate 3 Strategy and Physical diagram types (or equivalent layer entries) in the New Diagram dialog. [unverified] | Open the New Diagram dialog; Strategy and Physical entries exist and each opens a diagram with the matching Toolbox page. | P2 |
| FR-LANG-595 | The system shall allow each ArchiMate 3 layer diagram type to be expanded in the New Diagram dialog to select a viewpoint, creating a diagram with that viewpoint applied. | In New Diagram, expand the Business diagram type, select Application Usage; the created diagram shows "Application Usage" as its applied view. | P2 |
| FR-LANG-596 | The system shall show, for a diagram with an ArchiMate viewpoint applied, only Toolbox pages that hold the elements and relationships permitted by that viewpoint, one page per contributing layer. | Create an Application Usage viewpoint diagram; the Toolbox shows one page with a subset of Application Layer items and one page with a subset of Business Layer items, and no other ArchiMate items. | P2 |
| FR-LANG-597 | The system shall allow the viewpoint of an existing ArchiMate diagram to be changed through the 'Applied Metamodel' drop-down of the docked Properties window and the 'View' drop-down of the diagram Properties dialog. | Open an ArchiMate Business diagram, set 'Applied Metamodel' to Product; the Toolbox reduces to Product viewpoint items. | P2 |
| FR-LANG-598 | The system shall provide ArchiMate 2 diagram types for Business, Application, Technology, Motivation and Implementation and Migration content. [unverified] | Under All Enterprise Architecture, the New Diagram dialog lists ArchiMate 2 diagram types for those five areas. | P2 |
| FR-LANG-599 | The system shall create ArchiMate 3 diagrams through the 'Design > Diagram > Add Diagram' command, the Browser Package context menu 'New Diagram' and the Ctrl+Insert shortcut. | Select a Package and press Ctrl+Insert; the New Diagram dialog opens listing ArchiMate types. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.19.3 Toolbox pages - elements

Element Toolbox pages correspond to the layers and aspects of the ArchiMate framework, and within a page items are grouped by aspect (Active Structure, Behavior, Passive Structure, Motivation). Element names below are exact.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-600 | The system shall provide an ArchiMate 3 Motivation Toolbox page with the elements Stakeholder, Driver, Assessment, Goal, Outcome, Principle, Requirement, Constraint, Meaning and Value. | Open a Motivation diagram; each of the ten elements can be dragged from the page and creates an element with the matching ArchiMate stereotype. | P2 |
| FR-LANG-601 | The system shall provide an ArchiMate 3 Strategy Toolbox page with the elements Capability, Value Stream, Course of Action and Resource. | Open a Strategy-capable diagram; the four elements are present and create correctly stereotyped elements. | P2 |
| FR-LANG-602 | The system shall provide an ArchiMate 3 Business Toolbox page with the elements Business Actor, Business Role, Business Collaboration, Business Interface, Business Process, Business Function, Business Interaction, Business Event, Business Service, Business Object, Contract, Representation and Product. | Open a Business diagram; all thirteen elements are present grouped under Active Structure, Behavior and Passive Structure (Product as composite). | P2 |
| FR-LANG-603 | The system shall provide an ArchiMate 3 Application Toolbox page with the elements Application Component, Application Collaboration, Application Interface, Application Function, Application Interaction, Application Process, Application Event, Application Service and Data Object. | Open an Application diagram; all nine elements are present. | P2 |
| FR-LANG-604 | The system shall provide an ArchiMate 3 Technology Toolbox page with the elements Node, Device, System Software, Technology Collaboration, Technology Interface, Path, Communication Network, Technology Function, Technology Process, Technology Interaction, Technology Event, Technology Service and Artifact. | Open a Technology diagram; all thirteen elements are present. | P2 |
| FR-LANG-605 | The system shall additionally offer Path, Communication Network and Distribution Network as connector items on the ArchiMate 3 Technology/Physical Toolbox pages, alongside the element forms. | Open a Technology diagram; Path and Communication Network appear as connector tools that can be drawn between two Nodes. | P2 |
| FR-LANG-606 | The system shall provide Technology object items (the abstract technology object of the ArchiMate 3.x metamodel) on the ArchiMate 3 Technology Toolbox page. [unverified] | Open a Technology diagram; a Technology Object item exists and creates an element that the Model Exchange File export skips. | P2 |
| FR-LANG-607 | The system shall provide an ArchiMate 3 Physical Toolbox page with the elements Equipment, Facility, Distribution Network and Material. | Open a Physical-capable diagram; the four elements are present. | P2 |
| FR-LANG-608 | The system shall provide an ArchiMate 3 Implementation and Migration Toolbox page with the elements Work Package, Deliverable, Implementation Event, Plateau and Gap. | Open an Implementation and Migration diagram; the five elements are present. | P2 |
| FR-LANG-609 | The system shall provide the ArchiMate 3 composite elements Grouping and Location on the ArchiMate Toolbox (an "Other" or composite group available on every ArchiMate 3 diagram). | On any ArchiMate 3 layer diagram, Grouping and Location can be created from the Toolbox. | P2 |
| FR-LANG-610 | The system shall provide the ArchiMate 2.1 element set on the ArchiMate 2 Toolbox pages: Business Actor, Business Role, Business Collaboration, Business Interface, Location, Business Object, Business Process, Business Function, Business Interaction, Business Event, Business Service, Representation, Meaning, Value, Product, Contract; Application Component, Application Collaboration, Application Interface, Data Object, Application Function, Application Interaction, Application Service; Node, Device, Network, Communication Path, Infrastructure Interface, System Software, Infrastructure Function, Infrastructure Service, Artifact; Stakeholder, Driver, Assessment, Goal, Requirement, Constraint, Principle; Work Package, Deliverable, Plateau, Gap. [unverified] | Under All Enterprise Architecture, open each ArchiMate 2 diagram type; the listed items are present on the corresponding pages. | P2 |
| FR-LANG-611 | The system shall implement Network and Communication Path as connector items on the 'ArchiMate 2::Technology' Toolbox page. | Open an ArchiMate 2 Technology diagram; Network and Communication Path are drawn as connectors between Nodes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://pubs.opengroup.org/architecture/archimate32-doc/, https://pubs.opengroup.org/architecture/archimate2-doc/

### 4.19.4 Toolbox pages - relationships and junctions

Relationships appear on each Toolbox page below the elements. ArchiMate relationships are classified as structural, dependency, dynamic and other; junctions join relationships of one type.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-612 | The system shall provide the ArchiMate 3 structural relationships Composition, Aggregation, Assignment and Realization as Toolbox connector items. | Open any ArchiMate 3 diagram; the four relationships are present in the relationship group and draw with ArchiMate notation. | P2 |
| FR-LANG-613 | The system shall provide the ArchiMate 3 dependency relationships Serving, Access, Influence and Association as Toolbox connector items. | Open any ArchiMate 3 diagram; the four relationships are present. | P2 |
| FR-LANG-614 | The system shall provide the ArchiMate 3 dynamic relationships Triggering and Flow as Toolbox connector items. | Open any ArchiMate 3 diagram; Triggering and Flow are present. | P2 |
| FR-LANG-615 | The system shall provide the ArchiMate 3 Specialization relationship as a Toolbox connector item. | Open any ArchiMate 3 diagram; Specialization is present and draws a hollow-triangle arrowhead at the general end. | P2 |
| FR-LANG-616 | The system shall provide the relationship connectors Junction (AND) and Junction (OR) as Toolbox items. | Drop each junction; an AND junction renders filled and an OR junction renders hollow. | P2 |
| FR-LANG-617 | The system shall let the Access relationship carry the access type values defined by ArchiMate 3.2 (access, read, write, readwrite) and render the arrowhead accordingly. [unverified] | Set an Access relationship to 'read'; the arrowhead points from the passive element to the behavior element. | P2 |
| FR-LANG-618 | The system shall let the Influence relationship carry a sign or strength label (for example "+" or "-") displayed on the connector. | Draw two Influence relationships labelled "+" and "-" between Outcomes; both labels show on the diagram. | P2 |
| FR-LANG-619 | The system shall let the Association relationship be set as directed or undirected. [unverified] | Toggle the direction of an Association; a directed association shows a half arrowhead. | P2 |
| FR-LANG-620 | The system shall provide the ArchiMate 2.1 relationships Association, Access, Used By, Realization, Assignment, Aggregation, Composition, Flow, Triggering, Specialization and Influence, and the Junction connector, on the ArchiMate 2 Toolbox pages. [unverified] | Open an ArchiMate 2 diagram; all listed relationships exist. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://pubs.opengroup.org/architecture/archimate32-doc/

### 4.19.5 Relationship validity, Quick Linker and junction rules

EA ships a metamodel that encodes the relationship table of the ArchiMate specification (Appendix B) and uses it to restrict which relationships can be created between two concepts. The same relationship-table format is available to profile authors.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-621 | The system shall restrict the relationships offered by the Quick Linker between an ArchiMate source and target to those permitted for that ordered pair by the ArchiMate relationship table of the supported version. | Drag the Quick Linker from a Business Actor to a Business Function; the menu offers Assignment (and other permitted relationships) but not Triggering or Access. | P2 |
| FR-LANG-622 | The system shall evaluate the Quick Linker restriction in the direction of the drag, so reversing source and target can change the offered set. | Drag from a Business Function to a Business Actor; Assignment is not offered. | P2 |
| FR-LANG-623 | The system shall start a Quick Linker drag from a small vertical arrow at the top-right of an element and from the center of a relationship, so relationships can target other relationships where the specification allows. | Drag the Quick Linker from the midpoint of a Flow between two Application Components onto a Data Object; Association is offered and created with one end on the Flow. | P2 |
| FR-LANG-624 | The system shall allow one end of Aggregation, Composition and Association relationships to attach to another relationship, as permitted by ArchiMate 3.2 (for example associating a Data Object with a Flow). | Draw an Association from a Data Object to a Flow line; the connector attaches to the Flow and is saved. | P2 |
| FR-LANG-625 | The system shall hide the 'Filter to Toolbox' Quick Linker option on diagrams with an applied ArchiMate viewpoint and keep their element and connector set fixed. | On an Application Usage viewpoint diagram, open the Quick Linker; no 'Filter to Toolbox' option appears and only viewpoint items are offered. | P2 |
| FR-LANG-626 | The system shall allow a chain of relationships through Junctions only when a direct relationship of that same type is permitted between the concepts at the ends of the chain. | Connect a Business Process via an AND Junction to two Data Objects using Triggering; the system refuses or flags the Triggering segments because Triggering is not permitted from a Business Process to a Data Object. | P2 |
| FR-LANG-627 | The system shall require all relationships attached to one Junction to be of the same relationship type. | Attach a Triggering and a Flow to the same Junction; the second relationship type is refused or flagged. | P2 |
| FR-LANG-628 | The system shall store the ArchiMate relationship rules in a replaceable metamodel so that a newer specification table can be loaded without changing other behaviour. | Replace the relationship table resource with a modified copy that forbids one pair; after reload the Quick Linker no longer offers it. | P2 |
| FR-LANG-629 | The system shall support profile relationship tables imported from a CSV file into a Document Artifact, where row 1 maps single-letter connector aliases to fully qualified stereotypes, row 2 maps element aliases to fully qualified stereotypes, row 3 lists source elements as column headers, column 1 from row 4 lists target elements, and each cell holds the letters of permitted connectors. | Import a CSV with `a=ArchiMate3::ArchiMate_Access;c=ArchiMate3::ArchiMate_Composition;` in row 1 and a cell "c" for Assessment-to-Constraint; the Quick Linker then offers Composition between those types. | P2 |
| FR-LANG-630 | The system shall include in the permitted set the relationships derivable under the ArchiMate 3.2 derivation rules as listed in the specification's relationship tables, and shall not create derived relationships automatically. [unverified] | Check a pair reachable only by a valid derivation (for example Application Component serving a Business Actor via an Application Service); Serving is offered; no extra connector appears unasked. | P2 |
| FR-LANG-631 | The system shall allow relationships between two sets of ArchiMate elements to be created in the Relationship Matrix by right-clicking an empty cell and choosing 'Create new relationship'. | Open a Matrix with Application Components on one axis and Business Processes on the other, set type Serving, create a relationship from an empty cell; an arrow appears and the connector exists in the model. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://pubs.opengroup.org/architecture/archimate32-doc/

### 4.19.6 Viewpoints and Model Builder patterns

Every example viewpoint of the ArchiMate 3.2 specification is available both as a Model Builder pattern (creating elements, connectors, a diagram and documentation) and as a diagram view selectable when creating a diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-632 | The system shall provide Basic Viewpoints as Model Builder patterns and diagram views: Organization, Application Structure, Information Structure, Technology, Layered, Physical, Product, Application Usage, Technology Usage, Business Process Cooperation, Application Cooperation, Service Realization, Implementation and Deployment. | Open the Model Builder ArchiMate group "Basic Viewpoints"; all thirteen patterns are listed and each creates a populated diagram. | P2 |
| FR-LANG-633 | The system shall provide Motivation Viewpoints as patterns and views: Stakeholder, Goal Realization, Requirements Realization, Motivation. | Open "Motivation Viewpoints"; the four patterns are listed; Stakeholder creates Stakeholders, Drivers, Assessments and Goals. | P2 |
| FR-LANG-634 | The system shall provide Strategy Viewpoints as patterns and views: Strategy, Capability Map, Value Stream, Outcome Realization, Resource Map. | Open "Strategy Viewpoints"; five patterns are listed; Capability Map creates nested Capabilities whose Browser hierarchy mirrors the nesting. | P2 |
| FR-LANG-635 | The system shall provide Implementation and Migration Viewpoints as patterns and views: Project, Migration, Implementation and Migration. | Open "Implementation and Migration Viewpoints"; three patterns are listed; Migration creates Plateaus and a Gap. | P2 |
| FR-LANG-636 | The system shall show, for each ArchiMate pattern in the Model Builder, documentation including a description, an example diagram image, the resulting Browser structure and related Help topics before creation. | Select the Capability Map pattern; the documentation pane shows description, diagram preview and Browser preview. | P2 |
| FR-LANG-637 | The system shall inject the selected ArchiMate pattern into the currently selected Package at any location in the repository. | Select a nested Package, create the Layered pattern; the new content appears under that Package. | P2 |
| FR-LANG-638 | The system shall create the Layered viewpoint pattern using Grouping elements to partition dedicated layers and service layers. | Create the Layered pattern; the diagram contains Grouping elements each holding elements of one layer. | P2 |
| FR-LANG-639 | The system shall open the Model Builder for ArchiMate from the Browser window toolbar icon, the 'Design > Package > Model Builder' ribbon command and Ctrl+Shift+M. | Press Ctrl+Shift+M with a Package selected; the Model Builder opens. | P2 |
| FR-LANG-640 | The system shall provide a Diagram Builder tab listing the ArchiMate viewpoints grouped by Basic, Motivation, Strategy and Implementation and Migration, creating an empty diagram with the viewpoint applied. | In the Diagram Builder select Motivation Viewpoints > Stakeholder; an empty diagram is created with the Stakeholder viewpoint Toolbox. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://pubs.opengroup.org/architecture/archimate32-doc/

### 4.19.7 Custom viewpoints and language customization

Custom ArchiMate viewpoints and specialized elements are defined with the standard profile and metamodel mechanism; these requirements state only the ArchiMate-specific hooks.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-641 | The system shall allow a custom viewpoint to be defined in a Profile Package by a View Specification element with an Extension connector to an abstract Stereotype named after an ArchiMate diagram type (`ArchiMate3::Business`, `ArchiMate3::Application`, `ArchiMate3::Technology`, `ArchiMate3::Motivation` or `ArchiMate3::Implementation`). | Build such a profile extending `ArchiMate3::Business`, import it; the viewpoint appears under the Business type in New Diagram. | P2 |
| FR-LANG-642 | The system shall determine the elements and relationships of a custom viewpoint from Exposes relationships from the View Specification to Metaclass elements referencing ArchiMate3 stereotypes or types from any other technology. | Expose only Business Actor and Assignment; a diagram using the viewpoint shows a Toolbox with just those two items. | P2 |
| FR-LANG-643 | The system shall allow a profile to specialize an ArchiMate element or relationship (for example an Application Component with added properties, or a Flow specialized as "Money Flow" with "Amount" and "Currency") such that the specialization keeps the ArchiMate base type's relationship rules. | Create a profile stereotype specializing `ArchiMate3::ArchiMate_Flow`; Quick Linker offers it wherever Flow is allowed. | P2 |
| FR-LANG-644 | The system shall import a viewpoint profile into the current model through 'Specialize > Technologies > Publish Technology > Import Package as UML Profile', wrapping it automatically in an MDG Technology. | Run the command on a viewpoint profile Package; the viewpoint becomes selectable without restarting. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf

### 4.19.8 Special behaviour

ArchiMate models use EA's general element-reuse model; these items are ArchiMate-relevant behaviours called out by the guide.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-645 | The system shall allow an ArchiMate element to be nested inside another element on a diagram only when a qualifying relationship (such as Composition, Aggregation, Assignment or Realization) exists or is created between them, and shall hide that relationship line on the diagram while it remains in the model. | Create a Composition between two Technology Functions, drag the part inside the whole; the line disappears; the Traceability window and Relationships window still list the Composition. | P2 |
| FR-LANG-646 | The system shall list every diagram that contains an ArchiMate element through a 'Find in all Diagrams' command, giving diagram type and name with navigation. | Place one Capability on three diagrams and run the command; three rows appear and double-click opens each diagram. | P2 |
| FR-LANG-647 | The system shall allow ArchiMate elements to be connected to elements of other languages (for example a UML Realization from a UML Component to an ArchiMate Application Component) without violating ArchiMate rules. | Draw a UML Realization from a UML Component to an Application Component; it is saved without warning. | P2 |
| FR-LANG-648 | The system shall allow a Location and a Grouping to aggregate or compose other composite elements, forming hierarchies. | Nest Location "Cold Store" inside Location "Warehouse" with Aggregation; both levels persist. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf

### 4.19.9 Notation and EA-specific rendering

Shapes follow the ArchiMate 3.2 specification notation; EA adds a per-element toggle between the rectangle form with a corner icon and the full icon form.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-649 | The system shall render ArchiMate elements and relationships in the notation of the ArchiMate specification version of their technology (3.2, 2.1 or 1.x). | Compare a diagram of each element with the specification figures; shapes, line styles and arrowheads match. | P2 |
| FR-LANG-650 | The system shall render, in rectangular notation, an ArchiMate element as a rectangle with the element's ArchiMate icon in the top-right corner where the language defines an icon. | Toggle a Business Actor to rectangle notation; it shows a rectangle with a small actor icon top-right. | P2 |
| FR-LANG-651 | The system shall render, in icon notation, the element as its full icon shape with the name inside where space allows and below the shape otherwise, and shall not offer icon notation for elements without an icon form. | Show an Application Service in icon notation; it renders as a rounded service shape with the name inside. | P2 |
| FR-LANG-652 | The system shall toggle rectangle notation per diagram object through a rectangle icon shown beside the selected element and through the context menu 'Appearance > Use Rectangle Notation', with reciprocal options such as 'Use Circle Notation' and 'Use Actor Notation'. | Click the rectangle icon on a selected Stakeholder; it switches; choose 'Use Actor Notation'; it switches back. | P2 |
| FR-LANG-653 | The system shall apply style changes to an ArchiMate element either to the current diagram object only or as the element default for all diagrams, at the user's choice. | Set fill colour as default appearance; the element changes colour on all diagrams; set it on the diagram object only; other diagrams are unchanged. | P2 |
| FR-LANG-654 | The system shall render AND junctions as small filled circles and OR junctions as small hollow circles. | Place both junctions; visual check against the specification. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://pubs.opengroup.org/architecture/archimate32-doc/

### 4.19.10 Model Exchange File Format import and export

EA exchanges ArchiMate content through The Open Group ArchiMate Model Exchange File Format (XML). Only the language-level hooks are specified here; the interchange engine itself belongs to the interchange chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-655 | The system shall provide a 'Generate Model Exchange File' command under 'Specialize > Technologies > ArchiMate' and the Package context menu 'Specialize > ArchiMate'. | Right-click an ArchiMate Package; the command is present and opens the export dialog. | P3 |
| FR-LANG-656 | The system shall offer in the export dialog the fields Package, Filename, Version (exchange file version, ArchiMate 2 or ArchiMate 3.x), Language (two-letter IANA language subtag) and the checkboxes 'Element Relationships', 'Tagged Values', 'Element Organization' and 'Diagrams', with Generate, View File and Close buttons. | Open the dialog; all fields, checkboxes and buttons are present; Generate writes a file that validates against The Open Group schema. | P3 |
| FR-LANG-657 | The system shall skip during export all elements, connectors and diagrams not belonging to the selected ArchiMate version, and shall skip concepts without a mapping in the schema (ArchiMate 2 Network and Communication Path connectors; ArchiMate 3 Technology object elements and the Path, Communication Network and Distribution Network connector forms). | Export a Package containing a UML Class and a Path connector; neither appears in the file. | P3 |
| FR-LANG-658 | The system shall report export and import progress on an 'ArchiMate' tab of the System Output window, where double-clicking an item locates it in the Browser, and show a completion message. | Run export; entries appear on the ArchiMate tab; double-click one; it is selected in the Browser. | P3 |
| FR-LANG-659 | The system shall provide an 'Import Model Exchange File' command with Package, Filename and Connector Style (Orthogonal - Rounded, Orthogonal - Square, Custom) fields and View File, Import and Close buttons. | Import a valid exchange file with Orthogonal - Square; elements, relationships and views are created with square-cornered connectors. | P3 |
| FR-LANG-660 | The system shall import an exchange file into a new child Package of the selected Package, and on re-import into that child offer to overwrite it (deleting its content first) or import as new. | Import a file twice selecting the created child the second time; the overwrite/new choice is shown and overwrite replaces content. | P3 |
| FR-LANG-661 | The system shall ignore content not defined by The Open Group exchange schema during import. | Import a file containing a foreign-namespace element; import completes and the foreign item is absent. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://www.opengroup.org/xsd/archimate/

### 4.19.11 Version migration

Models are upgraded between ArchiMate generations by an automation function and a built-in script; scripting itself is owned by the automation chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-662 | The system shall expose an automation Project interface function `Migrate(guid, fromTechnology, toTechnology)` that updates stereotypes and Tagged Values of all elements, attributes, connectors and diagrams under a Package or element (for example `Migrate(guid, "ArchiMate", "ArchiMate 2")`). | Call Migrate on a Package of ArchiMate 1 content; afterwards the elements carry ArchiMate 2 stereotypes. | P4 |
| FR-LANG-663 | The system shall provide a built-in script 'Migrate ArchiMate 2 to ArchiMate 3' in the ArchiMate 3 script folder of the Scripting window, logging to the System Output window. | Open Scripting, right-click the script, Run Script on a selected ArchiMate 2 Package; content becomes ArchiMate 3. | P4 |
| FR-LANG-664 | The system shall require both the source and target ArchiMate technologies to be enabled during migration and shall migrate ArchiMate 1 to ArchiMate 3 only through two steps (ArchiMate 1 to 2, then 2 to 3). | Disable ArchiMate 2 and run migration; it reports the missing technology. | P4 |
| FR-LANG-665 | The system shall, when migrating ArchiMate 1 to ArchiMate 2, convert: all diagrams to Business Layer diagrams; Collaboration, Object, Interface, Function, Interaction and Service to their layer-specific types according to 'collaborationtype', 'objecttype', 'interfacetype', 'functiontype', 'interactiontype' and 'servicetype'; Process, Event, Actor and Role to their Business forms; Component to Application Component; Software to System Software; Specialisation and Realisation connectors to Specialization and Realization; Network Connector to Network; and shall replace 'iconstyle' with the 'Use Rectangle Notation' setting. | Migrate a sample containing each kind; each resulting element and connector type matches the mapping. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf

## 4.20 TOGAF

The Open Group Architecture Framework (TOGAF) is supported by the MDG Technology for TOGAF (licence text names version 3.0), aligned with TOGAF 9.x content including the Architecture Development Method (ADM), the Architecture Content Model, the Enterprise Continuum, OMG's Business Motivation Model and FEAF reference models. It is integrated in the Unified and Ultimate editions and appears as the "TOGAF" Perspective in the "Enterprise Architecture" group.

### 4.20.1 Technology, Perspective and model patterns

TOGAF content is created through Model Builder patterns and Diagram Builder categories in the TOGAF Perspective.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-666 | The system shall provide a built-in TOGAF MDG Technology and a "TOGAF" Perspective in the Enterprise Architecture group. | Select Enterprise Architecture > TOGAF; TOGAF diagram types and Toolbox pages become available. | P2 |
| FR-LANG-667 | The system shall provide TOGAF Model Builder patterns: Starter Model (ADM plus Enterprise Continuum), Architecture Development Method (ADM), Enterprise Continuum, Technical Reference Model and Catalogs. | Open the Model Builder in the TOGAF Perspective; the five patterns are listed and each creates content. | P2 |
| FR-LANG-668 | The system shall provide FEAF Model Builder patterns that create out-of-the-box FEAF Performance Reference Model and FEAF Technical Reference Model content. | Create the FEAF PRM pattern; a PRM Package with Measurement Areas and Categories is created. | P2 |
| FR-LANG-669 | The system shall create, from the Starter Model pattern, the ADM phase Packages and Enterprise Continuum asset Packages and open the TOGAF-ADM interface diagram. | Create the Starter Model in an empty project; the Browser shows ADM phase Packages and Continuum Packages and the interface diagram opens. | P2 |
| FR-LANG-670 | The system shall offer in the Diagram Builder the TOGAF categories "FEAF Diagrams", "TOGAF_BusinessArchitecture", "TOGAF_DataArchitecture" and "TOGAF Diagrams". | Open the Diagram Builder in the TOGAF Perspective; the four categories are listed. | P2 |
| FR-LANG-671 | The system shall make the Gap Analysis Matrix unavailable in the Professional edition profile while keeping it in Corporate and above. | Run under a Professional licence configuration; 'Design > Package > Gap Analysis' is disabled; under Ultimate it is enabled. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.20.2 Diagram types, interface diagram and model structure

TOGAF diagrams extend EA's UML-based diagram set. The model is driven by a clickable interface diagram showing the ADM cycle.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-672 | The system shall provide the TOGAF diagram types TOGAF Interface, Conceptual Framework, Architecture Content, Architecture Development Method, Service Model, Enterprise Continuum and Standards Information Base. | New Diagram lists the seven types under TOGAF. | P2 |
| FR-LANG-673 | The system shall provide the TOGAF_BusinessArchitecture diagram types Benefits, Business Motivation Model, Organization Structure, Business Logistics and Business Process. | New Diagram lists the five types. | P2 |
| FR-LANG-674 | The system shall provide the TOGAF_DataArchitecture diagram type Data Map. | New Diagram lists Data Map. | P2 |
| FR-LANG-675 | The system shall provide the FEAF diagram types (FEAF) Business Reference Model, (FEAF) Service Component Reference Model, (FEAF) Technical Reference Model and (FEAF) Performance Reference Model. | New Diagram lists the four FEAF types. | P2 |
| FR-LANG-676 | The system shall open the Toolbox pages associated with a TOGAF diagram type automatically when such a diagram opens, plus the 'Common Elements' and 'Common Relationships' pages. | Open a Data Map diagram; the Data Map page and the common pages are shown. | P2 |
| FR-LANG-677 | The system shall implement the TOGAF Interface diagram as a UML Package diagram using custom images of the ADM cycle, where double-clicking a phase cell opens the Package and diagram for that ADM phase. | Double-click the Phase B cell; the Business Architecture phase diagram opens. | P2 |
| FR-LANG-678 | The system shall model each ADM phase as a top-level Package of the TOGAF framework model. | After creating the Starter Model, top-level Packages exist for Preliminary, A to H and Requirements Management. | P2 |
| FR-LANG-679 | The system shall make TOGAF Toolbox pages findable by entering "TOGAF" in the 'Find Toolbox Item' dialog (Ctrl+Shift+3). | Press Ctrl+Shift+3 and type TOGAF; TOGAF pages are listed. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

### 4.20.3 Architecture Development Method Toolbox

The ADM page holds the primitives used across ADM phases. Each element is created with the listed TOGAF Tagged Values.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-680 | The system shall provide on the Architecture Development Method Toolbox page the items Architecture Vision, Architecture Board, Baseline Architecture, Target Architecture, Framework Definition, Request for Architecture Work, Statement of Architecture Work, Product, Work Package, Project, Business Driver, Business Scenario, Business Entity, Goal, Objective, Strategy, IT Governance Strategy, Principle, Guideline, Asset, Document Asset, Equipment Asset, Architecture, Solution, Architecture Building Block and Solutions Building Block. | Open an Architecture Development Method diagram; all 26 items are on the page. | P2 |
| FR-LANG-681 | The system shall create ADM elements with these Tagged Values: Architecture Vision (ID, Scope, Version); Architecture Board (ID, Authority Limits, Responsibilities); Baseline Architecture and Target Architecture (ID, Type, Version); Framework Definition (ID, Version); Request for Architecture Work (ID, Architecturing Organization, Sponsoring Organization); Statement of Architecture Work (ID, Version); Product (ID); Work Package (CapabilityDelivered, WorkPackageCategory, ID, Source, Owner); Project (ID, FutureDirections, Introduction, ProjectDevelopment, Process Overview, References, Target Architecture(s) Mapping); Business Driver (ID, Version); Business Scenario (ID); Business Entity (ID, Description). | Drop each element; the Properties window TOGAF section lists exactly those tags. | P2 |
| FR-LANG-682 | The system shall create Goal with Tagged Values Assumption, Critical Success Factor, Goal Type, ID, Key Performance Indicator, Measure, Unit Responsible, Opportunity, Strength, Threat, Weakness; Objective with ID; Strategy with Action Plan, Estimated Budget, Estimated Time Period, ID, Measure, Target Value; IT Governance Strategy with ID, Version. | Drop each; tag lists match. | P2 |
| FR-LANG-683 | The system shall create Principle with ID, Implications, Rationale, Statement, Type, Version; Guideline with ID; Asset, Document Asset and Equipment Asset with ID, AssetValue, Description; Architecture with ID, Category, Source, Owner, Subject Matter, View Point, Level Of Detail, Level Of Abstraction, Accuracy, Version, Maturity; Solution with ID, Category, Source, Owner, Subject Matter, Time, Volatility, Version, Maturity; Architecture Building Block with ID, Description, Owning Organization, Rationale, ServicePortfolio; Solutions Building Block with ID, Description, Supplier Organization. | Drop each; tag lists match. | P2 |
| FR-LANG-684 | The system shall implement Request for Architecture Work and Statement of Architecture Work as Document Artifacts whose Linked Document can be initialized from the templates 'TOGAF - Request for Architecture Work' and 'TOGAF - Statement of Architecture Work'. | Double-click a new Request for Architecture Work; the Linked Document editor opens and 'Copy Template' lists the matching template. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

### 4.20.4 Architecture Content Model Toolbox pages

The Architecture Content Model (ACM) pages implement the TOGAF content metamodel core and its extensions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-685 | The system shall provide an ACM Core page with Actor, Assumption, Business Constraint, Business Function, Business Requirement, Business Service, Capability, Data Entity, Gap, Organization Unit, Principle, Process, Platform Service, Role, Work Package, Application Component, Logical Application Component, Technology Component and Physical Technology Component. | Open an Architecture Content diagram; the 19 items are on the ACM Core page. | P2 |
| FR-LANG-686 | The system shall create ACM Core elements with Tagged Values: Actor (ID, Category, Source, Owner, #FTEs, ActorGoal, ActorTasks); Assumption (ID, Rationale, Statement, Type); Business Constraint, Business Function and Business Requirement (ID); Business Service (ID, Category, Source, Owner, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate); Capability (ID, Category, Source, Owner, Increments, BusinessValue); Data Entity (ID, Category, Source, Owner, PrivacyClassification, RetentionClassification); Gap (ID, Category, Source, Owner). | Drop each; tags match. | P2 |
| FR-LANG-687 | The system shall create Organization Unit (ID, PersonIncharge); Principle (ID, Type, Statement, Rationale, Implications); Process (ID, Category, Source, Owner, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate, ProcessCriticality, ProcessVolumetrics, ProcessType); Platform Service (ID, Category, Source, Owner, StandardClass); Role (ID, Category, Source, Owner, Responsibilities); Work Package (ID, Category, Source, Owner, CapabilityDelivered); Application Component, Logical Application Component and Technology Component (ID, Category, Source, Owner, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate); Physical Technology Component (the same plus ModuleName, ProductName, Vendor, Version). | Drop each; tags match. | P2 |
| FR-LANG-688 | The system shall provide a Data Modeling Extension page with Logical Data Component and Physical Data Component, each with ID, Category, Source, Owner, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate. | Open the page; both items exist with those tags. | P2 |
| FR-LANG-689 | The system shall provide a Governance Extension page with Measure (ID, Category, Source, Owner), Contract, OLA, SLA and Service Quality (ID, Category, Source, Owner). | Open the page; five items exist. | P2 |
| FR-LANG-690 | The system shall create Contract, OLA and SLA with Tagged Values ID, Source, Owner, AvailabilityCharacteristics, BehaviorCharacteristics, CapacityCharacteristics, ConsumingService, ContractControlRequirements, CredibilityCharacteristics, ExtensibilityCharacteristics, Growth, GrowthPeriod, IntegrityCharacteristics, InternationalizationCharacteristics, LocalizationCharacteristics, LocatabilityCharacteristics, ManageabilityCharacteristics, PeakProfileLongTerm, PeakProfileShortTerm, PerformanceCharacteristics, PortabilityCharacteristics, PrivacyCharacteristics, ProvidingService, QualityOfInformationRequired, RecoverabilityCharacteristics, ReliabilityCharacteristics, ResponseRequirements, ResultControlRequirements, ScalabilityCharacteristics, SecurityCharacteristics, ServiceabilityCharacteristics, ServiceQualityCharacteristics, ServiceTimes, Throughput, ThroughputPeriod. | Drop an SLA; all 35 tags are listed. | P2 |
| FR-LANG-691 | The system shall provide an Infrastructure Consolidation Extension page with Location (ID, Category, Source, Owner), Logical Technology Component (ID, Category, Source, Owner, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate) and Physical Application Component. | Open the page; three items exist with those tags. | P2 |
| FR-LANG-692 | The system shall create Physical Application Component with Tagged Values ID, Source, Owner, AvailabilityCharacteristics, CapacityCharacteristics, CredibilityCharacteristics, ExtensibilityCharacteristics, Growth, GrowthPeriod, IntegrityCharacteristics, InternationalizationCharacteristics, InteroperabilityCharacteristics, LocalizationCharacteristics, LocatabilityCharacteristics, ManageabilityCharacteristics, PeakProfileLongTerm, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetirementDate, PeakProfileShortTerm, PerformanceCharacteristics, PortabilityCharacteristics, PrivacyCharacteristics, RecoverabilityCharacteristics, ReliabilityCharacteristics, ScalabilityCharacteristics, SecurityCharacteristics, ServiceabilityCharacteristics, ServiceTimes, Throughput, ThroughputPeriod, LifeCycleStatus, InitialLiveDate, DateOfLastRelease, DateOfNextRelease, StandardsClass. | Drop the element; tag list matches. | P2 |
| FR-LANG-693 | The system shall provide a Motivation Extension page with Business Driver (ID, Version), Goal (ID, Category, Source, Owner) and Objective (ID). | Open the page; three items with those tags. | P2 |
| FR-LANG-694 | The system shall provide a Process Modeling Extension page with Control, Event and Product, each with ID, Category, Source, Owner. | Open the page; three items with those tags. | P2 |
| FR-LANG-695 | The system shall provide a Services Extension page with IT Service (ID, Category, Source, Owner, DefinitionText, ContactPoint, Availability, ChargeToUser, DependentSystems, StandardsClass, StandardCreationDate, LastStandardReviewDate, NextStandardReviewDate, RetireDate). | Open the page; IT Service exists with those tags. | P2 |
| FR-LANG-696 | The system shall restrict or guide relationships between ACM elements according to the TOGAF content metamodel relationships. [unverified] | Quick Linker from an Actor to a Role offers the metamodel relationship. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf, https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap34.html

### 4.20.5 Benefits and Business Motivation Model pages

The Benefits page supports opportunity assessment; the BMM pages implement OMG's Business Motivation Model inside TOGAF.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-697 | The system shall provide a Benefits page with Benefit, Feature, KPI, Outcome and Solution (each ID, Owner, Source, Category), Objective (ID), and Potential Impact, Risk and Reward (as on the BMM Impact page). | Open a Benefits diagram; the nine items exist. | P2 |
| FR-LANG-698 | The system shall provide a BMM 'Ends' page with End (ID, Category, Source, Owner), Vision (ID), Desired Result (ID, Category, Source, Owner), Goal (Assumption, Critical Success Factor, Goal Type, ID, Key Performance Indicator, Measure, Unit Responsible, Opportunity, Strength, Threat, Weakness) and Objective (ID). | Open a Business Motivation Model diagram; Ends page has five items with those tags. | P2 |
| FR-LANG-699 | The system shall provide a BMM 'Means' page with Means (ID, Category, Source, Owner), Mission (ID, Category, Source, Owner), Course of Action (ID, Category), Strategy (Action Plan, Estimated Budget, Estimated Time Period, ID, Measure, Target Value), Tactic (ID, Category), Directive (ID, Category), Business Rule (ID, Name, Description, Effective_From, Expiry_From, Status, Version, Enforcement_Level) and Business Policy (ID). | Means page has eight items with those tags. | P2 |
| FR-LANG-700 | The system shall provide a BMM 'Impact' page with Potential Impact (ID, Category, Source, Owner), Risk (ID) and Reward (ID). | Impact page has three items. | P2 |
| FR-LANG-701 | The system shall provide a BMM 'Assessment' page with Assessment (ID, Source, Owner), Strength, Weakness, Opportunity and Threat (each ID). | Assessment page has five items. | P2 |
| FR-LANG-702 | The system shall provide a BMM 'Influencers' page with Influencer, External Influencer and Internal Influencer (ID, Category), Assumption (ID, Rationale, Statement, Type), Competitor, Corporate Value, Customer, Environment, Habit, Infrastructure, Issue, Management Prerogative, Partner (ID each), Principle (ID, Implications, Rationale, Statement, Type, Version), Regulation, Resource, Technology, Stakeholder (ID each), Standard (ID, Statement, Type) and Supplier (ID). | Influencers page has 20 items with those tags. | P2 |
| FR-LANG-703 | The system shall provide a 'BMM Extended' page with Organization Unit (ID, PersonInCharge), Liability (ID), Asset (ID, Description, AssetValue), Offering (ID), Business Process (ID, Description, ProcessType) and Fixed Asset (ID, AssetValue). | BMM Extended page has six items. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf, https://www.omg.org/spec/BMM/

### 4.20.6 Business architecture, framework and data pages

These pages support the remaining TOGAF business, conceptual, continuum, organization, data and service diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-704 | The system shall provide a Business Logistics page with elements Branch Office, Client Place, Head Quarters, Business Location, Office Block, Sales Agent, Supplier and connectors Communicate, Internet, Snail Mail, Phone, In Person, Intranet. | Open a Business Logistics diagram; seven elements and six connectors exist; Internet draws between two Business Locations. | P2 |
| FR-LANG-705 | The system shall provide a Business Process page with Actor, Decision, Business Function, Business Process, Business Entity and the connector Invokes. | Open a TOGAF Business Process diagram; six items exist. | P2 |
| FR-LANG-706 | The system shall provide a Conceptual Framework page (IEEE 1471-2000 based) with Mission, Environment, System, Architecture, Stakeholder, Architectural Description, Rationale, Concern, Viewpoint, View, Library Viewpoint and Model, each carrying Tagged Value ID except View. | Open a Conceptual Framework diagram; twelve items exist. | P2 |
| FR-LANG-707 | The system shall provide an Enterprise Continuum page with Enterprise Continuum, Architecture Continuum and Solutions Continuum (Package items; Enterprise Continuum tagged ID, Architecturing Organization, Sponsoring Organization), Architecture, Solution, Architecture Building Block, Solutions Building Block, and connectors ABB Mapping, SBB Mapping, Guides, Supports and Leverage Direction. | Open an Enterprise Continuum diagram; items exist; Guides draws from an ABB to an SBB. | P2 |
| FR-LANG-708 | The system shall open an Enterprise Continuum diagram when the user double-clicks an Architecture Continuum or Solutions Continuum element in the starter model. | Double-click the Architecture Continuum element; its diagram opens. | P2 |
| FR-LANG-709 | The system shall provide an Organization Structure page with Board of Directors, StakeHolder, External Organization, Organization Unit, Personnel and connectors In Contract, Works For, Supervise, Control. | Open an Organization Structure diagram; nine items exist. | P2 |
| FR-LANG-710 | The system shall provide a Data Map page with Principal Entity, Intersecting Entity and Structure Entity. | Open a Data Map diagram; three items exist. | P2 |
| FR-LANG-711 | The system shall provide a Service Model page with IT Service (ID, DefinitionText, Owner, Availability, Charge_to_User, ContactPoint, Dependent_Systems), IT Service Domain (ID, Description), IT Service Component (ID, Rationale), IT Service Portfolio (a Document Artifact, ID), Capability (ID, Category, Increments, Business Value, Source, Owner), System (ID), Asset, Document Asset and Equipment Asset (ID, AssetValue, Description). | Open a Service Model diagram; nine items with those tags exist. | P2 |
| FR-LANG-712 | The system shall provide a Standards Information Base diagram type with a suitable Toolbox page for recording standards. [unverified] | Create a Standards Information Base diagram; a page for standards opens. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

### 4.20.7 FEAF reference model pages

FEAF pages inside TOGAF capture the four US Federal Enterprise Architecture Framework reference models as layered Packages and elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-713 | The system shall provide a FEAF Business Reference Model page with BRM (Package, tag Version), Business Area (BusinessAreaID, Definition), Business Line (BusinessLineID, Definition, Referencing Business Area) and SubFunction (SubFunctionID, Definition, Referencing BusinessLine, Referencing Business Area). | Open a BRM diagram; four items with those tags. | P2 |
| FR-LANG-714 | The system shall provide a FEAF Performance Reference Model page with PRM (Package, Version), Measurement Area (MeasurementAreaID, Definition), Measurement Category (MeasurementCategoryID, Definition, Referencing Measurement Area), Measurement Grouping (MeasurementGroupingID, Definition, Referencing Measurement Category) and Measurement Indicator (MeasurementIndicatorID, Definition, Referencing Measurement Grouping). | Open a PRM diagram; five items. | P2 |
| FR-LANG-715 | The system shall provide a FEAF Service Component Reference Model page with SRM (Package, Version), Service Domain (ServiceDomainID, Definition), Service Type (ServiceTypeID, Definition, Referencing Service Domain) and Service Component (ServiceComponentID, Definition, Referencing Service Domain, Referencing Service Type). | Open an SRM diagram; four items. | P2 |
| FR-LANG-716 | The system shall provide a FEAF Technical Reference Model page with TRM (Package, Version), Service Area (ServiceAreaID, Definition), Service Category (ServiceCategoryID, Definition, Referencing Service Area), Service Standard (ServiceStandardID, Definition, Referencing Service Category) and Standard Specification (StandardSpecificationID). | Open a TRM diagram; five items. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

### 4.20.8 Gap Analysis Matrix

The Gap Analysis Matrix compares a Baseline Architecture Package with a Target Architecture Package and records Gap elements, as described in the ADM.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-717 | The system shall open a Gap Analysis Matrix from 'Design > Package > Gap Analysis'. | Run the command; the matrix window opens. | P3 |
| FR-LANG-718 | The system shall provide stereotype 'Filter' fields and Package selectors for Target Architecture and Baseline Architecture, and on Refresh list Target elements as columns and Baseline elements as rows. | Select Packages and filter "ABB", Refresh; matching elements fill headers. | P3 |
| FR-LANG-719 | The system shall append a 'Missing / Eliminated' last column and a 'New' last row for recording gaps. | Refresh; the extra column and row are present. | P3 |
| FR-LANG-720 | The system shall let users edit a Gap Analysis Note in any cell by double-click or the 'Edit Gap Note' context option. | Double-click a cell, enter text; the note persists after reopening. | P3 |
| FR-LANG-721 | The system shall open the element Properties dialog on double-click of a row or column header and locate the element in the Browser with 'Find in Project Browser'. | Double-click a header; Properties opens. | P3 |
| FR-LANG-722 | The system shall provide cell context options 'Create Gap Element', 'Link to Existing Gap Element', 'Edit Gap Element', 'Locate in Project Browser', 'Remove Gap Element Link' and 'Delete Gap Element' (irreversible), with the created Gap's name and category shown in the cell. | Create a Gap from the 'New' row; choose a Package; name it; its name and category display in the cell. | P3 |
| FR-LANG-723 | The system shall give Gap elements the Tagged Values ID, Owner, Source, Category (values "Intentionally eliminated", "Unintentionally eliminated", "New - To be produced or developed", "To be enhanced"), RefBaseline Architecture and RefTarget Architecture. | Open a created Gap; tags listed; Category drop-down has four values. | P3 |
| FR-LANG-724 | The system shall let users create, update and delete named Gap Analysis Matrix profiles storing target, baseline and stereotype settings, selectable from a 'Profile' drop-down via an Options button. | Save a profile, change settings, reselect the profile; the saved settings are restored. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

### 4.20.9 Tagged values, linked document templates and catalogs

TOGAF relies on Tagged Values, ships Linked Document templates from The Open Group and supports TOGAF catalogs built on Model Views.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-725 | The system shall show TOGAF Tagged Values in a dedicated 'TOGAF' section of the Properties window. | Select a TOGAF Principle; the Properties window has a TOGAF section with its tags. | P2 |
| FR-LANG-726 | The system shall provide a 'Synchronize Stereotype' option on TOGAF Toolbox items that adds missing profile Tagged Values to all elements of that stereotype in the model. | Delete the 'Rationale' tag of a Principle, run Synchronize Stereotype on the Principle Toolbox item; the tag is restored. | P2 |
| FR-LANG-727 | The system shall provide TOGAF Linked Document templates in the 'Technology Templates' list of the 'New Linked Document from Template' dialog, including 'TOGAF - Request for Architecture Work', 'TOGAF - Statement of Architecture Work' and 'TOGAF - Business Scenario/Architecture Vision'. | Open the dialog on any element; the three templates are listed under Technology Templates. | P2 |
| FR-LANG-728 | The system shall also provide Linked Document templates for the other TOGAF 9 deliverables (such as Architecture Definition Document, Architecture Requirements Specification, Architecture Roadmap, Architecture Principles, Architecture Contract, Compliance Assessment, Change Request, Communications Plan, Implementation and Migration Plan, Implementation Governance Model, Requirements Impact Assessment, Transition Architecture). [unverified] | Open the dialog; the listed TOGAF templates are present. | P2 |
| FR-LANG-729 | The system shall display The Open Group copyright and permission notice for the TOGAF 9 templates wherever the templates are documented. | View the template documentation; the notice is present. | P2 |
| FR-LANG-730 | The system shall create, from the Catalogs pattern, Model View catalogs for Actors, Business Services, Organization Units, Principles, Requirements and Roles, each listing all elements of that type in the model. | Create the Catalogs pattern in a model holding three Actors; the Actors catalog lists all three. | P3 |
| FR-LANG-731 | The system shall let TOGAF catalogs be created on a diagram using Model View elements from the 'Dashboard' Toolbox pages. | Drop a Model View from the Dashboard page and set it to list Roles; it lists Roles. | P3 |
| FR-LANG-732 | The system shall provide a TOGAF-specific Glossary when the technology is enabled. [unverified] | Open the Glossary; TOGAF terms are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

## 4.21 Zachman Framework

The Zachman Framework classifies enterprise descriptions by six interrogatives (What, How, Where, Who, When, Why) against six perspectives (Planner, Owner, Designer, Builder, Subcontractor, Functioning Enterprise). EA supplies the MDG Technology for Zachman Framework (guide states version 1.1.4, licence names version 1.1), integrated in Unified and Ultimate editions and exposed as the "Zachman" Perspective in the Enterprise Architecture group. Its profile section in the Properties window is named 'ZF'.

### 4.21.1 Interface diagram, model structure and template

The framework is created from one Model Builder pattern whose top diagram is a clickable grid.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-733 | The system shall provide a "Zachman Framework" Model Builder pattern under the 'Enterprise Architecture > Zachman' Perspective, in group "Zachman Framework". | Open the Model Builder, choose Zachman; the pattern is listed and Create Model works. | P2 |
| FR-LANG-734 | The system shall create from the pattern a Zachman Framework Interface diagram and top-level Packages Planner, Owner, Designer, Builder, Subcontractor and Functioning Enterprise, with each cell as a child Package of its row Package. | Create the pattern; the Browser shows six row Packages each holding cell Packages. | P2 |
| FR-LANG-735 | The system shall make every cell of the Zachman Framework Interface diagram a link that opens the corresponding cell diagram in the child Packages. | Double-click the Owner/Timing cell; the Event Schedule diagram opens. | P2 |
| FR-LANG-736 | The system shall let a cell be presented either as a Diagram View or an Element List View. | Switch a cell diagram to list view; the elements appear as a list. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

### 4.21.2 Diagram types

Zachman diagrams are grouped by perspective in the New Diagram dialog; each cell has a recommended diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-737 | The system shall provide Zachman diagram categories Planner, Owner, Designer, Builder, Subcontractor and Zachman Framework Interface in the New Diagram dialog. | Open New Diagram in the Zachman Perspective; six categories are shown. | P2 |
| FR-LANG-738 | The system shall provide the Planner diagram types Business Data, Business Process, Business Locations, Organization Chart, Business Events and Business Motivation. | The Planner category lists the six types. | P2 |
| FR-LANG-739 | The system shall provide the Owner diagram types Data Map, Process Analysis, Business Logistics, BPMN, Event Schedule and Strategy Map, with Process Map generated by the add-in and a Mind Mapping diagram suggested for Owner/Motivation. | The Owner category lists the types. | P2 |
| FR-LANG-740 | The system shall map Designer cells to Class, Activity, Data Distribution Architecture, Use Case, State Transition and Business Rule Model diagrams. | The Designer category offers Data Distribution Architecture and Business Rule Model; template cells use the UML types. | P2 |
| FR-LANG-741 | The system shall map Builder cells to Physical Data Model, Class and Component, Deployment, User Interface, Communication and Interaction, and Rule Design diagrams. | Builder category offers Rule Design; template cells use the other types. | P2 |
| FR-LANG-742 | The system shall map Subcontractor cells to Data Definition (default Toolbox Custom), no diagram for Function (code generation cell), Network Architecture, Security Architecture, Timing and Rule Specification. | Subcontractor category offers Network Architecture, Security Architecture, Rule Specification and Data Definition. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

### 4.21.3 Toolbox pages

The Zachman pages are reachable by searching "Zachman" in 'Find Toolbox Item'. Items are listed exactly.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-743 | The system shall provide a Business Data page with Actor, Asset, Business Entity, Document Asset, Equipment Asset, Assumption, Principle and Standard. | Open a Business Data diagram; eight items. | P2 |
| FR-LANG-744 | The system shall provide a Business Process page with Actor, Decision, Business Function, Business Process, Business Entity and connector Invokes. | Six items present. | P2 |
| FR-LANG-745 | The system shall provide a Business Location page with Branch Office, Client Place, Head Quarters, Business Location, Office Block, Sales Agent and Supplier. | Seven items present. | P2 |
| FR-LANG-746 | The system shall provide a Business Motivation page with Goal, Mission, Strategy, Assumption, Principle and Standard. | Six items present. | P2 |
| FR-LANG-747 | The system shall provide an Organization Chart page with Board of Directors, StakeHolder, External Organization, Organization Unit, Personnel and connectors In Contract, Works For, Supervise, Control. | Nine items present. | P2 |
| FR-LANG-748 | The system shall provide a Business Events page with Business Event and connector Trigger. | Two items present. | P2 |
| FR-LANG-749 | The system shall provide a Data Map page with Principal Entity, Intersecting Entity and Structure Entity. | Three items present. | P2 |
| FR-LANG-750 | The system shall provide a Business Logistics page with Branch Office, Client Place, Head Quarters, Business Location, Office Block, Sales Agent, Supplier and connectors Communicate, Internet, Snail Mail, Phone, In Person, Intranet. | Thirteen items present. | P2 |
| FR-LANG-751 | The system shall provide a Zachman BPMN page with Business Process, Activity, Start Event, Intermediate Event, End Event, Gateway, Pool, Lane, Data Object, Group, Text Annotation, Sequence Flow, Message Flow, Association and the non-graphical types Message, Participant, Rule, Transaction, Web Service and Property, separate from the main BPMN technologies. | Open a Zachman BPMN diagram; twenty items present; Pool extends Partition and Message extends Class. | P2 |
| FR-LANG-752 | The system shall provide an Event Schedule page with Business Event, Business Cycle and Event Node. | Three items present. | P2 |
| FR-LANG-753 | The system shall provide a Strategy Map page with Strategy, Goal, Business Perspective and connector Strategy Link. | Four items present. | P2 |
| FR-LANG-754 | The system shall provide a Data Distribution Architecture page with File, Desktop, Processor, Registry, Storage Device and Web Service. | Six items present. | P2 |
| FR-LANG-755 | The system shall provide a Business Rule Model page with Business Rule, Principle, Standard, Assumption and connectors Based On, Replaces, Conflict, Equivalent To, Exception To. | Nine items present. | P2 |
| FR-LANG-756 | The system shall provide a Rule Design page with Formal Rule, Principle, Standard, Assumption and connectors Applied To, Validates. | Six items present. | P2 |
| FR-LANG-757 | The system shall provide a Network Architecture page with Artifact and Document Artifact. | Two items present. | P2 |
| FR-LANG-758 | The system shall provide a Rule Specification page with Rule Impl Component, Principle, Standard, Assumption and connectors Implements, Violates. | Six items present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

### 4.21.4 Tagged values

Zachman elements carry 'ZF' Tagged Values; several are named in the validation rules.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-759 | The system shall give Assumption, Principle and Standard elements a 'Type' Tagged Value with enumeration Enterprise, Business, System, Application, Technology, Data. | Drop a Principle; 'Type' offers the six values. | P2 |
| FR-LANG-760 | The system shall give Event Node a 'Trigger' Tagged Value with at least the values Message, Rule, ErrorDetail and Multiple, plus 'MessageDetail', 'Rule' and 'Error' Tagged Values. | Drop an Event Node; the tags exist and 'Trigger' offers the values. | P2 |
| FR-LANG-761 | The system shall store a phase number property on Data Map entities that the Data Map analysis sets. [unverified] | After analysis, each entity shows its phase value. | P2 |
| FR-LANG-762 | The system shall show Zachman Tagged Values in a 'ZF' section of the Properties window (Ctrl+2) and provide 'Synchronize Stereotype' on Zachman Toolbox items. | Remove a tag from a Principle, synchronize; the tag returns. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

### 4.21.5 Analyses and reports

The technology includes a Data Map analysis (algorithm from Clive Finkelstein's "Enterprise Architecture for Integration") that produces a Cluster Report and Process Map, and a Business Scorecard report template.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-763 | The system shall provide a 'Do Data-Map Analysis' command under 'Specialize > Add-Ins > Zachman Framework' and the Browser diagram context menu 'Specialize > Zachman Framework', opening a 'Data Map Analysis' dialog with checkboxes for each deliverable ('Generate Cluster Report' with a file path, and Process Map) and a Generate button. | Open a Data Map diagram, run the command; the dialog shows the options. | P3 |
| FR-LANG-764 | The system shall generate a Cluster Report in RTF that groups entities of a Data Map into clusters of processes and prefixes each entity with its phase number, phase 1 marking resources to be obtained first and higher phases giving process execution order. | Analyse the sample Data Map; the RTF lists clusters with numbered entities. | P3 |
| FR-LANG-765 | The system shall set each analysed entity's phase property in the Data Map diagram after successful analysis. | Inspect an entity after analysis; phase equals the report's number. | P3 |
| FR-LANG-766 | The system shall generate a Process Map diagram visualising the Cluster Report stages, omitting phase 1 entities. | Run analysis with Process Map ticked; a diagram appears without phase 1 entities. | P3 |
| FR-LANG-767 | The system shall provide a 'Balanced Score Card' document template that, applied to a Package of Business Perspectives owning Strategies (Owner > Business Plan > Strategic Plan), generates a Business Scorecard. | Select the Package, press F8, choose 'Balanced Score Card', Generate; a scorecard document is produced. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

### 4.21.6 Validation

Zachman registers a rule set 'Zachman Framework (ZF) Rules' with model validation; the messages below are produced.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-768 | The system shall register 'Zachman Framework (ZF) Rules' in the Model Validation Configuration dialog and validate an element with its connectors, a diagram, or a Package recursively via 'Validate Current Package'. | Select None, tick ZF Rules, validate a Package; the status dialog reports only ZF messages. | P3 |
| FR-LANG-769 | The system shall report on Event Schedule diagrams: an Event Node used with elements other than a Business Cycle; a 'Message' trigger without 'MessageDetail'; a 'Rule' trigger without 'Rule'; an 'ErrorDetail' trigger without 'Error'; a 'Multiple' trigger without a trigger list; and a Business Cycle without Event Nodes. | Build each faulty case; each yields its own message. | P3 |
| FR-LANG-770 | The system shall report "Goal not realized" and "Strategy not realized" for a Goal or Strategy on Business Motivation or Strategy Map diagrams that has no relationship to other artifacts. | Validate an isolated Goal; the message appears. | P3 |
| FR-LANG-771 | The system shall report on Data Map diagrams an Association whose source or target is not a Principal Entity, Structure Entity or Intersecting Entity, and warn that a many-to-many Association may hide an Intersecting entity representing a potential business process. | Draw an Association from a Principal Entity to a Class and a many-to-many one; one error and one warning appear. | P3 |
| FR-LANG-772 | The system shall report on Strategy Map diagrams a Strategy Link whose source or target is not a Strategy or Goal. | Link a Strategy to a Business Perspective; an invalid target message appears. | P3 |
| FR-LANG-773 | The system shall report "Entities must have relations in DataMap" for a Data Map diagram holding an unconnected entity. | Add an isolated Principal Entity; the message appears. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf

## 4.22 FEAF, GRA-UML and The Essential Architecture

The guide lists further Enterprise Architecture Perspective content: FEAF support delivered inside the TOGAF technology (see the TOGAF section for its pages and diagram types), a "GRA-UML annotations library and starter model", and "The Essential Architecture (TEA)". The guide gives no Toolbox detail for GRA-UML or TEA, so those requirements are marked unverified.

### 4.22.1 FEAF, GRA-UML and TEA support

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-774 | The system shall make FEAF diagram types and reference model Toolbox pages available through the TOGAF technology and offer the FEAF patterns from the TOGAF Perspective of the Model Builder. | Select TOGAF in the Model Builder; FEAF PRM and TRM patterns are offered. | P2 |
| FR-LANG-775 | The system shall provide a GRA-UML (Global Reference Architecture UML profile) technology with an annotations library and a starter model available from the Enterprise Architecture Perspective group. | Open the Model Builder in the GRA-UML Perspective; a starter model pattern and an annotations library pattern exist. | P2 |
| FR-LANG-776 | The system shall provide a GRA-UML Component diagram type that custom metamodel views can extend. | Create a View Specification extending the GRA-UML Component diagram; the view is listed under that type in New Diagram. | P2 |
| FR-LANG-777 | The system shall provide GRA-UML Toolbox pages containing the GRA service annotation stereotypes. [unverified] | Open a GRA-UML Component diagram; the GRA pages appear. | P2 |
| FR-LANG-778 | The system shall offer a GRA-UML Toolbox Set among the version-specific Toolbox Sets for ArchiMate, TOGAF, Zachman Framework and GRA-UML. | Open the Toolbox Set selector; GRA-UML is listed. | P2 |
| FR-LANG-779 | The system shall provide "The Essential Architecture (TEA)" Perspective with its model patterns in the Enterprise Architecture group. [unverified] | Open the Perspective selector; TEA is listed and its Model Builder patterns create content. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/introducing-metamodels.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/togaf.pdf

## 4.23 UPDM (Unified Profile for DoDAF/MODAF)

UPDM is the OMG profile that unifies the US Department of Defense Architecture Framework (DoDAF) and the UK Ministry of Defence Architecture Framework (MODAF) on top of UML. EA 17.2 ships it as the built-in "MDG Technology for UPDM", shown in menus as "UPDM 2.0" and in the technology list as "UPDM Technology". The guide states that the profile is based on UPDM 1.0, which in turn targets DoDAF 1.5 and MODAF 1.2, while the Model Builder also offers DoDAF 2 viewpoint groups (CV, DIV, PV, SvcV, StdV); the current OMG edition is UPDM 2.1.1 (formal/13-08-04, ISO/IEC 19513). UPDM is reached from the 'Systems Engineering > UPDM' Perspective. In EA, UAF supersedes UPDM, but UPDM stays available for existing models.

### 4.23.1 Technology and enablement

This group covers how the UPDM technology is turned on and the framework-level commands it adds.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-780 | The system shall provide a built-in MDG Technology named "UPDM Technology" that is enabled by default in the Ultimate edition and needs no extra license or install step. | On a fresh install, open the MDG Technologies manager; "UPDM Technology" is listed and enabled. | P2 |
| FR-LANG-781 | The system shall let the user make UPDM the active technology from the Manage Technology dialog ('Set Active') and from the default-tools technology selector, where it is listed as "UPDM 2.0". | Set UPDM active by each route; the 'All UPDM Stereotypes' Toolbox page stays available whatever diagram is open. | P2 |
| FR-LANG-782 | The system shall provide a 'Systems Engineering > UPDM' Perspective that limits the diagram types, Toolbox and Model Builder patterns to the UPDM technology. | Select the Perspective; the Diagram Builder and Model Builder show only UPDM content plus the base UML entries the Perspective keeps. | P2 |
| FR-LANG-783 | The system shall provide a UPDM technology menu (Specialize > Technologies > UPDM 2.0, and Specialize > UPDM 2.0 on the context menu of a Package, diagram or element) holding the commands 'Synchronize Tagged Values', 'Import Glossary', 'Import Images', 'Help' and 'About'. | Open the menu from the ribbon and from the context menu of a Package, a diagram and an element; all five commands appear. | P2 |
| FR-LANG-784 | The 'Synchronize Tagged Values' command shall add every Tagged Value that the UPDM profile defines for an element's stereotype but that the element lacks, for all elements in the model, without changing existing values. | Delete two UPDM tags from an element and give a third a value; run the command; the two missing tags come back with their defaults and the third keeps its value. | P2 |
| FR-LANG-785 | The 'Import Glossary' command shall add a Glossary term for every UPDM stereotype, giving its meaning, the views it may appear in and, for an abstract stereotype, the concrete stereotypes that specialize it. | Run the command; the Project Glossary holds an entry for "Needline" listing OV-2 and OV-3, and an entry for "Resource" listing its specializations. | P2 |
| FR-LANG-786 | The 'Import Images' command shall load into the model's Image Library the alternate images used by the UPDM Framework diagrams, so that the user can pick them via 'Appearance > Select Alternate Image' (Ctrl+Shift+W). | Run the command; open the Image Library; the framework images are present and can be assigned as the alternate image of any diagram object. | P2 |
| FR-LANG-787 | The 'About' command shall show the UPDM technology version as major.minor.build (e.g. 1.0.001), where major.minor names the supported UPDM specification version and build is an incremental build number. | Run 'About'; the dialog shows a three-part version string in that format. | P2 |
| FR-LANG-788 | The system shall ship a UPDM example model that shows a typical defence architecture problem solved with the profile [unverified]. | Open the bundled Example Model; a UPDM section with DoDAF or MODAF views is present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-based-systems-engineering.pdf, https://www.omg.org/spec/UPDM/

### 4.23.2 Framework diagram

UPDM supplies two "front page" Framework diagrams, one for DoDAF and one for MODAF, laid out as color-coded swimlanes with one lane per group of views, that act as a hyperlinked index into the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-789 | The system shall create a DoDAF Framework diagram from the Model Builder pattern 'UPDM Frameworks > DoDAF Framework', laid out with one color-coded swimlane per DoDAF viewpoint group. | Apply the pattern to an empty Package; a Framework diagram with labelled colored lanes is created along with the base DoDAF Package structure. | P2 |
| FR-LANG-790 | The system shall create a MODAF Framework diagram from the Model Builder pattern 'UPDM Frameworks > MODAF Framework', laid out with one color-coded swimlane per MODAF viewpoint group. | Apply the pattern; a Framework diagram and the base MODAF Package structure appear in the Browser. | P2 |
| FR-LANG-791 | The Framework diagram shall accept dropped Packages (acting as links to their contents), Document Artifacts, composite elements (opening their child diagram) and Hyperlinks to custom SQL searches, Relationship Matrix profiles or external files. | Drop one of each onto the diagram and double-click each; the Package opens, the document opens, the child diagram opens and each hyperlink target opens. | P2 |
| FR-LANG-792 | The system shall let the user add, remove, rename and recolor the Framework diagram's swimlanes through the swimlane manager and resize them by dragging lane boundaries. | Add a lane, rename another, drag a boundary; the diagram shows the change and keeps it after reload. | P2 |
| FR-LANG-793 | Each Package, document and hyperlink on the Framework diagrams shall carry an alternate image taken from the imported UPDM image set, and the user shall be able to replace it with an own image or with a stereotype Shape Script. | After 'Import Images', the framework objects show their images; assign another image to one object; it renders with the new image. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.3 Diagram types

UPDM adds one custom diagram type per view, in most cases an extended UML diagram. They are created from the Diagram Builder by choosing 'UPDM' in the 'Select From' list. The guide names the views through the stereotype usage lists and the Model Builder groups; full per-view lists below follow MODAF 1.2 and DoDAF 2.02 as covered by UPDM 2.1.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-794 | The system shall list a 'UPDM' entry in the Diagram Builder 'Select From' panel and, under it, one diagram type per UPDM view, each based on a UML diagram kind (Class, Composite Structure, Activity, Sequence, StateMachine, Use Case, Object or Package). | Open the Diagram Builder on a Package and select 'UPDM'; the view diagram types are listed and each creates an empty diagram of the matching base kind. | P2 |
| FR-LANG-795 | The system shall provide MODAF All Views diagram types AV-1 (Overview and Summary Information), AV-2 (Integrated Dictionary) and AV-3 (measurements). | Create each type; each opens with its UPDM view Toolbox page. | P2 |
| FR-LANG-796 | The system shall provide MODAF Strategic diagram types StV-1 (Enterprise Vision), StV-2 (Capability Taxonomy), StV-3 (Capability Phasing), StV-4 (Capability Dependencies), StV-5 (Capability to Organizational Deployment Mapping) and StV-6 (Operational Activity to Capability Mapping). | Create each type; each opens with its view Toolbox page. | P2 |
| FR-LANG-797 | The system shall provide MODAF Operational diagram types OV-1 (High Level Operational Concept, with OV-1a/OV-1b/OV-1c variants [unverified]), OV-2 (Operational Node Relationship), OV-3 (Operational Information Exchange), OV-4 (Organizational Relationships), OV-5 (Operational Activity), OV-6a (Operational Rules), OV-6b (Operational State Transition), OV-6c (Operational Event Trace) and OV-7 (Information Model). | Create each type; OV-5 is Activity-based, OV-6b StateMachine-based and OV-6c Sequence-based. | P2 |
| FR-LANG-798 | The system shall provide MODAF Service Oriented diagram types SOV-1 (Service Taxonomy), SOV-2 (Service Interface Specification), SOV-3 (Capability to Service Mapping), SOV-4a (Service Constraints), SOV-4b (Service State Model), SOV-4c (Service Interaction Specification) and SOV-5 (Service Functionality). | Create SOV-5; the 'SOV-5 Elements', 'UML Activity' and 'UML Activity Relationships' Toolbox pages open. | P2 |
| FR-LANG-799 | The system shall provide MODAF System diagram types SV-1 (Resource Interaction Specification), SV-2 (Systems Communications), SV-3 (Resource Interaction Matrix), SV-4 (Functionality Description), SV-5 (Function to Operational Activity Traceability), SV-6 (Systems Data Exchange), SV-7 (Resource Performance Parameters), SV-8 (Capability Configuration Management), SV-9 (Technology and Skills Forecast), SV-10a (Resource Constraints), SV-10b (Resource State Transition), SV-10c (Resource Event Trace), SV-11 (Physical Data Model) and SV-12 (Service Provision). | Create each type; each opens with its view Toolbox page. | P2 |
| FR-LANG-800 | The system shall provide MODAF Technical Standards diagram types TV-1 (Standards Profile) and TV-2 (Standards Forecast), and TV-3 (Technical Standards Profile for MODAF 1.2) [unverified]. | Create TV-1 and TV-2; each opens with its view Toolbox page. | P2 |
| FR-LANG-801 | The system shall provide MODAF Acquisition diagram types AcV-1 (Acquisition Clusters) and AcV-2 (Programme Timelines). | Create each type; each opens with its view Toolbox page. | P2 |
| FR-LANG-802 | The system shall provide DoDAF 2 All Viewpoint diagram types AV-1 and AV-2 [unverified]. | Create each type under the DoDAF view set. | P2 |
| FR-LANG-803 | The system shall provide DoDAF 2 Capability Viewpoint diagram types CV-1 (Vision), CV-2 (Capability Taxonomy), CV-3 (Capability Phasing), CV-4 (Capability Dependencies), CV-5 (Capability to Organizational Development Mapping), CV-6 (Capability to Operational Activities Mapping) and CV-7 (Capability to Services Mapping) [unverified]. | Create each type. | P2 |
| FR-LANG-804 | The system shall provide DoDAF 2 Data and Information Viewpoint diagram types DIV-1 (Conceptual Data Model), DIV-2 (Logical Data Model) and DIV-3 (Physical Data Model) [unverified]. | Create each type; each is Class-based. | P2 |
| FR-LANG-805 | The system shall provide DoDAF 2 Operational Viewpoint diagram types OV-1, OV-2, OV-3, OV-4, OV-5a (Operational Activity Decomposition Tree), OV-5b (Operational Activity Model), OV-6a, OV-6b and OV-6c [unverified]. | Create each type. | P2 |
| FR-LANG-806 | The system shall provide DoDAF 2 Project Viewpoint diagram types PV-1 (Project Portfolio Relationships), PV-2 (Project Timelines) and PV-3 (Project to Capability Mapping) [unverified]. | Create each type. | P2 |
| FR-LANG-807 | The system shall provide DoDAF 2 Services Viewpoint diagram types SvcV-1, SvcV-2, SvcV-3a, SvcV-3b, SvcV-4, SvcV-5, SvcV-6, SvcV-7, SvcV-8, SvcV-9, SvcV-10a, SvcV-10b and SvcV-10c [unverified]. | Create each type. | P2 |
| FR-LANG-808 | The system shall provide DoDAF 2 Standard Viewpoint diagram types StdV-1 (Standards Profile) and StdV-2 (Standards Forecast) [unverified]. | Create each type. | P2 |
| FR-LANG-809 | The system shall provide DoDAF 2 Systems Viewpoint diagram types SV-1, SV-2, SV-3, SV-4, SV-5a, SV-5b, SV-6, SV-7, SV-8, SV-9, SV-10a, SV-10b and SV-10c [unverified]. | Create each type. | P2 |
| FR-LANG-810 | Opening any UPDM diagram shall open, in the Diagram Toolbox, the UPDM page(s) for that view together with the UML pages of the diagram's base kind. | Open an OV-6c diagram; the OV-6c page and the UML Interaction pages are shown. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/UPDM/

### 4.23.4 Toolbox pages

UPDM gives each view a context-sensitive Toolbox page (named "<view> Elements", for example 'SOV-5 Elements') and keeps the base UML pages and the always-present 'Common Elements' and 'Common Relationships' pages. An extra page lists every UPDM stereotype alphabetically.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-811 | The system shall provide one Toolbox page per UPDM view, named "<view id> Elements", holding the stereotypes that the view uses as listed in the stereotypes subsection below (for example the 'OV-4 Elements' page holds Organization, Post, Person, ActualOrganization, ActualPost, ActualPerson, Competence, PostRole, SubOrganization, ActualOrganizationRelationship, FillsPost, OwnsProcess, ProvidesCompetence andUPDM::Post / Commands) [unverified]. | Open an OV-4 diagram; its page lists those items; drop each and the element or connector gets the stereotype. | P2 |
| FR-LANG-812 | The system shall provide an 'All UPDM Stereotypes' Toolbox page listing every concrete UPDM stereotype in alphabetical order. | Open the page; it starts with ActualMeasurementSet and ends with WholeLifeEnterprise. | P2 |
| FR-LANG-813 | The 'Common Elements' and 'Common Relationships' Toolbox pages shall stay available on every UPDM diagram. | Open several UPDM diagram types; both pages are present on each. | P2 |
| FR-LANG-814 | If the user hides the default Toolbox pages of a UPDM diagram, switching to the Start Page and back shall reopen all default pages for that diagram type. | Close the view page, switch to the Start Page and back; the page is shown again. | P2 |
| FR-LANG-815 | Dropping a UPDM stereotype from the Toolbox onto an existing diagram object shall offer to apply it, and applying it shall add any missing Tagged Values of that stereotype (single diagram objects only, not connectors). | Drop 'Node' onto a plain Class and pick 'Apply'; the Class becomes a Node with all Node Tagged Values. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.5 Stereotypes

The UPDM profile defines more than 150 concrete stereotypes. Each one extends a UML metaclass and carries constraints on what it may relate to. They are grouped here by the viewpoint where the guide says they are used. Where a stereotype is used in several viewpoints, it is listed under the first one.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-816 | The system shall provide the All Views (AV) stereotypes ArchitecturalDescription (Package), ArchitecturalReference (Dependency), ArchitectureMetadata (Note), DefinesArchitecture (Realization), Metadata (Note), StructuralPart (Part), TemporalPart (Part), EnterprisePhase, WholeLifeEnterprise (Class), Environment (Class), Mission (UseCase), Alias (Note), Definition (Note), ExternalIndividual (Object), ExternalType (Class), SameAs (Dependency), StereotypeExtension (Note), Measurement (Attribute), MeasurementSet (Class) and ActualMeasurementSet (Object). | Create each from the AV pages; each has the listed base type and the stereotype in the UPDM profile. | P2 |
| FR-LANG-817 | The system shall provide the Strategic (StV) stereotypes Capability, EnduringTask, EnterpriseGoal (Class), EnterpriseVision (Class), VisionStatement (Note), Climate (Class), LightCondition (Class), EnvironmentProperty (Attribute), MapsToCapability (Dependency), RealizesCapability, DeployedMilestone and NoLongerUsedMilestone. | Create each from the StV pages; each gets the right base type. | P2 |
| FR-LANG-818 | The system shall provide the Operational (OV) stereotypes HighLevelOperationalConcept (Class), ConceptRole (Part), Location, PhysicalLocation (Class), Node (Class), NodePort, NodeRole (Part), ExternalNode (Class), OperationalNode (Class), LogicalArchitecture (Class), ProblemDomain (Part), KnownResource (Part), CompatibleWith (Dependency), Needline (Association), InformationExchange, ConfigurationExchange, EnergyExchange, MaterielExchange, OrganizationalExchange and MovementOfPeople (all InformationFlow), Energy, InformationElement (Class), RequestPoint (Port) and ServicePoint (Port). | Create each from the OV pages; each gets the right base type. | P2 |
| FR-LANG-819 | The system shall provide the Operational behavior stereotypes OperationalActivity, StandardOperationalActivity (Activity), OperationalActivityAction (CallBehaviorAction), OperationalActivityEdge (ControlFlow), OperationalParameter (ActivityParameter), OperationalConstraint (Constraint), OperationalRule (Constraint), OperationalStateMachine (StateMachine) and OperationalMessage. | Create each on OV-5, OV-6a, OV-6b and OV-6c diagrams; each gets the right base type. | P2 |
| FR-LANG-820 | The system shall provide the Operational organizational stereotypes Organization (Class), Post (Class), Person (Class), ActualOrganization (Object), ActualPost (Object), ActualPerson (Object), ActualOrganizationRelationship (InformationFlow), FillsPost (Dependency), OwnsProcess, ProvidesCompetence (Dependency), Competence,UPDM::Post / Commands (InformationFlow), PostRole (Part) and SubOrganization (Part). | Create each on an OV-4 diagram; each gets the right base type. | P2 |
| FR-LANG-821 | The system shall provide the information model stereotypes EntityItem (Class), EntityAttribute (Attribute), EntityRelationship, LogicalDataModel, PhysicalDataModel (Package) and InternalDataModel (Package). | Create each on OV-7 and SV-11 diagrams. | P2 |
| FR-LANG-822 | The system shall provide the Service Oriented (SOV) stereotypes ServiceInterface, ServiceAttribute (Attribute), ServiceOperation (Operation), ServicePolicy (Constraint), ServiceStateMachine (StateMachine), ServiceInteraction (Interaction), ServiceMessage, ServiceFunction (Activity), ServiceFunctionAction (CallBehaviorAction), ServiceOperationAction (CallOperationAction), Expose (Dependency) and SupportsOperationalActivity (Dependency). | Create each from the SOV pages; each gets the right base type. | P2 |
| FR-LANG-823 | The system shall provide the System (SV) structural stereotypes CapabilityConfiguration, SystemsNode (Class), System, SystemConnector (Association), ResourceArtifact (Class), Software (Class), Equipment, Platform, Part, HostedSoftware, HumanResource, ResourceComponent, UsedConfiguration and SubSystemPart (all Part), RequiresCompetence (Dependency), FieldedCapability (Object) and PerformanceParameter (Attribute). | Create each from the SV pages; each gets the right base type. | P2 |
| FR-LANG-824 | The system shall provide the System interaction stereotypes Controls (InformationFlow), ResourceInteraction, DataExchange (InformationFlow), ResourceInterface (Association), ResourceConnector, ResourcePort (Port), ResourceMessage (Message), DataElement and Protocol (Class). | Create each on SV-1, SV-2, SV-6 and SV-10c diagrams. | P2 |
| FR-LANG-825 | The system shall provide the System behavior and forecast stereotypes Function, SystemFunction (Activity), FunctionAction, SystemFunctionAction (CallBehaviorAction), FunctionEdge, SystemFunctionEdge (ControlFlow), FunctionParameter (ActivityParameter), ImplementsOperational (Dependency), ResourceConstraint (Constraint), ResourceStateMachine (StateMachine), Forecast (Dependency) and TechnologyForecast. | Create each on SV-4, SV-5, SV-9, SV-10a and SV-10b diagrams. | P2 |
| FR-LANG-826 | The system shall provide the Technical Standards (TV) stereotypes Standard (Class), ProtocolLayer (Attribute) and StandardConfiguration. | Create each on TV-1 and TV-2 diagrams. | P2 |
| FR-LANG-827 | The system shall provide the Acquisition (AcV) stereotypes Project, ProjectMilestone (Class), ProjectSequence (Dependency), ProjectTheme (Attribute), ActualProject (Object), ActualProjectMilestone, IncrementMilestone, OutOfServiceMilestone (Object) and MilestoneSequence (Dependency). | Create each on AcV-1 and AcV-2 diagrams. | P2 |
| FR-LANG-828 | The system shall provide the DoDAF alias stereotypes DataExchange (for ResourceInteraction), OperationalRule (for OperationalConstraint), InternalDataModel (for PhysicalDataModel), SystemFunction (for Function), SystemFunctionAction (for FunctionAction), SystemFunctionEdge (for FunctionEdge) and SystemsNode (for CapabilityConfiguration), and the MODAF alias MovementOfPeople (for OrganizationalExchange), each behaving like the stereotype it aliases. | Create a DataExchange; validation and Quicklinks treat it as a ResourceInteraction. | P2 |
| FR-LANG-829 | The system shall enforce or validate each stereotype's documented constraints, for example that an ActualOrganization's classifier is an Organization and that an ActualOrganizationRelationship links two ActualOrganizationalResources and realizes a ResourceInteraction. | Classify an ActualOrganization by a Post and run validation; a classifier error is reported. | P2 |
| FR-LANG-830 | Stereotypes that UPDM defines on the Property metaclass (ConceptRole, EntityAttribute, EnvironmentProperty, Equipment, HostedSoftware, HumanResource, KnownResource, Measurement, NodeRole, Part, PerformanceParameter, Platform, PostRole, ProblemDomain, ProjectTheme, ProtocolLayer, ResourceComponent, ServiceAttribute, StructuralPart, SubOrganization, SubSystemPart, TemporalPart, UsedConfiguration) shall, when dropped on a classifier, prompt the user to create an attribute, a Part or a Port. | Drop NodeRole onto a Node; a prompt offers Attribute, Part and Port; each choice creates that feature with the stereotype. | P2 |
| FR-LANG-831 | The system shall let the user apply UPDM Property stereotypes to an Association End through the Roles page of the connector Properties dialog, by choosing 'UPDM' in the stereotype Profile list and ticking one or more stereotypes. | Apply SubOrganization to the target role of an Association; the role shows the stereotype after reload. | P2 |
| FR-LANG-832 | The UPDM stereotypes defined on the UML Slot metaclass (ActualMeasurement, ActualOrganizationRole, MeasureOfPerformance, ProjectStatus) shall not be offered as stereotypes; their values shall be entered as run-state values on the owning instance (ActualMeasurementSet, ActualOrganization, ActualProjectMilestone). | The Toolbox has no ActualMeasurement item; set a run-state value on an ActualMeasurementSet and it is kept. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://www.omg.org/spec/UPDM/

### 4.23.6 Abstract stereotypes

UPDM defines abstract stereotypes that never appear on the Toolbox. They exist to group concrete stereotypes, so that constraints, validation rules and Glossary entries can refer to a whole family at once.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-833 | The UPDM profile shall define the abstract stereotypes ActualOrganizationalResource, ConceptItem, DataModel, EnvironmentalType, ManufacturedResourceType, NodeChild, NodeParent, OperationalElement, OperationalExchange, OperationalExchangeItem, OrganizationalResource, OrganizationRole, PerformedActivity, Performer, ProtocolImplementation, ReferredLocation, Resource, ResourceInteractionItem, ResourceRole, SubjectOfForecast, SubjectOfOperationalConstraint, SubjectOfOperationalStateMachine, SubjectOfResourceConstraint, SubjectOfResourceStateMachine, SystemsElement and UPDMElement, and none of them shall be creatable from the Toolbox. | Search the Toolbox for "Resource"; only concrete items appear; the profile definition lists the abstract stereotypes. | P2 |
| FR-LANG-834 | The system shall record the abstract-to-concrete specialization sets as given by UPDM (for example OperationalExchange specializes into ConfigurationExchange, EnergyExchange, InformationExchange, MaterielExchange and OrganizationalExchange; ResourceRole into UsedConfiguration, Equipment, SubOrganization, PostRole, Part, SubSystemPart, HumanResource, ResourceComponent, Platform and HostedSoftware; Resource into Post, Organization, CapabilityConfiguration, SystemsNode, Software, ResourceArtifact and System). | A validation rule that requires "OperationalExchange" accepts an InformationExchange and rejects a Needline. | P2 |
| FR-LANG-835 | UPDMElement shall be the root super-stereotype of every UPDM stereotype, so that rules naming UPDMElement accept any UPDM element. | Attach an Alias note to any UPDM element; validation passes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.7 Classifier/instance pairs and run state

UPDM pairs types with their instances. EA creates the instances as stereotyped Objects with a classifier and a run state.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-836 | The system shall support the UPDM classifier/instance pairs MeasurementSet/ActualMeasurementSet, Organization/ActualOrganization, Person/ActualPerson, Post/ActualPost, Project/ActualProject, ProjectMilestoneType/ActualProjectMilestone and CapabilityConfiguration/FieldedCapability. | For each pair, Ctrl+drag the classifier from the Browser and choose 'Paste as Instance of Element'; an anonymous instance with the paired stereotype is created. | P2 |
| FR-LANG-837 | The system shall let the user set the classifier of a UPDM instance with Ctrl+L ('Advanced > Instance Classifier'), limiting the choice to elements with the paired stereotype. | Drop an ActualPost, press Ctrl+L; only Post elements are offered. | P2 |
| FR-LANG-838 | The system shall let the user set the run state of a UPDM instance (Ctrl+Shift+R), with one slot per attribute of its classifier. | Give a MeasurementSet two attributes; set the run state of an ActualMeasurementSet; both slots can be filled and are shown on the diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.8 Tagged values

UPDM stereotypes carry Tagged Values defined by the profile. The Properties window shows them in a 'UPDM' section.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-839 | The system shall show the Tagged Values of a UPDM element grouped under a 'UPDM' section in the Properties window. | Select an ActualProject; its UPDM tags show under a 'UPDM' heading. | P2 |
| FR-LANG-840 | Applying a UPDM stereotype through the stereotype combo box shall not add Tagged Values, and the user shall be able to add them afterwards with 'Synchronize Tagged Values' or by re-applying the stereotype from the Toolbox. | Apply 'Node' by the combo; no tags appear; run synchronize; the tags appear. | P2 |
| FR-LANG-841 | The system shall not define the UPDM specification's URL/URI Tagged Value on UPDMElement; the equivalent information shall be stored as a web location on the element's Files page. | Inspect any UPDM element; no URL/URI tag exists; add a web file entry; it is kept. | P2 |
| FR-LANG-842 | The system shall store the Tagged Values that the UPDM specification defines for each stereotype with their specified types and defaults (for example the start and end dates of ActualProject and the date of ActualProjectMilestone) [unverified]. | Create an ActualProject; date-typed start and end tags are present with date pickers. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://www.omg.org/spec/UPDM/

### 4.23.9 Quicklinks, model views and matrix profiles

UPDM provides Quick Linker definitions so that only allowed relationships are offered, plus navigation aids.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-843 | Dragging the Quick Linker arrow from a UPDM element to empty space shall offer, in a menu, the UPDM element/connector combinations commonly attached to that stereotype, each labelled with the target stereotype and the relationship name (for example "UPDM::Post" with "Commands"). | From an Organization, drag to empty space and pick the Post entry with the Commands relationship; a new Post is created linked by a Commands connector. | P2 |
| FR-LANG-844 | Dragging the Quick Linker from one UPDM element onto another shall offer only the UPDM relationships whose constraints allow that source and target [unverified]. | Drag from an ActualPerson to an ActualPost; FillsPost is offered and Needline is not. | P2 |
| FR-LANG-845 | The system shall provide Model Views entries in the Focus window's 'Model Views' tab that list the model's UPDM diagrams in folders, opening a diagram on double-click. | Open Model Views; expand the UPDM folders; double-click a diagram; it opens. | P2 |
| FR-LANG-846 | The system shall ship Relationship Matrix profiles that show relationships between UPDM elements (matrix engine specified in the traceability chapter). | Open the Relationship Matrix; UPDM profiles are listed and fill the matrix for an OV-3 or SV-3 Package. | P3 |
| FR-LANG-847 | The system shall let the user import the UPDM Glossary file through the generic import of other tools/formats as well as through the 'Import Glossary' command, once per model. | Import via both routes into two models; each model's Glossary holds the UPDM terms. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.10 Model patterns

The Model Builder (Ctrl+Shift+M) offers UPDM patterns under the 'Systems Engineering > UPDM' Perspective. Each pattern creates template Packages and diagrams for a view, with a short description of the view and what the modeler should add.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-848 | The system shall provide the Model Builder pattern group 'UPDM Frameworks' containing the 'DoDAF Framework' and 'MODAF Framework' patterns. | Open the Model Builder with the UPDM Perspective; both patterns are listed; 'Create Model' builds the base model in the Browser. | P2 |
| FR-LANG-849 | The system shall provide DoDAF pattern groups 'DoDAF All Viewpoints (AV-n)', 'DoDAF Capability Viewpoints (CV-n)', 'DoDAF Data and Information Viewpoints (DIV-n)', 'DoDAF Operational Viewpoints (OV-n)', 'DoDAF Project Viewpoints (PV-n)', 'DoDAF Services Viewpoints (SvcV-n)', 'DoDAF Standard Viewpoints (StdV-n)' and 'DoDAF Systems Viewpoints (SV-n)', with one pattern per view in each group. | Expand each group; it holds a pattern per view of that viewpoint; apply one; a template Package with the view diagram is created. | P2 |
| FR-LANG-850 | The system shall provide MODAF pattern groups 'MODAF All Views (AV-n)', 'MODAF Acquisition (AcV-n)', 'MODAF Operational (OV-n)', 'MODAF Service Oriented Views (SOV-n)', 'MODAF Strategic Views (StV-n)', 'MODAF System Viewpoints (SV-n)' and 'MODAF Technical Standards Views (TV-n)', with one pattern per view in each group. | Expand each group and apply one pattern; the view template is created. | P2 |
| FR-LANG-851 | Each UPDM pattern shall show, before creation, a description of the view and guidance on what the modeler is expected to add. | Select a pattern; the description pane shows text for that view. | P2 |
| FR-LANG-852 | The Model Builder shall also be reachable for UPDM from Start > Personal > Model Builder, from the Package context menu ('Model Builder (pattern library) > Model Patterns') and from Design > Package > Model Builder. | Open by each route; the UPDM groups are available. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.23.11 Model validation

UPDM adds a set of model validation rules (the guide speaks of more than 160 checks), all reported under 19 error codes of the form MVRxxnnnn. Here xx is the add-in slot (80 by default) and nnnn is a hex number from 0001 to 0013. They run through the standard validation command and report to the System Output window.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-853 | The system shall provide a 'UPDM' rule set in the Configure Validation Rules dialog that the user can enable alone, and shall run it with Validate Current Package (Ctrl+Alt+V) on a diagram, a Package or selected Browser elements. | Turn off all sets except UPDM, then validate a Package; only UPDM messages appear. | P2 |
| FR-LANG-854 | UPDM validation messages shall carry codes MVRxx0001 to MVRxx0013, where xx defaults to 80 when UPDM is the only validation provider, and double-clicking a message shall select the offending element. | Validate a faulty model; codes start with MVR80; double-click a line; the element is selected in the Browser. | P2 |
| FR-LANG-855 | Rule MVRxx0001 (activity) shall check that FunctionAction is owned by a Function, OperationalActivityAction by an OperationalActivity and ServiceOperationAction by a Function or ServiceFunction. | Put an OperationalActivityAction inside a Function; validation reports 0001. | P2 |
| FR-LANG-856 | Rule MVRxx0002 (annotatedElement) shall check that Alias, Definition and StereotypeExtension notes are linked to a UPDMElement, ArchitectureMetadata to an ArchitecturalDescription, and StandardConfiguration to a CapabilityConfiguration. | Link an ArchitectureMetadata note to a Node; 0002 is reported. | P2 |
| FR-LANG-857 | Rule MVRxx0003 (behavior) shall check that an OperationalActivityAction calls an OperationalActivity and a ServiceFunctionAction calls a ServiceFunction. | Make an OperationalActivityAction call a Function; 0003 is reported. | P2 |
| FR-LANG-858 | Rule MVRxx0004 (class) shall check the owning class of stereotyped Properties: Equipment in OrganizationalResource, HostedSoftware and Part in ResourceArtifact, HumanResource, ResourceComponent and UsedConfiguration in CapabilityConfiguration, NodeChild in NodeParent, NodeRole in Node, PostRole and SubOrganization in Organization, ProblemDomain in LogicalArchitecture, ProtocolLayer in Protocol, ResourceRole in Resource, StructuralPart and TemporalPart in EnterprisePhase. | Put a NodeRole inside an Organization; 0004 is reported. | P2 |
| FR-LANG-859 | Rule MVRxx0005 (classifier) shall check that each UPDM instance is classified by its paired stereotype. | Classify an ActualPerson by an Organization; 0005 is reported. | P2 |
| FR-LANG-860 | Rule MVRxx0006 (client) shall check that the client of each stereotyped relationship has a permitted stereotype. | Draw FillsPost from a Post (not an ActualPerson); 0006 is reported. | P2 |
| FR-LANG-861 | Rule MVRxx0007 (constrainedElement) shall check that stereotyped Constraints constrain an element of the required stereotype. | Attach an OperationalConstraint to a System; 0007 is reported. | P2 |
| FR-LANG-862 | Rules MVRxx0008 (endRoles) and MVRxx0009 (endType) shall check that stereotyped Associations have permitted end roles and end types. | Draw a Needline between two Systems; 0009 is reported. | P2 |
| FR-LANG-863 | Rules MVRxx000a (informationSource) and MVRxx000b (informationTarget) shall check that stereotyped InformationFlows have permitted sources and targets. | Draw an InformationExchange from a Standard; 000a is reported. | P2 |
| FR-LANG-864 | Rules MVRxx000c (ownedAttribute), MVRxx000d (ownedOperation), MVRxx000e (ownedParameter) and MVRxx000f (ownedPort) shall check that attributes, operations, activity parameters and Ports owned by UPDM elements have the required stereotypes. | Add a plain Port to a Node; 000f is reported. | P2 |
| FR-LANG-865 | Rules MVRxx0010 (source), MVRxx0011 (supplier) and MVRxx0012 (target) shall check that the source, supplier and target of stereotyped relationships have permitted stereotypes. | Draw ImplementsOperational to a System as supplier; 0011 is reported. | P2 |
| FR-LANG-866 | Rule MVRxx0013 (type) shall check that typed UPDM elements (Parts, Ports, attributes) are typed by an element of the required stereotype. | Type a NodeRole by a System; 0013 is reported. | P2 |
| FR-LANG-867 | Each UPDM validation message shall state the problem and list the required or permitted stereotypes (for example "Required stereotype: <list>"). | Trigger rule 0004; the message names the permitted owner stereotypes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf

### 4.23.12 Notation and EA-specific rendering

Notation follows the UPDM specification and EA's UML rendering for each base metaclass. The rendering engine itself is owned by the visual chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-868 | UPDM elements shall render with the base UML notation of their extended metaclass, the stereotype label in guillemets and any profile-defined Shape Script or fill color for that stereotype. | Place a Node and a CapabilityConfiguration; each draws as a Class box with its stereotype label and EA's UPDM styling. | P2 |
| FR-LANG-869 | Strategic statements (for example in StV-1) shall be representable as stereotyped Activity elements. | Create an EnduringTask on an StV-1 diagram; it renders as an Activity shape. | P2 |
| FR-LANG-870 | The user shall be able to replace a UPDM element's look with an alternate image (Ctrl+Shift+W) or with an own stereotype whose Shape Script draws an image and the wrapped element name. | Define a stereotype with an image Shape Script and apply it to a Node; the image and name render. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

## 4.24 UAF (Unified Architecture Framework)

UAF is the OMG standard that succeeds UPDM. It has two normative parts: the Domain Metamodel (DMM) and the UAF Modeling Language (UAFML), a profile built on UML and SysML. EA 17.2 supports UAF 1.2 (OMG formal/22-07-03 and formal/22-07-05, July 2022) through the 'UAF' Perspective. It also keeps UAF 1.1, reachable through the 'All Enterprise Architecture' Perspective or a custom Perspective. The UAF guide places the 'UAF' Perspective under 'Enterprise Architecture > UAF', while the Model Builder access and the Perspectives guide list it under 'Systems Engineering > UAF'. The UAF technology bundles the SysML 1.5 Model Builder pattern sets. EA does not document a newer edition (the OMG published UAF 1.3 in April 2026).

### 4.24.1 Technology and enablement

This group covers activation, versions and the UAF Perspective.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-871 | The system shall provide a built-in MDG Technology for UAF 1.2, enabled by default in the Ultimate edition. | On a fresh install, the MDG Technologies manager lists the UAF technology as enabled. | P2 |
| FR-LANG-872 | The system shall keep a UAF 1.1 technology alongside UAF 1.2, so that models built with UAF 1.1 open and can still be edited with their own diagram types and Toolbox pages. | Open a UAF 1.1 model through the 'All Enterprise Architecture' Perspective; its diagrams open with UAF 1.1 Toolbox pages. | P2 |
| FR-LANG-873 | Selecting the 'UAF' Perspective shall limit diagram types, Toolbox pages and language features to UAF 1.2 and shall open the Model Builder on the UAF patterns. | Switch to the UAF Perspective; the New Diagram dialog lists only UAF diagram types, and the Model Builder opens. | P2 |
| FR-LANG-874 | The UAF technology shall depend on the SysML 1.5 technology: UAF views shall use SysML diagram kinds (Block Definition, Internal Block, Activity, Sequence, StateMachine, Parametric, Requirements) and UAF stereotypes that the standard derives from SysML (for example Block, ItemFlow, Requirement) shall reuse EA's SysML 1.5 definitions. | Create a Resources Structure view; it uses an Internal Block frame; a ResourcePerformer has SysML Block semantics (parts, ports, flow properties). | P2 |
| FR-LANG-875 | The system shall document that UAF 1.2 as published by OMG is based on UML 2.5.1 and SysML 1.7, while EA's implementation is on SysML 1.5, and shall not offer SysML 1.6 or 1.7-only constructs inside UAF views [unverified]. | Check the UAF diagram Toolbox for SysML 1.6+ items (for example the BoundReference stereotype); none are present. | P2 |
| FR-LANG-876 | The system shall support migrating a UPDM model or a UAF 1.1 model to UAF 1.2 by converting stereotypes to their UAF 1.2 equivalents [unverified]. | Run the migration on a UAF 1.1 Package; the elements carry UAF 1.2 stereotypes and the diagrams open as UAF 1.2 views. | P2 |
| FR-LANG-877 | The system shall offer exchange of UAF models through XMI that keeps the UAF stereotypes (XMI engine owned by the interchange chapter) [unverified]. | Export a UAF Package to XMI and import it into a new model; the stereotypes and Tagged Values are kept. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/UAF/1.2, https://www.omg.org/spec/UAF/1.2/UAFML/PDF

### 4.24.2 Viewpoint grid and diagram types

UAF arranges views in a two-dimensional grid. Rows are the domains (viewpoints). Columns are the model kinds: Motivation (Mv), Taxonomy (Tx), Structure (Sr), Connectivity (Cn), Processes (Pr), States (St), Sequences (Sq), Information (If), Parameters (Pm), Constraints (Ct), Roadmap (Rm) and Traceability (Tr). EA offers each view as a diagram type in the Diagram Builder, filtered by viewpoint, and as a Model Builder pattern.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-878 | The system shall provide Architecture Management diagram types Architecture Principles (Am-Mv), Architecture Views (Am-Sr), Architecture References (Am-Cn), Architecture Development Method (Am-Pr), Architecture Status (Am-St), Dictionary (Am-If), Architecture Parameters (Am-Pm), Architecture Constraints (Am-Ct), Architecture Roadmap (Am-Rm) and Architecture Traceability (Am-Tr). | Open the Diagram Builder with the UAF Perspective and select the Architecture Management group; all ten types are listed and each can be created. | P2 |
| FR-LANG-879 | The system shall provide the Summary and Overview diagram type (Sm-Ov). | Create it; it opens with Toolbox pages for ArchitecturalDescription and related elements. | P2 |
| FR-LANG-880 | The system shall provide Strategic diagram types Strategic Motivation (St-Mv), Strategic Taxonomy (St-Tx), Strategic Structure (St-Sr), Strategic Connectivity (St-Cn), Strategic Processes (St-Pr), Strategic States (St-St), Strategic Information (St-If), Strategic Constraints (St-Ct), Strategic Deployment (St-Rm-D), Strategic Phasing (St-Rm-P) and Strategic Traceability (St-Tr). | Create each type from the Strategic group. | P2 |
| FR-LANG-881 | The system shall provide Operational diagram types Operational Taxonomy (Op-Tx), Operational Structure (Op-Sr), Operational Connectivity (Op-Cn), Operational Processes (Op-Pr), Operational States (Op-St), Operational Sequences (Op-Sq), Operational Constraints (Op-Ct) and Operational Traceability (Op-Tr). | Create each type; Op-Pr is Activity-based, Op-St StateMachine-based and Op-Sq Sequence-based. | P2 |
| FR-LANG-882 | The system shall provide Services diagram types Services Taxonomy (Sv-Tx), Services Structure (Sv-Sr), Services Connectivity (Sv-Cn), Services Processes (Sv-Pr), Services States (Sv-St), Services Sequences (Sv-Sq), Services Constraints (Sv-Ct), Services Roadmap (Sv-Rm) and Services Traceability (Sv-Tr). | Create each type from the Services group. | P2 |
| FR-LANG-883 | The system shall provide Personnel diagram types Personnel Taxonomy (Ps-Tx), Personnel Structure (Ps-Sr), Personnel Connectivity (Ps-Cn), Personnel Processes (Ps-Pr), Personnel States (Ps-St), Personnel Sequences (Ps-Sq), Personnel Constraints Competence (Ps-Ct), Personnel Constraints Drivers (Ps-Ct), Personnel Constraints Performance (Ps-Ct), Personnel Availability (Ps-Rm-A), Personnel Evolution (Ps-Rm-E), Personnel Forecast (Ps-Rm-F) and Personnel Traceability (Ps-Tr). | Create each type; the three Ps-Ct types are separate entries. | P2 |
| FR-LANG-884 | The system shall provide Resources diagram types Resources Taxonomy (Rs-Tx), Resources Structure (Rs-Sr), Resources Connectivity (Rs-Cn), Resources Processes (Rs-Pr), Resources States (Rs-St), Resources Sequences (Rs-Sq), Resources Constraints (Rs-Ct), Resources Evolution (Rs-Rm-E), Resources Forecast (Rs-Rm-F) and Resources Traceability (Rs-Tr). | Create each type from the Resources group. | P2 |
| FR-LANG-885 | The system shall provide Security diagram types Security Motivation (Sc-Mv, the Security Controls view), Security Taxonomy (Sc-Tx), Security Structure (Sc-Sr), Security Connectivity (Sc-Cn), Security Processes (Sc-Pr), Security Constraints (Sc-Ct) and Security Traceability (Sc-Tr). | Create each type from the Security group. | P2 |
| FR-LANG-886 | The system shall provide Projects diagram types Projects Taxonomy (Pj-Tx), Projects Structure (Pj-Sr), Projects Connectivity (Pj-Cn), Projects Processes (Pj-Pr), Projects Roadmap (Pj-Rm) and Project Traceability (Pj-Tr). | Create each type from the Projects group. | P2 |
| FR-LANG-887 | The system shall provide Standards diagram types Standards Taxonomy (Sd-Tx), Standards Structure (Sd-Sr), Standards Roadmap (Sd-Rm) and Standards Traceability (Sd-Tr). | Create each type from the Standards group. | P2 |
| FR-LANG-888 | The system shall provide Actual Resources diagram types Actual Resources Structure (Ar-Sr), Actual Resources Connectivity (Ar-Cn) and Actual Resources Traceability (Ar-Tr). | Create each type from the Actual Resources group. | P2 |
| FR-LANG-889 | The system shall provide the Motivation diagram type Motivation Requirements (Rq-Mv), based on the SysML Requirements diagram, supporting trace, verify, satisfy and refine relationships between requirements and UAF elements. | Create an Rq-Mv view; draw Satisfy from a ResourcePerformer to a Requirement; it is accepted. | P2 |
| FR-LANG-890 | The system shall provide Information diagram types Operational Information (Op-If) and Resources Information (Rs-If). | Create each type from the Information group. | P2 |
| FR-LANG-891 | The system shall provide Parameters diagram types Environment Parameters (En-Pm-E), Measurements Parameters (Me-Pm-M) and Risk Parameters (Rk-Pm-R). | Create each type from the Parameters group. | P2 |
| FR-LANG-892 | The Diagram Builder shall let the user limit the UAF diagram list to one viewpoint group (for example 'Motivation Viewpoints > Stakeholder'), and a view created this way shall limit its Toolbox to the elements and connectors that belong to that viewpoint. | Create a view from one group; the Toolbox shows only that viewpoint's items. | P2 |
| FR-LANG-893 | Matrix-format views that the standard recommends (for example St-Tr, Op-Tr, Sv-Tr, Pj-Tr) shall also be producible as Relationship Matrix or Block Definition diagram views (matrix engine owned by the traceability chapter). | Create an St-Tr view as a diagram and open a matching Relationship Matrix; both show the capability-to-phase links. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://www.omg.org/spec/UAF/1.2/UAFML/PDF

### 4.24.3 Toolbox pages and stereotypes

EA groups UAF Toolbox pages by viewpoint. A view's diagram opens the pages for its viewpoint and model kind. The EA guide does not list page contents. The items below are the UAFML 1.2 stereotypes of each package, which the per-viewpoint pages are expected to expose. Exact page names and item grouping in EA are [unverified].

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-894 | The system shall provide Architecture Management Toolbox items for the UAFML stereotypes ActualState, ISO8601DateTime, Exchange, Resource, Activity, CapableElement, IsCapableToPerform, PerformsInContext, Alias, ArchitectureMetadata, Definition, Information, InformationModel, Metadata, SameAs, Rule, ArchitecturalReference, ComparesTo, Implements and Sequence (abstract ones only as profile definitions) [unverified]. | Open an Am-Cn view; ArchitecturalReference, ComparesTo and Implements are on the Toolbox. | P2 |
| FR-LANG-895 | The system shall provide Summary and Overview Toolbox items for ArchitecturalDescription, Architecture, Concern, Phases, Stakeholder, View and Viewpoint, with UAFElement as the abstract root [unverified]. | Open an Sm-Ov view; ArchitecturalDescription and Stakeholder are on the Toolbox. | P2 |
| FR-LANG-896 | The system shall provide Strategic Toolbox items for Challenge, Driver, Opportunity, Enables, ImpactedBy, MotivatedBy, PresentedBy, Capability, EnterpriseGoal, EnterpriseObjective, EnterpriseVision, VisionStatement, OwnsValue, StrategicAsset, StrategicPhase, ValueItem, WholeLifeEnterprise, CapabilityRole, StructuralPart, TemporalPart, StrategicExchange, StrategicExchangeItem, ActualEnduringTask, ActualEnterprisePhase, ActualStrategicPhase, Creates, EnterpriseMission, ValueStream, Achiever, Achieves, ActualEffect, ActualOutcome, Desirer, Desires, Effect, MapsToGoal, StrategicInformation, StrategicConstraint, EvokedBy, Exhibits, MapsToCapability and OrganizationInPhase [unverified]. | Open an St-Mv view; Driver, Challenge and Opportunity are offered; open an St-Tx view; Capability is offered. | P2 |
| FR-LANG-897 | The system shall provide Operational Toolbox items for ArbitraryConnector, ConceptRole, HighLevelOperationalConcept, KnownResource, OperationalAgent, OperationalArchitecture, OperationalMethod, OperationalParameter, OperationalPerformer, OperationalPort, OperationalRole, ProblemDomain, OperationalConnector, OperationalExchange, OperationalExchangeItem, OperationalInterface, OperationalSignal, OperationalSignalProperty, OperationalActivity, OperationalActivityAction, OperationalActivityEdge, OperationalControlFlow, OperationalObjectFlow, StandardOperationalActivity, OperationalStateDescription, OperationalMessage, OperationalInformation and OperationalConstraint [unverified]. | Open an Op-Sr view; OperationalPerformer, OperationalRole, OperationalPort and OperationalConnector are offered. | P2 |
| FR-LANG-898 | The system shall provide Services Toolbox items for Service, ServiceArchitecture, ServiceMethod, ServiceParameter, ServicePort, ServiceRole, ServiceConnector, ServiceExchange, ServiceExchangeItem, ServiceInterface, ServiceSignal, ServiceSignalProperty, ServiceControlFlow, ServiceFunction, ServiceFunctionAction, ServiceFunctionEdge, ServiceObjectFlow, ServiceStateDescription, ServiceMessage, ServiceContract, ServicePolicy, GovernedBy and Supports [unverified]. | Open an Sv-Sr view; Service, ServiceRole and ServicePort are offered. | P2 |
| FR-LANG-899 | The system shall provide Personnel Toolbox items for Organization, OrganizationalResource (abstract), Person, Post, Responsibility, Command, Control, CompetenceToConduct, Competence, CompetenceForRole, RequiresCompetence and ResponsibleFor [unverified]. | Open a Ps-Cn view; Command and Control connectors are offered. | P2 |
| FR-LANG-900 | The system shall provide Resources Toolbox items for CapabilityConfiguration, NaturalResource, PhysicalResource, ResourceArchitecture, ResourceArtifact, ResourcePerformer, ResourceService, Software, System, ResourceMethod, ResourceParameter, ResourcePort, ResourceRole, ResourceConnector, ResourceExchange, ResourceExchangeItem, ResourceInterface, ResourceServiceInterface, ResourceSignal, ResourceSignalProperty, Function, FunctionAction, FunctionControlFlow, FunctionEdge, FunctionObjectFlow, ResourceStateDescription, ResourceMessage, ResourceInformation, ResourceConstraint, Forecast, Technology, VersionedElement, VersionOfConfiguration, VersionSuccession, WholeLifeConfiguration and ProtocolImplementation [unverified]. | Open an Rs-Sr view; System, ResourceRole and ResourcePort are offered. | P2 |
| FR-LANG-901 | The system shall provide Security Toolbox items for EnhancedSecurityControl, Enhances, Protects, ProtectsInContext, SecurityControl, SecurityControlFamily, Asset, OperationalAsset, OperationalMitigation, ResourceAsset, ResourceMitigation, SecurityEnclave, AssetRole, OperationalInformationRole, ResourceInformationRole, SecurityProcess, SecurityProcessAction, SecurityConstraint and SecurityRisk [unverified]. | Open an Sc-Mv view; SecurityControl and SecurityControlFamily are offered. | P2 |
| FR-LANG-902 | The system shall provide Projects Toolbox items for Project, ProjectMilestone, ProjectMilestoneRole, ProjectRole, ProjectStatus, ProjectTheme, StatusIndicators, MilestoneDependency, ProjectSequence, ProjectActivity, ProjectActivityAction, ActualProject, ActualProjectMilestone, ActualProjectMilestoneRole and ActualProjectRole [unverified]. | Open a Pj-Rm view; ActualProject and ActualProjectMilestone are offered. | P2 |
| FR-LANG-903 | The system shall provide Standards Toolbox items for Protocol, ProtocolStack, Standard and ProtocolLayer [unverified]. | Open an Sd-Sr view; ProtocolStack and ProtocolLayer are offered. | P2 |
| FR-LANG-904 | The system shall provide Actual Resources Toolbox items for ActualOrganization, ActualPerson, ActualPost, ActualResource, ActualResponsibility, FieldedCapability, ActualOrganizationRole, ActualResourceRole, ActualResourceRelationship, FillsPost, ActualService, ProvidedServiceLevel, ProvidesCompetence, RequiredServiceLevel and OwnsProcess [unverified]. | Open an Ar-Sr view; FieldedCapability and ActualResourceRelationship are offered. | P2 |
| FR-LANG-905 | The system shall provide Parameters Toolbox items for ActualCondition, ActualEnvironment, ActualLocation, ActualMeasurement, ActualMeasurementSet, ActualPropertySet, ActualRisk, Affects, AffectsInContext, Condition, Environment, EnvironmentProperty, GeoPoliticalExtentType, Location, LocationHolder, Measurement, MeasurementSet, Mitigates, OwnsRisk, OwnsRiskInContext, PropertySet and Risk [unverified]. | Open an Rk-Pm-R view; Risk, Mitigates and OwnsRisk are offered. | P2 |
| FR-LANG-906 | The UAF profile shall define the abstract stereotypes that UAFML marks abstract (for example UAFElement, Resource, Activity, CapableElement, MotivationalElement, PhaseableElement, ConceptItem, OrganizationalResource, ActualOrganizationalResource, ActualResponsibleResource, AffectableElement, MeasurableElement, SubjectOfForecast, SubjectOfOperationalConstraint, SubjectOfResourceConstraint, SubjectOfSecurityConstraint, SubjectOfStrategicConstraint) without Toolbox items [unverified]. | Search the Toolbox for "SubjectOf"; nothing is found. | P2 |
| FR-LANG-907 | UAF stereotypes shall carry the Tagged Values defined by UAFML, for example toBe on ArchitecturalDescription and isStandardConfiguration on ResourceArchitecture, and the describedBy reference used in the guide's example. | Create an ArchitecturalDescription; a boolean toBe tag is present; create a ResourceArchitecture; a boolean isStandardConfiguration tag is present. | P2 |
| FR-LANG-908 | The UAF technology shall include the UAF Measurements Library (the OMG MeasurementsLibrary model) as reusable measurement types [unverified]. | Apply the UAF base pattern; a measurements library Package is available to type Measurement elements. | P2 |

Sources: https://www.omg.org/spec/UAF/1.2/UAFML/PDF, https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://www.omg.org/spec/UAF/1.2

### 4.24.4 Relationships and special behavior

UAF relationships are stereotyped UML/SysML Dependencies, Abstractions, Connectors, InformationFlows and ItemFlows. Their source and target kinds are constrained by UAFML metaconstraints.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-909 | The system shall restrict each UAF relationship stereotype to the source and target stereotypes that UAFML permits (for example Exhibits from a capable element to a Capability, MapsToCapability from an activity to a Capability, Implements from a ResourceArchitecture or ServiceArchitecture to an OperationalArchitecture or ActualEnterprisePhase) [unverified]. | Try to draw Exhibits from a Capability to an OperationalPerformer; the connector is refused or validation reports it. | P2 |
| FR-LANG-910 | The Quick Linker on UAF elements shall offer only the UAF relationships and new-element combinations allowed for that source stereotype [unverified]. | Drag the Quick Linker from an OperationalPerformer; Exhibits to a new Capability is offered; Mitigates is not. | P2 |
| FR-LANG-911 | UAF exchanges (OperationalExchange, ServiceExchange, ResourceExchange, StrategicExchange) shall be realized as SysML ItemFlows on connectors between roles, and the exchanged item shall be selectable from the matching ExchangeItem kinds. | Draw an OperationalConnector between two OperationalRoles and add an OperationalExchange carrying an OperationalExchangeItem; the item is shown on the connector. | P2 |
| FR-LANG-912 | Changing a UAF element or relationship in one view shall update every other view that shows it, since views share one repository element. | Rename a Capability on an St-Tx diagram; the St-Cn and St-Tr views show the new name. | P2 |
| FR-LANG-913 | UAF Parameters and Constraints views shall support SysML parametric constraints for computing operational, service, resource and personnel constraints (Parametric simulation engine owned by the simulation chapter). | Create an Op-Ct view with a ConstraintBlock bound to Measurements; it can be passed to the parametric simulation. | P4 |
| FR-LANG-914 | Security Constraints shall be linkable to external XACML access-control policy files [unverified]. | Attach an XACML file to a SecurityConstraint; the link opens the file. | P2 |

Sources: https://www.omg.org/spec/UAF/1.2/UAFML/PDF, https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf

### 4.24.5 Model patterns

The Model Builder holds one documented pattern per UAF viewpoint/view. Each pattern ships with documentation covering an overview, diagrams and visualizations, elements and connectors, usage scenarios, discussion, workspace layouts, references and useful tools.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-915 | The system shall provide Model Builder pattern groups 'UAF Architecture Management', 'UAF Summary and Overview', 'UAF Strategic', 'UAF Operational', 'UAF Services', 'UAF Personnel', 'UAF Resources', 'UAF Security', 'UAF Projects', 'UAF Standards', 'UAF Actual Resources', 'UAF Motivation', 'UAF Information' and 'UAF Parameters', each holding a pattern per view of that viewpoint. | Open the Model Builder with the UAF Perspective; all fourteen groups are listed and expand to their views. | P2 |
| FR-LANG-916 | Each UAF pattern shall show documentation with the sections Overview, Diagrams and Visualizations, Elements and Connectors, Usage Scenarios, Discussion, Workspace Layouts, References and Useful Tools, plus an example image of the generated diagram and Browser structure. | Select the Strategic Motivation pattern; all sections and the example image are shown. | P2 |
| FR-LANG-917 | Applying a UAF pattern shall create a Package with the view's diagram, example elements and connectors carrying the correct UAF stereotypes. | Apply the Capability Map (St-Tx) pattern; a Package with Capability elements and a Strategic Taxonomy diagram is created. | P2 |
| FR-LANG-918 | The UAF Perspective shall also include the SysML 1.5 Model Builder pattern sets (project structures, Requirements, Use Case, Activity, Block Definition, Internal Block, Parametric and StateMachine diagrams, libraries and model elements), without the OpenModelica case studies. | Open the Model Builder under UAF; SysML pattern groups are present and no OpenModelica group is shown. | P2 |
| FR-LANG-919 | The system shall ship a UAF 1.2 example model replicating the OMG Search and Rescue sample problem, including an architecture traceability view (Block Definition based) linking an ArchitecturalDescription to Operational, Resource and Service Architectures that implement an ActualEnterprisePhase [unverified]. | Open the example; the traceability diagram shows three architectures with "implements" dependencies to the Actual Enterprise Phase. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.24.6 Notation and EA-specific rendering

UAF views use SysML frames and notation as the standard requires. Colors and icons follow EA's UAF technology.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-920 | Each UAF view shall render with the diagram frame of its underlying SysML diagram kind, and each UAF element shall use the SysML/UML notation of the metaclass it extends, with its UAF stereotype label. | Open an Rs-Sr view; it shows an ibd-style frame; parts show as SysML part boxes with UAF stereotype labels. | P2 |
| FR-LANG-921 | UAF elements shall use per-domain fill colors in EA (for example operational elements purple, resource elements orange, service elements pink, as seen in the guide's traceability example) [unverified]. | Place an OperationalArchitecture, ResourceArchitecture and ServiceArchitecture; they show distinct domain colors. | P2 |
| FR-LANG-922 | UAF diagrams shall support diagram legends, filters and notes as for other EA diagrams. | Add a legend to a UAF diagram and apply a diagram filter; both work. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://www.omg.org/spec/UAF/1.2/UAFML/PDF

## 4.25 DoDAF, MODAF, NAF and DNDAF coverage

EA does not ship separate technologies for DoDAF, MODAF, the NATO Architecture Framework (NAF) or the Canadian DND/CF Architecture Framework (DNDAF). It covers them through UPDM (DoDAF and MODAF) and through UAF, which the OMG built as the common framework for DoDAF, MODAF and NAF. The UAF guide mentions DNDAF only as one of the frameworks whose Systems domain the UAF Resources views replace.

### 4.25.1 Framework coverage

This group sets out how each defence framework is supported.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-923 | The system shall support DoDAF architecture modeling through UPDM, offering both the DoDAF Framework diagram and the DoDAF 2 viewpoint pattern groups (AV, CV, DIV, OV, PV, SvcV, StdV, SV). | Apply 'DoDAF Framework' and one pattern from each DoDAF group; all are created without error. | P2 |
| FR-LANG-924 | The system shall support MODAF 1.2 architecture modeling through UPDM, offering the MODAF Framework diagram and the MODAF view pattern groups (AV, AcV, OV, SOV, StV, SV, TV). | Apply 'MODAF Framework' and one pattern from each MODAF group. | P2 |
| FR-LANG-925 | The system shall support DoDAF-compliant modeling through UAF 1.2, letting the user produce DoDAF-equivalent views from UAF views as the UAF standard maps them (for example DoDAF CV-2 from Strategic Taxonomy) [unverified]. | Build an St-Tx view and label it as the DoDAF CV-2 equivalent; the content matches the DoDAF view definition. | P2 |
| FR-LANG-926 | The system shall support NATO Architecture Framework (NAF 4) modeling through UAF 1.2, with the NAF view mapping taken from UAF Appendix A (Traceability) [unverified]. | Using the UAF Appendix A table, build one NAF view (for example NOV-2 via Op-Cn); the UAF view holds all the required content. | P2 |
| FR-LANG-927 | The system shall support DNDAF needs only through UAF views (in particular the Resources views, which replace the Systems domain of DoDAF, NAF, MODAF and DNDAF) and shall not provide a separate DNDAF technology. | The MDG Technologies list has no DNDAF entry; DNDAF system content can be modeled in Rs-xx views. | P2 |
| FR-LANG-928 | The system shall list UAF in the MDG product list as "formerly Unified Profile for DoDAF and MODAF (UPDM)", keeping both technologies installed so that UPDM models stay editable while new work uses UAF. | Open a UPDM model and a UAF model in the same session; both edit normally. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/unified-architecture-framework.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/updm.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-based-systems-engineering.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://www.omg.org/spec/UAF/1.2

## 4.26 Data modeling (Information Engineering)

Data modeling covers conceptual, logical and physical models of information. EA implements it through its built-in UML Profile for Data Modeling (stereotyped Classes, attributes and operations on the Data Modeling diagram, an extended Class diagram) and through an integrated Entity Relationship Diagram MDG Technology based on Chen's notation. It appears under the Perspectives `Database Engineering > Database Engineering` and `Database Engineering > Entity Relationships` (Perspective group "Information Engineering" in the 'New Diagram' dialog: 'Information Engineering > Database Models'). The Database Builder, DDL generation, schema import, database compare and transformations belong to the engineering chapter; only language-level hooks are listed here.

### 4.26.1 Data model types

EA distinguishes three levels of data model. A Conceptual model (also called a Domain model) may be drawn as an Entity Relationship diagram or a UML Class model; a Logical model refines it with platform-independent UML attributes and generic types; a Physical model uses the Data Modeling profile with DBMS-specific types and keys. The levels are linked by ordinary traceability and by transformations.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-929 | The system shall support Conceptual data models drawn either as Entity Relationship diagrams or as UML Class diagrams, without requiring a DBMS assignment. | Create an Entity Relationship diagram and a Class diagram with two related concepts each; both save and reopen with no DBMS set and no validation error. | P2 |
| FR-LANG-930 | The system shall support Logical data models as UML Class models whose attributes carry platform-independent names and generic data types. | Create Classes 'Customers' and 'Customer Addresses' with attributes typed with generic types; no DBMS property is required. | P2 |
| FR-LANG-931 | The system shall support Physical data models as Data Modeling diagrams whose Tables carry a DBMS, DBMS-specific column types, Primary Keys and Foreign Keys. | Create a Data Modeling diagram with two «table» Classes for PostgreSQL, add typed columns and a PK and FK; the diagram shows both Tables with the FK relationship. | P2 |
| FR-LANG-932 | The system shall allow trace relationships between elements of conceptual, logical and physical models. | Draw a Trace connector from a physical «table» to a logical Class and from that Class to a conceptual Entity; the relationships appear in the Traceability view of each element. | P2 |
| FR-LANG-933 | The system shall provide a hook to transform a Logical (PIM) Class model into a Physical model for the default DBMS (the "DDL" transformation), including join tables for many-to-many associations and FK-based handling of Generalizations; the engine is specified in the transformation chapter. | Run the DDL transformation on a two-Class logical model with a many-to-many Association; the target Package receives «table» Classes and a join table (engine behaviour verified in the transformation chapter). | P3 |
| FR-LANG-934 | The system shall provide a hook to transform Entity Relationship diagrams into Data Modeling diagrams and back, using transformation templates specified in the transformation chapter. | Invoke the ERD-to-Data-Model transformation on an ERD Package; a Data Modeling diagram with «table» elements is produced. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

### 4.26.2 Technology, Perspectives and model patterns

Database models are created from Model Builder patterns, one per supported DBMS, plus an Entity Relationship pattern. Each pattern creates a ready-made workspace structure.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-935 | The system shall provide the Perspectives 'Database Engineering > Database Engineering' and 'Database Engineering > Entity Relationships', each restricting the New Diagram dialog, Toolbox and Model Builder to data modeling content. | Select each Perspective; the New Diagram dialog offers Data Modeling (resp. Entity Relationship) diagrams and the Model Builder shows the Database Engineering pattern group. | P2 |
| FR-LANG-936 | The system shall provide a Model Builder Database Engineering pattern for each supported DBMS: DB2, Firebird, MS Access, MS SQL Server (including Express and Azure SQL Database), MariaDB, MySQL, Oracle, PostgreSQL, SQLite, Informix, Ingres, InterBase, Sybase ASA and Sybase ASE, plus an Entity Relationship Diagram pattern. [unverified: exact per-DBMS pattern list in 17.2] | Open the Model Builder in the Database Engineering Perspective; one pattern per listed DBMS and one ERD pattern is listed and each can be applied. | P2 |
| FR-LANG-937 | The system shall provide All and None buttons in the Database Engineering pattern list that select or clear every DBMS pattern and the Entity Relationship pattern. | Click All; every checkbox in the group is set. Click None; all are cleared. | P2 |
| FR-LANG-938 | The system shall create, for each applied DBMS pattern, a summary diagram, a Report Specification Artifact on that diagram, a Logical model Package and a Physical model Package. | Apply the PostgreSQL pattern; the Browser shows the summary diagram with the Report Specification Artifact and the Logical and Physical Packages. | P2 |
| FR-LANG-939 | The system shall create, inside the Physical model Package of a DBMS pattern, a predefined sub-Package per object type supported by that DBMS (such as Tables, Views, Procedures, Functions, Sequences, Queries and Connections), into which new database objects are filed automatically. | Apply the Oracle pattern and add a View through the Database Builder; the View is placed in the Views sub-Package. | P2 |
| FR-LANG-940 | The system shall stereotype the root Package of a pattern-created data model «Database» (shown in the Database Builder as a data model, "Data Model" stereotype) and store on it the Tagged Values DBMS, DefaultOwner and DefaultConnection. [unverified: whether the stereotype name is «Database» or «DataModel»; the guide uses both] | Inspect the root Package of an applied pattern; it carries the stereotype and the Tags DBMS (set to the pattern DBMS), DefaultOwner and, after a Connection is set as default, DefaultConnection. | P2 |
| FR-LANG-941 | The system shall apply the data model's DBMS and DefaultOwner Tagged Values automatically to every new database object created in that data model. | Create a Table in a data model whose DBMS is MySQL and DefaultOwner is 'app'; the new Table has database type MySQL and Owner 'app'. | P2 |
| FR-LANG-942 | The system shall set the connector notation of every Data Modeling diagram created by a Database Engineering pattern to IDEF1X. | Open a diagram created by a DBMS pattern; its 'Connector Notation' property is IDEF1X. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.26.3 Data Modeling diagram and Toolbox

The Data Modeling diagram is an extended UML Class diagram. Opening it activates the 'Data Modeling' Toolbox pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-943 | The system shall provide a 'Data Modeling' diagram type, listed under 'Information Engineering > Database Models' > 'Extended' in the New Diagram dialog, defined as an extension of the UML Class diagram. | Create a diagram of type Data Modeling; it opens and the 'Data Modeling' Toolbox pages are shown. | P2 |
| FR-LANG-944 | The system shall provide a 'Data Modeling' Toolbox page containing the element items Table, View, Procedure, Sequence, Function, SQL Query and Database Connection, and the connector item Association (Foreign Key relationship). [unverified: additional generic items such as Package, Note or Dependency on the same page] | Open a Data Modeling diagram and search 'Data Modeling' in Find Toolbox Item; all listed items are present and each creates the stereotyped element described in this section. | P2 |
| FR-LANG-945 | The system shall make Data Modeling element and connector items available through the Toolbox Shortcut menu and the Quick Linker on Data Modeling diagrams. | Right-click on empty diagram space; the shortcut menu lists Table and View. Drag the Quick Linker from one Table to another; an Association (FK) is offered. | P2 |
| FR-LANG-946 | The system shall set the default connector notation of a newly created Data Modeling diagram (not created from a pattern) to Information Engineering. | Create a Data Modeling diagram from the New Diagram dialog; its 'Connector Notation' property shows Information Engineering. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

### 4.26.4 Database object stereotypes

The UML Profile for Data Modeling maps each relational construct onto a stereotyped UML element or feature. The stereotype names are fixed facts that other tools and DDL templates depend on.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-947 | The system shall represent a database Table as a UML Class with stereotype «table». | Drag Table onto a Data Modeling diagram; the new element is a Class whose stereotype is 'table'. | P2 |
| FR-LANG-948 | The system shall represent a Table column as a UML attribute of a «table» Class with stereotype «column», and shall not allow the column editor to change that stereotype. | Add a column through the Columns editor; the attribute stereotype is 'column' and the stereotype field is not editable there. | P2 |
| FR-LANG-949 | The system shall represent a Primary Key as a UML operation of a «table» Class with stereotype «PK». | Create a Primary Key constraint; the Table gains an operation stereotyped 'PK' whose parameters are the involved columns. | P2 |
| FR-LANG-950 | The system shall represent a Foreign Key as a UML operation with stereotype «FK» on the child Table together with an Association connector stereotyped «FK» between the child and parent Tables. | Create a Foreign Key between two Tables; an «FK» operation appears on the child and an «FK» Association links the Tables. | P2 |
| FR-LANG-951 | The system shall represent an Index, a Unique Constraint, a Check Constraint and a Table Trigger as UML operations of a «table» Class with stereotypes «index», «unique», «check» and «trigger» respectively. | Add one constraint of each type on the Constraints/Indexes tab; the Table shows four operations with those stereotypes. | P2 |
| FR-LANG-952 | The system shall create a new Table constraint with the default name 'constraint n' (n a counter) and the default type 'index', and shall allow its type to be changed to Primary Key, Foreign Key, Index, Unique, Check or Trigger. | Add a constraint by Ctrl+N; it is named 'constraint1' with type index; change type to unique and the operation stereotype becomes «unique». | P2 |
| FR-LANG-953 | The system shall require Primary Key, Foreign Key, Index and Unique constraints to have at least one assigned column. [unverified: exact enforcement point] | Try to save a Unique constraint with no assigned columns; the system reports that a column is required. | P2 |
| FR-LANG-954 | The system shall support a non-clustered Primary Key option for DBMSs that distinguish clustered and non-clustered keys. [unverified: storage as Tagged Value or property] | Set a SQL Server PK to non-clustered; the setting persists on the «PK» operation. | P2 |
| FR-LANG-955 | The system shall represent a database View as a UML Class with stereotype «view», whose SQL definition may omit the 'CREATE VIEW name AS' clause. | Create a View and enter only a SELECT statement as its definition; the definition is stored unchanged. | P2 |
| FR-LANG-956 | The system shall record View dependencies both as Dependency connectors from the View to Tables or Views and as a comma-separated list in the View's 'parents' Tagged Value, and shall list both sources in the View's 'Dependencies' list. | Draw a Dependency from View V to Table T and set parents='U'; the SQL Object Editor Dependencies list shows T and U. | P2 |
| FR-LANG-957 | The system shall represent a stored Procedure as a UML Class with stereotype «procedure» and a database Function as a UML Class with stereotype «function». | Drag Procedure and Function from the Toolbox; their stereotypes are 'procedure' and 'function'. | P2 |
| FR-LANG-958 | The system shall represent a Sequence as a UML Class with stereotype «dbsequence». | Drag Sequence from the Toolbox; the element stereotype is 'dbsequence'. | P2 |
| FR-LANG-959 | The system shall support operation containers: a Class stereotyped «functions», «procedures» or «sequences» whose operations are automatically stereotyped «func», «proc» or «sequ» respectively, with only that one operation stereotype allowed per container. | Stereotype a Class 'procedures', press F10 and add 'sp_AddOrder'; the operation stereotype is 'proc'. | P2 |
| FR-LANG-960 | The system shall provide a dedicated maintenance dialog for an operation container titled 'Database <Structure> container: <Classname>' with a list, Name, Notes and '<Structure> definition' fields, opened by F10 on the container. | Select a «functions» Class and press F10; the dialog lists functions and allows 'Add New Function'. | P2 |
| FR-LANG-961 | The system shall represent an SQL Query as an Artifact element with stereotype «sqlquery» that stores one SQL statement. | Drag SQL Query from the Toolbox; an Artifact stereotyped 'sqlquery' is created and its statement persists. | P2 |
| FR-LANG-962 | The system shall represent a Database Connection as an Artifact element with stereotype «database connection», supporting the connection types MS Access, Firebird, SQLite, Native Connection and ODBC. | Drag Database Connection onto a diagram and open it; the properties dialog offers the five connection types. | P2 |
| FR-LANG-963 | The system shall represent an Oracle Package as a UML Class with stereotype «package» holding two operations named 'Specification' and 'Body' whose complete SQL text is stored in each operation's code (Initial Code) field. | Create such a Class with both operations and code text; reopen the model and the code text is intact. | P2 |
| FR-LANG-964 | The system shall store a Table's database type (DBMS) as an element property that controls the Owner display, the validation rules, the list of column data types and the DDL template set. | Change a Table from MySQL to Oracle; the column type drop-down now lists Oracle types. | P2 |
| FR-LANG-965 | The system shall prevent adding columns to a Table that has no DBMS assigned. | Create a Table outside a data model with no default DBMS and open the Columns editor; adding a column is refused with an explanatory message. | P2 |
| FR-LANG-966 | The system shall store a Table's owner or schema in the Tagged Value 'Owner' and expose it as the 'Owner' field on a 'Table Detail' page of the Table properties. | Type 'sales' in Owner on Table Detail; the Tags list shows Owner=sales. | P2 |
| FR-LANG-967 | The system shall accept MySQL table options as Tagged Values named Type, ENGINE, CHARACTER SET, CHARSET and COLLATE on a «table». | Add ENGINE=InnoDB to a MySQL Table; the tag persists and is available to DDL generation. | P2 |
| FR-LANG-968 | The system shall accept Oracle table, index and constraint options as Tagged Values named CACHE, DBVERSION, FREELISTS, GRANT <owner>, INITIAL, INITRANS, LOGGING, MAXEXTENTS, MAXTRANS, MINEXTENTS, MONITORING, OWNER, PARALLEL, PCTFREE, PCTINCREASE, PCTUSED, SYNONYMS, TABLESPACE and TEMPORARY. | Add TABLESPACE=MY_TABLESPACE to an Oracle Table and to one of its «index» operations; both tags persist. | P2 |
| FR-LANG-969 | The system shall accept a 'LengthType' Tagged Value with values CHAR or BYTE on Oracle character columns. | Add LengthType=CHAR to a VARCHAR2 column; the tag persists. | P2 |
| FR-LANG-970 | The system shall apply DDL Name Templates (repository-level) with macros %tablename%, %columnname%, %primarytablename%, %foreigntablename% and %foreignkeyname% to name automatically created Primary Key, Unique Constraint, Foreign Key and Foreign Key Index constraints. | Set the PK template to 'PK_%tablename%' and create a PK on Table 'account'; the constraint is named 'PK_account'. | P2 |
| FR-LANG-971 | The system shall provide hooks for Generate DDL, Import DB Schema, Import DDL Script, Database Compare and Execute DDL on data models; these engines are specified in the database engineering chapter. | Right-click a data model in the Database Builder; the commands are present (behaviour verified in the database engineering chapter). | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

### 4.26.5 Data modeling notations and display settings

EA offers three connector notations for data models (the same connectors drawn three ways) plus several display settings for database objects. Exact shape rendering is owned by the rendering chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-972 | The system shall provide a diagram-level 'Connector Notation' property with the values UML 2.1, Information Engineering and IDEF1X, applying to the same underlying connectors. | On a Data Modeling diagram switch Connector Notation between the three values; the FK Association is redrawn each time without any model change. | P2 |
| FR-LANG-973 | The system shall render Information Engineering notation with crow's-foot cardinality end markers derived from connector multiplicities, following EA's rendering. | Set an FK Association to 1 to 0..*; in IE notation the child end shows the zero-or-many crow's foot and the parent end the one-only marker. | P2 |
| FR-LANG-974 | The system shall render IDEF1X notation for relationship ends derived from connector multiplicities, following EA's rendering. | Switch the same diagram to IDEF1X; the child end shows the IDEF1X filled-dot marker and no crow's feet. | P2 |
| FR-LANG-975 | The system shall render UML 2.1 notation showing multiplicity labels at connector ends. | Switch to UML 2.1; the connector shows '1' and '0..*' labels. | P2 |
| FR-LANG-976 | The system shall provide a diagram 'Use Stereotype Icons' setting (default True) that shows database objects with a small stereotype icon in the top-right corner instead of the stereotype name label. | Toggle Use Stereotype Icons off; Tables show '«table»' text instead of the icon. | P2 |
| FR-LANG-977 | The system shall provide a diagram 'Show Data Model Owner' setting (default True) that displays database object names as '{Owner.}ObjectName'. | Set Owner 'sales' on Table 'orders'; the diagram shows 'sales.orders'; clear the setting and 'orders' is shown. | P2 |
| FR-LANG-978 | The system shall provide a 'Show Attribute Detail' column display option with values 'Name Only' (default) and 'Name and Type'. | Switch to Name and Type; each column shows its data type after the name. | P2 |
| FR-LANG-979 | The system shall provide a 'Show Parameter Detail' constraint display option with values 'None', 'Type Only' (default), 'Name Only' and 'Full Details' controlling how involved columns appear in constraint operations. | Set Full Details; PK_account shows its involved column name and type. | P2 |
| FR-LANG-980 | The system shall provide a global 'Show <<column>> stereotype' preference (default True) that hides the «column» stereotype label above Table columns when cleared. | Clear the preference; Tables no longer show the «column» label. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

### 4.26.6 Entity Relationship Diagrams (Chen notation)

The ERD MDG Technology provides an Entity Relationship diagram type based on Chen's building blocks: entities as rectangles, attributes as ellipses joined to their entity, and relationships as diamond-shaped connectors. It is available in the Corporate, Unified and Ultimate editions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-981 | The system shall provide an 'Entity Relationship' diagram type in the New Diagram dialog under the Entity Relationships Perspective. | Create an Entity Relationship diagram; the 'Entity Relationship Diagrams' Toolbox page opens. | P2 |
| FR-LANG-982 | The system shall provide an 'Entity Relationship Diagrams' Toolbox page with the element items Entity, Attribute and N-ary Association and the connector items Connector, Relationship, Disjoint and Overlapping. | Search 'Entity Relationship Diagrams' in Find Toolbox Item; the seven items are listed and each creates its construct. | P2 |
| FR-LANG-983 | The system shall offer the ERD elements and relationships through the Toolbox Shortcut menu and the Quick Linker on Entity Relationship diagrams. | Drag the Quick Linker from an Entity to another Entity; Relationship is offered; from Entity to Attribute, Connector is offered. | P2 |
| FR-LANG-984 | The system shall render an Entity as a rectangle and an Attribute as an ellipse connected to its Entity, following EA's Chen notation rendering. | Place an Entity with two Attributes linked by Connector; the diagram shows a rectangle and two ellipses. | P2 |
| FR-LANG-985 | The system shall render a Relationship connector with a diamond shape at its middle, with cardinality taken from the SourceRole and TargetRole 'Multiplicity' properties. | Draw a Relationship between two Entities with multiplicities 1 and N; a diamond appears mid-line and the ends show 1 and N. | P2 |
| FR-LANG-986 | The system shall support 'Bend Line at Cursor' on a Relationship connector to limit the stretch of the diamond-shaped connector. | Right-click a Relationship and choose Bend Line at Cursor; a bend point is inserted and the diamond is drawn on the shortened segment. | P2 |
| FR-LANG-987 | The system shall allow the Connector item between an Entity and an Attribute and between two Attributes (composite attributes). | Draw Connector from Attribute 'Address' to Attribute 'Street'; the connection is accepted. | P2 |
| FR-LANG-988 | The system shall provide a boolean Tagged Value 'isWeakEntity' on Entity that, when true, marks it as a weak entity and renders it with EA's weak-entity (double rectangle) notation. [unverified: double-border rendering] | Set isWeakEntity=true; the Entity border is drawn as a double rectangle. | P2 |
| FR-LANG-989 | The system shall provide an 'attributeType' Tagged Value on Attribute with the values 'normal', 'primary key', 'multi-valued' and 'derived', rendered respectively as a plain ellipse, underlined name, double ellipse and dashed ellipse. [unverified: rendering per value] | Set each value in turn; the ellipse rendering changes accordingly. | P2 |
| FR-LANG-990 | The system shall provide a 'commonDataType' Tagged Value on Attribute selecting a common data type, including the value 'na', and a 'dbmsDataType' Tagged Value that is available only when commonDataType is 'na' and lists user-defined DBMS types from Database Datatypes. | Set commonDataType=na; dbmsDataType becomes editable and offers the custom types defined in Settings > Reference Data > Database Datatypes. | P2 |
| FR-LANG-991 | The system shall provide an N-ary Association element for unary many-to-many recursive and ternary relationships and for relationships that own attributes, always placed at the target end of its connectors. | Draw Relationship connectors from three Entities to one N-ary Association; each connector has the N-ary Association as target. | P2 |
| FR-LANG-992 | The system shall provide a boolean 'isRecursive' Tagged Value on N-ary Association marking a many-to-many recursive relationship. | Set isRecursive=true; the tag persists and the element remains valid with a single participating Entity. | P2 |
| FR-LANG-993 | The system shall provide on Relationship the Tagged Values 'isWeak' (boolean, identifying relationship) and 'Participation' with values 'partial' and 'total', rendered with EA's double-diamond and double-line notation respectively. [unverified: rendering] | Set isWeak=true and Participation=total; the diamond is doubled and the total end is drawn with a double line. | P2 |
| FR-LANG-994 | The system shall provide Disjoint and Overlapping connectors expressing specialization between a super-class Entity and sub-class Entities, carrying the same Participation tag. [unverified: Participation tag on Disjoint/Overlapping] | Draw Disjoint from two sub-Entities to a super-Entity; the connectors render with EA's disjoint marker. | P2 |
| FR-LANG-995 | The system shall model associative entities as an N-ary Association owning Attributes. [unverified: no separate Associative Entity item exists in 17.2] | Connect an Attribute to an N-ary Association with Connector; the model accepts it. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf

## 4.27 ArcGIS geodatabase profile

The ArcGIS MDG Technology implements a UML Profile for ArcGIS (developed with CSIRO mappings) for designing Esri geodatabase schemas for the ArcGIS 10.x tool suite. It provides ArcGIS diagrams, Toolbox pages, a model Pattern, ArcGIS-specific datatypes, Quick Linker rules, import and export of the Geodatabase XML Workspace document, and a validation script. It appears under the Perspective `Database Engineering > ArcGIS` (also described as the Geospatial group) and through 'Specialize > Technologies > ArcGIS'. It is available in the Professional, Corporate, Unified and Ultimate editions.

### 4.27.1 Technology and model pattern

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-996 | The system shall provide an ArcGIS MDG Technology enabled by default, with a 'Specialize > Technologies > ArcGIS' menu and a 'Specialize > ArcGIS' Package context submenu. | Right-click a Package; the Specialize > ArcGIS submenu lists Import ArcGIS Workspace XML, Export to ArcGIS Workspace XML, Validate ArcGIS Model, Set Coordinate System and Show or Hide ArcGIS System Fields. | P2 |
| FR-LANG-997 | The system shall provide an ArcGIS model Pattern in the Model Builder (Database Engineering group) creating an «ArcGIS» workspace Package structure that includes a Package named 'Spatial References' with a diagram. | Apply the ArcGIS pattern; the Browser shows the workspace Package and the Spatial References Package with its diagram. | P2 |
| FR-LANG-998 | The system shall provide an ArcGIS diagram type whose default Toolbox is the ArcGIS Core Toolbox. | Create an ArcGIS diagram; the Core pages are shown. | P2 |
| FR-LANG-999 | The system shall provide ArcGIS-specific datatypes (Esri field types) for Field attributes. [unverified: exact datatype names] | Edit a Field attribute's type; the drop-down lists ArcGIS field types such as esriFieldTypeString. | P2 |
| FR-LANG-1000 | The system shall offer Quick Linker choices on ArcGIS elements limited to valid ArcGIS connections. | Quick-link from a Point Feature Class to a Coded Value Domain; only connectors allowed by the profile are listed. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/geospatial-models.pdf

### 4.27.2 Toolbox pages

The ArcGIS Core Toolbox has five pages (Domains, Features and Tables, Network Features, Raster, Workspace); two further Toolboxes, 'ArcGIS Geometric Network' and 'ArcGIS Topology', serve the respective diagrams. The guide lists the items grouped as Packages, Elements, Relationships and Attributes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1001 | The system shall make the ArcGIS Toolboxes findable as 'ArcGIS Core', 'ArcGIS Geometric Network' and 'ArcGIS Topology' via Find Toolbox Item (Ctrl+Shift+3). | Search each name; the corresponding Toolbox opens. | P2 |
| FR-LANG-1002 | The system shall provide the Package items ArcGIS Workspace, ArcGIS Schema View, Feature Dataset, Geometric Network, Raster Dataset and Topology. | Drag each item onto an ArcGIS diagram; a Package with the matching stereotype («ArcGIS», «ArcGISSchemaView», «FeatureDataset», «GeometricNetwork», «RasterDataset», «Topology») is created. | P2 |
| FR-LANG-1003 | The system shall provide the element items Abstract Class, Coded Value Domain, Concrete Class, MultiPatch, Multipoint, Point, Polygon, Polyline, Range Domain, Raster Band, Raster Catalog, Raster StorageDef, Spatial Reference, Subtype and Table (Object Class). [unverified: exact stereotype spelling for Domain, Raster and ObjectClass items] | Drag each item; Classes stereotyped «CodedValueDomain», «MultiPatch», «Multipoint», «Point», «Polygon», «Polyline», «RangeDomain», «RasterBand», «RasterCatalog», «RasterStorageDef», «SpatialReference», «Subtype», «ObjectClass», an unstereotyped abstract Class and an unstereotyped concrete Class are created. | P2 |
| FR-LANG-1004 | The system shall provide the connector items Association, Connectivity Rule (Edge-Edge), Connectivity Rule (Edge-Junction), Dependency, Generalization, Relationship Class (Association form), Relationship Class (Association Class form), Relationship Rule, Subtype and Topology Rule. [unverified: stereotype spelling of the connectivity and subtype connectors] | Drag each connector between valid elements; the connectors carry stereotypes «ConnectivityRule», «RelationshipClass», «RelationshipRule», «Subtype» and «TopologyRule» where applicable. | P2 |
| FR-LANG-1005 | The system shall provide the attribute items Attribute Index, Domain Coded Value, Field, Spatial Index, Subtype Field and TopologyMembership, each dropped onto a Class to create a stereotyped attribute («AttributeIndex», «DomainCodedValue», «Field», «SpatialIndex», «SubtypeField», «TopologyMembership»). | Drop Field onto a Point Class; a «Field» attribute is added. | P2 |
| FR-LANG-1006 | The system shall group Domains items (Coded Value Domain, Range Domain, Domain Coded Value) on a 'Domains' page, Feature Class and Table items on a 'Features and Tables' page, Geometric Network and Topology Packages on a 'Network Features' page, Raster items on a 'Raster' page and Workspace, Schema View and Spatial Reference items on a 'Workspace' page. [unverified: exact allocation of each item to a page] | Open ArcGIS Core; each page shows its group of items. | P2 |
| FR-LANG-1007 | The system shall provide on the 'ArcGIS Topology' Toolbox the items Topology Rule and TopologyMembership, and on the 'ArcGIS Geometric Network' Toolbox the edge and junction Feature Classes plus both Connectivity Rule connectors. [unverified: full item lists of these two Toolboxes] | Open each Toolbox; the named items are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf

### 4.27.3 Stereotypes, containment and tagged values

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1008 | The system shall allow a «FeatureDataset» Package only directly under an ArcGIS Workspace Package and never under another Feature Dataset, while allowing ordinary sub-Packages inside it. | Try to drop Feature Dataset into a Feature Dataset; it is refused. A plain sub-Package is accepted. | P2 |
| FR-LANG-1009 | The system shall allow Tables (Object Classes) to be modeled inside a Feature Dataset even though ArcGIS forbids it. | Place a Table in a Feature Dataset; no error is raised during modeling. | P2 |
| FR-LANG-1010 | The system shall treat a Concrete Class with no stereotyped ancestor as an ArcGIS Table (Object Class). | Create an unstereotyped Concrete Class; validation and export treat it as a Table. | P2 |
| FR-LANG-1011 | The system shall create Classes from the 'Abstract Class' item with the UML Abstract property set to True and allow a geometry stereotype or «ObjectClass» to be set on them for inheritance by concrete descendants at any depth. | Create Abstract Class 'Building' stereotyped «Point» and concrete 'House' generalizing it; House is treated as a Point Feature Class. | P2 |
| FR-LANG-1012 | The system shall inherit geometry stereotypes only from abstract ancestors, never from concrete Classes, and shall treat inheritance from more than one geometry-stereotyped abstract Class as a modeling error. | Make a concrete Class inherit from two abstract Classes stereotyped «Point» and «Polygon»; validation reports an error. | P2 |
| FR-LANG-1013 | The system shall give a Tagged Value on a concrete Class precedence over the same tag on an inherited abstract Class. | Set a tag on both; the concrete value is the effective one. | P2 |
| FR-LANG-1014 | The system shall hide system-assigned «AttributeIndex», «SpatialIndex» and «RequiredField» attributes on newly created ArcGIS elements and provide 'Show or Hide ArcGIS System Fields' to toggle them on the selected elements only, disabled when nothing is selected. | Select a new Point and run the command; the system fields appear; run it again and they hide; with no selection the command is grayed. | P2 |
| FR-LANG-1015 | The system shall provide a 'SpatialReference' Tagged Value on Feature Datasets and Feature Classes that links dynamically to a «SpatialReference» Class. | Set SpatialReference on a Polygon to 'SR1'; renaming SR1 updates the displayed value. | P2 |
| FR-LANG-1016 | The system shall provide a 'DefaultSpatialReference' Tagged Value on the ArcGIS Workspace Package that applies to all Feature Datasets and Feature Classes lacking their own SpatialReference. | Set DefaultSpatialReference and leave a Point without SpatialReference; export uses the default. | P2 |
| FR-LANG-1017 | The system shall provide a boolean 'HasZ' Tagged Value on Feature Classes for storing three-dimensional data. | Set HasZ=true; the tag persists and is exported. | P2 |
| FR-LANG-1018 | The system shall provide 'ClusterTolerance' and 'ZClusterTolerance' Tagged Values on «Topology» Packages. | Set both values; they persist and are exported. | P2 |
| FR-LANG-1019 | The system shall provide XYRank and ZRank Tagged Values (range 1 to 50) on a «TopologyMembership» attribute named after its Topology Package. [unverified: range enforcement at entry] | Add TopologyMembership named 'T1' to a Polygon and set XYRank=5; the value persists; entering 60 is rejected. | P2 |
| FR-LANG-1020 | The system shall provide a 'TopologyRuleType' Tagged Value on «TopologyRule» connectors selecting the ArcGIS topology rule type. [unverified: list of allowed values] | Set TopologyRuleType to a rule such as 'Must Not Overlap'; it persists. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf

### 4.27.4 Coordinate systems

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1021 | The system shall provide a 'Set Coordinate System' dialog on «SpatialReference» elements listing predefined ArcGIS Geographic and Projected coordinate systems in an expandable hierarchy. | Right-click a Spatial Reference and choose Specialize > ArcGIS > Set Coordinate System; the two hierarchies are shown and a system can be selected. | P2 |
| FR-LANG-1022 | The system shall, on selection of a coordinate system, write default values for its Well Known Text and associated properties (resolution, precision, tolerances, XYTolerance) into Tagged Values of the «SpatialReference» element, including the WKT tag with its full text in the tag note. | Select 'WGS 1984 Australian Centre for Remote Sensing Lambert'; the WKT tag and the tolerance tags are filled. | P2 |
| FR-LANG-1023 | The system shall provide a 'Set Vertical Coordinate System' dialog from the 'Vertical Coordinate' field and store the choice in the VCSWKT and VCSWKID Tagged Values. | Choose a vertical system; VCSWKT and VCSWKID are filled. | P2 |
| FR-LANG-1024 | The system shall ship an ArcGIS coordinate system catalog that is original data compiled from public Esri/EPSG definitions. [unverified] | Inspect the installed catalog; it contains WKT strings for at least the EPSG geographic and projected systems listed by ArcGIS 10. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf

### 4.27.5 Connectivity, relationship and topology rules

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1025 | The system shall model an Edge-Junction connectivity rule as a binary «ConnectivityRule» Association between one edge element and one junction element (or Subtypes of them), with cardinality from the end Multiplicity fields and an optional 'Default' role name. | Draw the connector between a Polyline and a Point inside a Geometric Network Package and set Target Role 'Default'; the rule is accepted. | P2 |
| FR-LANG-1026 | The system shall model an Edge-Edge connectivity rule as an N-ary Association joining two edge elements and any number of junction elements, using a Directed Association from the 'from' edge to the N-ary element, using only the target multiplicity when both ends are set and requiring exactly one junction connection marked 'Default'. | Build the rule with two Polylines and two Points, mark one junction Default; validation passes; remove Default and validation reports an error. | P2 |
| FR-LANG-1027 | The system shall require all elements of a connectivity rule to reside in the same «GeometricNetwork» Package. | Place one junction outside the network Package; validation reports an error. | P2 |
| FR-LANG-1028 | The system shall model a Relationship Rule as a «RelationshipRule» Association that refines a «RelationshipClass» between the same Feature Classes or Tables (or their Subtypes), ignored on export when no such Relationship Class exists and required to have cardinalities compatible with it. | Draw a Relationship Rule with no Relationship Class; export logs that it was ignored. | P2 |
| FR-LANG-1029 | The system shall enforce for «Topology» Packages that they exist only inside a «FeatureDataset», that several may exist per Feature Dataset, that a Feature Class participates in at most one Topology and never in both a Topology and a Geometric Network. | Add the same Polygon to two Topology Packages; validation reports an error. | P2 |
| FR-LANG-1030 | The system shall allow «TopologyRule» connectors between two Feature Classes, two Subtypes, a Feature Class and a Subtype, or from a Feature Class or Subtype to itself. | Draw a self-loop Topology Rule on a Polygon; it is accepted. | P2 |
| FR-LANG-1031 | The system shall generate default XYRank and ZRank values on export for Feature Classes in a Topology that have no TopologyMembership attribute. | Export a Topology whose Point has no membership attribute; the XML contains ranks for it. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf

### 4.27.6 Import, export and validation hooks

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1032 | The system shall import an ArcGIS Geodatabase XML Workspace document into a selected Package via 'Publish > Model Exchange > Import > ArcGIS' with options Filename, Create Diagrams, Hide System-Level ArcGIS Fields on Diagrams (enabled only with Create Diagrams), Strip GUIDs (always on), Write Log File (writing '<file>_import.log' beside the source) and View XML. | Import a sample workspace with Create Diagrams on; Packages, stereotyped Classes and Class diagrams are created and the log file exists. | P3 |
| FR-LANG-1033 | The system shall export an «ArcGIS» workspace or «ArcGISSchemaView» Package to Geodatabase XML Workspace via 'Export to ArcGIS Workspace XML' with options Filename, XML Type 'ArcGIS', Format XML Output, Write Log File and View XML, flattening Feature Dataset sub-Packages and moving Tables to root level. | Export a workspace containing a Table inside a Feature Dataset; the XML places the Table at root and contains no sub-Package level. | P3 |
| FR-LANG-1034 | The system shall export inherited fields of Abstract Classes into each concrete Feature Class and add missing system fields OBJECTID, Shape, Shape_Length and Shape_Area as needed. | Export 'House' inheriting 'StreetAddress'; the XML for House contains StreetAddress and OBJECTID. | P3 |
| FR-LANG-1035 | The system shall export an «ArcGISSchemaView» Package as a partial schema containing elements of all Packages reachable by Dependency connectors (direct or indirect, drawn or not), plus referenced Abstract Class fields and Coded Value Domains, excluding Relationship Classes to non-included elements and logging them. | Export a schema view depending only on Feature Dataset A whose Point inherits from a Class in B; the XML includes the inherited fields but not other contents of B. | P3 |
| FR-LANG-1036 | The system shall require 'Export XMI' permission for ArcGIS export when security is enabled, and require at least one Spatial Reference or emit Unknown Spatial Reference for unreferenced elements. | Export with no Spatial Reference; the XML uses the Unknown type. | P3 |
| FR-LANG-1037 | The system shall provide 'Validate ArcGIS Model' on an «ArcGIS» workspace Package that runs a validation script against built-in ArcGIS rules and writes errors and warnings to an 'ArcGIS Model Validation' tab of the System Output window, where double-clicking a line selects the offending element or attribute in the Browser. | Validate a workspace containing a Feature Class in two Topologies; an error line appears and double-clicking it selects the Class. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/arcgis.pdf, https://pro.arcgis.com/en/pro-app/latest/help/data/geodatabases/overview/what-is-a-geodatabase-xml-workspace-document-.htm

## 4.28 Geography Markup Language (GML)

The GML MDG Technology implements a UML Profile for the OGC Geography Markup Language 3.3 (with generation also for 3.2.1, ISO 19136). It provides a GML diagram type, GML Toolbox pages, Toolbox Shortcut and Quick Linker entries and generation of GML Application Schemas. It appears under the Perspective `Information Exchange > Geographic GML` and 'Specialize > Technologies > GML', in the Professional, Corporate, Unified and Ultimate editions.

### 4.28.1 Diagram type and Toolbox pages

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1038 | The system shall provide a 'GML' diagram type in the New Diagram dialog whose default Toolbox is the GML Toolbox, findable as 'GML' in Find Toolbox Item. | Create a GML diagram; the GML pages open. | P2 |
| FR-LANG-1039 | The system shall provide a 'GML Element' Toolbox page with the items FeatureType, Type, DataType, CodeList, Union and Enumeration, creating Classes stereotyped «FeatureType», «Type», «DataType», «CodeList», «Union» and «Enumeration». | Drag each item; the stereotype matches the item name. | P2 |
| FR-LANG-1040 | The system shall provide a 'GML Package' Toolbox page with the items ApplicationSchema and Leaf, creating Packages stereotyped «ApplicationSchema» and «Leaf», where Leaf may only be created under an Application Schema. [unverified: enforcement mode] | Drag Leaf outside an Application Schema; it is refused or flagged. | P2 |
| FR-LANG-1041 | The system shall provide a 'GML Relationship' Toolbox page with the items Generalization, Association, Aggregation, Composition, Association Class, Attribute Property and Association Role Property. | Open the page; the seven items are listed. | P2 |
| FR-LANG-1042 | The system shall allow Generalization only between Feature Types, between DataTypes and Unions, and between Types, and at most one Generalization per element. | Draw a second Generalization from a FeatureType; it is refused or flagged. | P2 |
| FR-LANG-1043 | The system shall provide «Property» stereotyped attributes (Attribute Property) typed by a property type or simple type, and «Property» stereotyped Association ends (Association Role Property) typed by a property type. [unverified: stereotype name «Property»] | Drop Attribute Property onto a FeatureType; a «Property» attribute is created. | P2 |
| FR-LANG-1044 | The system shall offer GML elements and relationships through the Toolbox Shortcut menu and Quick Linker. | Quick-link between two FeatureTypes; Association and Generalization are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/gml.pdf, https://www.ogc.org/standards/gml/

### 4.28.2 Tagged values and configuration files

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1045 | The system shall store on «ApplicationSchema» and «Leaf» Packages the Tagged Values xsdDocument (target file name), targetNamespace and xmlns (namespace prefix), editable both in the Tags tab and in the generation dialog. | Enter Filename, Namespace and Prefix in Package Details; the three tags carry the values. | P2 |
| FR-LANG-1046 | The system shall include the contents of a «Leaf» Package with empty xsdDocument in the schema of the nearest ancestor Package whose xsdDocument is set. | Leave a Leaf's xsdDocument empty and generate; its classes appear in the parent's .xsd. | P3 |
| FR-LANG-1047 | The system shall provide a boolean 'asDictionary' Tagged Value on «CodeList» that causes export of a separate 'CodeList_<classname>.xml' dictionary file. | Set asDictionary=true and generate; the dictionary file is written to the output directory. | P3 |
| FR-LANG-1048 | The system shall read user-editable configuration files GMLClassMapping.xml (ISO/TC 211 Class to GML type mappings), GMLNamespaces.xml (namespaces of those Classes) and GMLStereotypes.xml (stereotype aliases honored by the generator) from a GML configuration folder. | Add an alias 'Feature' for «FeatureType» in GMLStereotypes.xml; a Class stereotyped «Feature» is generated as a feature type. | P3 |
| FR-LANG-1049 | The system shall allow import of the ISO/TC 211 harmonized UML model from XMI as reusable Classes for GML models. | Import the ISO/TC 211 XMI; its Classes can type FeatureType properties. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/gml.pdf

### 4.28.3 Application Schema generation hook

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1050 | The system shall provide 'Generate GML Application Schema' on an «ApplicationSchema» Package with fields Source Package, Directory, GML Version (3.3 or 3.2.1), XML Encoding, Ignore Element and Property Visibility, Stylesheet, the list of Application Schemas with checkboxes and Package Details, and buttons Generate and View Schema; the generator itself is specified in the schema engineering chapter. | Generate for GML 3.2.1; an .xsd is written per checked Package (engine verified in the schema engineering chapter). | P3 |
| FR-LANG-1051 | The system shall treat an Association Class as a separate Association and Class when generating GML 3.2.1, and as an association class only for GML 3.3. | Generate the same model for both versions; the 3.2.1 output contains separate declarations. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/gml.pdf

## 4.29 XML Schema (XSD) profile and Schema Composer profiles

EA's UML Profile for XSD (an adaptation of the profile in "Modeling XML Applications with UML") refines Class models into W3C XML Schema 1.0 constructs through the 'XML Schema' Toolbox pages; unstereotyped Class models are mapped by default rules. Schema Composer profiles describe message subsets of a core model for the technologies CIM, NIEM, UBL, UPCC (CCTS) and Generic. Perspective: `Software Engineering > XML Schema`. Generation, import and the Schema Composer engine belong to the schema engineering chapter.

### 4.29.1 XSD diagram and Toolbox

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1052 | The system shall provide 'XML Schema' Toolbox pages, findable as 'XML Schema' in Find Toolbox Item and usable on UML Class diagrams, with the items Schema, Element, Attribute, Attribute Group, Complex Type, Simple Type, Group, Any, Any Attribute, Union, Model Group and Enum. [unverified: further generic items such as Association, Generalization on the same page] | Open the pages on a Class diagram; the twelve items are listed. | P2 |
| FR-LANG-1053 | The system shall create, from the Schema item, a Package stereotyped «XSDschema» with a child Class diagram, after showing the 'XSD schema Properties' dialog with fields Schema Name, Target Namespace, Prefix, Default Namespace, Schema File and XMLNS (prefix/namespace list with New and Delete). | Drag Schema onto a Class diagram and fill the dialog; an «XSDschema» Package with a child diagram is created and the values persist. | P2 |
| FR-LANG-1054 | The system shall hold schema-wide defaults of an «XSDschema» Package as Tagged Values that individual constructs may override, including targetNamespace, targetNamespacePrefix, version, elementFormDefault, attributeFormDefault, modelGroup, memberNames, anonymousRole, anonymousType and schemaLocation. [unverified: complete tag list] | Inspect a new «XSDschema» Package's Tags; the listed tags exist. | P2 |
| FR-LANG-1055 | The system shall create a Global Element as a Class stereotyped «XSDtopLevelElement» via the 'XSD element Properties' dialog with fields Name, Type (built-in type, typed name or browsed classifier), Nested complexType, Nested simpleType, Value, Default/Fixed and Annotation, the Type and Nested options being mutually exclusive and the Nested options available only on creation. | Drag Element onto the diagram and tick Nested complexType; an «XSDcomplexType» child Class is created and Type is disabled. | P2 |
| FR-LANG-1056 | The system shall enforce that a Global Element has no attributes, is never the source of an Association, may be the target of an Association from a Complex Type or Group, is never the target of a Generalization and has at most one Generalization to a Complex Type or Simple Type. | Draw an Association from a Global Element; it is refused. | P2 |
| FR-LANG-1057 | The system shall create a Local Element as an attribute stereotyped «XSDelement» when Element is dropped onto an «XSDcomplexType», «XSDgroup» or Model Group Class. | Drop Element onto a Complex Type; an «XSDelement» attribute is added. | P2 |
| FR-LANG-1058 | The system shall create a Global Attribute as a Class stereotyped «XSDtopLevelAttribute» (Type limited to simple types, optional Nested simpleType, Default/Fixed value). | Drag Attribute onto the diagram; an «XSDtopLevelAttribute» Class is created. | P2 |
| FR-LANG-1059 | The system shall create a Local Attribute as an attribute stereotyped «XSDattribute» when Attribute is dropped onto an «XSDcomplexType» or «XSDattributeGroup» Class. | Drop Attribute onto an Attribute Group; an «XSDattribute» attribute is added. | P2 |
| FR-LANG-1060 | The system shall create an Attribute Group as a Class stereotyped «XSDattributeGroup» that may contain only «XSDattribute» attributes and Simple Type Classes and can be referenced from Complex Types. | Drop Element onto an Attribute Group; it is refused. | P2 |
| FR-LANG-1061 | The system shall create a Complex Type as a Class stereotyped «XSDcomplexType» with fields Name, Model Group (sequence, choice, all), MinOccurs (default 1), MaxOccurs (default 1, 'unbounded' allowed), Annotation, Abstract and Mixed. | Create a Complex Type with Model Group 'choice' and MaxOccurs 'unbounded'; the values persist. | P2 |
| FR-LANG-1062 | The system shall allow a Complex Type to contain «XSDelement» and «XSDattribute» attributes and child complexTypes, to be the source of Associations to Complex Types, Simple Types, Attribute Groups, Groups and Model Groups, and to have at most one Generalization to a Complex Type or Simple Type. | Add a second Generalization from a Complex Type; it is refused. | P2 |
| FR-LANG-1063 | The system shall create a Simple Type as a Class stereotyped «XSDsimpleType» with Type, a Restriction or List choice and Annotation, the restriction facets being Tagged Values, and enforce that it has no XSD attributes or child Classes, is never an Association source and has at most one Generalization to another Simple Type. [unverified: facet tag names] | Create a Restriction Simple Type on xs:string; facet tags such as length and pattern are available. | P2 |
| FR-LANG-1064 | The system shall create a Group as a Class stereotyped «XSDgroup» containing only «XSDelement» attributes, referenceable from Complex Types. | Drop Attribute onto a Group; it is refused. | P2 |
| FR-LANG-1065 | The system shall create Any as a Class stereotyped «XSDany» (xs:any wildcard) and Any Attribute as an attribute stereotyped «XSDany» allowed only on Complex Type and Attribute Group Classes. | Drop Any Attribute onto a Group; it is refused; onto a Complex Type it is accepted. | P2 |
| FR-LANG-1066 | The system shall provide the namespace and processContents properties for Any and Any Attribute. [unverified: field names] | Open the XSD any Properties dialog; Namespace and Process Contents fields exist. | P2 |
| FR-LANG-1067 | The system shall create a Union as a Class stereotyped «XSDunion» with a list of Member Types, which has no child Classes or XSD attributes, is never an Association source, may be an Association target from a Complex Type and a Generalization target from a Simple Type. | Create a Union with two Member Types; both are listed in its properties. | P2 |
| FR-LANG-1068 | The system shall create a Model Group as a Class stereotyped «XSDsequence» (default), «XSDchoice» or «XSDall», whose attributes and associations are added to the model group of its owners, with owner Tagged Values such as memberNames propagating to its children. | Create a Model Group, change its kind to choice; its stereotype becomes «XSDchoice». | P2 |
| FR-LANG-1069 | The system shall create an Enumeration from the Enum item as an element stereotyped «enumeration» with a base Type and a comma-separated Values field whose values become attributes, without child Classes or XSD attributes and with at most one Generalization to a Simple Type. | Enter 'A,B,C' as Values; three attributes A, B and C are created. | P2 |
| FR-LANG-1070 | The system shall not provide constructs for appinfo, field, key, keyref, notation, redefine, selector, substitutionGroup and unique, and Classes in an XSD model shall have no operations. | Search the XML Schema Toolbox; none of these constructs is offered. | P2 |
| FR-LANG-1071 | The system shall apply the default UML-to-XSD mappings to unstereotyped Classes (Package to schema with include/import by targetNamespace, Class to root element plus complexType with sequence, attribute to element with min/maxOccurs from multiplicity defaulting to 1, Association role to element, single inheritance to extension, Enumeration to string restriction), while stereotypes and Tagged Values override them; the generator is specified in the schema engineering chapter. | Generate XSD from the abstract Employee example; output matches these mappings (verified in the schema engineering chapter). | P3 |
| FR-LANG-1072 | The system shall provide hooks for Generate XSD, Generate Global Element, Import XSD, XSL transformation and XML Validation; these are specified in the schema engineering chapter. | The Develop > Schema Modeling ribbon lists the commands. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://www.w3.org/TR/xmlschema-1/

### 4.29.2 Schema Composer profiles (language level)

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1073 | The system shall store Schema Composer profiles of two types, 'Schema' (generates XSD, RDFS or JSON) and 'Model Transform' (generates a UML sub-model), each bound to one technology. | Create a Schema profile and a Transform profile; each lists its technology and type. | P3 |
| FR-LANG-1074 | The system shall offer the Schema Composer technologies Common Information Model (CIM), National Information Exchange Model (NIEM), Universal Business Language (UBL), UPCC (CCTS UN/CEFACT Naming and Design Rules) and Generic. | Click New > Schema; the technology list shows the five entries. | P3 |
| FR-LANG-1075 | The system shall allow a script assigned to a Schema Composer profile to translate MDG Technology names, UML profile names and stereotypes (TranslateStereotype function) so that extended profiles are mapped onto core technology stereotypes. | Assign a script mapping 'ABIE' to 'XXX ABIE'; the transformed sub-model uses the mapped stereotype. | P4 |
| FR-LANG-1076 | The system shall import CIM-specific XML Schema and CIM RDFS XML through the Schema Importer into a Schema-type Composer profile after validating against a reference Package. | Import a CIM XSD; a Schema profile appears in the Schema Composer. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf

## 4.30 WSDL 1.1 profile

The WSDL MDG Technology models W3C Web Services Description Language 1.1 documents with stereotyped Packages, Classes, Interfaces and Components on Class diagrams, using the 'WSDL' Toolbox page. It appears under `Software Engineering > WSDL`. Generation and import are engineering hooks.

### 4.30.1 Model structure and Toolbox

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1077 | The system shall provide a 'WSDL' Toolbox page with the items Namespace, Message, Message Part, Port Type, Port Type Operation, Binding, Service and WSDL (Document). [unverified: exact item labels] | Search 'WSDL' in Find Toolbox Item; the page lists the eight items. | P2 |
| FR-LANG-1078 | The system shall create, from the Namespace item, a «WSDLnamespace» Package after the 'WSDL Namespace Properties' dialog (WSDL Package Name, Target Namespace) with the sub-Packages Types, Messages, PortTypes, Bindings and Services, each with a diagram, an Overview diagram linking them and one «WSDL» Document Component. | Drag Namespace and confirm; the full structure appears expanded in the Browser and a Package diagram opens with the template. | P2 |
| FR-LANG-1079 | The system shall represent XSD types used by the service with «XSDelement», «XSDsimpleType» and «XSDcomplexType» elements placed on the Types diagram from the XML Schema Toolbox. | Drop a Complex Type on the Types diagram; it can type a Message Part. | P2 |
| FR-LANG-1080 | The system shall create a WSDL Message as a Class stereotyped «WSDLmessage» (Name, Documentation) only under the Messages Package, with a unique name within the namespace. [unverified: enforcement mode] | Create two Messages with the same name; a warning is raised. | P2 |
| FR-LANG-1081 | The system shall create a Message Part as an attribute of a «WSDLmessage» Class typed by an XSD built-in type or an «XSDelement», «XSDcomplexType» or «XSDsimpleType» from any Package, and recast any other attribute added to a Message as a Message Part. | Add a plain attribute to a Message; it becomes a Message Part. | P2 |
| FR-LANG-1082 | The system shall create a Port Type as an Interface stereotyped «WSDLportType» only under the PortTypes Package, with unique names. | Drag Port Type onto the PortTypes diagram; a «WSDLportType» Interface is created. | P2 |
| FR-LANG-1083 | The system shall create a Port Type Operation as a UML operation of a «WSDLportType» with Operation Type OneWay, Request-Response, Solicit-Response or Notification, Input and Output (each with Name, Message, Documentation; Input disabled for Notification, Output disabled for OneWay) and a Faults list (default name 'Fault<n>'), exposing the messages as operation parameters. | Create a OneWay operation; the Output section is disabled and the input message appears as a parameter. | P2 |
| FR-LANG-1084 | The system shall create a Binding as a Class stereotyped «WSDLbinding» only under the Bindings Package with fields Name, PortType, Protocol (SOAP or HTTP), Transport (SOAP only, default 'http://schemas.xmlsoap.org/soap/http'), Style (SOAP only), Verb (HTTP only: GET or POST) and Documentation. | Set Protocol HTTP; Transport and Style disable and Verb enables. | P2 |
| FR-LANG-1085 | The system shall, on saving a new Binding, add its Port Type to the Bindings diagram, draw a Realization from the Binding to it and copy all Port Type operations into the Binding as Binding Operations; re-creating the Realization shall refresh them via the 'Overrides & Implementations' dialog. | Save a Binding for a Port Type with two operations; the Realization and two Binding Operations appear. | P2 |
| FR-LANG-1086 | The system shall provide Binding Operation details Operation Name (read-only), Action (SOAP), Style (SOAP), Location (HTTP), Documentation and per-message parameter details Use, Encoding Style, Namespace, Parts, Header and Documentation, disabling fields that do not apply to the protocol or operation type. | Open a Binding Operation of an HTTP binding; Action and Style are grayed. | P2 |
| FR-LANG-1087 | The system shall create a Service as an Interface stereotyped «WSDLservice» only under the Services Package, with Ports (Port Name, Binding, Location, Documentation), and on save add the referenced Bindings to the diagram with an Association to each labeled with the port name. | Add a port 'P1' bound to B1 and save; an Association labeled P1 links the Service to B1. | P2 |
| FR-LANG-1088 | The system shall represent a WSDL Document as a Component stereotyped «WSDL» directly under the «WSDLnamespace», with Name, File Name, Documentation, XMLNS list and a checklist of Services to include; several Documents may share a namespace. | Add a second WSDL Document selecting a different Service; both persist. | P2 |
| FR-LANG-1089 | The system shall provide hooks for Generate WSDL (Develop > Schema Modeling > Export WSDL, default encoding UTF-8), Import WSDL (single-file only) and a WSDL model transformation from a UML Interface; these are specified in the schema engineering chapter. | The commands exist on the Develop ribbon. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://www.w3.org/TR/2001/NOTE-wsdl-20010315

## 4.31 Service-oriented modeling (SoaML and SOMF 2.1)

EA supports SOA modeling with several technologies: XSD, XSLT, WSDL 1.1, SoaML, SOMF 2.1, NIEM and MOF. SoaML (OMG Service oriented architecture Modeling Language, version 1.0.1) and SOMF 2.1 (Service-Oriented Modeling Framework by Michael Bell) are MDG Technologies integrated with the installer, appearing under `Software Engineering > SoaML` and `Software Engineering > Service Oriented SOMF 2.1`. SoaML is available in the Corporate, Unified and Ultimate editions.

### 4.31.1 SoaML

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1090 | The system shall provide the diagram types 'SoaML Component' and 'SoaML Sequence' in the New Diagram dialog. | Create one of each; each opens its own Toolbox set. | P2 |
| FR-LANG-1091 | The system shall provide a Toolbox set per SoaML diagram type, findable as 'SoaML Component' and 'SoaML Sequence', in which the last five SOA-specific pages are identical. | Compare both Toolbox sets; the final five pages list the same items. | P2 |
| FR-LANG-1092 | The system shall provide the SoaML element stereotypes Participant, Agent, ServiceInterface, ServiceContract, ServicesArchitecture, ParticipantArchitecture, MessageType, Attachment, Capability, ServicePoint (Service), RequestPoint (Request), Port, Property, Collaboration, CollaborationUse, Consumer, Provider and Milestone. [unverified: exact item set and labels on EA pages] | Create one element of each from the Toolbox; each carries the SoaML stereotype. | P2 |
| FR-LANG-1093 | The system shall provide the SoaML relationships ServiceChannel, Expose, CollaborationUse role bindings and Realization/Usage of ServiceInterfaces. [unverified] | Connect a ServicePoint to a RequestPoint with ServiceChannel; it is accepted. | P2 |
| FR-LANG-1094 | The system shall create ports on Participants typed by ServiceInterfaces, with ServicePoint ports offering the provided interface and RequestPoint ports the conjugate (required) interface. [unverified: auto-display of interfaces] | Add a ServicePoint typed by ServiceInterface 'Order'; the port shows a provided-interface lollipop for 'Order'. | P2 |
| FR-LANG-1095 | The system shall offer SoaML elements and relationships in the Toolbox Shortcut menu and Quick Linker. | Quick-link from a Participant; SoaML relationships are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://www.omg.org/spec/SoaML/1.0.1/PDF

### 4.31.2 SOMF 2.1

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1096 | The system shall provide the eleven SOMF 2.1 diagram types Conceptual, Analysis, Cloud Computing, Logical Design Relationship, Logical Design Composition, Business Integration, Conceptual Architecture, Asset Utilization, Transaction, Transaction Directory and Reference Architecture. | Open the New Diagram dialog in the SOMF Perspective; all eleven types are listed and each creates a diagram. | P2 |
| FR-LANG-1097 | The system shall provide, for each SOMF diagram type, one or more Toolbox pages with the SOMF asset elements (such as Atomic Service, Composite Service, Service Cluster, Cloud, Consumer, Service Pattern) and the SOMF relationships for that discipline (such as Aggregated, Coupled, Decoupled, Bound, Unbound, Transferred, Intersected, Overlapped, Subtracted and Contained). [unverified: exact item names per page] | Open the Toolbox of a Logical Design Relationship diagram; SOMF relationship items are present. | P2 |
| FR-LANG-1098 | The system shall render SOMF elements and connectors with the SOMF 2.1 symbols as drawn by EA. [unverified] | Place Atomic Service and Composite Service; each renders with its SOMF glyph. | P2 |
| FR-LANG-1099 | The system shall offer SOMF entries in the Toolbox Shortcut menu and Quick Linker. | Quick-link between two services on a Conceptual diagram; SOMF relationships are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

## 4.32 NIEM (National Information Exchange Model)

EA supports NIEM 2.1 through a dedicated NIEM 2.1 technology, and NIEM 3.x, 4.x and 5.0 through an implementation of the OMG NIEM-UML 1.1 profile (Common, PIM, PSM and Model Package Description profiles), with downloadable Reference Models (NIEM 3.0, 3.1, 4.0, 5.0), NIEM IEPD Types, IEPD starter models and Schema Composer subsetting. It appears under the Perspective `Information Exchange > NIEM`.

### 4.32.1 Diagram types and patterns

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1100 | The system shall provide the NIEM diagram types Model Package Description (MPD), Platform Independent Model (PIM) and Platform Specific Model (PSM), plus a NIEM IEPD diagram. [unverified: IEPD diagram as distinct type] | Create one of each from the New Diagram dialog; each opens its Toolbox. | P2 |
| FR-LANG-1101 | The system shall provide Model Builder patterns 'NIEM n.n Reference Model' (3.0, 3.1, 4.0, 5.0), 'NIEM n IEPD Types' and 'NIEM n IEPD Starter Model' under 'Information Exchange > NIEM' ('NIEM 3, 4 and 5'). | Apply 'NIEM 5.0 Reference Model' and 'NIEM 5 IEPD Starter Model'; a ReferenceModel Package with niem-core and domain Packages and an IEPD Package with PIM content are created. | P2 |
| FR-LANG-1102 | The system shall create, with the IEPD starter model, an MPD diagram containing the MPD element (IEPD instance), its namespaces and files, an IEPD-Exchange Package and a Schema Composer artifact 'Schema Composer profile - NIEM 5 subset'. | Apply the starter model; the listed items are present. | P2 |
| FR-LANG-1103 | The system shall provide for NIEM 2.1 a model Pattern producing an IEPD Package with a PIM Package and an MPD diagram whose «ModelPackageDescription» Component must import at least one namespace. [unverified: availability of NIEM 2.1 pattern in 17.2] | Apply the NIEM 2.1 pattern; the MPD Component and PIM Package appear. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://www.omg.org/spec/NIEM-UML/

### 4.32.2 Toolbox pages and stereotypes

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1104 | The system shall make NIEM Toolboxes findable as 'NIEM 3.0 MPD', 'NIEM 3.0 PIM' and 'NIEM 3.0 PSM' (and '<profile> <toolbox>' generally), with PIM and PSM sharing a Common page. | Search each name; the Toolbox opens. | P2 |
| FR-LANG-1105 | The system shall provide the NIEM Common page items AdapterType, AssociationType, AugmentationType, Choice, Documentation, Generalization, List, LocalVocabulary, LocalTerm, MetadataApplication, MetadataType, Namespace, NIEMType (abstract), ObjectType, PrimitiveType, Property, PropertyHolder, References, Representation, Restriction, Union, UnionOf and ValueRestriction. | Open the Common page; all items are present and create the matching stereotype. | P2 |
| FR-LANG-1106 | The system shall restrict «MetadataApplication» to Usage connectors from a «MetadataType» to another «MetadataType» or a Property, «UnionOf» to Usage from a Union to a member DataType, «References» to Realizations between Properties, Classes or Packages, and «Restriction» to Realizations between type definitions. | Draw UnionOf from an ObjectType; it is refused. | P2 |
| FR-LANG-1107 | The system shall provide the NIEM PIM page items Association, AssociationClass, Augments (Realization), InformationModel (Package), RoleOf (AssociationEnd), RolePlayedBy (Generalization) and Subsets (Realization). | Open the PIM page; the seven items are listed. | P2 |
| FR-LANG-1108 | The system shall provide the NIEM PSM page items XSDAnyProperty, XSDDeclaration, XSDProperty, XSDRepresentationRestriction and XSDSimpleContent. | Open the PSM page; the five items are listed. | P2 |
| FR-LANG-1109 | The system shall provide the NIEM MPD Toolbox pages 'Model Patterns', 'Relationships' (Dependency, MPDRelationship, Usage, QualifiedName), 'File Type Usage' (FileType, ApplicationInfo, BusinessRulesArtifact, ConformanceAssertion, ConformanceReport, Documentation, File, IEPSampleXMLDocument, MPDChangeLog, ReadMe, RelaxNGSchema, RequiredFile, SchematronSchema, WantList, XMLCatalog) and 'Schema Document Usage' (XMLSchemaDocument, ExtensionSchemaDocument, ExternalSchemaDocument, ReferenceSchemaDocument, SubsetSchemaDocument). [unverified: Model Patterns page items] | Open the MPD Toolbox; the four pages and listed items are present. | P2 |
| FR-LANG-1110 | The system shall model the IEP Document Element by a «qualifiedName» Usage from a QualifiedNamesType instance (in the ValidityConstraintWithContext slot of an IEPConformanceTargetType instance) to a Property representing an XSD element. | Build the three-step structure; validation accepts it and generation emits the document element in the catalog. | P2 |
| FR-LANG-1111 | The system shall set IEPD instance properties through run-state values (Features > Set Run State, Ctrl+Shift+R) for simple types, and for class-typed properties through nested child Objects named after the property or Associations whose target role name equals the property name. | Nest an IEPConformanceTargetType Object named 'IEPConformanceTarget' under the IEPD instance; generation reads it as that property. | P2 |
| FR-LANG-1112 | The system shall model file usage by Artifacts linked to the IEPD with File Type Usage connectors whose properties (including the 'pathURI' Tagged Value on Usage connectors to InformationModel Packages) set file names and locations in the catalog. | Change pathURI on a Usage; the generated schema path changes accordingly. | P2 |
| FR-LANG-1113 | The system shall model NIEM data as «InformationModel» Packages (subset, extension and exchange namespaces) whose default purpose is a Tagged Value. [unverified: tag name 'defaultPurpose'] | Create an InformationModel Package and set its purpose to 'extension'; the tag persists. | P2 |
| FR-LANG-1114 | The system shall provide for NIEM 2.1 a «ModelPackageDescription» stereotyped Component and NIEM 2.1 PIM, PSM, MPD and Common Toolbox pages. [unverified: 2.1 item lists] | Open the NIEM 2.1 MPD page; a ModelPackageDescription item exists. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://www.omg.org/spec/NIEM-UML/

### 4.32.3 IEPD structure and engineering hooks

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1115 | The system shall require an IEPD instance specification (from the NIEM IEPD Types Package) to drive IEPD generation and report an error when none is selected. | Run Generate NIEM Schema on a Package with no IEPD instance; an error is shown. | P3 |
| FR-LANG-1116 | The system shall provide 'Specialize > Technologies > NIEM > Generate NIEM Schema' on an IEPD instance opening 'Generate NIEM IEPD Schemas' with Directory, NIEM Version (default 5.0; 3 and 4 selectable), IEPD Artifacts checklist (static artifacts, Structures, Catalog), Namespace Schema(s) checklist, Generate and View Schema; the generator is specified in the schema engineering chapter. | Generate a NIEM 5 IEPD; the catalog and namespace schemas are written. | P3 |
| FR-LANG-1117 | The system shall provide 'Generate NIEM 2.1 Schema' on a «ModelPackageDescription» Component with Directory, NIEM Version, MPD Artifacts and Namespace Schema(s). | Run it on a 2.1 MPD; Catalog and Metadata artifacts are listed. | P3 |
| FR-LANG-1118 | The system shall provide 'Import NIEM Schema' and 'Import NIEM 2.1 Schema' with options Package, Directory, Selected File(s), Import referenced XML Schema(s), Skip Schema if Namespace in Model, Create Diagram for XML Schema(s) (NIEM PIM diagram) and Layout created Diagram, reporting progress on a 'NIEM Importer' System Output tab. | Import a NIEM extension schema with referenced schemas; Namespace Packages and PIM diagrams are created. | P3 |
| FR-LANG-1119 | The system shall support creation of NIEM subset namespaces with the Schema Composer ('National Information Exchange Model (NIEM)' schema set, 'NIEM Model Subset' generation target). | Subset niem-core Activity with two attributes; the subset Package contains only those. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://niem.github.io/

## 4.33 Information exchange and business document frameworks (UN/CEFACT, UBL, CIM, SIMF, ODM, AML)

This group covers the framework technologies listed under the `Information Exchange` Perspective group: UML Profile for Core Components (UPCC 2.1 and 3.0, UN/CEFACT CCTS), UMM 2.0 (UN/CEFACT Modeling Methodology), Universal Business Language (UBL 2.1, OASIS), the IEC Common Information Model (CIM, IEC TC 57), SIMF, the OMG Ontology Definition Metamodel (ODM, RDF and OWL) and the OMG Archetype Modeling Language (AML 1.0). The frameworks are deployed through the Model Builder or the Reusable Asset Service.

### 4.33.1 UPCC (Core Components)

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1120 | The system shall provide the UML Profile for Core Components in two versions, UPCC 3.0 (NDR 3.0) and UPCC 2.1 (NDR 2.1), with Model Builder frameworks containing core component and core datatype libraries. | Apply the UPCC 3.0 framework; CCLibrary and CDTLibrary Packages are created. | P2 |
| FR-LANG-1121 | The system shall provide the library Package stereotypes CCLibrary, CDTLibrary, BIELibrary and DOCLibrary for both versions, BDTLibrary for NDR 3.0 and UDTLibrary and QDTLibrary for NDR 2.1. | Create one Package of each; the stereotypes are applied. | P2 |
| FR-LANG-1122 | The system shall provide UPCC Toolbox pages named 'UPCCx - CCLibrary Abstract Syntax', 'UPCCx - DOCLibrary Abstract Syntax', 'UPCCx - CDTLibrary Abstract Syntax', 'UPCCx - BIELibrary Abstract Syntax' (x = NDR version), 'UPCC - BDTLibrary Abstract Syntax' (NDR 3.0), and 'UPCC - UDTLibrary Abstract Syntax' and 'UPCC - QDTLibrary Abstract Syntax' (NDR 2.1), used on UML Class diagrams. | Search each page name; it opens. | P2 |
| FR-LANG-1123 | The system shall provide the UPCC element stereotypes PRIM, ENUM, CDT, BDT, CON, SUP, ACC, BCC, ASCC, ABIE, BBIE, ASBIE, MA and ASMA, and the dependencies basedOn and isEquivalentTo, plus library stereotypes bLibrary, PRIMLibrary and ENUMLibrary. [unverified: complete item list per page in EA] | Create an ABIE basedOn an ACC; the dependency is accepted. | P2 |
| FR-LANG-1124 | The system shall provide Schema Composer hooks to generate BDT, UDT and QDT libraries from CDT types and ABIE content of BIE libraries from CC libraries, and to generate XSD or JSON from DOCLibrary message assemblies. | Generate a BDTLibrary from selected CDTs; the library is filled (engine in the schema engineering chapter). | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://unece.org/trade/uncefact/mainstandards

### 4.33.2 UMM 2.0

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1125 | The system shall provide a UMM 2.0 Profile technology with Model Builder frameworks for the business requirements, choreography and information views. | Apply the UMM 2.0 framework; Packages for the three views are created. | P2 |
| FR-LANG-1126 | The system shall provide the UMM 2.0 view Package stereotypes bRequirementsV, bChoreographyV and bInformationV and their sub-views bDomainV, bPartnerV, bEntityV, bCollaborationRequirementsV, bTransactionRequirementsV, bRealizationV, bCollaborationV, bTransactionV. [unverified] | Create a bChoreographyV Package; the stereotype is applied. | P2 |
| FR-LANG-1127 | The system shall provide the UMM 2.0 element stereotypes BusinessArea, ProcessArea, bProcessUC, bPartner, Stakeholder, bProcess, bEntity, bEntityState, bCollaborationUC, bTransactionUC, AuthorizedRole, bCollaboration, bTransaction, ReqAction, ResAction, bTransactionUse, bCollaborationUse, bRealization, InfEnvelope, and relationships participates, isOfInterestTo, mapsTo and include. [unverified: EA item names] | Create a bTransaction with ReqAction and ResAction partitions; the stereotypes are applied. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://unece.org/trade/uncefact/mainstandards

### 4.33.3 UBL and CIM

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1128 | The system shall provide a UBL framework containing UBL 2.1 Main Document Libraries and UBL 2.1 Common Component Libraries, deployable from the Model Builder. | Apply the UBL framework; the two library groups appear. | P2 |
| FR-LANG-1129 | The system shall support UBL component composition, document composition and schema generation through the Schema Composer with the UBL technology. | Create a UBL Schema profile from an Invoice main document; generation produces an XSD (engine in the schema engineering chapter). | P3 |
| FR-LANG-1130 | The system shall support IEC CIM (IEC 61970/61968, TC 57) models as Schema Composer input and generate CIM profiles as XSD, RDFS, augmented RDFS and JSON. | Create a CIM message profile and generate RDFS; a file is produced (engine in the schema engineering chapter). | P3 |
| FR-LANG-1131 | The system shall offer a CIM framework model via the Model Builder or Reusable Asset Service. [unverified: CIM model distribution channel in 17.2] | Apply the CIM framework; a CIM Package hierarchy is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf, https://docs.oasis-open.org/ubl/os-UBL-2.1/UBL-2.1.html

### 4.33.4 SIMF

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1132 | The system shall provide a SIMF (OMG Semantic Information Modeling for Federation) technology listed in the Information Exchange Perspective group with its model Patterns. | Select the SIMF Perspective; Model Builder lists SIMF patterns. | P2 |
| FR-LANG-1133 | The system shall provide SIMF diagram types, Toolbox pages and stereotypes for conceptual, logical and mapping models as delivered by EA's SIMF technology. [unverified: SIMF content in EA 17.2 not documented in the public guide] | Create a SIMF diagram and place one element from each SIMF Toolbox page. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/cgi-bin/doc?ad/2011-12-10

### 4.33.5 Ontology Definition Metamodel (ODM)

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1134 | The system shall provide an ODM MDG Technology implementing the OMG ODM 1.1 UML profiles for RDF and OWL, with model Patterns, listed as the 'Ontology Definition Metamodel' Perspective in the Information Exchange group. | Select the Perspective; ODM patterns appear in the Model Builder. | P2 |
| FR-LANG-1135 | The system shall provide two ODM Toolbox sets findable as 'ODM': OWL pages for Ontology Definition and Ontology Facts diagrams (with separate 'OWL Relationships' and 'Semantic Relationships' pages) and RDF pages for Resource Definition diagrams. [unverified: exact page and diagram names in 17.2] | Search 'ODM'; the OWL and RDF pages are found. | P2 |
| FR-LANG-1136 | The system shall provide the RDF/RDFS stereotypes RDFSClass, RDFSResource, RDFProperty, RDFSLiteral, RDFSDatatype, RDFStatement, RDFSContainer, RDFBag, RDFSeq, RDFAlt, RDFList, NamedGraph and the relationships RDFSsubClassOf, RDFSsubPropertyOf, RDFType, RDFSDomain, RDFSRange, RDFSseeAlso and RDFSisDefinedBy. [unverified: EA item labels] | Create an RDFSClass and an RDFProperty with RDFSDomain to it; both are accepted. | P2 |
| FR-LANG-1137 | The system shall provide the OWL stereotypes OWLOntology, OWLClass, OWLRestriction, OWLDatatypeProperty, OWLObjectProperty, OWLAnnotationProperty, OWLOntologyProperty, OWLDataRange, OWLAllDifferent and Individual, the property characteristics Functional, InverseFunctional, Symmetric and Transitive, and the restriction kinds allValuesFrom, someValuesFrom, hasValue, cardinality, minCardinality and maxCardinality. [unverified: EA item labels] | Create an OWLObjectProperty marked Transitive and an OWLRestriction someValuesFrom; values persist. | P2 |
| FR-LANG-1138 | The system shall provide the OWL relationships equivalentClass, disjointWith, complementOf, unionOf, intersectionOf, oneOf, equivalentProperty, inverseOf, sameAs, differentFrom, imports, priorVersion, backwardCompatibleWith and incompatibleWith. [unverified: EA item labels] | Draw disjointWith between two OWLClasses; it is accepted. | P2 |
| FR-LANG-1139 | The system shall provide ODM commands to define new namespaces and new labels, and hooks to export OWL/RDF models and import OWL or RDF files as an ODM Package; the import/export engines are specified in the interchange chapter. | Run Import OWL/RDF on a Turtle or RDF/XML file; an ODM Package is created. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/enterprise-architecture.pdf, https://www.omg.org/spec/ODM/1.1/PDF, https://sparxsystems.com/enterprise_architect_user_guide/17.2/odm_commands.html

### 4.33.6 Archetype Modeling Language (AML)

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1140 | The system shall provide an AML MDG Technology implementing OMG AML 1.0 for CIMI-compliant clinical Archetype Models, listed under the Information Exchange Perspective group. | Select the AML Perspective; the AML diagram type is available. | P2 |
| FR-LANG-1141 | The system shall provide an 'AML' diagram type in the New Diagram dialog and an 'Archetype Modeling Language' Toolbox page (findable via Ctrl+Shift+3) with stereotyped UML elements. | Create an AML diagram; the Archetype Modeling Language page opens. | P2 |
| FR-LANG-1142 | The system shall provide stereotypes from the three AML profiles: Reference Model profile (such as ReferenceModel, RMPackage), Constraint Model profile (such as Archetype, ArchetypeSlot, ArchetypeRoot) and Terminology Binding profile (such as ValueSet, ConceptReference, TerminologyBinding). [unverified: exact stereotype names in EA's toolbox] | Create one element of each profile; the stereotypes are applied. | P2 |
| FR-LANG-1143 | The system shall offer AML elements and relationships through the Toolbox Shortcut menu and Quick Linker. | Quick-link from an Archetype; AML relationships are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archetype.pdf, https://www.omg.org/spec/AML/1.0/PDF

## 4.34 User Interaction and Experience (Wireframing)

Wireframing lets a modeler depict how a phone, tablet, desktop dialog or web page looks at a given point in an application's execution. EA delivers it as a set of Diagram Toolbox page groups (Android, Apple iPhone/Tablet, Windows Phone, Dialog and Webpage) that are reachable through the 'Find Toolbox Item' dialog with the terms 'Wireframing', 'Android', 'Apple', 'Dialog', 'Windows Phone' or 'Webpage'. The facilities appear under the Perspective 'UX Design > Wireframes' (perspective group UX Design). The notation is EA-specific: there is no governing standard, and each element is drawn as a stylised picture of the real control whose look is driven by Tagged Values and by a structured property tree on a 'Wireframe' page of the element's Properties dialog.

### 4.34.1 Technology, access and common behaviour

These requirements apply to every wireframing toolbox group.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1144 | The system shall provide a built-in wireframing technology available under the Perspective 'UX Design > Wireframes', whose toolbox page groups are Android, Apple, Windows Phone, Dialog and Webpage. | Select the Perspective; open a User Interface diagram; confirm the five toolbox groups are available. | P2 |
| FR-LANG-1145 | The system shall let the user find each wireframing toolbox page by searching the terms 'Wireframing', 'Android', 'Apple', 'Dialog', 'Windows Phone' or 'Webpage' in the Find Toolbox Item function (default shortcut Ctrl+Shift+3 for the Toolbox). | Search each term; the matching wireframing pages are listed and can be opened. | P2 |
| FR-LANG-1146 | The system shall make the wireframing toolbox pages usable on the User Interface diagram type, so that wireframe elements, Screen elements and UI Control elements can be mixed on one diagram. | Create a User Interface diagram, drop an Android Button and a UI Control; both are created on the same diagram. | P2 |
| FR-LANG-1147 | The system shall open the Properties of a wireframe element either at a top-level 'Wireframe' page (for elements whose rendering is defined by a structured property tree) or at a 'Wireframing' Tagged Value group (for elements whose rendering is defined by Tagged Values). | Double-click a Table element: the Wireframe page opens. Double-click a Button: the Wireframing tags are shown. | P2 |
| FR-LANG-1148 | The system shall provide, on the Wireframe page, a tree editor with Add, Remove, Move Up, Move Down and (where levels exist) Move Left and Move Right (promote or demote) actions and a property panel for the selected node. | On a Menu Bar element, add a sub-option, move it up, demote it, remove it; the diagram updates after closing the dialog. | P2 |
| FR-LANG-1149 | The system shall store the Wireframe page content of an element as an editable XML property and allow the user to edit that XML directly. [unverified] | Edit the XML of a Tree Control to rename a node; the diagram shows the new name. | P2 |
| FR-LANG-1150 | The system shall re-render a wireframe element immediately when one of its controlling Tagged Values changes. | Change a Checkbox 'State' from Unchecked to Checked; the tick appears without reopening the diagram. | P2 |
| FR-LANG-1151 | The system shall support enumerated wireframe Tagged Values whose value list is stored in the tag's notes as a 'Values:' list, and shall let the user add, rename and remove entries of that list so that the drop-down and the rendered items change accordingly. | Edit the 'Values:' list of a Tab Control 'Tabs' tag to add a fourth tab; the element draws four tabs and the drop-down offers four values. | P2 |
| FR-LANG-1152 | The system shall resolve wireframe image references (for example 'Image', 'Selected Image', 'Link Image', 'User Icon', 'Bitmap') by name against the Image Manager and draw the referenced image inside the element. | Type an Image Manager image name into an App Icon 'Image' tag; the icon shows the image. | P2 |
| FR-LANG-1153 | The system shall let the user assign an alternative image to an Image placeholder element so that the actual picture replaces the placeholder. | Assign an alternate image to an Image element; the placeholder cross is replaced by the picture. | P2 |
| FR-LANG-1154 | The system shall provide in each wireframing toolbox group one or more Pattern items that create a ready-made example model structure for the device or screen type. | Drag the Android Phone Pattern onto a diagram; an example phone model is created. | P2 |
| FR-LANG-1155 | The system shall, when a device frame element (phone, tablet, Windows Phone, App Bar) is dropped, prompt for Portrait or Landscape orientation and draw the frame accordingly. | Drop an Android Phone, choose Landscape; the frame is drawn wider than it is tall. | P2 |
| FR-LANG-1156 | The system shall treat device frame elements as containers whose screen area holds the child controls dropped onto it. | Drop a Button inside an Android Phone screen; the Button becomes a child of the phone in the Browser. | P2 |
| FR-LANG-1157 | The system shall prevent elements created within a Windows Phone screen area from being resized or moved beyond the screen borders, while elements created outside the frame may be dragged onto and off the frame. | Try to drag a child Button past the Windows Phone screen edge; it stops at the edge. | P2 |
| FR-LANG-1158 | The system shall support date and time wireframe elements that default to the current system date or time when their Date or Time tag is empty, and shall provide a Today action that resets a fixed date to the system date. | Create a Calendar; it shows today. Set a fixed date, click Today; it reverts. | P2 |
| FR-LANG-1159 | The system shall enforce the fixed-size rules of wireframe elements: Android Calendar, Date Picker and Time Picker cannot be resized, the Clock is resizable only in Analog type, and Rating Control is resizable only horizontally (height follows five uniform stars). | Attempt to resize each element; observe the stated constraints. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.34.2 Android Wireframing toolbox pages

The Android pages model Android phones and tablets. Each row lists one toolbox page with its exact items.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1160 | The system shall provide an Android 'Screen Types' toolbox page with the items Android Phone, Android Tablet and Client Area. | Open the page; the three items are present. | P2 |
| FR-LANG-1161 | The system shall give Android Phone and Android Tablet the Tagged Values MenuButtons (Show, Hide; draws the menu button bar at the bottom) and NotificationBar (Show, Hide; draws the notification bar at the top). | Set MenuButtons to Hide; the bottom bar disappears. | P2 |
| FR-LANG-1162 | The system shall give the Android Client Area the Tagged Values Border Style (Solid, Dashed, None), ScrollbarH (Top, Bottom, <none>) and ScrollbarV (Left, Right, <none>). | Set ScrollbarV to Right; a vertical scrollbar appears on the right edge. | P2 |
| FR-LANG-1163 | The system shall provide an Android 'Composite' toolbox page with the items Expandable List View, Table, Tab Host, Simple List, 2 Lane List, Checklist and Single Choice List. | Open the page; the seven items are present. | P2 |
| FR-LANG-1164 | The system shall render the Expandable List View as a two-level list edited on the Wireframe page, where each group node has Name and Expanded (True, False) and each item node has Name and Selected (True, False). | Set a group Expanded=False; its sub-items are hidden. | P2 |
| FR-LANG-1165 | The system shall render the Android Table with columns, rows and cells edited on the Wireframe page, with Tagged Values Draw Lines (True, False) and Highlight Headers (True, False). | Set Draw Lines=False; cell grid lines disappear. | P2 |
| FR-LANG-1166 | The system shall render the Tab Host with a 'Tabs' Tagged Value selecting the highlighted tab, shall not swap child content when the selected tab changes, and shall draw a scroll icon in the top right corner when not all tabs fit. | Shrink the element; a scroll icon appears. | P2 |
| FR-LANG-1167 | The system shall render the Simple List as a list of Item<n> entries with per-item Name and Selected properties; the 2 Lane List adds a bold item name with a 'Text' description line; the Checklist adds a tick outline per item filled when 'Checked' is True; the Single Choice List adds a radio outline per item filled when 'Selected' is True, showing only the lowest selected item as selected when several are True. | Set two Single Choice items Selected=True; only the lower one is drawn filled. | P2 |
| FR-LANG-1168 | The system shall provide an Android 'Form Widgets' toolbox page with the items Switch, Rating Control, Toggle Button, Progress Bar (Large), Progress Bar (Horizontal), Button, Radio Button, Checkbox, Seek Bar, Keyboard and Spinner. | Open the page; the eleven items are present. | P2 |
| FR-LANG-1169 | The system shall render the Android Switch with a label from the element name and a 'States' Tagged Value whose first two list values are the toggleable positions, ignoring further values; the Toggle Button shall use the same States behaviour without a label. | Edit States values to Yes/No; the Switch draws Yes/No. | P2 |
| FR-LANG-1170 | The system shall render the Android Rating Control as five stars with the 'Rating' Tagged Value giving the number of filled stars. | Set Rating=3; three stars are filled. | P2 |
| FR-LANG-1171 | The system shall render Progress Bar (Large) as the circular Android progress icon and Progress Bar (Horizontal) as a bar with a 'Progress' percentage Tagged Value defaulting to 30. | Create Progress Bar (Horizontal); it shows 30% filled. Set 75; it shows 75%. | P2 |
| FR-LANG-1172 | The system shall render the Android Radio Button with 'State' (Selected, Unselected), Checkbox with 'State' (Checked, Unchecked), Seek Bar with 'Progress' percentage, Keyboard with 'Type' (text QWERTY or numeric) and Spinner with 'Expanded' (True, False) and 'Values' (selected value). | Set Keyboard Type to numeric; a numeric keypad is drawn. | P2 |
| FR-LANG-1173 | The system shall provide an Android 'Text Fields' toolbox page with the items Plain Text (tags Align Text: left, center, right; Multiline: True, False with automatic height growth) and Multiline Text (tags Align Text and a memo 'Text' accepting basic HTML formatting such as <b> and <u>). | Enter '<b>bold</b>' in Multiline Text 'Text'; the word renders bold. | P2 |
| FR-LANG-1174 | The system shall provide an Android 'Image_Media' toolbox page with the items Image, Video Player and Audio Player. | Open the page; the three items are present. | P2 |
| FR-LANG-1175 | The system shall provide an Android 'Time_date' toolbox page with the items Calendar, Date Picker, Time Picker and Clock. | Open the page; the four items are present. | P2 |
| FR-LANG-1176 | The system shall render the Android Calendar and Date Picker with Tagged Values DateFormat (d/m/y, m/d/y, y/m/d, the last not allowed with the calendar shown), ShowCalendar (Calendar default True, Date Picker default False) and ShowSpinners, with the Date Picker also having 'Date'; when ShowCalendar is False the day, month and year spinners are always drawn. | Set ShowCalendar=False on Calendar; spinners in DateFormat order appear. | P2 |
| FR-LANG-1177 | The system shall render the Android Time Picker with '24 Hour View' (True, False) and 'Time' (12-hour entry; '12:00 AM' reverts to system time), and the Clock with '24 Hour View', 'Time' and 'Type' (Analog, Digital). | Set Clock Type=Digital; a digital readout replaces the clock face. | P2 |
| FR-LANG-1178 | The system shall provide an Android 'Patterns' toolbox page with the items Android Phone and Android Tablet, each creating an example model of that device. | Drag each Pattern; an example model is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf

### 4.34.3 Apple iPhone/Tablet Wireframing toolbox pages

The Apple pages model iPhone and iPad screens.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1179 | The system shall provide an Apple 'Screen Types' toolbox page with the items iPad Air, iPad Mini, iPhone 4s, iPhone 5c, iPhone 5s, iPhone 6 and iPhone 6 Plus, each prompting for orientation and each having a 'ShowStatusBar' Tagged Value (Show, Hide). | Drop iPhone 6, set ShowStatusBar=Hide; the status bar disappears. | P2 |
| FR-LANG-1180 | The system shall provide an Apple 'Controls' toolbox page with the items Check Box, Radio Button, Combo Box, Label, List, Table and Image. | Open the page; the seven items are present. | P2 |
| FR-LANG-1181 | The system shall render the Apple Combo Box with 'DropDownState' (Open, Closed) and 'Items' (selected item, list editable in the tag notes), the Label with 'Align Text' and 'Multiline', the List with 'Items' and 'ListType' (Simple, Numbered, Bulleted), and the Table with 'Draw Lines', 'Highlight Headers' and 'Properties' (the table HTML). | Set ListType=Numbered; list items are prefixed with numbers. | P2 |
| FR-LANG-1182 | The system shall provide an 'Apple Controls' toolbox page with the items Address Bar, App Icon, Button, Date/Time Picker, Group List, Keyboard, Loading Icon, Page Control, Search Bar, Segment Control, Spinner Control, Stepper, Switch, Text Field, Title, Toolbar and Tab Bar. | Open the page; the seventeen items are present. | P2 |
| FR-LANG-1183 | The system shall render the Address Bar with an 'Address' tag, the App Icon with 'Image' (Image Manager name) and 'Notification count' (number drawn in a top-right circle), and the Button with 'Button Style' (Normal rounded rectangle, Previous left pennant, Next right pennant) and 'Text Alignment'. | Set Button Style=Previous; a left-pointing pennant is drawn. | P2 |
| FR-LANG-1184 | The system shall render the Apple Date/Time Picker with 'Date', 'Time', 'Expanded' (True draws a calendar section, False a text string) and 'Type' (Date, Time, Date & Time). | Set Type=Time and Expanded=False; only a time string is drawn. | P2 |
| FR-LANG-1185 | The system shall render the Group List from a Wireframe page tree with root property 'Show Groups', group property 'Name', and item properties 'Name', 'Text', 'Text near link', 'Image', 'Is Link' (draws '>'), 'Link Image' and 'Selected'. | Set an item Is Link=True; a '>' appears at its right. | P2 |
| FR-LANG-1186 | The system shall render the Page Control with 'Current page' and 'Pages', the Search Bar with 'DrawStyle' (default app search, web search), 'Placeholder', 'Prompt', 'Scope', 'Show Bookmarks', 'Show Cancel Button', 'Show Scope Bar', 'Show search results' and 'Text alignment', applying all but Placeholder and Text alignment only in the default DrawStyle. | Set Show Scope Bar=True with web DrawStyle; no scope bar appears. Switch to default; it appears. | P2 |
| FR-LANG-1187 | The system shall render the Segment Control with a 'Tabs' tag (three tabs by default) and the Spinner Control with 'Check Selected Item', 'Items', 'Rounded Edges' (Both, Left, Right, None, for docking spinners side by side) and 'Text alignment'. | Set Rounded Edges=Left; only the left corners are rounded. | P2 |
| FR-LANG-1188 | The system shall render the Stepper as a minus/plus control, the Switch with 'DisplayText' and 'State' (first two tag values, default On and Off), the Text Field with 'Border Style' (Rounded Rect, Bezel, Line, None) and 'Text alignment', and the Title as a grey bar with white element-name text. | Set Text Field Border Style=Bezel; a bevelled border is drawn. | P2 |
| FR-LANG-1189 | The system shall render the Toolbar from a Wireframe page list of icons with 'Image' per icon and support 'Separator' items drawn as a vertical bar. | Add a Separator; a vertical bar appears between icons. | P2 |
| FR-LANG-1190 | The system shall render the Tab Bar from a Wireframe page with root properties 'Show Text', 'Background Color', 'Selected Font Color', 'Non Selected Font Color', item properties 'Name', 'Image', 'Selected Image', and an element Tagged Value 'SelectedTab'. | Change SelectedTab; the selected image and font color move to that item. | P2 |
| FR-LANG-1191 | The system shall provide an Apple 'Patterns' toolbox page with the items Apple iPad Air, Apple iPad Mini, Apple iPhone 4s, Apple iPhone 5c, Apple iPhone 5s, Apple iPhone 6 and Apple iPhone 6 Plus. | Drag each Pattern; an example model is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf

### 4.34.4 Windows Phone Wireframing toolbox pages

The Windows Phone pages model a Windows 8.1 Phone.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1192 | The system shall provide a Windows Phone 'Screen Types' toolbox page with the item Windows Phone, prompting for orientation. | Drop the item; choose Portrait; the frame is drawn. | P2 |
| FR-LANG-1193 | The system shall provide a Windows Phone 'Text' toolbox page with the items Text Block and Text Box. | Open the page; both items are present. | P2 |
| FR-LANG-1194 | The system shall render the Text Block using a list of heading styles edited on the Wireframe page (six levels by default, user-extensible) and a 'Header Type' Tagged Value selecting the applied style; the Text Box shall be a bordered single-line non-wrapping text field. | Add a style, select it in Header Type; the text uses its font. | P2 |
| FR-LANG-1195 | The system shall provide a Windows Phone 'Controls' toolbox page with the items Button, Checkbox, Hyperlink Button, Image and Radio Button. | Open the page; the five items are present. | P2 |
| FR-LANG-1196 | The system shall render the Windows Phone Button with 'State' (Normal, Focused, Selected, Disabled), Checkbox with 'Enabled' (True, False) and 'State' (Unchecked, Checked), Radio Button with 'Enabled' and 'State' (Unselected, Selected), and draw disabled controls greyed. | Set Checkbox Enabled=False; it is drawn greyed. | P2 |
| FR-LANG-1197 | The system shall render the Hyperlink Button as underlined text whose state styles (Link, Visited, Hover, user-extensible) are defined on the Wireframe page and selected by a 'State' Tagged Value. | Set State=Visited; the Visited style is applied. | P2 |
| FR-LANG-1198 | The system shall provide a Windows Phone 'Tiles' toolbox page with the items Collection Tile, Image Tile, Peek Tile and Text Tile, all non-resizable, with text drawn in the top half only. | Try to resize a tile; it keeps its size. | P2 |
| FR-LANG-1199 | The system shall support the tile Tagged Values: Collection Tile 'Header', 'Show Back', 'Text' (memo), 'Tile Type'; Image Tile 'Image', 'Text', 'Tile Type'; Peek Tile 'Header', 'Image', 'Show Back', 'Text', 'Tile Type'; Text Tile 'Block Text' (long;short, for example Messages;16, short part limited to 2 characters square or 5 wide), 'Text', 'Tile Type'. | Set Text Tile Block Text 'Messages;16'; '16' is drawn large and 'Messages' small. | P2 |
| FR-LANG-1200 | The system shall provide a 'Windows Phone Controls' toolbox page with the items App Bar, Date Picker, Password Box, Progress Bar, Progress Ring, Search Bar, Slider, Time Picker and Toggle Switch. | Open the page; the nine items are present. | P2 |
| FR-LANG-1201 | The system shall render the App Bar with root property 'Mode' (Mini, Default, Expanded) and child items with 'Name' and 'Type' (SymbolIcon with 'Symbol', FontIcon with 'FontFamily' and hex 'Glyph', BitmapIcon with 'Bitmap', Text, Separator), limited to five icon slots (Separators count) and six text items shown only in Expanded mode. | Add six icons; only five are drawn. Set Mode=Mini; only the expand icon is drawn. | P2 |
| FR-LANG-1202 | The system shall render the Windows Phone Date Picker with 'Date' and 'DateFormat' (d/m/y, m/d/y, y/m/d), the Password Box with 'Password', 'Password Character', 'Reveal Button' (default True) and 'Show Text', the Search Bar with 'Placeholder Text' (default 'Search'), the Slider with 'Fill amount' (1 to 100, default 50), the Time Picker with '24 Hour Display' (default False) and 'Time', and the Toggle Switch with 'State' (On, Off; default Off). | Set Password Box Reveal Button=False; the password is shown masked with the Password Character. | P2 |
| FR-LANG-1203 | The system shall render the Windows Progress Bar as a dot-stage bar and the Progress Ring as the Windows circle of dots. | Drop both; each is drawn in the described form. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf

### 4.34.5 Dialog Wireframing toolbox pages

The Dialog pages model desktop screen dialogs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1204 | The system shall provide a Dialog 'Screen Types' toolbox page with the items Dialog and Client Area. | Open the page; both items are present. | P2 |
| FR-LANG-1205 | The system shall render the Dialog element as a titled window outline with Tagged Values Close Button (default True), Maximize Button (default False), Minimize Button (default False), ScrollbarH (<none>, Bottom, Top; default <none>), ScrollbarV (<none>, Left, Right; default <none>), StatusBar and User Icon (Image Manager name drawn before the title). | Set Maximize Button=True; a maximize icon appears in the title bar. | P2 |
| FR-LANG-1206 | The system shall render the Dialog status bar from its Wireframe page, with root properties Zoombar (default True) and Resize Handle (default True) and ordered segments (defaults 'Label' with Type Text and 'Progressbar' with Type Filled) each having Name, Text and Type (Text, Filled Progress Bar, Block Progress Bar), removing the status bar when all segments and both options are removed. | Remove both segments and set both options False; no status bar is drawn. | P2 |
| FR-LANG-1207 | The system shall give the Dialog Client Area the Tagged Values BorderStyle (Solid, Dashed, None), ScrollbarH (Top, Bottom, <none>) and ScrollbarV (Left, Right, <none>). | Set BorderStyle=Dashed; the border is dashed. | P2 |
| FR-LANG-1208 | The system shall provide a Dialog 'Controls' toolbox page with the items Button, Check Box, Radio Button, Combo Box, Label, List, Table and Image. | Open the page; the eight items are present. | P2 |
| FR-LANG-1209 | The system shall render the Dialog Button with 'State' (Normal, Focused with a highlighted inner border, Selected filled, Disabled with pale text and border). | Set State=Disabled; pale text and border are drawn. | P2 |
| FR-LANG-1210 | The system shall provide a 'Dialog Controls' toolbox page with the items Checkbox List, Format Bar, List View, Status Bar, Toolbar, Audio Player, Calendar, Header, Hyperlink, Menu Bar, Paragraph, Progress Bar, Rating Control, Scrollbar - Horizontal, Scrollbar - Vertical, Tab Control, Text Field, Video Player, Date/Time Picker, Tree Control and Groupbox. | Open the page; the twenty-one items are present. | P2 |
| FR-LANG-1211 | The system shall render the Checkbox List (items with Name and Checked), List View (items with Name, Image and Selected, multiple selection allowed, layout horizontal or vertical by element shape, scroll bar when overflowing), Status Bar (independently placeable copy of the Dialog status bar), Toolbar (items with Name and Image, preset standard icons, 'Separator' drawn as a vertical bar overriding any image) and Format Bar (a fixed text formatting bar). | Shrink a List View; a scroll bar appears on its right edge. | P2 |
| FR-LANG-1212 | The system shall render the Dialog Calendar with 'Date' and 'Highlight Date', the Header and Hyperlink from Wireframe page styles (Name, Color, Font Size, Font Family, Font Style, Text Align, Text Decoration) selected by 'HeaderType' or 'State' respectively, and the Paragraph with 'Align Text' and HTML memo 'Text'. | Change HeaderType to the second level; the header font changes. | P2 |
| FR-LANG-1213 | The system shall render the Menu Bar initially with File, Edit and View (File expanded) and allow multi-level options each with Name, Expanded and Highlighted (Expanded implies highlighted), plus 'Separator' items drawn as horizontal lines. | Set Edit Expanded=True; its sub-menu drops down highlighted. | P2 |
| FR-LANG-1214 | The system shall render the Dialog Progress Bar with 'Fill Percentage' (default 30) and 'Fill Style' (Filled, Block), Rating Control with 'Rating', Tab Control with 'Tabs', Text Field as a pale-bordered entry field, and Scrollbar - Horizontal and Scrollbar - Vertical as scrollbars. | Set Fill Style=Block; the fill is drawn as blocks. | P2 |
| FR-LANG-1215 | The system shall render the Date/Time Picker with 'Date', 'Format' (Long, Short, Time, Custom) and 'CustomFormat' accepting the case-sensitive codes d, dd, ddd, dddd, h, hh, H, HH, m, mm, M, MM, MMM, MMMM, s, ss, t, tt, y, yy and yyyy. | Set Format=Custom and CustomFormat 'dddd MMMM yyyy'; the full day, month and year are drawn. | P2 |
| FR-LANG-1216 | The system shall render the Tree Control from a multi-level node tree with Name, Expanded and Selected per node, drawing dashed sibling lines and +/- expansion boxes, and the Groupbox as a named frame that can enclose other dialog elements. | Collapse a node; its children disappear and the box shows '+'. | P2 |
| FR-LANG-1217 | The system shall provide a Dialog 'Patterns' toolbox page with the item Dialog, which creates a small dialog containing three panels with data entry fields and radio buttons and two buttons. | Drag the Pattern; the example dialog is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf

### 4.34.6 Webpage Wireframing toolbox pages

The Webpage pages model the schematics of web pages. The 17.2 guide shows the page content as an image, so the item list below is only partly confirmed.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1218 | The system shall provide Webpage wireframing toolbox page(s) containing at least the items Image, ComboBox, List, Tab Control, Calendar, Paragraph, Navigation Control, Progress/Navigation Control, Hyperlink and Header. | Open the Webpage pages; the listed items are present. | P2 |
| FR-LANG-1219 | The system shall provide on the Webpage pages further common web form items: Button, Checkbox, Radio Button, Text Field, Label, Table and a browser window frame element. [unverified] | Open the Webpage pages; the listed items are present. | P2 |
| FR-LANG-1220 | The system shall provide a Webpage Pattern toolbox item that creates an example web page model. | Drag the Webpage Pattern; an example page is created. | P2 |
| FR-LANG-1221 | The system shall let the user extend the value lists of the Webpage ComboBox, List, Progress/Navigation bar and Tab Control through the element's Wireframing Tagged Value 'Values' list. | Add a value to a ComboBox list; it appears in the drawn list. | P2 |
| FR-LANG-1222 | The system shall make the Webpage Calendar track the current day until its 'Date' tag is set, and keep a set date static until reset to Today. | Set a date; reopen the model next day; the date is unchanged. | P2 |
| FR-LANG-1223 | The system shall render the Navigation Control as a multi-level menu whose options have Name, Expanded (expanded items always highlighted) and Highlighted (different background). | Highlight an option; its background changes. | P2 |
| FR-LANG-1224 | The system shall render the Progress/Navigation Control as a step progression whose steps come from a 'Steps' Tagged Value list. | Add a step to Steps; one more step is drawn. | P2 |
| FR-LANG-1225 | The system shall give the Webpage Hyperlink and Header elements style entries edited on the Wireframe page with the properties Color, Font Size, Font Family, Font Style, Text Align and Text Decoration. | Change Text Decoration to line-through for the active style; the text is struck through. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf

## 4.35 Interaction Flow Modeling Language (IFML)

IFML is the OMG language for platform-independent description of user interface content, user events and the resulting interaction flows. EA supports OMG IFML 1.0 (February 2015) through the UML Profile for IFML, delivered as an MDG Technology integrated with the installer, available under the UX Design Perspective group ('Interaction Flow Models IFML'). Element names below follow the IFML 1.0 specification; the 17.2 guide shows the EA toolbox content only as an image.

### 4.35.1 Technology, diagram types and model patterns

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1226 | The system shall provide an IFML MDG Technology, based on the OMG UML Profile for IFML 1.0, that can be enabled and set as the active technology. | Set IFML active; IFML diagram types are offered first in the New Diagram dialog. | P2 |
| FR-LANG-1227 | The system shall provide the diagram types 'IFML Diagram' and 'IFML Domain Model' diagram. | Create one diagram of each type; each opens its IFML toolbox. | P2 |
| FR-LANG-1228 | The system shall provide eleven IFML model patterns on an 'Interaction Flow IFML' page of the Model Builder, covering Information Entry, Interaction and Wireframe, Searches and Desktop Applications. | Open the Model Builder page; eleven patterns are listed and each creates a model. | P2 |
| FR-LANG-1229 | The system shall show IFML facilities under the UX Design Perspective 'Interaction Flow Models IFML'. | Select the Perspective; IFML patterns and diagrams are available. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/IFML/1.0/

### 4.35.2 Toolbox pages

EA groups IFML items into three Toolbox pages, 'IFML Essential Concepts', 'IFML Core' and 'IFML Extensions'. The per-page assignment of items is not visible in public text.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1230 | The system shall provide the IFML Toolbox pages 'Essential Concepts', 'Core' and 'Extensions'. | Open an IFML diagram; the three pages are shown. | P2 |
| FR-LANG-1231 | The system shall provide on the Essential Concepts page the items View Container, View Component, Event, Action, Navigation Flow and Data Flow. [unverified] | Open the page; the items are present. | P2 |
| FR-LANG-1232 | The system shall provide on the Core page the items Module Definition, Module, Port Definition, Input Port, Output Port, View Component Part, Parameter, Parameter Binding Group, Parameter Binding, Context, Context Dimension, Activation Expression, Data Binding, Visualization Attribute, Conditional Expression, System Event, Action Event, Throwing Event and Catching Event. [unverified] | Open the page; the items are present. | P2 |
| FR-LANG-1233 | The system shall provide on the Extensions page the IFML 1.0 extension concepts Window, Menu, List, Details, Form, Simple Field, Selection Field, Slot, On Select Event, On Submit Event and On Load Event. [unverified] | Open the page; the items are present. | P2 |
| FR-LANG-1234 | The system shall model View Container Default, Landmark and XOR variants as Tagged Values on the View Container ('isDefault', 'isLandmark', 'isXOR', Boolean, default False) rather than as separate element types. | Set isXOR=True on a View Container; its notation shows the XOR marker. | P2 |
| FR-LANG-1235 | The system shall allow Navigation Flow and Data Flow connectors only from an Event or View Element/Action source to a View Element or Action target as defined by IFML 1.0, and shall attach Events to their owning View Element or Action as boundary elements. [unverified] | Drag an Event onto a View Component boundary; it attaches. Draw a Navigation Flow from it to a Window; it is created. | P2 |
| FR-LANG-1236 | The system shall provide on the IFML Domain Model diagram the UML Class, Attribute-bearing Class, Association, Generalization and Data Type items used for the IFML domain model. [unverified] | Create a Domain Model diagram; the class modeling items are offered. | P2 |
| FR-LANG-1237 | The system shall render IFML elements with the IFML 1.0 concrete syntax (for example rounded rectangles for View Containers, circles for Events and hexagon-style Actions) as drawn by EA. [unverified] | Compare each element against the IFML 1.0 notation table; shapes match. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/wireframe-models.pdf, https://www.omg.org/spec/IFML/1.0/

## 4.36 User Interface diagrams and Win32 User Interface Dialogs

The User Interface diagram is one of EA's extended diagram types (it is a specialised Custom diagram) for mocking up screens using Screen and UI Control elements. Alongside it, the MDG Win32 UI Technology (Professional, Corporate, Unified and Ultimate editions) models dialogs that match Microsoft resource-script (RC) DIALOG resources precisely. Both appear under the UX Design Perspective group ('A basic Enterprise Architect user interface model', 'An alternative simple user interface', 'Win32 User Interface Dialogs').

### 4.36.1 User Interface diagram toolbox

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1238 | The system shall provide the User Interface diagram type (Extended::User Interface) as a Custom-diagram derivative for mocking up screens. | Create a User Interface diagram; its toolbox opens. | P2 |
| FR-LANG-1239 | The system shall provide on the User Interface toolbox page the element items Package, Screen, UI Control and Object. | Open the page; the four element items are present. | P2 |
| FR-LANG-1240 | The system shall provide on the User Interface toolbox page the connector items Association, Aggregation, Generalization and Realizes. | Open the page; the four connector items are present. | P2 |
| FR-LANG-1241 | The system shall provide UI Control toolbox items List, Table, Text Box, Label, Form, Panel, Button, Combobox, Checkbox, Checkbox (left hand side), Radio button, Radio button (left hand side), Vertical Line and Horizontal Line. | Open the page; the fourteen items are present and each creates a UI Control with the matching stereotype. | P2 |
| FR-LANG-1242 | The system shall render each UI Control with a special icon chosen by its stereotype (for example 'list' drawn with a vertical scroll bar) and shall create the matching icon when the user types or selects another supported stereotype on the UI Control. | Change a UI Control stereotype from 'button' to 'list'; the drawing switches to a list with a scroll bar. | P2 |
| FR-LANG-1243 | The system shall make a Screen the Browser parent of every UI Control placed in it, list those controls when the Screen is expanded in the Browser, and move a control to another Screen on the diagram when it is dragged under that Screen in the Browser. | Drag a UI Control under a second Screen in the Browser; on the diagram it disappears from the first Screen and appears in the second. | P2 |
| FR-LANG-1244 | The system shall allow UI Controls and Screens to be traced to other model elements (Requirements, Use Cases, Classes) using ordinary connectors. | Draw a Realizes from a Screen to a Use Case; it is accepted. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.36.2 Win32 User Interface technology and diagram

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1245 | The system shall provide a Win32 UI MDG Technology, enabled or disabled in the Manage Technology dialog and settable as the active technology. | Disable the technology; its diagram type and toolbox disappear. | P2 |
| FR-LANG-1246 | The system shall provide the diagram type 'UserInterfaceWin32' under the technology 'User Interface - Win 32', reachable via the Perspective 'UX Design > Win32 UI Models'. | Create the diagram from the Diagram Builder; the Win32 UI toolbox opens. | P2 |
| FR-LANG-1247 | The system shall provide Win32 element stereotypes win32Dialog (RC DIALOG and DIALOGEX), win32StaticText (LTEXT, RTEXT, CTEXT), win32Edit (EDITTEXT), win32Button (BUTTON, DEFPUSHBUTTON and other button resources), win32CheckBox (CHECKBOX), win32ScrollBarH (SCROLLBAR with SBS_HORZ), win32ScrollBarV (SCROLLBAR with SBS_VERT), win32GroupBox (GROUPBOX), win32ComboBox (COMBOBOX), win32ListBox (LISTBOX), win32RadioButton (RADIOBUTTON), win32TabPane (TABPANE), win32Picture (STATIC with SS_BITMAP) and win32CustomControl (CONTROL). | Create one of each from the toolbox; each carries the listed stereotype. | P2 |
| FR-LANG-1248 | The system shall offer every Win32 stereotype as an item on the Win32 UI Toolbox page. | Open the page; one item per stereotype is present. | P2 |
| FR-LANG-1249 | The system shall offer additional Win32 common controls on the toolbox, including spin control and tree control. [unverified] | Open the page; Spin and Tree control items are present. | P2 |
| FR-LANG-1250 | The system shall render Win32 elements so that they closely emulate the visual style of the equivalent Windows dialog controls. | Compare a modeled dialog with the same RC dialog on Windows; control shapes match. | P2 |
| FR-LANG-1251 | The system shall, when a Drop Down or Drop Down List win32ComboBox is first placed, allow only width resizing until the user clicks the drop-down arrow part, after which the bottom handle sets the expanded virtual height. | Place a Combo Box; vertical handle is inactive; click the arrow; vertical resize works. | P2 |
| FR-LANG-1252 | The system shall expose all RC properties of a Win32 control (including resource ID and style flags) as Tagged Values editable in the Properties window Tags tab. [unverified] | Select a Button; its resource ID tag is editable. | P2 |
| FR-LANG-1253 | The system shall let the user apply an Image Manager image to a win32Picture control (shortcut Ctrl+Shift+W) and draw that image in the control. | Select a Picture control, press Ctrl+Shift+W, choose an image; it is drawn. | P2 |
| FR-LANG-1254 | The system shall allow copy and paste of a Win32 dialog Package. | Copy a dialog Package and paste it; a duplicate dialog with all controls exists. | P2 |
| FR-LANG-1255 | The system shall let Win32 UI elements take part in StateMachine and Activity simulations as interactive user-facing components (see simulation chapter). | Run a simulation bound to a dialog; button presses feed the simulation. | P4 |
| FR-LANG-1256 | The system shall import one named dialog or all dialogs from an RC resource script into the selected Package (command 'Import Resource Script'), see engineering chapter. | Import an RC file; win32Dialog elements and controls are created. | P3 |
| FR-LANG-1257 | The system shall export a win32Dialog back to its RC file through single-element generation (default F11) and synchronize code (F7), see engineering chapter. | Move a button; generate; the RC file shows the new coordinates. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

## 4.37 Web Stereotypes (web page modeling)

EA supports a set of Class stereotypes for web page modeling, derived from the Web Application Extension (WAE) for UML, which are drawn with a graphical icon instead of the usual guillemet stereotype label. A similar set of elements and relationships is available through dedicated 'Web Modeling' Toolbox pages. The 17.2 guide shows the stereotype list only as an image.

### 4.37.1 Stereotypes and toolbox

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1258 | The system shall support web page stereotypes that apply only to Class elements and that replace the stereotype label with a stereotype-specific graphical icon. | Apply a web stereotype to a Class; the icon is drawn. Apply it to a Component; no icon is drawn. | P2 |
| FR-LANG-1259 | The system shall provide the web stereotypes client page, server page, form, frameset, target, JavaScript and Web Component (or equivalent named set from WAE). [unverified] | Type each stereotype on a Class; each draws its own icon. | P2 |
| FR-LANG-1260 | The system shall let the user apply a web stereotype by typing it or picking it from the Stereotype drop-down of a Class. | Pick 'server page' from the drop-down; the Class redraws as the server page icon. | P2 |
| FR-LANG-1261 | The system shall provide 'Web Modeling' Toolbox page(s) offering the web page element items and the WAE relationships link, submit, build, redirect, forward and include. [unverified] | Open the Web Modeling page; the items are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf, https://phrogz.net/tmp/webuml/WebExtension091.htm

## 4.38 Domain Based Diagrams and Modeling Disciplines

Beyond the diagrams defined by UML, SysML and BPMN, EA ships extended (domain based) diagram types so that strategists, user experience designers and other disciplines can contribute to one repository. The detailed toolboxes of most of these types are specified in their owning chapters; this section fixes the catalogue and the base type of each.

### 4.38.1 Domain based diagram types

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1262 | The system shall provide the Analysis diagram type as a simplified Activity diagram for high-level business processes and early behavior models. | Create an Analysis diagram; Activity-derived items are offered. | P2 |
| FR-LANG-1263 | The system shall provide the Custom diagram type as an extended Class diagram for requirements, user interfaces or custom designs. | Create a Custom diagram; Class-derived items are offered. | P2 |
| FR-LANG-1264 | The system shall provide the Requirements diagram type as a Custom diagram for requirements and features. | Create the diagram; Requirement items are offered. | P2 |
| FR-LANG-1265 | The system shall provide the Maintenance diagram type as a Custom diagram for change requests and issue items. | Create the diagram; Change and Issue items are offered. | P2 |
| FR-LANG-1266 | The system shall provide the User Interface diagram type as a Custom diagram for mocking up user interfaces with forms, controls and labels. | Create the diagram; Screen and UI Control items are offered. | P2 |
| FR-LANG-1267 | The system shall provide the Data Modeling diagram type as a Class diagram for database schemas. | Create the diagram; Table items are offered. | P2 |
| FR-LANG-1268 | The system shall provide the Documentation (Virtual Document) diagram support for structuring document and web reports by selecting, grouping and ordering Packages independently of the Browser (see reporting chapter). | Create a Model Document; Packages can be added in any order. | P3 |
| FR-LANG-1269 | The system shall provide the Business Modeling diagram type (based on the UML Class diagram) and the Business Interaction diagram type (based on the UML Sequence diagram). | Create both; the Business Interaction diagram offers lifelines and messages. | P2 |
| FR-LANG-1270 | The system shall register these diagram types under the Extended diagram group (Extended::Custom, Extended::Requirements, Extended::Maintenance, Extended::Analysis, Extended::User Interface, Extended::Data Modeling, Extended::ModelDocument) so that MDG Technologies can derive custom diagrams from them. | Define a profile diagram extending Extended::Analysis; it is created with the Analysis toolbox. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.38.2 Modeling disciplines

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1271 | The system shall allow models from different disciplines (strategy, business, technology, engineering, user experience) to coexist in one repository with connectors traced across language boundaries. | Draw a Trace from a Wireframe element to a BPMN Activity and a SysML Block; all are accepted. | P2 |
| FR-LANG-1272 | The system shall let users extend the tool with their own UML Profiles when no built-in modeling solution fits (see profiles chapter). | Import a user profile; its stereotypes are usable. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf

## 4.39 Gang of Four (GoF) Patterns

EA provides the 23 design patterns from 'Design Patterns: Elements of Reusable Object-Oriented Software' as an MDG Technology whose toolbox items invoke the Pattern engine. They appear under the Software Engineering Perspective 'Gang of Four (GoF) Patterns'.

### 4.39.1 Toolbox pages and pattern insertion

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1273 | The system shall provide a GoF Patterns MDG Technology with the Toolbox pages 'GoF Creational Patterns', 'GoF Structural Patterns' and 'GoF Behavioral Patterns', found by searching 'GoF Patterns'. | Search 'GoF Patterns'; the three pages open. | P2 |
| FR-LANG-1274 | The system shall provide on the GoF Creational Patterns page the items Abstract Factory, Builder, Factory Method, Prototype and Singleton. | Open the page; five items are present. | P2 |
| FR-LANG-1275 | The system shall provide on the GoF Structural Patterns page the items Adapter, Bridge, Composite, Decorator, Facade, Flyweight and Proxy. | Open the page; seven items are present. | P2 |
| FR-LANG-1276 | The system shall provide on the GoF Behavioral Patterns page the items Chain of Responsibility, Command, Interpreter, Iterator, Mediator, Memento, Observer, State, Strategy, Template Method and Visitor. | Open the page; eleven items are present. | P2 |
| FR-LANG-1277 | The system shall offer the GoF patterns also in the Toolbox Shortcut Menu of the diagram. | Right-click empty diagram space; a Gang of Four entry lists the patterns. | P2 |
| FR-LANG-1278 | The system shall, when a GoF pattern item is dropped, open an 'Add Pattern GoF <pattern group><pattern type>' dialog listing each pattern element with an editable action (Create, Merge or Ignore) and default name, and on OK create the pattern elements and connectors on the diagram. | Drop Observer, rename Subject, click OK; Classes and connectors are created with the new name. | P2 |
| FR-LANG-1279 | The system shall let a profile define a model-based pattern toolbox item using the 'Technology::Pattern(UMLPattern)' form (for example GoF::Mediator(UMLPattern)). | Add such an item to a custom toolbox; dropping it starts the pattern dialog. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

## 4.40 ICONIX

ICONIX is a use-case driven UML process by Doug Rosenberg centred on robustness analysis, which bridges use cases and design through boundary, control and entity objects. EA ships an ICONIX MDG Technology with the installer; it has no own diagram profile, so its pages are used on standard diagrams. It is listed under the Software Engineering Perspective 'ICONIX modeling'.

### 4.40.1 Toolbox pages, robustness diagram and process support

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1280 | The system shall provide an ICONIX MDG Technology with ICONIX variants of the Toolbox pages for Analysis, Use Case, Class, Interaction (Sequence), Activity and Custom diagrams, each with a slightly different element and relationship set from the standard page. | Search 'ICONIX'; six pages are listed. | P2 |
| FR-LANG-1281 | The system shall add all six ICONIX pages (collapsed) to the Toolbox when 'ICONIX' is chosen in the Default Tools drop-down, and the ICONIX pages shall override the same-named standard pages while ICONIX is active. | Select ICONIX; the six pages appear collapsed and replace the standard Class page. | P2 |
| FR-LANG-1282 | The system shall provide the robustness elements Boundary, Control and Entity on the ICONIX Analysis/Custom pages for robustness diagrams, drawn with the Jacobson icons. | Drop each; the circle-with-bar, circle-with-arrow and underlined-circle icons are drawn. | P2 |
| FR-LANG-1283 | The system shall provide ICONIX element and relationship entries in the Toolbox Shortcut Menu and the Quick Linker. | Use the Quick Linker from a Boundary; ICONIX relationship choices appear. | P2 |
| FR-LANG-1284 | The system shall restrict robustness Quick Linker suggestions to the ICONIX rules: Actors connect to Boundaries only, Boundaries to Actors and Controls, Entities to Controls, Controls to Boundaries, Entities and Controls. [unverified] | From an Entity, the Quick Linker offers Control targets but not Boundary or Actor. | P2 |
| FR-LANG-1285 | The system shall not provide an ICONIX diagram type, so a Perspective exposing only ICONIX does not allow diagram creation. | Select an ICONIX-only Perspective; New Diagram offers no ICONIX type. | P2 |
| FR-LANG-1286 | The system shall make available the ICONIX Roadmap guidance for the four ICONIX milestones (requirements review, preliminary design review, critical design review, delivery). [unverified] | Open the ICONIX help; the roadmap is reachable. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

## 4.41 Hardware Description Languages (SystemC, Verilog, VHDL)

EA supports round-trip engineering of the hardware description languages SystemC, Verilog and VHDL using language-specific stereotypes and Tagged Values on Classes, attributes and methods, plus dedicated Toolbox pages. It also defines modeling rules for StateMachines from which HDL code is generated. Code generation and reverse engineering themselves belong to the engineering chapter.

### 4.41.1 Toolbox pages

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1287 | The system shall provide a 'SystemC Constructs' toolbox group with a 'SystemC' page containing Module (an sc_module Class) and a 'SystemC Features' page containing Port (an sc_port attribute). | Search 'SystemC Constructs'; drop Module; it has stereotype sc_module. | P2 |
| FR-LANG-1288 | The system shall provide a 'Verilog Constructs' page (HDL group) containing Module (module Class), Enumeration, Port (port attribute), Part (part attribute), Attribute and Procedure. | Open the page; six items are present. | P2 |
| FR-LANG-1289 | The system shall, when the Verilog Procedure item is dropped, offer Concurrent (asynchronous method), Sequential (synchronous method) and Initializer (initializer method). | Drop Procedure, choose Sequential; a synchronous method is created. | P2 |
| FR-LANG-1290 | The system shall provide a 'VHDL Constructs' page with Architecture (architecture Class), Entity (entity Interface), Enumeration, Struct (struct Class) and Typedef (typedef Class), and a 'VHDL Features' page with Part, Port, Signal (signal attribute) and Procedure (Concurrent asynchronous, Sequential synchronous, Configuration configuration method). | Open both pages; the items are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

### 4.41.2 Stereotypes and Tagged Values

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1291 | The system shall support the SystemC stereotypes delegate (Method), enumeration (Inner Class), friend (Method), property (Method), sc_ctor (Method), sc_module (Class), sc_port (Attribute), sc_signal (Attribute) and struct (Inner Class), and inherit the C++ stereotypes. | Apply each to the stated owner type; it is accepted. | P2 |
| FR-LANG-1292 | The system shall support SystemC Tagged Values kind (Port: clocked, fifo, master, slave, resolved, vector), mode (Port), overrides (Method inheritance list) and throw (Method exception specification). | Set kind=fifo on a port; it persists. | P2 |
| FR-LANG-1293 | The system shall support the Verilog stereotypes asynchronous (Method, concurrent process), enumeration (Inner Class), initializer (Method), module (Class), part (Attribute, component instantiation), port (Attribute) and synchronous (Method, sequential process). | Apply each; it is accepted. | P2 |
| FR-LANG-1294 | The system shall support Verilog Tagged Values kind (signal kind such as register or bus), mode (Port: in, out, inout), Portmap (generic/Port map of a part), sensitivity (sensitivity list of a sequential process) and type (range or type of an attribute). | Set sensitivity 'posedge clk' on a synchronous method; it persists. | P2 |
| FR-LANG-1295 | The system shall support the VHDL stereotypes architecture (Class), asynchronous (Method), configuration (Method), enumeration (Inner Class), entity (Interface), part (Attribute), port (Attribute), signal (Attribute), struct (Inner Class, record), synchronous (Method) and typedef (Inner Class, type or subtype). | Apply each; it is accepted. | P2 |
| FR-LANG-1296 | The system shall support VHDL Tagged Values isGeneric (port in a generic interface), isSubType (typedef subtype), kind (signal kind), mode (Port: in, out, inout, buffer, linkage), portmap (part), sensitivity (synchronous method), type (typedef type indication) and typeNameSpace (part type namespace). | Set mode=buffer on a VHDL port; it persists. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

### 4.41.3 StateMachine modeling for HDLs

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1297 | The system shall treat a Change Trigger (specification True/False) as asynchronous when it triggers a transition out of the active SubMachine State and the target State has a self-transition with the same Trigger. | Model that pattern; the HDL validation/generation treats the trigger as asynchronous (e.g. reset). | P3 |
| FR-LANG-1298 | The system shall treat a Time Trigger on transitions into the active SubMachine State as the clock, with specification rising_edge/falling_edge (VHDL), posedge/negedge (Verilog) or positive/negative (SystemC). | Generate VHDL from a model with a rising_edge Time Trigger; a clock process results. | P3 |
| FR-LANG-1299 | The system shall associate Ports with Triggers through a Dependency connector from the Port to the Trigger. | Draw a Dependency from a Port to a Trigger; generation maps the port to the trigger. | P3 |
| FR-LANG-1300 | The system shall require HDL behavioral constructs to be owned by a Class and support only one clock Trigger per component, reporting an error otherwise. | Model two clock triggers; generation reports an error. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 4.42 Testing language elements (UML Testing Profile)

EA's native testing support is a test-record facility on any element (test classes Unit, Integration, System, Acceptance, Scenario and Inspection) owned by the testing chapter. At language level EA adds a Test Case element and an element 'Testing' compartment. Sparx also lists a free 'Testing' MDG Technology; an old Sparx forum statement describes it as implementing the OMG UML Testing Profile, but no 17.2 guide content confirms its contents, so UTP rows are marked unverified.

### 4.42.1 Test elements and UTP profile

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1301 | The system shall provide a Test Case element type that can own test records and be associated with other elements to share those tests. | Create a Test Case, add a Unit test, connect it to a Class; the test is visible from the Class. | P2 |
| FR-LANG-1302 | The system shall offer the Test Case element on a toolbox page available under the Management Perspective 'Test Management'. [unverified] | Select the Perspective; drop a Test Case from its toolbox. | P2 |
| FR-LANG-1303 | The system shall provide an element 'Testing' compartment that lists the element's tests on diagrams, controllable per diagram (ShowTests). | Enable the compartment; test names appear inside the element. | P2 |
| FR-LANG-1304 | The system shall support test records in the test classes Unit, Integration, System, Acceptance, Scenario and Inspection (behaviour specified in testing chapter). | Add a test of each class; each appears under its class heading. | P4 |
| FR-LANG-1305 | The system shall support importing the Sparx 'Testing' MDG Technology as an add-on technology. [unverified] | Import the Testing MDG file; its profile is listed in the Resources. | P2 |
| FR-LANG-1306 | The system shall provide UML Testing Profile 1.x stereotypes TestContext, TestCase, TestComponent, SUT, TestObjective, Arbiter, Scheduler, TestLog, TestLogApplication, DataPool, DataPartition, DataSelector, ValidationAction, FinishAction, Default and DefaultApplication, plus the Verdict enumeration (pass, fail, inconclusive, error). [unverified] | Apply each stereotype from the Testing toolbox; it is accepted on the UTP-defined metaclass. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/testing.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/UTP/1.2, https://www.omg.org/spec/UTP2

## 4.43 MARTE (Modeling and Analysis of Real-Time and Embedded Systems)

MARTE is the OMG UML profile for model-driven development of real-time and embedded systems, covering software and hardware aspects and annotation for schedulability and performance analysis. EA supports it from release 15.0 in the Unified and Ultimate editions, under the Systems Engineering Perspective 'MARTE', which supplies a range of model patterns. The 17.2 guide does not list the toolbox content, so profile details follow OMG MARTE 1.2.

### 4.43.1 Technology and profile content

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1307 | The system shall provide a MARTE MDG Technology (an Unified and Ultimate edition feature in the baseline), available under the Systems Engineering Perspective 'MARTE'. | Select the Perspective; MARTE patterns and toolboxes are available. | P2 |
| FR-LANG-1308 | The system shall provide a set of MARTE model patterns that create UML diagrams using the MARTE profile. | Open the Model Builder for MARTE; patterns are listed and each creates a model. | P2 |
| FR-LANG-1309 | The system shall implement OMG MARTE 1.2 as the profile version. [unverified] | Inspect the profile version; it reads 1.2. | P2 |
| FR-LANG-1310 | The system shall provide MARTE Foundations stereotypes, including NfpType, Nfp, Unit, Clock, ClockType, TimedConstraint, TimedEvent, TimedProcessing, Resource, ResourceUsage, Allocate, Allocated and Refine. [unverified] | Apply each to its MARTE base metaclass; it is accepted with its tags. | P2 |
| FR-LANG-1311 | The system shall provide MARTE Design Model stereotypes, including RtUnit, PpUnit, RtFeature (HLAM), SwSchedulableResource, SwMutualExclusionResource, MemoryPartition (SRM), and HwComponent, HwProcessor, HwMemory, HwCache, HwBus, HwDevice, HwTimer, HwASIC and HwPLD (HRM). [unverified] | Apply HwProcessor to a Class; its tags (for example frequency, nbCores) are shown. | P2 |
| FR-LANG-1312 | The system shall provide MARTE Analysis Model stereotypes, including GaScenario, GaStep, GaWorkloadEvent, GaExecHost, GaCommHost, SaStep, SaExecHost, SaSharedResource and PaStep. [unverified] | Apply SaStep to an Action; its tags appear. | P2 |
| FR-LANG-1313 | The system shall accept Value Specification Language (VSL) expressions as values of MARTE NFP-typed Tagged Values. [unverified] | Enter '(value=10, unit=ms)' in a duration tag; it is stored unchanged. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/marte.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/MARTE/1.2/

## 4.44 AUTOSAR (LieberLieber AUTOSAR Engineer)

AUTOSAR is the automotive partnership's standardised software architecture for electronic control units. EA ships the 'LieberLieber AUTOSAR Engineer' technology, a UML 2.5 profile supporting the AUTOSAR 4 Virtual Function Bus (VFB) language (component types, interfaces, runnables). It appears under the Systems Engineering Perspective 'AUTOSAR' and can be mixed with UML and SysML in one repository.

### 4.44.1 Technology and diagram types

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1314 | The system shall provide the technology 'LieberLieber AUTOSAR Engineer', enabled in the Manage Technology dialog. | Enable the technology; AUTOSAR diagram types appear. | P2 |
| FR-LANG-1315 | The system shall provide the diagram types AUTOSAR Type Definition Diagram (atdd), AUTOSAR Diagram and AUTOSAR Behavior Diagram (arbeh), each opening its matching Toolbox page automatically. | Create each type; the matching toolbox page is opened. | P2 |
| FR-LANG-1316 | The system shall provide AUTOSAR model patterns for the AUTOSAR 4 VFB specification under the Systems Engineering Perspective 'AUTOSAR'. | Open the Model Builder; AUTOSAR patterns are listed. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/autosar.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.44.2 Toolbox pages

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1317 | The system shall provide an 'AUTOSAR Data Modeling' page with AUTOSAR Base Type, AUTOSAR Client-Server Interface, AUTOSAR Compu Method, AUTOSAR Data Element, AUTOSAR Data Type, AUTOSAR Mode Switch Interface, AUTOSAR NV Data Interface, AUTOSAR Parameter Interface, AUTOSAR Sender Receiver Interface, AUTOSAR Trigger Interface, Part Association, Quantity Kind, Unit and AUTOSAR Usage. | Open the page; fourteen items are present. | P2 |
| FR-LANG-1318 | The system shall provide an 'AUTOSAR Components and Ports' page with AUTOSAR Component, AUTOSAR Client Server Port, AUTOSAR Sender Receiver Port, AUTOSAR Mode Switch Port, AUTOSAR NV Data Port, AUTOSAR Parameter Port, AUTOSAR Trigger Port and AUTOSAR Flow Connection. | Open the page; eight items are present. | P2 |
| FR-LANG-1319 | The system shall provide an 'AUTOSAR Behavior' page with AUTOSAR Artifact, AUTOSAR Behavior Container, AUTOSAR Control Flow, AUTOSAR Data Element (reserved), AUTOSAR Dependency, AUTOSAR Event, AUTOSAR Inter Runnable Variable, AUTOSAR Object Flow, AUTOSAR Realization, AUTOSAR Runnable, AUTOSAR Runnable Port, AUTOSAR Software Component Implementation and AUTOSAR Initialization. | Open the page; thirteen items are present. | P2 |
| FR-LANG-1320 | The system shall model Quantity Kind and Unit according to the SysML definitions of quantity kind and unit. | Create a Unit referencing a Quantity Kind; the reference is accepted. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/autosar.pdf

### 4.44.3 Stereotypes, Tagged Values and special behaviour

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1321 | The system shall give the AUTOSAR Data Type a 'Category' Tagged Value with values Value, Structure and Array (and type reference), where a Value has an AUTOSAR Usage to a base type, a Structure owns AUTOSAR Data Elements, and an Array embeds one Data Element whose Multiplicity gives the array size. | Create an Array Data Type with an embedded UInt8 Data Element multiplicity 8; it is accepted as an 8-element array. | P2 |
| FR-LANG-1322 | The system shall give the AUTOSAR Component a 'Characteristic' Tagged Value selecting the component type defined by the AUTOSAR VFB specification (for example application, sensor-actuator, service, composition). [unverified] | Set Characteristic; the value is stored and shown. | P2 |
| FR-LANG-1323 | The system shall give AUTOSAR Ports Tagged Values for port direction and whether the Port is a service port. | Set the service flag; it persists. | P2 |
| FR-LANG-1324 | The system shall, when a Ctrl+drag of an AUTOSAR Component classifier from the Browser is dropped, offer 'Instance (AUTOSAR Component)' in the Paste dialog 'Drop as' field to create a part instance. | Ctrl+drag a Component; choose the option; a typed instance is created. | P2 |
| FR-LANG-1325 | The system shall automatically set name, Port type and direction of a new Port created by drawing an AUTOSAR Flow Connection (via the Quick Linker) from an existing Port to a Component when those are undefined. | Draw a Flow Connection from a Sender Receiver Port to a Component; a matching port is created with the opposite direction. | P2 |
| FR-LANG-1326 | The system shall derive Port direction from the Component hierarchy defined by UML Composition or SysML Part Association connectors. | Define a sub-component via composition and connect ports; directions are set correctly. | P2 |
| FR-LANG-1327 | The system shall implement the AUTOSAR Behavior Container on the Structured Activity element so that it supports a child AUTOSAR Behavior diagram with double-click navigation. | Create a child diagram under a Behavior element; double-click opens it. | P2 |
| FR-LANG-1328 | The system shall give AUTOSAR Behavior a Tagged Value for multiple instantiation and the AUTOSAR Runnable a Tagged Value for concurrent invocation, drawing the Runnable's top-right arrow filled blue when concurrent and unfilled otherwise. | Set the concurrency tag to true; the arrow becomes filled blue. | P2 |
| FR-LANG-1329 | The system shall connect Runnable Ports to Component Ports and Runnables to Inter Runnable Variables with AUTOSAR Object Flow, and Events to Runnables with AUTOSAR Control Flow. | Draw these connectors; they are accepted; an invalid pairing is refused. | P2 |
| FR-LANG-1330 | The system shall connect Sender-Receiver interfaces to their Data Elements with a Part Association (black diamond) and define Client-Server interface content as Operations. | Add Operations to a Client-Server Interface and Part Associations to a Sender-Receiver Interface; both are accepted. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/autosar.pdf, https://www.autosar.org/

## 4.45 EAST-ADL

EAST-ADL is an architecture description language for automotive embedded systems maintained by the EAST-ADL Association, complementary to AUTOSAR. Neither the 17.2 Perspectives guide nor the 17.2 MDG Technologies catalogue lists an EAST-ADL technology, and no Sparx public source shows one, so EA is taken not to ship it.

### 4.45.1 Support position

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1331 | The system shall not be required to ship a built-in EAST-ADL technology, matching the 17.2 baseline that has none. [unverified] | Inspect the built-in technology list; no EAST-ADL entry is required. | P2 |
| FR-LANG-1332 | The system shall allow a third-party EAST-ADL profile packaged as an MDG Technology to be imported and used through the generic MDG Technology mechanism. | Import an EAST-ADL MDG file; its stereotypes and toolbox become available. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.east-adl.info/

## 4.46 SPEM (Software and Systems Process Engineering Meta-Model)

SPEM 2.0 (OMG, April 2008) is a UML profile for defining software and systems development methods and processes. EA ships it as a built-in technology with a SPEM diagram type, SPEM Toolbox pages and Toolbox Shortcut Menu and Quick Linker entries. It appears under the Management Perspective group ('SPEM'); the Diagram Builder lists it under 'Construction > SPEM'.

### 4.46.1 Technology and diagram type

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1333 | The system shall provide a SPEM technology implementing the OMG SPEM 2.0 UML profile. | Enable SPEM; the profile stereotypes are available. | P2 |
| FR-LANG-1334 | The system shall provide the SPEM diagram type 'SPEM_DP', created from the technology 'SPEM' in the Diagram Builder. | Create the diagram; the SPEM toolbox opens. | P2 |
| FR-LANG-1335 | The system shall show SPEM under the Perspective 'Management > SPEM'. | Select the Perspective; SPEM diagrams and toolboxes are offered by default. | P2 |
| FR-LANG-1336 | The system shall provide SPEM elements and relationships in the Toolbox Shortcut Menu and the Quick Linker. | Use the Quick Linker from a Task Definition; SPEM relationships are offered. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/spem.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://www.omg.org/spec/SPEM/2.0/

### 4.46.2 Toolbox pages

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1337 | The system shall provide a SPEM 'Base Plug-in' page with Phase, Iteration (isRepeatable default True), Process, Delivery Process, Process Pattern, Process Planning Template, Artifact, Deliverable and Outcome. | Open the page; nine items are present. | P2 |
| FR-LANG-1338 | The system shall provide a SPEM 'Method Content' page with Category, Guidance, Metric, Role Definition, Step, Task Definition, Tool Definition and Work Product Definition. | Open the page; eight items are present. | P2 |
| FR-LANG-1339 | The system shall support Guidance kinds Guideline, Template, Checklist, Tool Mentor, Estimate, Supporting Material, Report and Concept. [unverified] | Set a Guidance kind to Checklist; it persists. | P2 |
| FR-LANG-1340 | The system shall provide a SPEM 'Package' page with Method Content Package, Method Library, Method Plug-in, Process Package, Process Component, Work Product Port and Expose Interface. | Open the page; seven items are present. | P2 |
| FR-LANG-1341 | The system shall, when Process Component is dropped, offer a choice between a Process Component Package and a Process Component element. | Drop the item; the choice prompt appears. | P2 |
| FR-LANG-1342 | The system shall give the Work Product Port properties for the Work Product type, required (input) or supplied (output) direction and optionality. | Set a port to optional supplied; it persists and the notation shows output. | P2 |
| FR-LANG-1343 | The system shall, when Expose Interface is dropped, prompt for the interface name and whether it is provided or required. | Drop the item; enter name and Required; a required interface is created. | P2 |
| FR-LANG-1344 | The system shall provide a SPEM 'Process' page with Activity, Composite Role, Milestone, Process, Role Use, Task Use, Team Profile and Work Product Use. | Open the page; eight items are present. | P2 |
| FR-LANG-1345 | The system shall provide SPEM relationship items for the SPEM 2.0 profile relationships, including Default Responsible Assignment, Default Task Definition Performer, Default Task Definition Parameter, Process Performer and Process Responsible Assignment, and Work Product relationships (composition, aggregation, impacts). [unverified] | Open the SPEM pages; the relationship items are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/spem.pdf, https://www.omg.org/spec/SPEM/2.0/

### 4.46.3 Notation and EA-specific rendering

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1346 | The system shall render each SPEM stereotype in iconic presentation (the shape is the SPEM icon) or textual presentation (a rectangle with the icon as a top-right decoration), controlled by the 'iconstyle' Tagged Value (True iconic, False textual). | Toggle iconstyle on a Role Definition; the shape switches between icon and rectangle. | P2 |
| FR-LANG-1347 | The system shall use SPEM 2.0 standard icons for each SPEM element as drawn by EA. | Compare each SPEM element with the SPEM 2.0 notation; icons match. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/spem.pdf, https://www.omg.org/spec/SPEM/2.0/

## 4.47 Cloud provider icon sets (Amazon Web Services, Microsoft Azure, Google Cloud Platform)

EA supports cloud infrastructure diagrams for Amazon Web Services (AWS), Microsoft Azure and Google Cloud Platform (GCP). None of the three is a formal modeling standard; each is delivered as a small diagram/toolbox profile plus a large library of Image Assets that is injected into the model by a Model Builder pattern. The perspectives are 'Analysis > AWS Architecture', 'Analysis > Microsoft Azure' and 'Analysis > Google Cloud Platform'. AWS and GCP are available from EA 15.0, Azure from 15.2; EA 15.2 supports Release 7 of the AWS Architecture graphics and Version 1.5 of the GCP graphics. The cloud elements are ordinary model elements rendered with Image Asset icons or images under Custom Style, so they can be connected to any other model element.

### 4.47.1 Technology and enablement

Each cloud set is selected through a Perspective and its graphics come from a Model Builder pattern that must be imported before diagrams can be drawn.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1348 | The system shall provide a Perspective named 'AWS Architecture' in the 'Analysis' Perspective group that exposes the AWS diagram type, its Toolbox pages and its Model Builder patterns. | Select 'Analysis > AWS Architecture'; open New Diagram; confirm 'AWS' appears in 'Select From' with diagram type 'AWS'. | P2 |
| FR-LANG-1349 | The system shall provide a Perspective named 'Microsoft Azure' in the 'Analysis' Perspective group that exposes the Azure diagram type, its Toolbox page and its Model Builder patterns. | Select 'Analysis > Microsoft Azure'; open New Diagram; confirm 'Azure' appears in 'Select From' with diagram type 'Azure'. | P2 |
| FR-LANG-1350 | The system shall provide a Perspective named 'Google Cloud Platform' in the 'Analysis' Perspective group that exposes the GCP diagram type, its Toolbox pages and its Model Builder patterns. | Select 'Analysis > Google Cloud Platform'; open New Diagram; confirm 'Google Cloud Platform' appears in 'Select From' with diagram type 'Google'. | P2 |
| FR-LANG-1351 | The system shall, when the user selects one of the three cloud Perspectives, open the Model Builder directly at that Perspective's pattern page. | Select 'Analysis > AWS Architecture'; observe the Model Builder opens on the AWS Architecture page; repeat for Azure and GCP. | P2 |
| FR-LANG-1352 | The system shall provide a Model Builder pattern named 'Amazon/AWS Web Images' that creates, under the selected Package, a Package structure containing more than 350 Image Assets of AWS service graphics. | Select a Package; apply 'Amazon/AWS Web Images'; count Image Assets created; expect > 350. | P2 |
| FR-LANG-1353 | The system shall organise the imported AWS image library as a '_General' Package holding the Image Assets referenced by the AWS Toolbox items plus 22 further category Packages, each with a diagram showing every image in that Package and two child Packages named 'Products' and 'Resources'. | Import the AWS pattern; inspect the Browser; confirm '_General', 22 category Packages, each with one overview diagram and 'Products'/'Resources' sub-Packages. | P2 |
| FR-LANG-1354 | The system shall distinguish AWS 'Product' images (light glyph on dark gray) from 'Resource' images (dark gray glyph on white) by storing them in the respective 'Products' and 'Resources' Packages. | Open any AWS category Package; compare one Image Asset from each sub-Package; confirm the colour inversion and placement. | P2 |
| FR-LANG-1355 | The system shall provide a Model Builder pattern named 'Microsoft Azure icons and images' that creates a Package structure containing more than 350 Azure Image Assets, each Package having a diagram that shows all images in that Package. | Apply the pattern; count Image Assets (> 350); open a Package diagram and confirm it lists that Package's images. | P2 |
| FR-LANG-1356 | The system shall provide a Model Builder pattern named 'Google Web Images' that creates a Package structure containing more than 250 GCP Image Assets, each Package having a diagram that shows all images in that Package. | Apply the pattern; count Image Assets (> 250); open a Package diagram and confirm it lists that Package's images. | P2 |
| FR-LANG-1357 | The system shall provide example diagram patterns for each cloud set in the Model Builder: three AWS examples reproducing typical icon usage (including an 'Instances on AWS' example with two availability zones and auto scaling groups), two Azure examples (including 'Azure Multi-region Web App') and GCP examples (including 'Sensor Stream Ingest and Processing'). | Open each cloud Perspective page in the Model Builder; confirm the listed example patterns exist and generate a diagram that references the imported Image Assets. | P2 |
| FR-LANG-1358 | The system shall make the cloud Toolbox patterns reference Image Assets by GUID, so that Toolbox items work only against the image library imported by the Model Builder. | Import AWS images; drag an 'AWS Groups' item and confirm its icon appears; copy the image Package to a new location (new GUIDs) and delete the original; confirm the Toolbox item no longer resolves its icon. | P2 |
| FR-LANG-1359 | The system shall warn the user, when a cloud image library Package is copied or exported to XMI, that Toolbox patterns depend on the original Image Asset GUIDs. [unverified] | Copy the '_General' AWS Package; observe a warning message about broken Toolbox references. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/ms-azure.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/google-cloud-platform.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.47.2 Diagram types

Each cloud set contributes one diagram type, created through the Diagram Builder tab of the Model Builder.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1360 | The system shall provide an 'AWS' diagram type under the 'AWS' Select From group. | New Diagram > 'AWS' > 'AWS'; diagram is created and the AWS Toolbox pages open. | P2 |
| FR-LANG-1361 | The system shall provide an 'Azure' diagram type under the 'Azure' Select From group. | New Diagram > 'Azure' > 'Azure'; diagram is created and the 'Azure' Toolbox page opens. | P2 |
| FR-LANG-1362 | The system shall provide a 'Google' diagram type under the 'Google Cloud Platform' Select From group. | New Diagram > 'Google Cloud Platform' > 'Google'; diagram is created and the GCP Toolbox pages open. | P2 |
| FR-LANG-1363 | The system shall create AWS, Azure and GCP diagrams with the diagram 'Custom Style' option already enabled. | Create each diagram type; open diagram Properties; confirm 'Custom Style' is checked. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/ms-azure.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/google-cloud-platform.pdf

### 4.47.3 Toolbox pages

The cloud Toolboxes are thin: they hold group/container patterns, a few illustration patterns and some UML base types. Most content is placed by dragging Image Assets from the Browser.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1364 | The system shall provide an 'AWS Groups' Toolbox page whose items are patterns creating Group (boundary) elements carrying an AWS icon Image Asset at top left and a left-aligned name at the top; the 'Auto Scaling Group' and 'Elastic Load Balancing' items shall place their icon centered at the top; the 'Generic Group' and 'Highlight' items shall have no icon. | Open an AWS diagram; drag each 'AWS Groups' item; verify icon presence and position as stated. | P2 |
| FR-LANG-1365 | The system shall include on the 'AWS Groups' page group items for the AWS container concepts AWS Cloud, Region, Availability Zone, VPC, Public subnet, Private subnet, Security group, Auto Scaling Group, Elastic Load Balancing, Server contents, Corporate data center, Spot Fleet, AWS Step Functions workflow, Elastic Beanstalk container, EC2 instance contents, Generic Group and Highlight. [unverified] | Open the 'AWS Groups' page; compare item list with this list. | P2 |
| FR-LANG-1366 | The system shall provide an 'AWS Illustrations' Toolbox page with exactly five illustrative patterns: Users, Notification, Devices, Desktop and Office building. | Open the page; count five items with those names; drag each and observe an element with the matching image. | P2 |
| FR-LANG-1367 | The system shall provide a 'UML Base Types' Toolbox page on AWS diagrams holding a small set of UML elements and connectors for use alongside AWS images (at minimum Class, Component, Node, Boundary, Note, Association, Dependency, Trace). [unverified] | Open the page; confirm the listed items. | P2 |
| FR-LANG-1368 | The system shall provide an 'Azure' Toolbox page listing a small number of UML base element types for Azure diagrams, with diagram content otherwise built from imported Azure Image Assets. | Open an Azure diagram; confirm the 'Azure' Toolbox page and its base items. | P2 |
| FR-LANG-1369 | The system shall provide these GCP Toolbox pages in this order: Zones, Open Source, AI & Machine Learning, API Management, Compute, Data Analytics, Databases, Developer tools, General Cards, Hybrid and Multi Cloud, Internet of Things, Management Tools, Migration, Networking, Serverless Computing Product Cards (Expanded), Security, Serverless Computing, Storage, Paths. | Open a GCP diagram; list Toolbox page titles; compare to the list and order. | P2 |
| FR-LANG-1370 | The system shall make each GCP Toolbox item create an element whose icon or image is the corresponding imported GCP Image Asset (for example App Engine, Compute Engine, Cloud Storage), and Zones items create container Groups. [unverified] | Drag one item from each GCP page; confirm a correctly imaged element is created. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/ms-azure.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/google-cloud-platform.pdf, https://aws.amazon.com/architecture/icons/

### 4.47.4 Image Library usage and element types

Cloud elements are created from Image Assets, which can become an element icon, a full element image, or a link to an already created element.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1371 | The system shall store each cloud graphic as an Image Asset element in the Browser, findable by name search. | Search the model for 'EC2'; the EC2 Image Asset is returned. | P2 |
| FR-LANG-1372 | The system shall, when the user selects an image on a library overview diagram and presses Alt+G, highlight the underlying Image Asset in the Browser. | Open an AWS category diagram; select an image; press Alt+G; Browser selects the Image Asset. | P2 |
| FR-LANG-1373 | The system shall, when an Image Asset is dropped on a cloud diagram, offer the options 'Add as element with icon', 'Add as element with image' and, if an element was previously created from that asset, 'Add as link'. | Drag an Image Asset onto an AWS diagram; confirm the menu options; choose each and observe the outcome. | P2 |
| FR-LANG-1374 | The system shall render 'element with icon' as a Custom Style rectangle carrying the Image Asset as an icon, and 'element with image' as an element whose whole shape is the Image Asset picture. | Create one of each; compare rendering to EA. | P2 |
| FR-LANG-1375 | The system shall show the Custom Style format toolbar for elements on cloud diagrams so shape, opacity, text position, orientation, icon position and size, border style and stacking can be set. | Select a cloud element; open the Custom Style toolbar; change each option; observe the change. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/google-cloud-platform.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.47.5 Traceability to project artifacts

Cloud elements participate in ordinary relationships with the rest of the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1376 | The system shall allow Trace, Dependency, Association and any other UML relationship between cloud diagram elements and other model elements such as Requirements, User Stories and Conceptual, Logical or Physical database Tables. | On an AWS diagram, draw a Trace from an RDS element to a Requirement and a Dependency to a Table; confirm both connectors persist and appear in the Traceability window. | P2 |
| FR-LANG-1377 | The system shall allow cloud elements to be placed on, and related to, on-premise infrastructure elements (Nodes, Devices) on the same diagram. | Add a Node to a GCP diagram; connect it to a GCP element; save and reload. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/google-cloud-platform.pdf

### 4.47.6 Notation and EA-specific rendering

Cloud notation is the vendors' published icon sets displayed through EA's Custom Style rendering. Open Architect must ship its own original artwork and must not redistribute Sparx or vendor images except where the vendor licence permits.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1378 | The system shall render cloud diagrams using Custom Style with group boundaries drawn as rectangles with the group icon and label placed as defined by the group pattern. | Compare an imported AWS example diagram against EA rendering. | P2 |
| FR-LANG-1379 | The system shall obtain AWS, Azure and GCP graphics only from the vendors' publicly licensed icon packages, recording each source and licence in the image library Package notes. [unverified] | Inspect the imported library notes; confirm source URL and licence text are present. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/amazon-web-services.pdf, https://aws.amazon.com/architecture/icons/, https://learn.microsoft.com/en-us/azure/architecture/icons/, https://cloud.google.com/icons

## 4.48 Network and deployment-style diagrams

EA 17.2 does not ship a dedicated "Network" MDG Technology or Network diagram Toolbox in the guide material reviewed. Network and infrastructure structure is modeled with the UML Deployment diagram (Deployment Toolbox), the cloud icon sets above, and in the Zachman Framework with a 'Network Architecture' Toolbox page. This section records those touch points so no network capability is lost.

### 4.48.1 Network modeling coverage

Network structure is drawn with existing UML and framework toolboxes rather than a dedicated network technology.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1380 | The system shall provide, in the Zachman Framework technology, a 'Network Architecture' Toolbox page containing the items 'Artifact' (generic information element) and 'Document Artifact' (for detailed information such as network configuration). | Open a Zachman Network Architecture diagram; confirm both items on the page. | P2 |
| FR-LANG-1381 | The system shall support network topology modeling on the UML Deployment diagram using the Deployment Toolbox (Node, Device, Execution Environment, Component, Artifact, Deployment Specification, Communication Path, Deployment, Manifest) and a 'Basic Deployment' pattern item that adds the Basic Deployment Pattern via the 'Add Pattern <name> to Diagram' dialog. | Create a Deployment diagram; draw two Devices linked by a Communication Path; drag 'Basic Deployment' and confirm the pattern dialog. | P2 |
| FR-LANG-1382 | The system shall provide stereotyped Node variants used for infrastructure drawings (for example PC, Server, Router, Switch, Firewall) with distinct icons on Deployment diagrams. [unverified] | Search the Deployment Toolbox for these items; drag each and compare rendering. | P2 |
| FR-LANG-1383 | The system shall not expose a separate 'Network' diagram type unless one is identified in the EA baseline; if found, it shall be added to this chapter. [unverified] | Check the New Diagram dialog for a 'Network' type in EA 17.2 and record the result. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/frameworks/zachman.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://www.omg.org/spec/UML/2.5.1/

## 4.49 Roadmap diagrams and Time Aware modeling

Roadmap diagrams overlay a time scale on an ordinary diagram so element widths map to durations, and use a Diagram Legend to split each element bar into colored phase segments. The Roadmap diagram type belongs to the 'Construction > Project Management' Perspective. Time Aware Modeling (TAM) represents evolution by versioned clones of Packages, diagrams and elements; it is EA-specific and independent of baselines and version control. Only the language-level aspects are specified here.

### 4.49.1 Roadmap diagram type and patterns

Roadmaps are a Project Management diagram type and can also be generated from Model Builder patterns.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1384 | The system shall provide the diagram types 'Project Management', 'Roadmap' and 'Backlog' under the 'Project Management' Select From group of the 'Construction > Project Management' Perspective. | New Diagram; choose that Perspective; confirm the three types. | P2 |
| FR-LANG-1385 | The system shall create a Roadmap diagram with the roadmap timeline already enabled. [unverified] | Create a Roadmap diagram; confirm a timeline is drawn without opening options. | P2 |
| FR-LANG-1386 | The system shall provide a 'Roadmaps' group of pre-designed Roadmap patterns in the Model Builder for the 'Construction > Project Management' Perspective, each pattern creating its Roadmap in its own Package. | Open Model Builder at that Perspective; expand 'Roadmaps'; apply two patterns; confirm two new Packages each containing a Roadmap diagram. | P2 |
| FR-LANG-1387 | The system shall allow a roadmap timeline to be enabled on any diagram, not only on Roadmap diagram types, through the 'Roadmap' command. | Open a Class diagram; right-click background > Roadmap; enable; timeline appears. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/roadmap-diagrams.pdf

### 4.49.2 Roadmap options and time scale

The 'Roadmap options' dialog (ribbon Design > Diagram > Manage > Roadmap, or diagram background context menu 'Roadmap') configures the timeline overlay.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1388 | The system shall provide an 'Enabled' option that shows or hides the roadmap timeline and all Legend-derived roadmap features, without removing Legend effects that are independent of the roadmap. | Enable then disable; segments disappear while Legend auto color on fill remains. | P2 |
| FR-LANG-1389 | The system shall provide an optional 'Roadmap Title' text displayed on the timeline. | Enter a title; it appears on the timeline; clear it; nothing shown. | P2 |
| FR-LANG-1390 | The system shall provide a 'Units' selector including at least 'Years', 'Quarterly', 'Months', 'Days', finer time units and 'Custom'. | Open Units; confirm these values. | P2 |
| FR-LANG-1391 | The system shall offer the full EA unit list Years, Quarterly, Months, Weeks, Days, Hours, Minutes, Seconds and Custom. [unverified] | Compare Units list against EA 17.2. | P2 |
| FR-LANG-1392 | The system shall subdivide each major unit into minor ticks appropriate to the unit (3 per Quarter, 12 per Year, 24 per Day). | Set Quarterly; count 2 ticks (3 divisions) per section; set Years; 11 ticks; set Days; 23 ticks. | P2 |
| FR-LANG-1393 | The system shall provide a 'Show Unit Label' option, enabled by default, that writes "Unit:<Scale>" in the top-left corner for a top timeline and bottom-left for a bottom timeline. | Toggle the option; observe the label appear and disappear in the correct corner. | P2 |
| FR-LANG-1394 | The system shall provide a 'Tick spacing' slider and, when it changes, proportionally lengthen or shorten existing elements so they keep their time alignment. | Place an element spanning one quarter; double the spacing; element width doubles and still spans one quarter. | P2 |
| FR-LANG-1395 | The system shall default 'Timeline Start' to today's date for Years, Quarterly, Months or Days units and disable 'Timeline End' for those units (indefinite timeline). | Choose Months; Start shows today, End is disabled. | P2 |
| FR-LANG-1396 | The system shall, for finer units and Custom, leave Start blank (first marker 0 if unset) and allow an End value; without End, numbering continues to the marker that contains the right edge of the rightmost element; with End, numbering wraps back to Start. | Use Custom with Start 0, End 5; place an element past marker 5; numbering restarts at 0. | P2 |
| FR-LANG-1397 | The system shall, for Custom units, enable 'Scale' (free-text unit label shown as the Unit), 'Marker offset' (units per major section) and 'Ticks' (separators per major section, one fewer than subdivisions). | Set Scale '$US', offset 1000, Ticks 3; major labels read 1000, 2000...; each section shows 4 subdivisions. | P2 |
| FR-LANG-1398 | The system shall provide 'Roadmap Position' with values Top, Bottom and Top & Bottom. | Choose each value; timeline is drawn at those edges. | P2 |
| FR-LANG-1399 | The system shall provide 'Timeline Height' slider, 'Timeline Color' (alternating light and dark shades of the chosen color between sections), 'Line Color', and 'Font' settings for the timeline. | Change each; observe rendering. | P2 |
| FR-LANG-1400 | The system shall provide 'Lines at major intervals' to draw vertical guide lines across the diagram at major section boundaries in the 'Line Color'. | Enable; vertical lines appear at each quarter boundary. | P2 |
| FR-LANG-1401 | The system shall provide 'Center marker labels' to toggle section labels between centered in the section and straddling the section's left edge. | Toggle; observe label positions. | P2 |
| FR-LANG-1402 | The system shall keep the timeline and its text visible at all times while the diagram scrolls vertically and include it in saved images and printouts. | Scroll a tall roadmap; timeline stays pinned; export to PNG; timeline present. | P2 |
| FR-LANG-1403 | The system shall support horizontal Swimlanes on Roadmap diagrams for grouping elements. | Add swimlanes to a roadmap; elements can be placed in lanes under the timeline. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/roadmap-diagrams.pdf

### 4.49.3 Roadmap phase segments and legend

A Diagram Legend with auto color drives the colored phase segments drawn inside each element on a roadmap.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1404 | The system shall provide 'Use legend for phase colors' which, when a Diagram Legend with 'Apply auto color' exists on the diagram, renders every element as a bar divided into colored segments, one per Legend entry, in Legend order. | Add a Legend with four values and 'Apply auto color' and 'Apply Fill'; enable the option; each element shows four equal colored segments. | P2 |
| FR-LANG-1405 | The system shall let the user drag the divider between two segments of an element to change each segment's duration against the timeline, persisting segment boundaries per element. | Drag a divider; reload diagram; boundary stays. | P2 |
| FR-LANG-1406 | The system shall provide the element context command 'Hide/Show Roadmap Segments' opening a dialog with one checkbox per Legend segment. | Right-click element; open the dialog; uncheck a segment; it disappears. | P2 |
| FR-LANG-1407 | The system shall, when a segment is hidden, give its span to the chronologically next visible segment, or to the previous one if the hidden segment is last, keeping total element length and other segment lengths unchanged. | Hide middle segment; following segment widens by that width; hide last; previous widens. | P2 |
| FR-LANG-1408 | The system shall, when a hidden segment is shown again, give it the first time unit of the next segment (or the last time unit of the previous segment when at the end), leaving total length unchanged. | Re-show the segment; it occupies one tick unit at the stated position. | P2 |
| FR-LANG-1409 | The system shall show all segments on newly added elements, and hide by default a segment newly added to the Legend on existing elements. | Add a fifth Legend value; existing elements do not show it; a newly dropped element shows all five. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/roadmap-diagrams.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.49.4 Time Aware modeling language aspects

TAM uses the existing Version property of Packages, diagrams and elements, linked (reference) diagram objects, and Trace connectors; it introduces no stereotypes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1410 | The system shall provide 'Clone Structure as New Version' on a Package (ribbon Design > Package > Manage, and Browser context menu) that asks for a name (defaulting to the Package name) and version number, then a destination Package (existing or new), and creates a copy of the Package hierarchy and its diagrams with the new version applied to every new Package and diagram. | Run on a Package with two sub-Packages and three diagrams; confirm structure copied, versions set, clone diagrams opened as tabs. | P2 |
| FR-LANG-1411 | The system shall place original elements on the cloned diagrams as linked references (not copies) that keep their original version, except that Note, Text and Boundary elements are copied with the diagram and Object and Sequence elements are copied as new elements with the new version and Trace connectors to their originals. | Inspect clone diagram; check element owners and versions; confirm Trace connectors for Objects. | P2 |
| FR-LANG-1412 | The system shall provide 'Clone as New Version' for a single diagram (Design > Diagram > Manage) prompting for a version number and destination Package, and record the clone relationship as a diagram cross-reference. | Clone a diagram; confirm new diagram with version and xref record. | P2 |
| FR-LANG-1413 | The system shall provide a 'Show Diagram Versions' Browser command listing clones newest first with Open Source, Open Target buttons and context options Open Source Diagram, Open Target Diagram, Find Source Diagram and Find Target Diagram. | Clone twice; open the dialog; verify order and each command. | P2 |
| FR-LANG-1414 | The system shall provide 'Clone Element as New Version' (Design > Element > Manage and diagram context menu) on linked elements of a diagram inside the TAM root Package, defaulting the version to the diagram's version, creating the clone in the diagram's Package, also cloning parent and child elements, and excluding Package, Note, Text and Boundary elements and elements already owned by the diagram's Package. | Clone a linked Class with a child; confirm both cloned with version; confirm command absent for a local element and for a Note. | P2 |
| FR-LANG-1415 | The system shall, when cloning an element, redirect each relationship to the newest version of the related element when one exists, otherwise keep the original target, and keep a Trace to the previous version. | Clone A (v2) where B has v2 clone; confirm A v2 links to B v2; Trace A v2 to A v1 exists. | P2 |
| FR-LANG-1416 | The system shall provide the element context command "Update Element to Version '<n>'" that replaces a diagram object linked to an old version with the current version's element. | Use the command; the diagram object now references the newer element. | P2 |
| FR-LANG-1417 | The system shall provide a diagram 'Filter to Version' option that grays out elements whose version differs from the diagram 'Version' field. | Enable on a mixed-version diagram; non-matching elements render grayed. | P2 |
| FR-LANG-1418 | The system shall show 'Source Version' and 'Target Version' columns in the Relationships window. | Open Relationships window; add the columns; values shown. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/time-aware-models.pdf

## 4.50 Kanban diagrams and Gantt view (notation level)

Kanban in EA is a set of properties that can be applied to any diagram, plus a 'Kanban' MDG Technology that supplies four preset diagram types, a Kanban Toolbox page and workflow patterns. It appears under the 'Construction > Kanban' (Kanban Boards) Perspective. Lane binding, resources, searches, charts and backlog management behaviour are owned by the project management chapter (P4); only notation, diagram types and toolboxes are specified here.

### 4.50.1 Technology, diagram types and patterns

The Kanban MDG Technology supplies four preset board types and three workflow patterns built from them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1419 | The system shall provide a 'Kanban' MDG Technology that can be enabled or disabled in 'Specialize > Technologies > Manage Technology', and hide the Kanban diagram types when disabled. | Disable Kanban; New Diagram lacks 'Kanban'; enable; it returns. | P2 |
| FR-LANG-1420 | The system shall provide the Kanban diagram type 'Basic' with lanes Backlog, Queue, In Progress, Done and no lane binding. | Create Basic; verify lanes and that binding is None. | P2 |
| FR-LANG-1421 | The system shall provide the Kanban diagram type 'Backlog' with lanes Low, Medium, High, Critical bound to element Priority. | Create Backlog; verify lanes and binding to Priority. | P2 |
| FR-LANG-1422 | The system shall provide the Kanban diagram type 'Iteration' with lanes Queue, In Progress, Test/Review, Done bound to element Phase. | Create Iteration; verify lanes and binding to Phase. | P2 |
| FR-LANG-1423 | The system shall provide the Kanban diagram type 'Complete' with lanes Ready for Release, Staging, Production, Done bound to element Phase. | Create Complete; verify lanes and binding. | P2 |
| FR-LANG-1424 | The system shall provide Model Builder patterns 'Kanban One Stage Workflow' (one board with Backlog, Queue, In Progress, Test/Review, Done, Deploy lanes bound to Phase), 'Kanban Two Stage Workflow' (Backlog board bound to Priority plus Iteration board with Queue, In Progress, Test/Review, Done, Deploy bound to Phase) and 'Kanban Three Stage Workflow' (Backlog, Iteration and Complete boards). | Apply each pattern; inspect generated diagrams and lanes. | P2 |
| FR-LANG-1425 | The system shall include on multi-board workflow pattern diagrams a drop zone per target board which, on drop, offers 'Move to' and 'Create link on diagram'. | Drag an item on the drop zone in the two-stage pattern; choose each option; verify result. | P4 |
| FR-LANG-1426 | The system shall allow Kanban properties to be added to a diagram of any other type, turning it into a Kanban board, and hide all its connectors while Kanban is enabled. | Enable Kanban on a Use Case diagram; connectors disappear; disable; connectors reappear. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/kanban-features.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf

### 4.50.2 Kanban Toolbox and work item element types

Work items are ordinary model elements; the Kanban page offers the common types and search fills skip non-work element types.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1427 | The system shall open the 'Kanban' Toolbox page automatically whenever a Kanban diagram is opened. | Open a Kanban diagram; the Toolbox shows the Kanban page. | P2 |
| FR-LANG-1428 | The system shall provide on the 'Kanban' Toolbox page work item element types including Feature, User Story, Defect, Change, Issue and Task. [unverified] | Compare page items against EA 17.2. | P2 |
| FR-LANG-1429 | The system shall accept any element type on a Kanban diagram by drag from the Browser, while excluding from Kanban Package/SQL search fills the types ActionPin, Boundary, Chart, Constraint, Diagram Legend, ExpansionRegion, GUIElement, Hyperlink, InterruptibleActivityRegion, ModelView, Note, Package, Port, ProvidedInterface, RequiredInterface, Screen, Sequence, StateNode, Text, TimeSeriesChart and UMLDiagram. | Drag a Use Case: accepted. Run a Package search containing a Note and a Port: neither added. | P2 |
| FR-LANG-1430 | The system shall place a dropped element in the lane matching its bound property value, else in the Default lane, else to the right of the last lane. | Drop items with matching, non-matching values with and without a Default lane; observe placement. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/kanban-features.pdf

### 4.50.3 Kanban notation and appearance

A Kanban board is drawn as lanes and optional sub-lanes holding cards whose content and styling are configurable.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1431 | The system shall draw Kanban lanes as columns with heading cells, optional names in the diagram title bar ('Show Names in Title Bar'), optional locked widths ('Swimlane width locked') and per-lane fill color (hex or palette, 'Default' from preferences). | Configure each option; compare rendering. | P2 |
| FR-LANG-1432 | The system shall support sub-lanes, created with default name '<anonymous>' if unnamed, assigned per parent lane, ordered globally with per-lane overrides ('Set lane order' / 'Reset lane order'). | Create sub-lanes; assign to two lanes; reorder in one lane only. | P2 |
| FR-LANG-1433 | The system shall resize each element on a Kanban diagram to the width of its lane or sub-lane, on move and on lane resize. | Resize a lane; contained cards follow. | P2 |
| FR-LANG-1434 | The system shall provide Kanban appearance settings: Line Color (lane borders with chiseled effect), Font Color, Font, Title Color, Overfilled Color, Underfill Color, Line Width (1, 2, 3), Vertical Spacing (Small, Medium, Large), Hide Names, Bold Font, Hand Drawn, Enable Overfill Highlight, Enable Underfill Highlight, Highlight Hierarchies. | Change each; observe expected rendering. | P2 |
| FR-LANG-1435 | The system shall draw Kanban cards by default in Info View style with a type icon at top right and a priority triangle to its left, red for High, yellow for Medium and none for Low. | Set priorities; compare icons. | P2 |
| FR-LANG-1436 | The system shall provide 'Use Kanban drawing style' with per-card property checkboxes Type, Status, Version, Priority, Bold name, Notes, Capitalize Name, Shadows, Stereotype, Phase, Author, Truncate name, Icon (default on), Checkboxes and Tagged Values, and a 'Native Element drawing style' alternative showing native shapes and compartments including Resources. | Toggle each; observe card content. | P2 |
| FR-LANG-1437 | The system shall draw resource progress as one or more progress bars at the bottom of a card when resources with percent complete are allocated. | Allocate a resource at 50%; bar shows half filled. | P2 |
| FR-LANG-1438 | The system shall color a lane heading with the Overfilled color when the lane holds more items than its Max Items and with the Underfill color when fewer, if the respective highlight is enabled. | Set Max 2; add 3 items; heading changes; reduce to 1; underfill color. | P2 |
| FR-LANG-1439 | The system shall implement lane property binding (Element Phase, Version, Priority, Status, Author or a Tagged Value; Not-Bound, Bind to Left, Read-only Bind, Fill from binding, move confirmation prompt) as specified in the project management chapter. | See project management chapter tests. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/kanban-features.pdf

### 4.50.4 Alternative views including Gantt

A Kanban board, like any diagram, can be shown in other views without altering its layout.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1440 | The system shall let any diagram, including Kanban diagrams, be switched to Gantt View, List View, Specification Manager view and back without changing the diagram layout (ribbon Design > Diagram > Views, context 'Open Diagram in'). | Switch a Kanban diagram to Gantt and back; lanes and positions unchanged. | P2 |
| FR-LANG-1441 | The system shall render the Gantt View as bars for each diagram item's resource allocation with start, finish and percent complete; scheduling behaviour is specified in the project management chapter. | Open Gantt on items with allocations; bars shown. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/kanban-features.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf

### 4.50.5 Construction perspective toolboxes

The 'Construction' Perspective group contains Project Management, Kanban Boards, Reviews and Discussions, Construction View, Test Management, Change Management, Scriptlets, The Data Miner and SPEM perspectives. Construction diagrams render an element's management features as compartments.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1442 | The system shall provide a 'Construction' Perspective group containing the Perspectives All Construction, Project Management, Kanban Boards, Reviews and Discussions, Construction View, Test Management, Change Management, Scriptlets, The Data Miner and SPEM. | Open the Perspective menu; compare. | P2 |
| FR-LANG-1443 | The system shall provide an Extended 'Construction' diagram type, also creatable via 'New Child Diagram > Construction Diagram' on an element, that renders each element with a 'C' marker at bottom right and compartments for Tags, Requirements, Constraints, Testing, Maintenance, Discussions, Reviews, Resources, Projects (Decisions, Events, Issues, Tasks), Notes and Package Contents, shown only when populated. | Create a Construction diagram for an element with a test and an issue; Testing and Maintenance compartments appear; 'C' marker visible. | P2 |
| FR-LANG-1444 | The system shall default Actor elements to Rectangular Notation on Construction diagrams. | Add an Actor; it renders as a rectangle. | P2 |
| FR-LANG-1445 | The system shall provide a Toolbox page for the 'Project Management' diagram type with project management element types (such as Task, Feature, Change, Issue, Defect, Risk, Checklist) and the Common page. [unverified] | Open a Project Management diagram; compare Toolbox. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf

## 4.51 Whiteboard, Hand-drawn and Custom Diagram Style modes, Diagram Legends

These are diagram presentation modes applicable to any diagram, plus the Diagram Legend element. They are grouped as Analysis Perspectives 'Whiteboards' (diagram structures in Whiteboard and/or Hand-drawn mode) and 'Custom Diagram Style' (the Simple Style rendering), and the Publishing Perspective 'Diagram Legends'. Visual details are owned by the rendering chapter; element-level behaviour is listed here.

### 4.51.1 Diagram modes

Hand Drawn and Whiteboard are per-diagram rendering modes usable on any diagram type.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1446 | The system shall provide a diagram 'Hand Drawn' option rendering all diagram content as if roughly sketched by hand. | Enable on a Class diagram; lines and shapes become sketchy; disable reverts. | P2 |
| FR-LANG-1447 | The system shall provide a diagram 'Whiteboard Mode' option rendering with hand-drawn effect, white element fill and white background. | Enable; fills and background become white. | P2 |
| FR-LANG-1448 | The system shall store Whiteboard mode in diagram profile data as 'Whiteboard=1' so MDG diagram profiles can preset it. | Create a diagram profile with Whiteboard=1; new diagrams of that type open in Whiteboard mode. | P2 |
| FR-LANG-1449 | The system shall provide an 'Analysis > Whiteboards' Perspective whose Model Builder patterns create diagrams preset to Whiteboard and/or Hand-drawn mode. | Apply a Whiteboards pattern; diagram opens with those modes. | P2 |
| FR-LANG-1450 | The system shall provide a dedicated 'Whiteboard' Toolbox page of freeform sketch shapes for Whiteboard diagrams. [unverified] | Open a Whiteboards pattern diagram; check for a Whiteboard Toolbox page. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf

### 4.51.2 Custom Diagram Style (Simple Style)

Custom Style is a simplified presentation rendering applied per diagram or per element and edited through a dedicated format toolbar.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1451 | The system shall provide a diagram 'Custom Style' option (also 'Custom Draw' on the diagram Properties 'Elements' tab, kept in sync) that renders elements as white rectangles showing name, stereotype and, in parentheses, Notes, and simplifies connectors to solid lines with basic arrowheads, leaving structural elements such as Ports and stereotyped connectors unchanged. | Enable on a diagram; compare. | P2 |
| FR-LANG-1452 | The system shall provide the element command 'Appearance > Enable Custom Draw Style' to apply Custom Style to one element on a diagram that does not have it enabled. | Apply to one element; only it changes. | P2 |
| FR-LANG-1453 | The system shall provide the Custom Style format toolbar options: Shape (Rectangle, Rounded rectangle, Ellipse, Diamond, Triangle, Polygon with 5 to 10 sides, None), Opacity (0, 25, 50, 75, 100 %), Text position (nine positions plus Custom draggable label), Text orientation (None, Vertical clockwise, Vertical anticlockwise, hiding stereotype and notes when vertical), Icon position (Top Left, Top Center, Top Right, Bottom Left, Bottom Center, Bottom Right) and size (16x16, 24x24, 32x32 default, Image Size), Border style (Solid, Dashed, Dotted, Dashed-and-Dotted, None), Stacks (1 to 4) with Direction (NW, NE default, SW, SE). | Exercise each option on a test element; compare to EA. | P2 |
| FR-LANG-1454 | The system shall, on a Custom Style diagram, offer 'Set as Icon' when an Image Asset is dropped on an existing element and 'Add as element with icon' when dropped on empty space. | Drop an Image Asset in both places; confirm menus. | P2 |
| FR-LANG-1455 | The system shall show a 'Description' Tagged Value as secondary text on Custom Style elements. | Add tag Description='x'; text appears under the name. | P2 |
| FR-LANG-1456 | The system shall treat Custom Style and Info View style as mutually exclusive on an element. | Apply Info View to a Custom Style element; only one style is active. | P2 |
| FR-LANG-1457 | The system shall provide an 'Analysis > Custom Diagram Style' Perspective with three templates and six example patterns in the Model Builder, including a 'Custom Drawing Styles' template. | Open Model Builder at that Perspective; count 3 templates and 6 examples. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.51.3 Diagram Legend element

The Diagram Legend is a model element that documents, and can automatically apply, appearance conventions on its diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1458 | The system shall provide a 'Diagram Legend' element on the 'Common' Toolbox page and a 'New Diagram Legend' button on the UML Elements toolbar. | Drag from Common page; element created. | P2 |
| FR-LANG-1459 | The system shall list Diagram Legends in the Browser as elements but exclude them from diagram renderings of Package contents. | Create a Legend; it appears in the Browser; a Package element showing contents does not list it. | P2 |
| FR-LANG-1460 | The system shall support Simple Legends (manual key entries of value, fill color, line color and line width for elements and connectors, element entries listed before connector entries). | Create entries; Legend renders key rows in that order. | P2 |
| FR-LANG-1461 | The system shall support Auto Legends ('Apply auto color') that temporarily apply fill, border color, border thickness, connector thickness or connector color to diagram items matching a filter on a property (for example Status, Phase, Version, Stereotype, Type), reverting when deactivated. | Legend: Requirement Status='Validated' fill green; matching Requirements turn green; disable; revert. | P2 |
| FR-LANG-1462 | The system shall allow stacking multiple auto Legends on one diagram, combining their effects, with the most recently created or highest Z-order Legend winning when two act on the same display property. | Two Legends both set Class fill; top-most wins. | P2 |
| FR-LANG-1463 | The system shall provide Legend 'Style Options' for the Legend's own background color, title text color and size and border color, defaulting from the Standard Colors preferences. | Change options; Legend frame updates. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/roadmap-diagrams.pdf

## 4.52 Extended diagram types and non-UML built-in toolboxes

EA ships, outside the UML diagram set, a group of 'Extended' diagram types with their own Toolbox pages. The type identifiers used in profiles are Extended::Custom, Extended::Requirements, Extended::Maintenance, Extended::Analysis, Extended::User Interface, Extended::Data Modeling, Extended::ModelDocument, and in other contexts Extended::WSDL and Extended::XMLSchema. Eriksson-Penker, Mind Mapping, User Interface/Wireframe, Data Modeling, WSDL and XML Schema are specified in other sections; Dashboard charts belong elsewhere.

### 4.52.1 Extended diagram types

Extended diagram types are EA-defined, non-UML diagram kinds with their own default Toolbox pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1464 | The system shall provide an 'Extended' Select From group offering at least the diagram types Analysis, Custom, Requirements, Maintenance, User Interface, Data Modeling, Construction and Dashboard. | New Diagram > All Perspectives > Extended; list types. | P2 |
| FR-LANG-1465 | The system shall accept the identifiers Extended::Custom, Extended::Requirements, Extended::Maintenance, Extended::Analysis, Extended::User Interface, Extended::Data Modeling and Extended::ModelDocument as _defaultDiagramType initial values in profiles. | Set _defaultDiagramType='Extended::Analysis' on a Metaclass; make a stereotyped element composite; child diagram is Analysis. | P2 |
| FR-LANG-1466 | The system shall render a Dashboard diagram so that it auto-sizes to the display and disable Pan & Zoom for it; Dashboard chart elements are specified in the reporting chapter. | Open a Dashboard diagram; resize window; content scales. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/architecture-frameworks.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.52.2 Analysis Toolbox

The Analysis page offers stereotyped elements for early domain and process capture.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1467 | The system shall provide an 'Analysis' Toolbox page for Analysis diagrams containing Process (stereotyped Activity), Boundary, Control and Entity (stereotyped Objects), together with UML items used in early analysis. | Open an Analysis diagram; confirm Process, Boundary, Control, Entity. | P2 |
| FR-LANG-1468 | The system shall include on the Analysis page the UML items Activity, Action, Object, Collaboration, Information Item, Note and the connectors Association, Dependency, Realization, Trace, Information Flow, Control Flow, Object Flow. [unverified] | Compare page items against EA. | P2 |
| FR-LANG-1469 | The system shall make the Business Modeling pages (worker, case worker, entity, controller extensions) available to Analysis diagrams. | Search Toolbox for Business Modeling from an Analysis diagram; items usable. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.52.3 Custom Toolbox

The Custom page collects EA's non-UML extension elements for requirements, issues, changes, screens and tests.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1470 | The system shall provide a 'Custom' Toolbox page for Custom diagrams containing Requirement, Issue, Change, Screen (stereotyped Class), UI Control, Test Case and Entity (deprecated, superseded by Table). | Open a Custom diagram; confirm the items. | P2 |
| FR-LANG-1471 | The system shall include Table and the connectors Realize, Trace, Dependency, Association, Aggregate and Generalize on the Custom page. [unverified] | Compare against EA. | P2 |
| FR-LANG-1472 | The system shall link Issue and Change elements to affected elements with Trace connectors and Requirements to implementing elements with Realize connectors. | Draw each; Quick Linker offers these. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf

### 4.52.4 Requirements and Extended Requirements Toolbox

These pages provide the Requirement element and its typed variants, checklists and structure patterns.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1473 | The system shall provide a 'Requirements' Toolbox page containing Requirement, specific stereotyped Requirement types, Feature, Risk, Requirements Checklist and the two Requirements Patterns (Functional and Non-Functional structures each with a Checklist). | Open a Requirements diagram; confirm items; drag each pattern. | P2 |
| FR-LANG-1474 | The system shall provide an 'Extended Requirements' Toolbox page containing the Requirements Checklist, a stereotyped Checklist pre-populated with ten characteristics of a good Requirement. | Drag it; ten checklist items present. | P2 |
| FR-LANG-1475 | The system shall provide on the 'Extended Requirements' page stereotyped Requirement types such as Functional, Non-Functional, Business, Stakeholder, Constraint, Performance, Usability, Interface and Display. [unverified] | Compare page items against EA. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/mbse-and-sysml.pdf

### 4.52.5 Maintenance Toolbox

The Maintenance diagram is a change management view built from structured comment and work elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1476 | The system shall provide a Maintenance diagram type (a Custom diagram extension) whose 'Maintenance' Toolbox page contains Package, Issue, Change, Task, Test Case (stereotyped Use Case), Entity, Test, Defect and Review elements, and the Aggregation connector. | Open a Maintenance diagram; confirm items. | P2 |
| FR-LANG-1477 | The system shall represent Issue, Change and Defect elements as structured comments linked to affected elements by Trace connectors. | Create each; link with Trace; persists. | P2 |
| FR-LANG-1478 | The system shall allow Task elements to receive resource allocations distinct from the parent element and be shown on Gantt views. | Allocate to a Task; Gantt shows it. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf

### 4.52.6 Governance, Dynamic Viewpoints and Charts toolbox lists

These general pages hold management Artifacts, dynamic display Artifacts and chart Artifacts; only their item lists are fixed here.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1479 | The system shall provide a 'Governance' Toolbox page containing Requirement, Change, Issue, Review, Discussion Artifact, Checklist Artifact, Audited Checklist Artifact, Matrix Specification Artifact and Feature Mapping Artifact. | Open the page; confirm items. | P2 |
| FR-LANG-1480 | The system shall create a Feature Mapping Artifact with stereotype <<EAFeatureMapping>>, and a Matrix Specification Artifact that opens the Relationship Matrix with its stored profile on double-click. | Drag each; check stereotype; double-click the Matrix Specification. | P2 |
| FR-LANG-1481 | The system shall provide a 'Dynamic Viewpoints' Toolbox page containing Scriptlet Artifact, Model View Artifact, Custom Table Artifact and Working Set Artifact. | Open the page; confirm the four items. | P2 |
| FR-LANG-1482 | The system shall provide a 'Charts' Toolbox page listing chart Artifacts (including Standard Chart Artifact) whose behaviour is specified in the reporting chapter. | Open the page; confirm items exist. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

## 4.53 Model Perspectives, MDG Technology Builder, Model Add-Ins, Process Guidance, Scriptlets and Data Miner

This group covers EA's self-customisation languages: Perspective workspace modeling (Perspectives, technology sets, ribbon sets), the Profile toolbox and MDG Technology Builder used to build modeled MDG Technologies, Model Add-Ins, Scriptlets and the Data Miner. They appear under the 'Custom Technologies' (MDG Technology Builder, Model Perspectives, Model Add-Ins), 'Publishing' (Process Guidance) and 'Construction'/'Management' (Scriptlets, Data Miner) Perspective groups. Only notation and toolbox level is specified; execution engines are owned by the scripting/automation chapter.

### 4.53.1 Perspective modeling

Administrators model custom Perspectives, technology sets and ribbon sets on a perspective workspace diagram and link them to security groups.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1483 | The system shall provide a perspective workspace Package (<<perspective workspace>>, also exported as <<workspace perspective>>) containing a perspective workspace diagram which, when opened, shows the 'Model Perspectives' Toolbox. | Create via Model Builder; open diagram; Toolbox shows Model Perspectives page. | P2 |
| FR-LANG-1484 | The system shall provide on the Model Perspectives Toolbox the items perspective (Class <<perspective>>), technology set (Class <<technology set>> with tag 'Strict' boolean), technology (Attribute <<technology>>), ribbon set (Class <<ribbon set>> with tag 'default ribbon'), ribbon category (Class <<ribbon category>>), ribbon group (Attribute <<ribbon group>>), security group (Class <<security group>>), internal perspective (Class <<internal perspective>>), and the connectors Linked To and <<has>>. | Open the Toolbox; confirm each item and its stereotype/tag. | P2 |
| FR-LANG-1485 | The system shall, when a technology Attribute is dropped on a technology set, present a picker listing all available technologies. | Drop; dialog lists technologies; selection names the attribute. | P2 |
| FR-LANG-1486 | The system shall, when a security group element is dropped, present the model's security groups, or only '<Model Default>' in a non-secured model. | Drop in both kinds of model; compare choices. | P2 |
| FR-LANG-1487 | The system shall provide the context command 'Set Restrictions' on a technology set. | Right-click technology set; command present. | P2 |
| FR-LANG-1488 | The system shall provide the patterns 'Internal Perspective Groups' (one internal perspective per built-in group), 'Complete Ribbon Set' (every ribbon category except Start with every ribbon group) and 'Technology Set' (one technology set per built-in perspective). | Apply each; count created elements. | P2 |
| FR-LANG-1489 | The system shall provide 'Specialize > Technologies > Publish Perspective' on a perspective workspace Package, opening the Perspective Sets dialog to load and activate the modeled perspectives into the 'Shared Sets' group. | Publish; new perspectives listed under Shared Sets. | P4 |
| FR-LANG-1490 | The system shall support Personal ribbon sets (stored in the user's AppData) and Shared ribbon sets (stored in the model) created from the 'Ribbons' tab of Perspective Sets and assignable to security groups. | Create one of each; reopen model on another profile; only shared set present. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf

### 4.53.2 Profile Toolbox and MDG Technology Builder

MDG Technologies are modeled with the Profile Toolbox, its Profile Helpers and the MDG Technology Builder templates.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1491 | The system shall provide a 'Profile' Toolbox page containing Profile (Package), Stereotype, Metaclass, Enumeration, Data Type, Model Pattern, Diagram Property, Removed Attribute and the connectors Extension, Generalize and Tagged Value. | Open a Profile diagram; confirm items. | P2 |
| FR-LANG-1492 | The system shall give the Model Pattern element two tagged values: 'pattern' (reference to a Package stored internally) and 'rtf' (reference to a document Artifact whose linked document is stored internally). | Create one; inspect tags. | P2 |
| FR-LANG-1493 | The system shall provide a 'Profile Helpers' Toolbox page whose items include Add Stereotype, Create Custom Toolbox, Add Toolbox Page and Add Diagram Extension, each opening a guided dialog. | Drag each; dialog opens. | P2 |
| FR-LANG-1494 | The system shall provide Profile Helper items for creating an MDG Technology Package and hidden Toolbox sub-menus. [unverified] | Compare page items against EA. | P2 |
| FR-LANG-1495 | The system shall provide a 'Management > MDG Technology Builder' Model Builder group with a 'Basic Template' pattern that, after prompting for a technology name, creates three Packages named after it with stereotypes <<profile>>, <<diagram profile>> and <<toolbox profile>>, each with sample content. | Apply; check three Packages and stereotypes. | P2 |
| FR-LANG-1496 | The system shall support a modeled <<mdg technology>> Package whose child profile Packages are generated into an active MDG Technology, and export/import of such Packages plus perspective workspaces, model frameworks and model add-ins to a Viewpoint file (.ssviewpt) via 'Save to Viewpoint File' and 'Import Viewpoint File'. | Export a modeled technology; import into a new model; technology becomes active. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.53.3 Model Add-Ins and Process Guidance

Model Add-Ins and Process Guidance are customisation and publishing Perspectives whose toolbox content is only partly documented in the reviewed guide volumes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1497 | The system shall provide a 'Custom Technologies > Model Add-Ins' Perspective with a Toolbox page for defining model-based add-ins as stereotyped Class elements whose Receptions receive EA broadcast events and whose behaviour is written in JavaScript; execution is specified in the automation chapter. [unverified] | Open the Perspective; check Toolbox page and element stereotype. | P4 |
| FR-LANG-1498 | The system shall provide a 'Publishing > Process Guidance' Perspective with Model Builder templates for working up process guidance models. [unverified] | Open the Perspective; check templates. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.53.4 Scriptlets and Data Miner (element level)

Scriptlets and the Data Miner are modeled as Artifacts and stereotyped elements; their execution belongs to the automation chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1499 | The system shall provide a Scriptlet Artifact (Dynamic Viewpoints page, Perspective 'Construction > Scriptlets') placeable any number of times on any diagram and on multiple diagrams, with context commands 'Edit Script', 'Run Script' and 'Debug Script' and a 'Scriptlets > Simple' Model Builder pattern. | Drag a Scriptlet; confirm commands; apply pattern. | P2 |
| FR-LANG-1500 | The system shall run Scriptlets in Z-order when the diagram loads or reloads, exposing theDiagram, theElement and theInstance, without writing changes back to the repository. | See automation chapter. | P4 |
| FR-LANG-1501 | The system shall support the '_scriptlet' special attribute in stereotype definitions. [unverified] | Define a stereotype with _scriptlet; observe effect per EA. | P2 |
| FR-LANG-1502 | The system shall provide a 'Data Miner' diagram type and Toolbox page (Perspective 'Management > Data Miner', also reachable via 'Find Toolbox Item' and Ctrl+Shift+3) containing DMConnection (<<SSDataSource>>), DMSet and DMScripts (<<SSHarvester>> with ProcessData() operation) elements and the connectors Data Source (DMSet to DMConnection) and Data Harvester (DMScripts to DMSet). | Open Toolbox; confirm items, stereotypes and allowed connector directions. | P2 |
| FR-LANG-1503 | The system shall provide DMConnection Type values ODBC, EA Repository, File, External Data and URL (with properties URL, Method GET/POST/PUT, User, Password, Ignore SSL Errors, Data to POST, Additional Headers), and DMSet Type values SQL and None. | Open Properties of each; compare drop-downs. | P2 |
| FR-LANG-1504 | The system shall provide the context commands 'Edit Data Miner Connection' on DMConnection and 'Open Data Miner Visualizer' on SQL DMSet; data retrieval and script execution are specified in the automation chapter. | Right-click each; commands present. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

## 4.54 Case, review, test and change management toolboxes

These management areas each have a Construction Perspective and use Toolbox elements defined on the Governance, Maintenance and Test Domain pages. Case Management in EA is provided by the CMMN technology (specified in its own section, including the 'Analysis' CMMN Perspective with 'Claims Management' example and 'Basic 5-Task Plan'); no separate Case Management technology was found. Behaviour of reviews, tests and maintenance items is owned by the P4 chapters.

### 4.54.1 Reviews and Discussions

Team review and discussion are represented by dedicated elements available from the Governance page.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1505 | The system shall provide a 'Construction > Reviews and Discussions' Perspective exposing Review elements and Discussion Artifacts. | Select Perspective; Toolbox shows these items. | P2 |
| FR-LANG-1506 | The system shall provide a Review element that records start date, end date and responsible team members, and a Discussion Artifact that hosts a model-level discussion with Notes and an optional Linked Document; review workflow is specified in the collaboration chapter. | Create both; set fields; save and reload. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

### 4.54.2 Test Management

Test modeling uses Test Domain elements, Test Case and Test elements, and the element Testing compartment.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1507 | The system shall provide a 'Construction > Test Management' Perspective. | Select it in the Perspective menu. | P2 |
| FR-LANG-1508 | The system shall provide a Test Domain diagram with a 'Test Domain' Toolbox page containing Test Cut, Test Set and Test Suite elements. | Open a Test Domain diagram; confirm items. | P2 |
| FR-LANG-1509 | The system shall provide a Test Case element (stereotyped Use Case) on the Custom and Maintenance pages and a Test element representing a scenario step. | Drag both; check base types. | P2 |
| FR-LANG-1510 | The system shall show an element 'Testing' compartment (diagram profile flag ShowTests=1) listing element tests; test records and execution are specified in the testing chapter. | Enable; compartment lists tests. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/testing.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf

### 4.54.3 Change Management

Change management uses Issue, Change, Defect, Task and Feature elements and the element Maintenance compartment.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-LANG-1511 | The system shall provide a 'Construction > Change Management' Perspective using the Maintenance and Governance element types Issue, Change, Defect, Task and Feature. | Select it; confirm Toolbox items available. | P2 |
| FR-LANG-1512 | The system shall allow Issue, Change and Defect elements to be dropped from the 'Custom' and 'Common' pages as well as the Maintenance page. | Open a Class diagram; locate Issue on Common page; drag. | P2 |
| FR-LANG-1513 | The system shall show an element 'Maintenance' compartment (ShowMaint=1) listing the six maintenance item types Features, Changes, Documents, Issues, Tasks and Defects; their management is specified in the project management chapter. | Add a defect item; enable compartment; it lists. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/pm.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-perspectives.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/mdg-technologies.pdf
