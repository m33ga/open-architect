# 10 - Requirements, project management, collaboration, simulation and automation

Area code: `MGT`

Baseline: Sparx Systems Enterprise Architect 17.2, Ultimate edition, as described by the Enterprise Architect User Guide for version 17.2 (online guide at https://sparxsystems.com/enterprise_architect_user_guide/17.2/ and the matching 17.2 PDF User Guide library dated 28 May 2026 at https://sparxsystems.com/resources/user-guides/17.2/). The online HTML pages refuse automated retrieval, so the facts in this chapter were taken from the 17.2 PDF library, which is generated from the same help topics.

Scope: requirements engineering, scenarios and use case management, project management (resources, effort, risk, metrics, Gantt, estimation, Kanban, issues, tasks), maintenance items, testing, collaboration (discussions, reviews, chat, model mail, journal, diary, library, calendar), workflow governance, model simulation (UML, BPMN, Win32 UI, Executable StateMachines, BPSim, DMN, SysML parametrics, solvers), and automation and extensibility (automation interface, scripting, add-ins, model add-ins, command line, protocol handlers, Pro Cloud Server style integrations, Data Miner). Repository security, auditing engine, baselines and version control are owned by the repository and enterprise chapters; this chapter only states the views and hooks they need here.

Conventions used in this chapter:

- "Automation interface" means the Open Architect object model that is call-compatible with the EA Object Model (COM interop on Windows and a Java binding), and is the same object model used by scripts and add-ins.
- Class and member names listed in sections 33 to 41 are required verbatim so that existing EA scripts and add-ins run unmodified.

## 1. Requirement elements and properties

Requirements are modeled as external Requirement elements (first class elements in the Browser) or as internal requirements (responsibilities) recorded on another element. Requirement elements carry the common element properties plus requirement-specific ones and may be specialised by stereotypes (for example SysML requirement kinds).

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-001 | The system shall provide a Requirement element type available on Requirements diagrams and in the Requirements toolbox page, rendered with the requirement icon in the top right corner. | Drop a Requirement on a Requirements diagram; it renders with the icon. | P2 |
| FR-MGT-002 | Requirement elements shall carry the properties Name, Alias, Notes, Status, Priority, Difficulty, Phase, Version, Author, Type (requirement type), Stability, Keywords, Created and Modified dates. | Open the Requirement properties; every listed property is editable and persisted. | P4 |
| FR-MGT-003 | The Priority and Difficulty properties shall take values Low, Medium and High. | Set each value; it persists. | P4 |
| FR-MGT-004 | The Status property shall take its values from the Status Types reference list, which by default contains Proposed, Approved, Implemented, Mandatory and Validated, extendable by the user. | Add status "Rejected" to the reference list; it is selectable. | P4 |
| FR-MGT-005 | The requirement Type shall take its values from the Requirement Types reference list (for example Functional, Non-Functional, Performance, Display, Usability [unverified default list]), editable by the user. | Add a type "Security"; it is selectable on requirements. | P4 |
| FR-MGT-006 | Requirement properties shall be showable as compartments on diagrams (notes, Tagged Values, requirement properties) per diagram or per element, with diagram-level settings taking precedence and a configurable notes length per element. | Enable the notes compartment on one element only; only it shows notes. | P4 |
| FR-MGT-007 | A Requirement shall be displayable in a rectangular notation with stereotype and status colour indicator, as an alternative to the icon notation. | Switch notation; the element redraws as a rectangle with the stereotype. | P4 |
| FR-MGT-008 | SysML requirement elements (Requirement, and stereotyped kinds such as functional, interface, performance, physical and design constraint requirements of the SysML profile) shall carry the SysML id and text properties and be traceable by SysML relationships (deriveReqt, satisfy, verify, refine, trace, copy, containment). | Create a SysML Requirement with id and text; satisfy it from a Block; the relationship is recorded. | P4 |
| FR-MGT-009 | The system shall auto-name and auto-number new elements per element type and stereotype according to Auto Names and Counters settings (prefix, counter start, suffix, apply to alias or name). | Configure "REQ-###" for Requirement; new requirements are named REQ-001, REQ-002. | P4 |
| FR-MGT-010 | The system shall support requirement naming and numbering conventions through Package and element level numbering (level numbers) shown in the Browser and Specification Manager. | Turn on level numbering; items show 1, 1.1, 1.2. | P4 |
| FR-MGT-011 | The system shall provide a Requirements Checklist element that lists checklist items with a checked state, editable on the diagram. | Create a checklist with three items, tick one; the state persists. | P4 |
| FR-MGT-012 | Requirement elements shall be creatable and edited in the Specification Manager (chapter 09) with the same properties. | Edit priority in the Specification Manager; the element's priority changes. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 2. Internal and external requirements

Internal requirements are responsibilities stored on an element; they can be moved out to become external Requirement elements connected back to the owner.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-013 | The system shall record internal requirements on any element with fields Name (requirement text), Type, Status, Difficulty, Priority, Stability, Last Update and Notes. | Add an internal requirement to a Use Case; it appears in the element's Requirements list. | P4 |
| FR-MGT-014 | The system shall list an element's internal and external requirements together, distinguishing external requirements (connected by Realization) from internal ones. | Connect an external requirement by Realization; it appears in the list marked external. | P4 |
| FR-MGT-015 | The Move External command shall convert an internal requirement into a Requirement element in a chosen Package and create a Realization connector from the original element to it, deleting the internal entry. | Run Move External; the internal entry is gone and a connected Requirement exists. | P4 |
| FR-MGT-016 | Internal requirements shall be reportable through the Element > Requirement template section and searchable through the Internal Requirements search. | Generate a report; internal requirements appear. | P4 |
| FR-MGT-017 | Creating a Realization from an element to a Requirement shall make that requirement visible as an external requirement of the element in its requirement list. | Draw the connector; the list updates immediately. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 3. Requirement status colour coding

Requirement status can be shown as colour on diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-018 | When the preference "Show status colors on diagrams" is on, Requirement elements shall be coloured by status: Yellow for Proposed, Blue for Approved, Green for Validated, Orange for Mandatory and Black for Implemented. | Set five requirements to each status; each shows the specified colour. | P4 |
| FR-MGT-019 | The status-to-colour mapping shall be configurable per status in the Status Types reference data, including for user-added statuses. | Assign red to "Rejected"; rejected requirements show red. | P4 |
| FR-MGT-020 | In rectangle notation the status colour shall appear in the requirement icon at the top right corner. | Switch notation; the icon carries the status colour. | P4 |
| FR-MGT-021 | Status colours shall be honoured by document generation and image export when "Show status colors" is selected in document options. | Generate with the option on; diagram images show status colours. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 4. Requirements structure, tracing and change impact

Requirements are organised into hierarchies by Package nesting and by composition and aggregation, traced to other elements by Realization, Trace, Derive, Refine, Satisfy and Verify relationships, and monitored for change.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-022 | The system shall provide a Requirements diagram type with a Requirements toolbox (Requirement, Feature, Checklist, Issue, Change, Package, Composition, Aggregation, Realization, Trace, Dependency and related items). | Create a Requirements diagram; the toolbox lists the items. | P2 |
| FR-MGT-023 | The system shall support requirement hierarchies through nested Packages, through nesting requirements under requirements in the Browser, and through Composition and Aggregation connectors between requirements. | Nest one requirement under another in the Browser; the hierarchy shows in the Specification Manager. | P4 |
| FR-MGT-024 | The system shall trace requirements to model elements with Realization, Trace, Derive, Refine, Satisfy and Verify connectors and show these links in the Traceability window, Relationship Matrix and Relationships window. | Create each connector; each appears in all three views. | P4 |
| FR-MGT-025 | The system shall derive test cases from requirements by importing a requirement or constraint as a test (see Testing). | Import a requirement as a test; a test record named after it is created. | P4 |
| FR-MGT-026 | The system shall support impact analysis of a changed requirement by listing all elements that trace to it directly or transitively. | Change a requirement; the impact list contains its realizing components. | P4 |
| FR-MGT-027 | The system shall record requirement changes as Change maintenance items, and the auditing view shall show the history of property changes on a requirement when auditing is enabled. | Edit a requirement's text with auditing on; the audit view lists before and after values. | P5 |
| FR-MGT-028 | The system shall support requirement volatility tracking through change counts per requirement and a chart or search that lists requirements by number of changes in a period. [unverified mechanism] | Change one requirement three times; it ranks first in the volatility list. | P4 |
| FR-MGT-029 | The system shall support requirement reuse by referencing requirements from shared Packages, by copy (Full Structure for Duplication) and by Reusable Asset Service import. | Paste a requirement Package from another model; new GUIDs are assigned. | P4 |
| FR-MGT-030 | The system shall compare requirements against a baseline and show differences per property. | Baseline a Package, change a requirement, compare; the changed property is highlighted. | P5 |
| FR-MGT-031 | The system shall model assumptions and constraints as element constraints (pre-condition, post-condition, invariant) and as Constraint elements linked to requirements. | Add an invariant; it is reported by the Constraint section. | P4 |
| FR-MGT-032 | The system shall prioritise requirements with priority properties, Tagged Values and a dedicated requirement priority view sorted by priority in the Specification Manager or Package Browser. | Sort the list by Priority. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 5. Requirement import and export

Requirements can be imported from other models, text documents, spreadsheets, XMI and requirement management tools.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-033 | The system shall import requirements from another Open Architect or EA model by Copy to Clipboard (Full Structure for Duplication) and Paste Element(s) or Paste Package from Clipboard, assigning new GUIDs. | Copy three requirements between two open models; copies have new GUIDs. | P4 |
| FR-MGT-034 | Dragging highlighted heading and text from a text editor onto a diagram shall offer an element type menu and create an element with the heading as Name and the remaining text as Notes. | Drag text onto a Requirements diagram, choose Requirement; it is created with name and notes. | P4 |
| FR-MGT-035 | The system shall import and export requirements through CSV using CSV specifications (field mapping, delimiter, preserve hierarchy option) in the CSV Import/Export dialog. | Import a CSV of 50 requirements; 50 elements are created with mapped fields. | P4 |
| FR-MGT-036 | The system shall import requirements from XMI exported by another model (Import Package from Native/XMI File, Ctrl+Alt+I). | Import an XMI file; requirements appear. | P2 |
| FR-MGT-037 | The system shall import requirements from any file format through a user script that reads the file and creates elements via the automation interface. | Run a sample script that reads a JSON file; requirements are created. | P4 |
| FR-MGT-038 | The system shall import requirements registered in a Reusable Asset Service. | Import a registered requirements asset. | P5 |
| FR-MGT-039 | The system shall import and export requirements in OMG ReqIF 1.2 format, mapping SpecObjects to Requirement elements, SpecHierarchy to nesting and attribute definitions to properties and Tagged Values. | Round-trip a ReqIF file; object count, hierarchy and attribute values are preserved. | P5 |
| FR-MGT-040 | The system shall provide a link to IBM DOORS (MDG Link for DOORS equivalent): create a link from a Package to a DOORS module, export requirements to DOORS and import requirements from DOORS, preserving hierarchy and mapping attributes. | Against a DOORS test module, export then import; requirement text and hierarchy match. | P5 |
| FR-MGT-041 | The system shall import and export spreadsheets (CSV and XLSX through a mapping) for requirements and other elements. [unverified for XLSX in baseline] | Export to XLSX, edit, reimport; changes apply. | P4 |
| FR-MGT-042 | The system shall provide requirements documentation outputs: Project Glossary, Software Requirements Specification (template-based), Use Case Report and Data Dictionary. | Generate each; documents are produced. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/model-exchange.pdf

## 6. Scenarios and use case management

The Scenario Builder records structured scenarios (basic path, alternate and exception paths) on Use Cases and other elements, generates behavioural diagrams and tests from them, and keeps them synchronised.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-043 | The system shall provide a Scenario Builder in which each element can have multiple scenarios with Name, Type (Basic Path, Alternate, Exception and user types), and Notes. | Add three scenarios of different types to a Use Case. | P4 |
| FR-MGT-044 | Each scenario shall have structured steps with step number, actor or system indicator, Action, Uses (linked elements), Results and State, editable in a grid with insert, delete, move up and down. | Create five steps; numbering updates automatically. | P4 |
| FR-MGT-045 | A step shall be the start or join point of alternate and exception paths (extensions), each extension referring to a scenario, with automatic step numbering such as 2a, 2b. | Add an extension at step 2; it is numbered 2a and linked to the alternate scenario. | P4 |
| FR-MGT-046 | Typing an element name in a step shall allow linking that element (context reference) so the step's Uses column refers to model elements, highlighted in the text. | Type an Actor's name; it becomes a link. | P4 |
| FR-MGT-047 | The Scenario Builder shall record pre-conditions, post-conditions and constraints of the scenario in a Constraints tab and context references in a Context tab. | Add a pre-condition; it is stored as a constraint. | P4 |
| FR-MGT-048 | The system shall generate an Activity diagram, an Activity diagram with Action Pins, a Sequence diagram, a State Machine diagram and a Robustness diagram from a structured scenario as a child of the element. | Generate each type; diagrams contain one node or message per step and branch at extensions. | P4 |
| FR-MGT-049 | The system shall synchronize structured steps with generated diagrams (update diagram from steps) so that later edits of steps can be pushed to the generated diagrams. [unverified bidirectionality] | Edit a step and regenerate; the diagram updates without duplicates. | P4 |
| FR-MGT-050 | The system shall generate test records (Scenario tests) from scenarios, including a test per path. | Generate tests; one Scenario test per path exists. | P4 |
| FR-MGT-051 | The system shall copy scenarios between elements and convert free-text scenario notes into structured steps (line per step). | Convert a 4-line notes scenario; 4 steps are created. | P4 |
| FR-MGT-052 | The automation interface shall expose scenarios through Scenario, ScenarioStep and ScenarioExtension classes and the ScenarioStepType, ScenarioDiagramType and ScenarioTestType enumerations, including generation methods. | A script creates a scenario with steps and generates an Activity diagram. | P4 |
| FR-MGT-053 | The system shall provide the "Find Scenarios" search and report scenarios through the Scenario template sections. | Run the search; elements with scenarios are listed. | P4 |
| FR-MGT-054 | Use Case elements shall carry a Complexity property (Easy, Medium, Difficult) used by Use Case estimation. | Set complexity; the estimation reflects it. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/testing.pdf

## 7. Glossary and data dictionary

The Project Glossary records terms with type and meaning, usable from notes and reports.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-055 | The system shall maintain a Project Glossary of terms with fields Term, Type (from a glossary type list, default Business and Technical) and Meaning. | Add a term; it is listed with its type. | P4 |
| FR-MGT-056 | The Glossary view shall allow add, modify, delete, filter by type and search, and export the glossary to RTF or DOCX via the Glossary template. | Filter by Technical; only technical terms show. | P4 |
| FR-MGT-057 | Glossary terms shall be highlighted in element notes and Linked Documents, with the meaning shown on hover, and insertable through autocompletion. [unverified for autocompletion] | Hover a term in notes; its meaning appears. | P4 |
| FR-MGT-058 | The system shall create a glossary term from selected notes text. | Select a word in notes, choose create term; the term exists. | P4 |
| FR-MGT-059 | The system shall support Glossary elements on diagrams that display filtered glossary terms. [unverified] | Place a glossary element; terms show. | P4 |
| FR-MGT-060 | Glossary terms shall be importable and exportable as reference data, and exposed through the automation interface (Repository.Terms, Term class) with EA_OnPreNewGlossaryTerm, EA_OnPostNewGlossaryTerm and EA_OnPreDeleteGlossaryTerm broadcasts. | Create a term via script; the post-new event fires. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 8. Project resources and reference data

Project resources (people), roles, effort types, risk types, metric types and test, maintenance and status types are project-wide reference lists used by the management features.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-061 | The system shall maintain a list of Project Resources (people) with name, organisation, phone, mobile, fax, email, notes and roles. | Add a resource; it is selectable in Resource Allocation. | P4 |
| FR-MGT-062 | The system shall maintain Project Roles with name, description and notes. | Add a role; it is selectable in allocations. | P4 |
| FR-MGT-063 | The system shall maintain project Authors and Clients lists with name, roles and contact details, selectable in element properties. | Add an author; it is selectable as element author. | P4 |
| FR-MGT-064 | The system shall maintain Effort Types, Metric Types, Risk Types, Test Types, Maintenance statuses, Constraint Types, Requirement Types, Status Types, Scenario Types and Problem Types (priority, status, type lists for maintenance items) as editable reference lists. | Add an entry to each list; it appears in the related editor. | P4 |
| FR-MGT-065 | All reference lists shall be transferable between models through Export Reference Data and Import Reference Data. | Export and import into another model; lists match. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf

## 9. Resource Allocation

Resource Allocation assigns project resources to elements that represent work, with dates, time and progress.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-066 | The system shall provide a Resource Allocation window for the selected element listing its allocations and editing Resource, Role, Start Date, End Date, Percent Complete, Expected Time, Allocated Time, Expended Time, Description and History. | Add an allocation with all fields; it persists. | P4 |
| FR-MGT-067 | The system shall assign multiple resources to one element and one resource to multiple elements in a single operation (Assign Multiple Resources). | Assign two resources to five elements; ten allocations exist. | P4 |
| FR-MGT-068 | Elements with resource allocations shall display a progress bar on diagrams when the diagram option is enabled, showing percent complete. | Set 50%; the bar is half filled. | P4 |
| FR-MGT-069 | Progress bars shall be configurable: source (resource allocations, Tagged Value, or derived from status values), colours per completion range, position and size. [unverified option list] | Map status "Done" to 100%; the bar reflects it. | P4 |
| FR-MGT-070 | The system shall show project items (resources, effort, risk, metrics, tests, maintenance) as compartments on diagram elements when the element's compartment visibility is set. | Enable the resource compartment; allocations display in the element. | P4 |
| FR-MGT-071 | The system shall provide searches and charts over allocations (Active Tasks, Overdue, Completed, Ending Today, Starting Today, 30 day summaries and the corresponding charts). | Run each command. | P4 |
| FR-MGT-072 | The system shall provide a Project Tools window collecting the project management windows (Resources, Effort, Risks, Metrics, Tests, Maintenance) for the current element. [unverified composition] | Open the window; the tabs list the element's records. | P4 |
| FR-MGT-073 | The automation interface shall expose allocations through Element.Resources (Resource class) and project resources through Repository.Resources and ProjectResource, ProjectRole classes. | Read allocations in a script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 10. Effort, risk and metrics

Effort, Risk and Metric records quantify work and exposure per element.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-074 | The system shall record Effort items per element with Name, Type (Effort Types), Time (numeric) and Notes. | Add an effort of 5 units; it persists. | P4 |
| FR-MGT-075 | The system shall record Risk items per element with Name, Type (Risk Types), Weight (numeric) and Notes. | Add a risk with weight 0.8. | P4 |
| FR-MGT-076 | The system shall record Metric items per element with Name, Type (Metric Types), Weight and Notes. | Add a metric. | P4 |
| FR-MGT-077 | The system shall total effort, risk weight and metrics over a Package for reports and charts. [unverified aggregation UI] | Chart total effort per Package. | P4 |
| FR-MGT-078 | Effort, risks and metrics shall be reported by the Project Management Report template and included in HTML reports when Resource allocations are included. | Generate the report. | P4 |
| FR-MGT-079 | The system shall move or copy effort, risk, metric, decision and event records between elements. | Move a risk to another element. | P4 |
| FR-MGT-080 | The automation interface shall expose Element.Efforts, Element.Risks and Element.Metrics with Effort, Risk and Metric classes. | Add a risk via script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf

## 11. Gantt views

The Project Gantt View shows allocations of all resources over time, while the personal Gantt shows the current user's work.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-081 | The system shall provide a Project Gantt View with tabs Resource View (grouped by resource), Element View (grouped by element) and Report View (tabular report of allocations). | Open the view; three tabs show the same allocations differently. | P4 |
| FR-MGT-082 | Gantt bars shall show start, end and percent complete; dragging a bar shall move dates, dragging an end shall change duration, and edits shall update the allocation. | Drag a bar; the allocation dates change. | P4 |
| FR-MGT-083 | The Gantt timeline shall zoom between day, week, month, quarter and year scales and highlight today. [unverified scale list] | Change scale; the header updates. | P4 |
| FR-MGT-084 | The Gantt View shall filter by resource, by Package scope (current Package and children), by date range and by completion, and use the Filter Bar on its columns. | Filter to one resource. | P4 |
| FR-MGT-085 | The system shall provide a personal Gantt view ("My Gantt") of tasks allocated to the current user that are not yet complete. | Allocate a task to the user; it appears in My Gantt. | P4 |
| FR-MGT-086 | The system shall provide personal task review (Review Allocated Work, Monitor Your Tasks) listing the user's allocations with status. | Open the view; the user's work is listed. | P4 |
| FR-MGT-087 | Gantt views shall print and export to an image and generate documentation for selected items. | Print the Gantt view. | P4 |
| FR-MGT-088 | The Report View shall be exportable to CSV. [unverified] | Export to CSV. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 12. Use Case estimation

Use Case Points estimation computes project size from use cases, actors, technical and environment complexity factors and default hours per point.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-089 | The system shall provide a Use Case Metrics window for a Package with filters Phase like, Keywords like and include sub-Packages, that recalculates the estimate on demand. | Run on a Package with 10 Use Cases; totals are shown. | P4 |
| FR-MGT-090 | Unadjusted use case weight shall weight Use Cases by Complexity: Easy 5, Medium 10, Difficult 15, and actors by complexity: Easy 1, Medium 2, Difficult 3. [unverified weights in baseline] | Two easy and one medium use case and one medium actor give UUCP = 22. | P4 |
| FR-MGT-091 | The system shall maintain the Technical Complexity Factors list (T1 to T13 by default, each with description, weight and value 0 to 5) and compute TCF = 0.6 + 0.01 x sum(weight x value). | With all values 3 and default weights, TCF equals 0.6 + 0.01 x 3 x total weight. | P4 |
| FR-MGT-092 | The system shall maintain the Environment Complexity Factors list (E1 to E8 by default, with weights including negative weights) and compute ECF = 1.4 - 0.03 x sum(weight x value). | Verify with known values. | P4 |
| FR-MGT-093 | TCF and ECF factor lists shall be editable (add, change, delete factors, weights and values). | Add a factor T14; the TCF changes. | P4 |
| FR-MGT-094 | The system shall maintain a Default Hours per Use Case Point setting (default 10) editable in the metrics window and in the estimation reference data. [unverified default] | Change to 20; the hours double. | P4 |
| FR-MGT-095 | The Use Case Metrics window shall show UUCP, TCF, ECF, UCP = UUCP x TCF x ECF, estimated total hours and a per-use-case breakdown, and generate a report. | Values satisfy the formulas; a report can be produced. | P4 |
| FR-MGT-096 | Estimation parameters shall be transferable between models as reference data. | Export and import. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf

## 13. Kanban

Kanban diagrams present elements as cards in lanes bound to a property (status, phase, priority, Tagged Value and similar). Lanes can have sub-lanes, limits and colours; content can be filled from a search; patterns create Backlog, Iteration and Complete boards and multi-stage workflows.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-097 | The system shall provide a Kanban diagram type whose lanes are bound to an element property (Status, Phase, Version, Priority, Complexity, Difficulty, Author, Resource and similar), to a Tagged Value of enumeration or string type, or to None (all lanes unbound). | Bind lanes to Status; cards move lanes when status changes. | P4 |
| FR-MGT-098 | Moving a card to another lane shall update the bound property of the element to that lane's value, unless the Read-only Bind option is set. | Drag a card from Queue to Done; its status becomes Done. | P4 |
| FR-MGT-099 | Lane definitions shall have Name, binding value, Max Items, Color, Default (lane receiving unbound new items) and Bind to Left options, with New, Modify and Delete, and a Fill from binding command that creates lanes from all values of the bound property. | Fill from binding on Status; one lane per status value is created. | P4 |
| FR-MGT-100 | A lane exceeding Max Items shall be drawn with the Overfilled colour and a lane below its minimum with the Underfill colour. [unverified for minimum] | Put 6 items in a lane with max 5; it shows the overfilled colour. | P4 |
| FR-MGT-101 | Lanes shall support Sub-Lanes bound to a second property, drawn as swimlanes inside the lane. | Create sub-lanes by Priority inside each status lane. | P4 |
| FR-MGT-102 | Kanban appearance shall set Line Color, Font Color, Title Color, Overfilled and Underfill colours, Highlight Hierarchies, and the card drawing style (Kanban drawing style or Native Element drawing style). | Toggle each option. | P4 |
| FR-MGT-103 | In Kanban drawing style, cards shall optionally display Type, Status, Version, Priority, Bold name, Stereotype, Phase, Author, resources, a progress bar, priority icons, a single-line name and a notes compartment. | Enable each item; cards show it. | P4 |
| FR-MGT-104 | Kanban Advanced options shall populate the board from a Model Search or SQL (Object_ID as Element_ID) with Include Child Packages, Auto fill, Synch with search and a Run Search command. | Set a search with Synch; new matching elements appear automatically. | P4 |
| FR-MGT-105 | Kanban Filters shall filter cards using filters (Import Search, Add, Edit, Remove Filter, Optional or Required) identical to element filters. | Filter on Author = me; only my cards show. | P4 |
| FR-MGT-106 | The system shall provide Kanban diagram types Basic (lanes Backlog, Queue, In Progress, Done), Backlog (Low, Medium, High, Critical), Iteration (Queue, In Progress, Test/Review, Done) and Complete (Ready for Release, Staging, Production, Done). | Create each type; lanes match. | P4 |
| FR-MGT-107 | The system shall provide Kanban workflow patterns: 1-stage, 2-stage (Backlog and Iteration boards) and 3-stage (Backlog, Iteration and Complete boards) creating linked boards. | Apply the 3-stage pattern; three boards are created. | P4 |
| FR-MGT-108 | The system shall support Kanban work items (Feature, Task, Change, Defect, Issue, Work Item elements of the Kanban MDG technology) and resource allocation on cards. | Create a work item on a board and allocate a resource. | P4 |
| FR-MGT-109 | The system shall support setting a user default Kanban (My Kanban) and a model default Kanban (Project Kanban), opening each from commands, and Find Kanban Diagrams. | Set My Kanban; the command opens it. | P4 |
| FR-MGT-110 | Kanban diagrams shall be viewable as alternative views: list view, Gantt view and the standard diagram view, and support Kanban in context of other boards (moving items between boards). | Switch a Kanban to Gantt view. | P4 |
| FR-MGT-111 | Kanban support for backlog grooming shall allow filtering the backlog by priority, elaboration of items with notes and scenarios, and dragging items from the backlog board to the iteration board. | Drag an item between boards; its status updates to the target lane. | P4 |
| FR-MGT-112 | Kanban lane values from Tagged Values shall create the Tagged Value on elements dropped into the lane if absent. | Drop an element without the tag; the tag is created with the lane value. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 14. Project issues, tasks, status and change monitoring

Project-level Issues and Tasks are repository-wide lists separate from element maintenance items. Package Status updates and Model Watches support monitoring.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-113 | The system shall maintain Project Issues with fields Issue, Date Raised, Raised By, Owner, Status, Priority, Date Completed, Description, Resolution and History. | Add, modify and delete an issue. | P4 |
| FR-MGT-114 | The system shall generate an RTF or DOCX report from Project Issues. | Generate the report; all issues appear. | P4 |
| FR-MGT-115 | The system shall maintain Project Tasks with fields Name, Type, Status, Priority, Owner, Start, End, Percent Complete, Phase, Total Time, Actual Time, Details and History. | Add, modify and delete a task. | P4 |
| FR-MGT-116 | The system shall update the Status (and optionally Phase) of all elements in a Package and its sub-Packages in one operation (Update Package Status). | Update to Approved; all elements in the tree become Approved. | P4 |
| FR-MGT-117 | The system shall provide Model Watches: named watches on a Package scope with selected change categories (elements, diagrams, connectors, features) that signal when the watched content changes since the last check. | Create a watch, change an element; the watch reports a change. | P4 |
| FR-MGT-118 | The system shall provide a monitor of change events (recently changed items) usable as a Model View or search. | Modify items; they appear in the monitor. | P4 |
| FR-MGT-119 | The system shall provide a Construct History window and a Construct View listing the user's and team's recently worked items (allocations, maintenance, tests) and a Construction diagram summarising them. [unverified detail] | Open the window; recent items are listed. | P4 |
| FR-MGT-120 | The automation interface shall expose Project Issues (Repository.Issues, ProjectIssues class), Tasks (Repository.Tasks, Task class) and Model Watches (ModelWatcher class). | Create an issue via script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/project-management.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 15. Maintenance items

Maintenance items are records attached to an element that track work and decisions about it: Changes, Defects, Issues, Tasks, Features, Events, Decisions and Documents. They can also be modeled as first-class Change, Issue and Defect elements on Maintenance diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-121 | The system shall record element maintenance items of kinds Change, Defect, Issue, Task, Feature, Event, Decision and Document. | Add one of each kind to an element. | P4 |
| FR-MGT-122 | Change, Defect, Issue, Task and Feature items shall have Name, Requested or Reported By, Requested or Reported Date, Completed or Resolved By, Completed or Resolved Date, Status, Priority, Version, Description, Resolution or Notes, and History. | Fill every field; values persist. | P4 |
| FR-MGT-123 | Event items shall additionally have a Resolved flag and Priority; Decision items shall have Effective date, status and owner; Document items shall have a document reference. [unverified field sets] | Add an Event marked resolved; Open Events no longer lists it. | P4 |
| FR-MGT-124 | The system shall provide a Maintenance window per kind for the selected element with add, edit, delete and a details dialog. | Use each command. | P4 |
| FR-MGT-125 | The system shall provide Maintenance diagrams with Change, Issue and Defect elements connectable to the affected elements. | Create a Maintenance diagram linking a Defect to a Class. | P4 |
| FR-MGT-126 | The system shall show maintenance items as compartments on diagram elements when enabled. | Enable the Defects compartment. | P4 |
| FR-MGT-127 | The system shall move maintenance items between elements and copy them. | Move a Defect record; it appears on the target element. | P4 |
| FR-MGT-128 | The system shall create a model element (Change, Issue, Defect, Requirement or Task element) from a maintenance item, linking it to the original element. | Create an Issue element from an issue item; a connector links it. | P4 |
| FR-MGT-129 | The system shall create a maintenance item from a test record (for example a Defect from a failed test). | Create a defect from a test. | P4 |
| FR-MGT-130 | Maintenance item statuses and priorities shall come from editable reference lists (default statuses New, Verified, Complete and similar [unverified defaults]). | Add status "Deferred". | P4 |
| FR-MGT-131 | The automation interface shall expose maintenance items (Issue (Maintenance) class via Element.Issues and related collections). | Read defects via script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/maintenance.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 16. Testing

The Testing workspace records test cases on elements grouped by test class, executes them manually or through xUnit and Testpoint tooling, and reports results.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-132 | The system shall record test records on any element in six test classes: Unit, Integration, System, Acceptance, Scenario and Inspection. | Add one test of each class. | P4 |
| FR-MGT-133 | A test record shall have Name, Test Class, Type (from Test Types, default Standard and Regression [unverified defaults]), Status (Not Run, Pass, Fail, Deferred, Cancelled), Run By, Last Run date, Checked By, Description, Input, Acceptance Criteria and Results. | Fill every field; values persist. | P4 |
| FR-MGT-134 | The system shall provide a Test Cases window for the selected element with a test class selector (All, Inspection, Unit, Integration, System, Acceptance, Scenario), list of tests, and a details editor (Test Details docked window) with rich text fields. | Switch class; the list filters. | P4 |
| FR-MGT-135 | The system shall show test script compartments on diagram elements listing tests by class. | Enable the compartment; tests display. | P4 |
| FR-MGT-136 | The system shall move or copy tests between test classes and between elements. | Move a Unit test to Integration. | P4 |
| FR-MGT-137 | The system shall import tests from other elements (Import Test From Other Elements), selecting tests by class. | Import tests from a component into a subsystem. | P4 |
| FR-MGT-138 | The system shall import a scenario as a test (Import Scenario as Test), creating a Scenario test containing the steps. | Import; the test's description contains the steps. | P4 |
| FR-MGT-139 | The system shall import a requirement or constraint as a test (Import Requirement or Constraint as Test). | Import; a test named after the requirement exists. | P4 |
| FR-MGT-140 | The system shall create a maintenance item from a test. | Create a Defect from a failed test. | P4 |
| FR-MGT-141 | The system shall produce test documentation through the Test Report template and test details report, and recent results through searches and charts (Recent Test Results and outcome charts). | Generate the report. | P4 |
| FR-MGT-142 | The system shall record xUnit (JUnit, NUnit) test results and Testpoint results into test records when tests are run from the build and test tooling. | Run a JUnit suite; results update test records. | P4 |
| FR-MGT-143 | The system shall provide Test Suite, Test Set and Test Cut elements for Testpoint management and searches over them. | Create a Test Suite; Test Suites search lists it. | P4 |
| FR-MGT-144 | The automation interface shall expose tests through Element.Tests and the Test class. | Add a test via script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/project-management/testing.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 17. Change management window

The Change Management panel and window collect change-type records of the selected element and of the project.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-145 | The system shall provide a Change Management window listing Changes, Defects, Issues, Tasks, Events, Decisions, Documents and Features for the selected element in tabs, with add and edit. | Select an element; each tab shows its records. | P4 |
| FR-MGT-146 | The system shall provide Change Management commands to open each maintenance kind and to run the corresponding maintenance searches (New, Incomplete, Recently Completed). | Run each command. | P4 |
| FR-MGT-147 | The system shall support change requests modeled as Change elements with status workflow and traceability to the affected elements. | Link a Change element to three affected elements. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/project-management/maintenance.pdf

## 18. Discussions and reviews

The Discuss & Review window supports threaded discussions on elements and diagrams, and formal Reviews: Review elements that group discussions on items under review with review status.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-148 | The system shall provide a Discuss & Review window with tabs Discuss, Review and Journal for the selected element or diagram. | Select an element; the window shows its discussions. | P4 |
| FR-MGT-149 | Users shall create discussion topics and replies on any element or diagram, with author, timestamp, rich text and a status (Open, Awaiting Review, Closed [unverified values]) and priority. | Post a topic and a reply; both persist with author and time. | P4 |
| FR-MGT-150 | Elements with discussions shall show a discussion indicator on diagrams and in the Browser. | Post a topic; the indicator appears. | P4 |
| FR-MGT-151 | The system shall provide Discussion History grouped by Today, Yesterday, This Week, Last Week, This Month and Last Month, and a Recently Discussed search (default 7 days). | Open history; groups appear. | P4 |
| FR-MGT-152 | The system shall provide Review elements (Artifacts stereotyped as review) with start and end dates and status; users join a review, and discussions created while joined are recorded as review comments with a review status (for example Approved, Rejected, Recommend changes [unverified values]). | Join a review, comment on two elements; both comments are recorded under the review. | P4 |
| FR-MGT-153 | The system shall provide a Reviews view (Manage Reviews) listing current and recent reviews with status, dates and counts, and Review History listing elements included in a selected review. | Open the view; reviews are listed. | P4 |
| FR-MGT-154 | The system shall provide a Review diagram or report summarising review comments per element, exportable as a document. [unverified] | Generate a review summary document. | P4 |
| FR-MGT-155 | The system shall support formal reviews of specifications through the Specification Manager review document (chapter 09). | Create a review document. | P4 |
| FR-MGT-156 | Discussions and reviews shall be available to web clients through the server API (WebEA equivalent). | Post a discussion from a web client; it appears in the desktop client. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 19. Chat, Model Mail, Journal, Diary, Library and Calendar

Collaboration tools exchange messages between model users (requires user security for identities), keep personal and element journals, a shared Model Library of documents, and a Project Calendar.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-157 | The system shall provide Model Chat between individual users and Chat Groups, with a Chat & Mail window, notifications of new messages and links to model items inside messages. | Two users chat; messages arrive within 10 seconds. | P5 |
| FR-MGT-158 | The system shall provide Chat History grouped by Today, This Month, Last Month and Older, and Recent Chats (default 3 days), Recent Group Chats and Find Model Chat searches. | Open history; chats are grouped. | P5 |
| FR-MGT-159 | The system shall provide Model Mail: compose (Model Message dialog) to one or more users or groups, inbox, Sent Messages view, reply, forward, flags and hyperlinks to model objects (including a message pre-filled with a link to the selected object). | Send a message with an element link; the recipient opens the element from it. | P5 |
| FR-MGT-160 | The system shall provide a Journal: daily notes per element or diagram in the Discuss & Review window, Journal History grouped by period, and Save Journal to File. | Write and save a journal entry. | P4 |
| FR-MGT-161 | The system shall provide My Diary in the Chat & Mail window: a personal daily diary of notes, to-do lists and reminders. | Write a diary entry; it persists per user. | P4 |
| FR-MGT-162 | The system shall provide a Model Library (Team Library): a hierarchy of categories, topics and documents (rich text posts, reviews, reports) with comments, attachments and search, stored in the repository. | Create category, topic and document; another user sees them. | P4 |
| FR-MGT-163 | The system shall provide a Project Calendar defaulting to today with month, week and day views, adding events, meetings and reminders with title, type, start, end, recurrence, attendees and notes. [unverified recurrence] | Add a meeting next week; it shows on that day. | P4 |
| FR-MGT-164 | The system shall provide Comments as notes on diagram elements and threaded comments on elements visible to other users. | Add a comment; another user sees it. | P4 |
| FR-MGT-165 | The system shall provide a model default diagram and a user default diagram, and a user default Package, set and opened through commands, the user default overriding the model default. | Set both; opening the model shows the user default. | P3 |
| FR-MGT-166 | Collaboration features requiring identity (Chat, Mail, Reviews membership) shall be available only when user security is enabled, and shall use the security user list. | Disable security; chat is unavailable with an explanation. | P5 |
| FR-MGT-167 | The automation interface shall expose model mail through the MailInterface class (Repository.GetMailInterface). | Send a message via script. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 20. Workflow governance and auditing views

Workflow scripts and workflow add-in events control which users may change which properties, supporting approval-style governance. Auditing records are produced by the repository audit engine; this chapter requires their review views.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-168 | The system shall consult the active workflow script and workflow add-ins before an element property or Tagged Value edit, and refuse the edit with the returned message when the workflow denies it (EA_CanEditProperty, EA_CanEditTag, EA_AllowPropertyUpdate, EA_AllowTagUpdate). | A workflow denying status changes by non-managers blocks a status edit by a normal user. | P4 |
| FR-MGT-169 | The system shall support approval patterns implemented by workflow scripts, such as restricting status transitions (Proposed to Approved) to members of a security group. | Implement the sample; only group members can approve. | P4 |
| FR-MGT-170 | The system shall provide an Audit View listing recorded changes by item, user and date with before and after values, filterable by date range, user and item, and Audit History per element. | Change an element with auditing on; the change is listed. | P5 |
| FR-MGT-171 | The system shall provide an Audit Report document template and audit log export. | Generate the Audit Report. | P5 |
| FR-MGT-172 | The automation interface shall expose clearing of audit logs (Repository.ClearAuditLogs) subject to permission. | Call it as an administrator. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf, https://sparxsystems.com/resources/user-guides/17.2/publish/document-reports.pdf

## 21. Dynamic model simulation

Dynamic simulation executes behavioural models (Activity, State Machine, Sequence/Interaction and BPMN diagrams) by interpreting their semantics, animating the diagram and evaluating guards and effects written in JavaScript. Simulation can run manually (step by step) or automatically.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-173 | The system shall simulate UML Activity diagrams, UML State Machine diagrams, UML Sequence and Interaction diagrams and BPMN process diagrams by interpreting the model, highlighting the active node, transition or message at each step. | Simulate each diagram kind; the active item highlights in order. | P4 |
| FR-MGT-174 | Simulation shall start from the current diagram or from an element context and support Start, Step In, Step Over, Step Out, Pause, Resume and Stop commands. | Use each command during a run. | P4 |
| FR-MGT-175 | The system shall provide a simulation speed control from manual stepping to full speed (slider) and a "run to breakpoint" mode. | Change speed; animation rate changes. | P4 |
| FR-MGT-176 | The system shall provide a Simulation window showing the execution trace (sequence of actions, states and transitions entered) and a console for commands and output. | Run; the trace lists each step. | P4 |
| FR-MGT-177 | The system shall support manual (no script) simulation in which the user chooses the branch at decisions and the transition when several are enabled. | At a decision, a prompt asks which branch to take. | P4 |
| FR-MGT-178 | The system shall support JavaScript-driven simulation in which guards and effects are JavaScript expressions and statements evaluated by an embedded ECMAScript engine, with variables in this (sim) and in named contexts. | A guard "this.count > 3" controls a loop; the loop exits after four iterations. | P4 |
| FR-MGT-179 | The system shall set up simulation through an Execution Analyzer simulation script that names the entry point, analyzer type (JavaScript or none) and initial variable values, and activate the script for the model. | Create and activate a script; the next run uses its initial values. | P4 |
| FR-MGT-180 | The system shall support breakpoints on actions, states and transitions, set from the diagram, listed in a Breakpoints window, enabled and disabled individually. | Set a breakpoint on a state; execution pauses on entry. | P4 |
| FR-MGT-181 | The system shall provide a Locals window showing simulation variables and their values, editable while paused. | Pause, edit a variable; the run uses the new value. | P4 |
| FR-MGT-182 | The system shall provide a Call Stack window showing nested behaviours (call behavior actions, submachine states) during simulation. | Pause inside a called activity; the stack shows both levels. | P4 |
| FR-MGT-183 | The system shall simulate objects and instances: create objects in a simulation (instances of Classes with attributes initialised from defaults or run state), destroy objects, and run per-instance state machines. | Create two instances; each has its own state. | P4 |
| FR-MGT-184 | The system shall simulate call behaviours: Call Behavior Actions and Call Operation Actions invoking activities, with parameter passing through Activity Parameter nodes and pins, and activity return values. | Call a sub-activity with a parameter; the return value is assigned. | P4 |
| FR-MGT-185 | The system shall simulate action behaviour by action type (CallBehavior, CallOperation, SendSignal, AcceptEvent, AcceptEventTimer, CreateObject, DestroyObject, ReadVariable, WriteVariable, Opaque/Atomic with JavaScript effect, and similar). | Simulate one action of each type. | P4 |
| FR-MGT-186 | The system shall simulate Structured Activities (including loop and conditional nodes) and Interruptible Activity Regions. | A loop node iterates as defined. | P4 |
| FR-MGT-187 | The system shall simulate concurrency: forks and joins in activities and concurrent regions in state machines, with multiple threads shown in the trace. | A fork produces two concurrent threads, joined later. | P4 |
| FR-MGT-188 | The system shall simulate composite diagrams (composite states, submachines, composite activities) by descending into the child diagram. | Enter a composite state; its child diagram opens and animates. | P4 |
| FR-MGT-189 | The system shall simulate Sequence diagrams by stepping messages in order, including combined fragments (alt, opt, loop, par) with guard evaluation. [unverified for combined fragment depth] | Simulate an alt fragment; the guarded branch executes. | P4 |
| FR-MGT-190 | Automatic (JavaScript) simulation shall be available in the Corporate, Unified and Ultimate equivalent configuration, and manual simulation in all configurations. | Both modes run in Open Architect. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/dynamic-model-simulation.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 22. Simulation triggers and events

Triggers (signals and events) drive state machines and accept-event actions. The Simulation Events window lists available and waiting triggers and lets the user or a Trigger Set fire them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-191 | The system shall support Trigger elements of type Signal, Call, Change and Time on transitions and accept event actions. | Attach a signal trigger; the transition waits for it. | P4 |
| FR-MGT-192 | The system shall provide a Simulation Events window with panels for Waiting Triggers (currently awaited), Trigger history and the full trigger list, from which the user fires a trigger by double-click. | Double-click a waiting trigger; the transition fires. | P4 |
| FR-MGT-193 | The system shall support re-signalling a trigger (Re-Signal Triggers) and broadcasting signals from effects via JavaScript (BroadcastSignal) and sending to a specific instance (SendSignal). [unverified function names] | An effect broadcasts a signal; another instance reacts. | P4 |
| FR-MGT-194 | The system shall support trigger parameters: signals with attributes whose values are entered when fired or set by the sender, available to guards and effects. | Fire a signal with a parameter; a guard tests it. | P4 |
| FR-MGT-195 | The system shall support Trigger Sets: named ordered sequences of triggers that are fired automatically (Auto-Firing) to simulate an event sequence. | Run with a trigger set of five triggers; they fire in order. | P4 |
| FR-MGT-196 | The system shall support time events (after and at) using simulation time. | A transition with "after 5 seconds" fires after 5 simulated seconds. | P4 |
| FR-MGT-197 | The system shall support deferred events in state machines. | A deferred event fires on entering a state that accepts it. | P4 |
| FR-MGT-198 | The system shall support history pseudostates (shallow and deep), entry and exit points (connection point references), choice, junction and terminate pseudostates in simulation. | Re-enter via history; the last sub-state resumes. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/dynamic-model-simulation.pdf, https://sparxsystems.com/resources/user-guides/17.2/simulation/executable-state-machines.pdf

## 23. BPMN simulation and Win32 user interface simulation

BPMN processes are simulated like activities with conditions and variables; Win32 UI simulation renders modeled screens as live dialogs during simulation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-199 | The system shall simulate BPMN 2.0 processes (tasks, gateways, events, sub-processes, call activities, pools and lanes) with JavaScript conditions on sequence flows and variable initialisation from the simulation script. | Simulate a process with an exclusive gateway; the branch follows the condition. | P4 |
| FR-MGT-200 | The system shall document and implement the semantic mapping between UML Activities and BPMN Processes used by the simulator. | Equivalent UML and BPMN models produce equivalent traces. | P4 |
| FR-MGT-201 | The system shall render Win32 User Interface model elements (dialogs and screens with controls) as live windows during simulation, and JavaScript in the simulation shall read and write control values and show or hide dialogs. | During simulation a modeled dialog appears and returns the entered text. | P4 |
| FR-MGT-202 | Supported Win32 UI controls shall include Dialog, Button, Edit Control, Check Box, Radio Button, Combo Box, List Box, List Control, Label (Static Text), Group Box, Panel, Tab Control, Progress Bar, Slider, Spin Control, Date Time Picker, Month Calendar, Tree Control, Hyperlink and Image. [unverified full list] | Model one of each; each renders. | P4 |
| FR-MGT-203 | Win32 UI control behaviour and appearance shall be configured by Tagged Values on the control (for example text, default value, items, read-only, visible). | Set a combo box item list tag; the items appear at run time. | P4 |
| FR-MGT-204 | Win32 UI simulation shall be implemented with a cross-platform UI toolkit so that it runs on every platform Open Architect supports, with visuals matching the modeled layout. | Run the same simulation on Windows and Linux. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/dynamic-model-simulation.pdf

## 24. Executable StateMachines

Executable StateMachines generate standalone code from state machine models and execute it, visualising execution on the diagrams. An Executable StateMachine Artifact defines the participating classes, instances and target language.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-205 | The system shall provide an Executable StateMachine Artifact (stereotype «executable statemachine») whose parts are properties typed by Classes owning State Machines, defining the instances that take part in execution. | Create the artifact with two instances. | P4 |
| FR-MGT-206 | The artifact shall specify the target language (Java, C, C++, C#, JavaScript), output folder and build and run settings. | Set language to C++; generated files are C++. | P4 |
| FR-MGT-207 | The system shall generate code for all instance state machines of the artifact, including states, transitions, guards, effects, entry, exit and do behaviours, events and signals, regions, history, fork and join, choice, junction, entry and exit points, and deferred events. | Generate and compile the CD Player example in each language. | P4 |
| FR-MGT-208 | The system shall build and execute the generated code and animate the state machine diagrams with the current states of each instance. | Run; active states highlight on diagrams. | P4 |
| FR-MGT-209 | The system shall support debugging of executable state machines: breakpoints on states and transitions in the model mapped to generated code, stepping, and variable inspection. | Break on a transition; the debugger stops there. | P4 |
| FR-MGT-210 | The system shall support interaction with running instances: send signals or events to instances from the Simulation Events window or console commands. | Send "play" to the CD player instance; it changes state. | P4 |
| FR-MGT-211 | The system shall support simulation console commands to run, step, send events and dump state of executable state machines. [unverified command names] | Use the console to send an event. | P4 |
| FR-MGT-212 | The system shall generate an HTML page with JavaScript that executes the state machine in a web browser (Simulation in HTML with JavaScript). | Open the generated page; buttons fire events and the state display updates. | P4 |
| FR-MGT-213 | The system shall support the EVENT_PARAMETER macro in guards and effects to access the parameters of the triggering event. | A guard uses EVENT_PARAMETER(value) > 3 and evaluates correctly. | P4 |
| FR-MGT-214 | Code generation templates for executable state machines shall be editable through the code template framework. | Change a template; regenerated code reflects it. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/simulation/executable-state-machines.pdf

## 25. BPSim business simulation

BPSim (WfMC Business Process Simulation 2.0) adds scenario, element and property parameters to BPMN models; the BPSim execution engine runs the configuration and produces time, cost, resource and token results, charts and reports.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-215 | The system shall provide a BPSim configuration Artifact (stereotype «BPSim») linked to a BPMN Package, edited in a BPSim Manager window with Configure, Execute, Step and Review pages. | Create a configuration; four pages are available. | P4 |
| FR-MGT-216 | The Configure page shall set Scenario Parameters: Name, Start (date-time), Duration, Warmup, Replication, Seed, Base Time Unit, Base Currency Unit, Expression Language, an optional DMN Module, JRE Home, JDK Home, Port, Created and Modified (read only). | Set each value; it is stored in the configuration. | P4 |
| FR-MGT-217 | The Configure page shall set element parameters in categories Control (InterTriggerTimer, TriggerCount, Probability, Condition), Time (TransferTime, QueueTime, WaitTime, SetupTime, ProcessingTime, ValidationTime, ReworkTime), Resource (Availability, Quantity, Selection, Role), Cost (FixedCost, UnitCost), Priority (Interruptible, Priority) and Property (user properties). | Set ProcessingTime on a task; the run uses it. | P4 |
| FR-MGT-218 | A Parameter Value dialog shall define values as Constant (Floating, Numeric, String, DateTime, Boolean, Duration), Distribution (BPSim distributions such as Normal, Uniform, Triangular, Exponential, Poisson, Binomial, Beta, Erlang, Gamma, LogNormal, NegativeExponential, Truncated Normal, Weibull and user distributions), Expression and Enumeration. | Use a Triangular distribution; sampled times fall in range. | P4 |
| FR-MGT-219 | Expressions shall use the BPSim expression language (XPath 1.0 operators including union for resource acquisition, arithmetic, comparison and BPSim functions such as getProperty and getResource). | Expression getResource('w1',1) acquires a resource. | P4 |
| FR-MGT-220 | The Configure page shall define Calendars (periods with recurrence) and bind parameters to calendars. | Define a working-hours calendar; arrivals occur only in working hours. | P4 |
| FR-MGT-221 | The Configure page shall validate the configuration and report errors with links to the offending elements. | Leave a probability sum unequal to 1; validation reports it. | P4 |
| FR-MGT-222 | The Execute page shall run a Standard Simulation or a Customized Simulation with the BPSim execution engine, showing token status and animating token counts on the diagram, with stop and open-report commands. | Run; token counts update on the diagram. | P4 |
| FR-MGT-223 | The Step page shall replay a simulation step by step or automatically, with Tokens, Property Parameters and Resources tabs, pause and stop, and generate a Timing diagram of token and resource states. | Step through; resource usage changes are shown. | P4 |
| FR-MGT-224 | The Review page shall show results (time, cost, resource utilisation, token counts) per element, compare runs (What-If Analysis) with Show Only Different Items, Highlight Different Items, Show Only Non Empty Items, Collapse and Expand All and Remove Model. | Compare two runs; differences are highlighted. | P4 |
| FR-MGT-225 | The system shall track property parameter values over a run and display them in tables and charts. | Track a property; its value series is shown. | P4 |
| FR-MGT-226 | The system shall store results as BPSim Result Artifacts and provide BPSim Chart elements (standard and customized) for result visualisation. | Run; a result artifact is created; a chart displays it. | P4 |
| FR-MGT-227 | The system shall set cost parameters on activities and on resources (fixed and unit costs) and report total costs. | Add unit cost on a resource; the review shows total cost. | P4 |
| FR-MGT-228 | The system shall export a BPSim configuration as BPMN 2.0 XML with BPSim extension elements conforming to BPSim 2.0, and import such files. | Export; the file validates against the BPSim schema. | P4 |
| FR-MGT-229 | The BPSim engine shall support BPMN 2.0 event semantics in simulation: error, escalation, event sub-process, link, message, signal, timer (boundary and standalone intermediate) events, and call activities. | Run the documented example kinds; behaviour matches the BPMN rules. | P4 |
| FR-MGT-230 | The BPSim engine shall be an Open Architect component with no dependency on a separately installed Java runtime unless the user selects an external engine. [design choice] | Run a simulation on a machine without Java. | P4 |
| FR-MGT-231 | The system shall integrate DMN models into BPSim (DMN Module, Business Knowledge Model as a property parameter) so decisions are evaluated during simulation. | A gateway condition uses a DMN decision result. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 26. DMN modeling, simulation and code generation

Decision Model and Notation (DMN) models define decisions, input data, business knowledge models and item definitions, with boxed expressions (decision tables, literal expressions, boxed contexts, lists, relations, invocations) that can be validated, simulated and generated to code.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-232 | The system shall provide Decision Requirements Diagrams with DMN elements Decision, Business Knowledge Model, InputData, Knowledge Source, Decision Service, ItemDefinition and the information, knowledge and authority requirement connectors. | Draw each element and connector. | P4 |
| FR-MGT-233 | The system shall provide a Decision Expression Editor for decisions and BKMs with expression kinds Decision Table, Literal Expression, Boxed Context, Boxed List, Relation and Invocation, each with its toolbar. | Create one of each kind. | P4 |
| FR-MGT-234 | The decision table editor shall add, delete and move input and output columns and rules, set input and output types and allowed values, and annotate rules. | Build a three-input table. | P4 |
| FR-MGT-235 | Decision tables shall support hit policies Unique, Any, Priority, First, Output order, Rule order and Collect (with Sum, Min, Max and Count aggregators). | Set Collect Sum; outputs add. | P4 |
| FR-MGT-236 | The system shall validate decision tables for overlapping and missing rules and type errors, listing results. | Create an overlap with Unique; validation reports it. | P4 |
| FR-MGT-237 | The system shall validate DMN expressions written in FEEL (S-FEEL at minimum) and offer autocompletion of variables, functions and item definition components in the Edit DMN Expression dialog. | Mistype a variable; validation flags it. | P4 |
| FR-MGT-238 | The system shall define ItemDefinitions with types, components, allowed value enumerations and Data Sets of sample values, and exchange data sets through DataObjects. | Create an item definition with an enumeration and a data set. | P4 |
| FR-MGT-239 | The system shall simulate a decision model or Decision Service using a selected data set, showing evaluated values on each decision and highlighting matched decision table rules. | Simulate with a data set; the matched rule is highlighted. | P4 |
| FR-MGT-240 | The system shall define BKM parameters and invoke BKMs from decisions with parameter binding. | Bind input data to a BKM parameter; the result is correct. | P4 |
| FR-MGT-241 | The system shall generate code for a DMN model (JavaScript, Java, C++ and C# [unverified language list]) with a generated test module that runs the data sets. | Generate JavaScript; the test module passes. | P4 |
| FR-MGT-242 | The system shall integrate DMN into UML Class elements (generated decision functions as operations) and into BPSim. | Bind a DMN model to a Class; a method calls the decision. | P4 |
| FR-MGT-243 | The system shall import and export DMN XML (DMN 1.1 to 1.3 [unverified upper version]) including diagram interchange. | Round-trip a DMN file; elements and expressions are preserved. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/dmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/decision-model-and-notation.pdf, https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 27. SysML parametric and physical simulation

SysML parametric models (Blocks, Constraint Blocks, value properties and binding connectors) are simulated by external solvers: OpenModelica (Modelica code generation) and MATLAB Simulink, Simscape and Stateflow, following the SysPhS standard for physical interaction and signal flow.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-244 | The system shall provide a SysMLSim Configuration Artifact that selects the model Package, the simulation target (OpenModelica or Simulink), the top-level Block, variables to plot, parameters, simulation start and stop time and solver options. | Create a configuration for a Block. | P4 |
| FR-MGT-245 | The system shall generate Modelica code from SysML Blocks, Constraint Blocks, value properties, ports, connectors and constraint equations, and run it with a user-installed OpenModelica compiler path. | Simulate the mass-spring-damper example; the plot matches the analytic result within 1%. | P4 |
| FR-MGT-246 | The system shall generate Simulink models from SysML parametric models and run them through a user-installed MATLAB, collecting results. | Simulate the electrical circuit example with Simulink. | P4 |
| FR-MGT-247 | The system shall support Simscape components for physical modeling and Stateflow charts generated from SysML State Machines, following SysPhS mappings. | A SysPhS-stereotyped model with a state machine generates Stateflow. | P4 |
| FR-MGT-248 | The system shall support the SysPhS profile (physical and signal flow properties, component libraries for Modelica and Simulink). | Apply SysPhS stereotypes; generation uses them. | P4 |
| FR-MGT-249 | The system shall plot simulation results as time series charts in the configuration window and export them to CSV. | Run; the plot and CSV are produced. | P4 |
| FR-MGT-250 | The system shall support model analysis using datasets: multiple named parameter sets per Block run as separate simulations and compared. | Run three datasets; three curves are plotted. | P4 |
| FR-MGT-251 | The system shall report solver errors with the external tool output in the System Output window. | Introduce an equation error; the solver message appears. | P4 |
| FR-MGT-252 | The system shall provide the reference examples of the baseline guide as original Open Architect sample models: electrical circuit, mass-spring-damper oscillator and water tank pressure regulator. | Open each sample; it simulates. | P4 |
| FR-MGT-253 | Monte Carlo style repeated runs with sampled parameter values shall be achievable by script loops calling the simulation interface and by BPSim replications. [unverified as a built-in feature] | A script runs 100 simulations with random parameters and aggregates results. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 28. Solvers and dynamic charts

Solver classes let any JavaScript in the system (simulation, scripts) call external mathematical tools; simulation results can feed charts.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-254 | The system shall provide a JavaScript Solver class that starts a session with MATLAB or Octave, sends commands and variables, and retrieves results (for example new Solver("octave"), exec, get, set). [unverified method names] | A script computes a matrix inverse in Octave and reads it back. | P4 |
| FR-MGT-255 | Solvers shall be usable from simulation guards and effects and from scripts, with tool paths configured in preferences. | A simulation effect uses Octave to compute a value. | P4 |
| FR-MGT-256 | The system shall provide a JavaScript Math Library available to scripts and simulations, covering arithmetic and algebraic functions, gamma, error, Bessel, hypergeometric and elliptic functions, probability distributions, miscellaneous functions, matrix operations and complex arithmetic including complex exponential and trigonometric functions. | Call a Bessel function and a matrix inverse from a script. | P4 |
| FR-MGT-257 | Simulation and scripts shall create and update chart data at run time (dynamic charts) through the Chart classes, refreshing chart elements on diagrams during a run. | A simulation updates a line chart every step. | P4 |
| FR-MGT-258 | The automation interface shall expose a Simulation class to control and query simulation from scripts and add-ins. | A script starts a simulation and reads a variable. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 29. Automation interface - access and conventions

The automation interface lets external programs, scripts and add-ins read and change the model. On Windows it is exposed as a COM server and type library compatible with the EA object model; a Java binding and a cross-platform binding are also provided.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-259 | On Windows the system shall register a COM automation server with ProgIDs "EA.Repository" and "EA.App" and a type library whose interfaces, members, dispatch IDs and enumerations are compatible with the EA Object Model, so that existing scripts and .NET, VB and C++ clients run unmodified. [unverified dispatch ID compatibility requirement] | Run an existing VBScript that uses CreateObject("EA.Repository"); it opens a model and lists Packages. | P4 |
| FR-MGT-260 | The system shall register and unregister its automation server through command line flags /register and /unregister. | Run with /unregister then /register; the COM server is removed and restored. | P4 |
| FR-MGT-261 | The system shall provide a Java binding with the same object model, usable from JVM languages. | A Java program opens a model and reads elements. | P4 |
| FR-MGT-262 | The system shall provide an App object with Repository, Project and Visible members, allowing clients to attach to a running instance or start a hidden one. | Attach to a running instance through App. | P4 |
| FR-MGT-263 | Collections shall support Count, GetAt, GetByName, AddNew(name, type), Delete, DeleteAt, Refresh and ObjectType, and new items created by AddNew shall be persisted only after their Update method is called. | Create an element via AddNew without Update; it is absent after Refresh. | P4 |
| FR-MGT-264 | Every class shall expose an ObjectType property returning an ObjectType enumeration value, and Update and GetLastError methods where the class is updatable. | Read ObjectType of an Element; it equals otElement. | P4 |
| FR-MGT-265 | The system shall support calling the automation interface from inside the application (scripts, add-ins, model add-ins) with the active Repository supplied. | A script reads Repository.ConnectionString. | P4 |
| FR-MGT-266 | The system shall provide a cross-platform, language-neutral binding of the same object model (for example a local JSON-RPC endpoint also used by the MCP server) so that the interface is usable on non-Windows platforms. [design choice] | Call GetElementByGuid through the binding on Linux. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 30. Automation interface - enumerations

The object model uses a fixed set of enumerations whose names and values must match the baseline.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-267 | The automation interface shall define the enumerations ConstLayoutStyles, CreateBaselineFlag, CreateModelType, DocumentBreak, DocumentPageOrientation, DocumentType, EAEditionTypes, EnumRelationSetType, ExportPackageXMIFlag, MDGMenus, MessageFlag, ObjectType, PropType, ReloadType, ScenarioDiagramType, ScenarioStepType, ScenarioTestType and XMIType with the same member names and numeric values as the baseline. | Compare the type library with a reference listing; names and values match. | P4 |
| FR-MGT-268 | The automation interface shall define the chart enumerations listed in FR-PUB-235 and the SearchType enumeration of the Schema Composer package. | Inspect the type library. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 31. Automation interface - Repository package classes

The Repository package holds the root Repository class and repository-level reference classes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-269 | The Repository class shall provide model access properties and collections: Models, Terms, Issues, Authors, Clients, Resources, Tasks, Datatypes, Stereotypes, PropertyTypes, ProjectRoles, ProjectGUID, ConnectionString, InstanceGUID, LibraryVersion, IsSecurityEnabled, EAEdition and EAEditionEx, BatchAppend, EnableCache, EnableUIUpdates, FlagUpdate, SuppressEADialogs and SuppressSecurityDialog. [unverified for last two] | Read each property from a script. | P4 |
| FR-MGT-270 | The Repository class shall provide file and lifecycle methods OpenFile, OpenFile2 (with user and password), CloseFile, Exit, CreateModel, ShutdownEA, RepositoryType, GetProjectInterface, LoadAddins and CloseAddins. | Open and close a model from an external program. | P4 |
| FR-MGT-271 | The Repository class shall provide lookup methods GetElementByID, GetElementByGuid, GetPackageByID, GetPackageByGuid, GetDiagramByID, GetDiagramByGuid, GetConnectorByID, GetConnectorByGuid, GetAttributeByID, GetAttributeByGuid, GetMethodByID, GetMethodByGuid, GetElementSet, GetElementsByQuery and GetReferenceList. | Look up each object kind by ID and GUID. | P4 |
| FR-MGT-272 | The Repository class shall provide query and execution methods SQLQuery (returns XML), Execute (runs a non-query statement) [unverified exposure], RunModelSearch, AddDefinedSearches, GetFormatFromField, GetFieldFromFormat, GetFormattedName, ExtractImagesFromNote and TranslateString. | SQLQuery returns XML rows. | P4 |
| FR-MGT-273 | The Repository class shall provide context and selection methods GetContextItem, GetContextItemType, GetContextObject, GetTreeSelectedItem, GetTreeSelectedItemType, GetTreeSelectedObject, GetTreeSelectedPackage, GetTreeSelectedElements, GetCurrentDiagram and ShowInProjectView. | With an element selected, GetContextObject returns it. | P4 |
| FR-MGT-274 | The Repository class shall provide diagram methods OpenDiagram, CloseDiagram, ActivateDiagram, ReloadDiagram, SaveDiagram, SaveAllDiagrams, RefreshOpenDiagrams, RefreshModelView, ReloadPackage, AdviseElementChange and AdviseConnectorChange. | Change an element via script and call AdviseElementChange; open diagrams refresh. | P4 |
| FR-MGT-275 | The Repository class shall provide user interface methods CreateOutputTab, WriteOutput, ClearOutput, EnsureOutputVisible, RemoveOutputTab, AddTab, AddWindow, RemoveWindow, ShowWindow, ShowAddinWindow, HideAddinWindow, ActivateTab, IsTabOpen, ShowDynamicHelp, ShowProfileToolbox, ActivateToolbox, InvokeFileDialog, InvokeConstructPicker, OpenFileInEditor and OpenFileInEditorAtLine. | A script writes to a new output tab. | P4 |
| FR-MGT-276 | The Repository class shall provide technology and perspective methods ImportTechnology, DeleteTechnology, IsTechnologyEnabled, IsTechnologyLoaded, ActivateTechnology, GetTechnologyVersion, GenerateMDGTechnology, SynchProfile, ActivatePerspective, AddPerspective, DeletePerspective, GetActivePerspective and HasPerspective. | Import a technology file; IsTechnologyLoaded returns true. | P4 |
| FR-MGT-277 | The Repository class shall provide security methods ChangeLoginUser, GetCurrentLoginUser, IsMemberOf and ClearAuditLogs. | IsMemberOf reports group membership. | P5 |
| FR-MGT-278 | The Repository class shall provide integration methods CreateDocumentGenerator, GetMailInterface, GetRelationshipMatrix, GetGapAnalysisMatrix, GetPropertiesTab, ImportRASAsset, ImportPackageBuildScripts, ScanXMIAndReconcile, AddDocumentationPath, CodeMinerService, CallSBPI, InsertSBPIParameter, ExtractSBPIParameter and CustomCommand. | CreateDocumentGenerator returns a working generator. | P4 |
| FR-MGT-279 | The system shall provide the repository-level classes Author, Client, Datatype, EventProperties, EventProperty, ModelWatcher, ProjectIssues, ProjectResource, ProjectRole, PropertyType, Reference, SecurityUser, Stereotype, Task and Term with their documented properties (names, notes, types, metadata) and Update methods. | Create one of each through its collection; values persist. | P4 |
| FR-MGT-280 | The Collection class shall implement the generic collection contract of FR-MGT-263, including the AddNew type-string rules for elements (type or "Stereotype::Type" style fully qualified MDG names). | AddNew("R1","SysML1.4::requirement") creates a SysML requirement. | P4 |
| FR-MGT-281 | The Package class shall provide properties (Name, Alias, Notes, PackageID, PackageGUID, ParentID, Element (the package element), Packages, Elements, Diagrams, Connectors, IsModel, IsNamespace, IsProtected, IsControlled, IsVersionControlled, Flags, Version, StereotypeEx, TreePos, Owner, Created, Modified, LogXML, XMLPath, BatchSave, BatchLoad, CodePath, UseDTD) and methods (Update, ApplyGroupLock, ApplyUserLock, ReleaseUserLock, VersionControlAdd, VersionControlCheckin, VersionControlCheckout, VersionControlGetLatest, VersionControlGetStatus, VersionControlPutLatest, VersionControlRemove, VersionControlResynchPkgStatus, FindObject, Clone, SetReadOnly, GetLastError). | Create a sub-Package, a diagram and an element through a Package object. | P4 |
| FR-MGT-282 | The PropertiesTab class shall let add-ins add custom property pages to element properties. | An add-in adds a tab; it appears in the element properties. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 32. Automation interface - Element, feature, connector and diagram classes

These classes represent the model content.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-283 | The Element class shall provide identity and descriptive properties (ElementID, ElementGUID, Name, Alias, Notes, Type, MetaType, Subtype, Stereotype, StereotypeEx, FQStereotype, Status, Phase, Version, Author, Complexity, Difficulty, Priority, Visibility, Abstract, IsLeaf, IsRoot, IsSpec, IsActive, Multiplicity, Persistence, Genlinks, Gentype, Genfile, Tag, Locked, Created, Modified, TreePos, PackageID, ParentID, ClassifierID, ClassfierID, ClassifierName, ClassifierType, PropertyType, RunState, Header1, Header2, Extends, StyleEx, EventFlags, ActionFlags, CompositeDiagram, IsComposite, IsNew [unverified], Properties, FQName). | Read and write each property. | P4 |
| FR-MGT-284 | The Element class shall provide collections Attributes, AttributesEx, Methods, MethodsEx, Connectors, Diagrams, Elements, EmbeddedElements, BaseClasses, Realizes, TaggedValues, TaggedValuesEx, CustomProperties, Constraints, ConstraintsEx, Requirements, RequirementsEx, Scenarios, Tests, Resources, Efforts, Risks, Metrics, Issues, Files, Partitions, StateTransitions, TemplateParameters, MiscData, and Properties. | Iterate each collection on a populated element. | P4 |
| FR-MGT-285 | The Element class shall provide methods Update, Refresh, GetLastError, GetLinkedDocument, LoadLinkedDocument, SaveLinkedDocument, GetRelationSet, GetStereotypeList, ApplyUserLock, ApplyGroupLock, ReleaseUserLock, SetAppearance, SetCompositeDiagram, SynchConstraints, SynchTaggedValues, UnlinkFromStereotype, HasStereotype, IsAssociationClass, GetTXName, GetTXAlias, GetTXNote, SetTXName, SetTXAlias, SetTXNote and CreateAssociationClass. | Call SaveLinkedDocument with an RTF file; the Linked Document is set. | P4 |
| FR-MGT-286 | The system shall provide the Element package classes Constraint, Effort, ElementGrid, File, Issue (Maintenance), Metric, Requirement, Resource, Risk, Scenario, ScenarioExtension, ScenarioStep, TaggedValue and Test, each with its documented properties and Update method. | Add one of each to an element via script. | P4 |
| FR-MGT-287 | The system shall provide the Element Features package classes Attribute, AttributeConstraint, AttributeTag, Method, MethodConstraint, MethodTag, Parameter, ParamTag, Partitions (collection), Properties and Property, TemplateParameter and Transitions (collection). | Create an attribute with a tag and an operation with a parameter via script. | P4 |
| FR-MGT-288 | The Attribute class shall expose Name, Type, ClassifierID, Default, Visibility, Scope, IsStatic, IsConst, IsCollection, IsOrdered, AllowDuplicates, Container, Containment, LowerBound, UpperBound, Length, Precision, Scale, Notes, Stereotype, StereotypeEx, Style, StyleEx, Pos, AttributeID, AttributeGUID, ParentID, IsDerived, IsID, RedefinedProperty, SubsettedProperty, TaggedValues, TaggedValuesEx, Constraints and Update. | Set IsStatic; the attribute is static. | P4 |
| FR-MGT-289 | The Method class shall expose Name, ReturnType, ClassifierID, Visibility, IsStatic, IsAbstract, IsConst, IsLeaf, IsPure, IsQuery, IsSynchronized, IsRoot, Concurrency, Abstract, Behavior (code), Code, Notes, Stereotype, StereotypeEx, Style, StyleEx, Pos, MethodID, MethodGUID, ParentID, ReturnIsArray, StateFlags, Throws, Parameters, PreConditions, PostConditions, TaggedValues and Update. | Add a parameter; it persists. | P4 |
| FR-MGT-290 | The Connector package shall provide classes Connector, ConnectorConstraint, ConnectorEnd, ConnectorTag, RoleTag and TemplateBinding; Connector shall expose ConnectorID, ConnectorGUID, Type, Subtype, MetaType, Name, Alias, Notes, Direction, Stereotype, StereotypeEx, FQStereotype, ClientID, SupplierID, ClientEnd, SupplierEnd, Color, Width, RouteStyle, IsLeaf, IsRoot, IsSpec, SequenceNo, StartPointX/Y, EndPointX/Y, StateGuard, TransitionAction, TransitionEvent, TransitionGuard, EventFlags, StyleEx, VirtualInheritance, DiagramID, MiscData, Properties, TaggedValues, TemplateBindings, Constraints, ConveyedItems, CustomProperties and methods Update, GetLastError, IsConnectorValid. | Create an Association with roles via script. | P4 |
| FR-MGT-291 | The Diagram package shall provide classes Diagram, DiagramLink, DiagramObject, SwimlaneDef, Swimlanes and Swimlane; Diagram shall expose DiagramID, DiagramGUID, Name, Type, MetaType, Notes, Stereotype, StereotypeEx, PackageID, ParentID, Author, Version, CreatedDate, ModifiedDate, Orientation, cx, cy, Scale, ShowDetails, ShowPackageContents, ShowPrivate, ShowProtected, ShowPublic, HighlightImports, ExtendedStyle, StyleEx, FilterElements, PageHeight, PageWidth, IsLocked, DiagramObjects, DiagramLinks, SelectedObjects, SelectedConnector, SwimlaneDef and methods Update, ApplyGroupLock, ApplyUserLock, ReleaseUserLock, FindElementInDiagram, ReorderMessages, SaveAsPDF [unverified], ShowAsElementList, ShowAsGanttView [unverified]. | Add DiagramObjects and reorder messages on a sequence diagram via script. | P4 |
| FR-MGT-292 | The DiagramObject class shall expose ElementID, DiagramID, InstanceID, left, right, top, bottom, Sequence, Style, BackgroundColor, BorderColor, BorderLineWidth, FontName, FontSize, FontBold, FontItalic, FontUnderline, FontColor, IsSelectable, ShowConstraints, ShowNotes, ShowPortType, ShowFormattedNotes, ShowInheritedAttributes, ShowInheritedOperations, ShowInheritedConstraints, ShowInheritedTags, ShowPackageAttributes, ShowPackageOperations, ShowPrivateAttributes, ShowPrivateOperations, ShowProtectedAttributes, ShowProtectedOperations, ShowPublicAttributes, ShowPublicOperations, ShowResponsibilities, ShowRuntimeState, ShowStructuredCompartments, ShowTags, TextAlign, ElementDisplayMode, FeatureStereotypesToHide, Update and SetStyleEx/GetStyleEx. | Move a DiagramObject by setting left/top; the element moves. | P4 |
| FR-MGT-293 | The DiagramLink class shall expose ConnectorID, DiagramID, InstanceID, Geometry, Path, Style, LineColor, LineWidth, IsHidden, HiddenLabels, SourceInstanceUID, TargetInstanceUID, Update and label position methods. | Hide a link via IsHidden. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 33. Automation interface - Project interface and other packages

The Project interface provides XML-oriented and tool-oriented operations; further packages cover charts, document generation, Code Miner, Data Miner, type information, mail, the search window, simulation and the Schema Composer.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-294 | The Project class shall provide XML enumeration and access methods (EnumViews, EnumPackages, EnumElements, EnumDiagrams, EnumLinks, EnumDiagramElements, EnumDiagramLinks, GetElement, GetDiagram, GetLink, GUIDtoXML, XMLtoGUID). | EnumPackages returns XML listing child Packages. | P4 |
| FR-MGT-295 | The Project class shall provide model exchange methods ExportPackageXMI, ExportPackageXMIEx, ImportPackageXMI, ExportReferenceData, ImportReferenceData, LoadControlledPackage, SaveControlledPackage, LoadProject, ReloadProject and ImportDirectory, ImportFile. | Export and import a Package via Project. | P4 |
| FR-MGT-296 | The Project class shall provide engineering methods GenerateClass, GeneratePackage, SynchronizeClass, SynchronizePackage [unverified], TransformElement, TransformPackage, GenerateXSD, GenerateWSDL, ImportDatabaseSchema [unverified] and RunExecutableStatemachine [unverified]. | GenerateClass writes source for a Class. | P4 |
| FR-MGT-297 | The Project class shall provide reporting and image methods RunReport, RunHTMLReport, PutDiagramImageOnClipboard, PutDiagramImageToFile, SaveDiagramImageToFile and PublishResult. | RunHTMLReport writes an HTML site. | P4 |
| FR-MGT-298 | The Project class shall provide layout and validation methods LayoutDiagram, LayoutDiagramEx (with ConstLayoutStyles), ValidateDiagram, ValidateElement, ValidatePackage, DefineRule, DefineRuleCategory and PublishResult for add-in model validation rules. | LayoutDiagramEx lays out a diagram. | P4 |
| FR-MGT-299 | The Project class shall provide baseline methods CreateBaseline, CreateBaselineEx, GetBaselines, DoBaselineCompare, DoBaselineMerge and baseline flags (CreateBaselineFlag), and scenario generation methods GenerateDiagramFromScenario and GenerateTestFromScenario. | CreateBaseline creates a baseline. | P5 |
| FR-MGT-300 | The Project class shall provide Exit, ShowWindow and CanValidate style utility members as documented for the baseline. [unverified member names] | Call ShowWindow. | P4 |
| FR-MGT-301 | The Chart package shall provide Chart, ChartAxisIndex, ChartDataValue, ChartDiagram3D, ChartFormatSeries and ChartSeries classes for dynamic charts. | Create a chart through these classes. | P4 |
| FR-MGT-302 | The DocumentGenerator class shall provide NewDocument, LoadDocument, SaveDocument (DocumentType), InsertCoverPageDocument, InsertTOCDocument, InsertTableOfContents, SetStyleSheetDocument, SetPageOrientation, DocumentElement, DocumentPackage, DocumentDiagram, DocumentCustomData, InsertText, InsertTextBlock, InsertBreak (DocumentBreak), InsertHyperlink, InsertLinkedDocument, ReplaceField, SetProjectConstant, GetProjectConstant and GetLastError. [unverified for some member names] | A script generates a document with a cover page, TOC and two elements. | P4 |
| FR-MGT-303 | The Code Miner package shall provide CMService, CMDataSet, CMDataNode and CMFacet interfaces to query Code Miner databases (via Repository.CodeMinerService). | A script runs a Code Miner query and iterates results. | P4 |
| FR-MGT-304 | The Data Miner package shall provide DataMinerManager, DataMiner, DataSet, DMArray, DMAction, DMScript and DMConnection classes (see Data Miner section). | A script uses DataMinerManager to load a data set. | P4 |
| FR-MGT-305 | The TypeInfoProperties package shall provide TypeInfoProperties and TypeInfoProperty classes describing the properties of model object types. | Enumerate properties of the Element type. | P4 |
| FR-MGT-306 | The Mail Interface package shall provide a MailInterface class to send, list and read model mail messages. | Send a model message via script. | P5 |
| FR-MGT-307 | The Search Window package shall provide EAContext, EASelection and SearchWindow classes to read the current context and selection and to populate the Model Search window from add-ins. | An add-in fills the search window with rows. | P4 |
| FR-MGT-308 | The Simulation package shall provide a Simulation class (see FR-MGT-258). | See FR-MGT-258. | P4 |
| FR-MGT-309 | The Schema Composer package shall provide SchemaComposer, SchemaProfile, SchemaProperty, SchemaType, SchemaTypeEnum, SchemaPropEnum, SchemaNamespace, SchemaNamespaceEnum, ModelType, ModelTypeEnum classes and the SearchType enumeration for schema exporters. | A schema exporter add-in iterates the profile's types. | P4 |
| FR-MGT-310 | The system shall ship original code samples demonstrating: open the repository, iterate a model, add and manage Packages, elements, connectors and diagrams, add and delete features, element and repository extras, stereotypes, and working with attributes and methods, in JavaScript, VBScript, C# and Java. | Each sample runs against a sample model. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 34. Scripting engine and script groups

Scripts are stored in the model (except built-in Local Scripts, which are file based) and organised into script groups whose type determines where the scripts are offered.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-311 | The system shall run scripts in JavaScript (ECMAScript engine embedded in Open Architect), JScript and VBScript (through the Windows scripting engines on Windows), with the automation interface available as the global Repository object. | Run "Session.Output(Repository.Models.Count)" in each language. | P4 |
| FR-MGT-312 | On platforms without the Windows scripting engines, the system shall run JScript scripts on its JavaScript engine where compatible and report VBScript scripts as unsupported with a clear message. [design choice] | Run a VBScript on Linux; a clear message appears. | P4 |
| FR-MGT-313 | The system shall provide a Scripting window showing script groups and scripts in a tree with a toolbar: New Group (Normal, Browser window, Diagram, Workflow, Search, Model Search group types), New Script (VBScript, JScript, JavaScript), Refresh, Run, Stop, Delete and View Script Output. | Use each toolbar command. | P4 |
| FR-MGT-314 | Script group types shall be: Normal (general scripts), Browser window (Scripts menu of Browser items), Workflow (workflow engine, VBScript only), Search (listed as model searches), Diagram (diagram context menu), Find in Project (results of SQL or Query Builder searches returning CLASSGUID and CLASSTYPE), Element, Package, Diagram and Link contextual groups offered on the respective context menus. | Create one group of each type; scripts appear in the right menus. | P4 |
| FR-MGT-315 | The Script Group Properties dialog shall show Name, Group UID (read only), Source (read only template location), Group Type and Notes. | Open the dialog; the fields are present. | P4 |
| FR-MGT-316 | The system shall ship Local Scripts (built-in, read-only, copyable) as file-based scripts, including the library scripts that other scripts include (for example JavaScript-Common, VBScript-Library [unverified names]). | Copy a local script into a user group and edit it. | P4 |
| FR-MGT-317 | Scripts shall include other scripts with the !INC GroupName.ScriptName directive. | A script includes a library script and calls its function. | P4 |
| FR-MGT-318 | Scripts shall be movable (drag) and copyable (Ctrl+drag) between user groups, renamable, and deletable with confirmation; deleting a group shall delete its scripts permanently. | Move a script; it appears in the target group. | P4 |
| FR-MGT-319 | Script output shall be written to the Script tab of the System Output window, and Session.Output, Session.Prompt and Session.Input shall be available. | Session.Prompt shows a message box. | P4 |
| FR-MGT-320 | The system shall import a workflow script from a .vbs file into the Workflow group. | Import a file; the workflow group lists it. | P4 |
| FR-MGT-321 | Scripts shall be runnable from context menus (Scripts submenu), from the Scripting window, from the command line of the console, from model hyperlinks and from automation (Repository.CustomCommand or an equivalent RunScript method [unverified]). | Run a script from each entry point. | P4 |
| FR-MGT-322 | Scripting shall be governed by repository security so that only permitted users can create or edit scripts. [unverified permission name] | A user without permission cannot edit scripts. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf

## 35. Script editor, debugging, console and libraries

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-323 | The Script Editor shall be based on the common code editor with syntax highlighting, line numbers, code folding, Intellisense for the automation interface (classes and members after "."), find and replace, and Ctrl+S to save. | Type "Repository." in the editor; members are offered. | P4 |
| FR-MGT-324 | The system shall debug scripts: set breakpoints in the editor, run under the debugger, step into, step over, step out, inspect Locals and the Call Stack, and evaluate expressions. | Set a breakpoint and inspect a variable. | P4 |
| FR-MGT-325 | The system shall provide a JavaScript console: a command line interpreter executing single-line commands, plus VBScript and JScript consoles and a generic Console window with commands to enable a script engine and run statements. | Enter "!Repository.Models.Count" style commands; results print. | P4 |
| FR-MGT-326 | The Session object shall provide Output, Prompt (with button and icon styles), Input and UserName members. | Call each member. | P4 |
| FR-MGT-327 | The system shall provide the JavaScript Math Library (FR-MGT-256) to scripts. | See FR-MGT-256. | P4 |
| FR-MGT-328 | The system shall support Hybrid Scripting: scripts written in C#, Java or other compiled languages run as external processes with access to the automation interface through a session connection to the running instance, and debuggable from Open Architect. | Run the C# and Java hybrid examples. | P4 |
| FR-MGT-329 | JavaScript scripts shall be able to call COM objects on Windows (new COMObject) and file system functions provided by the host. [unverified constructor name] | Create a FileSystemObject from JavaScript on Windows. | P4 |
| FR-MGT-330 | Script groups and scripts shall be exportable and importable as reference data and included in MDG Technologies. | Export scripts and import them into another model. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 36. Workflow scripts

Workflow scripts implement element access governance: the workflow engine calls known functions before edits and exposes data structures describing the user and the item.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-331 | The system shall run the enabled Workflow group script on model events, calling the workflow functions defined by the baseline (for example functions deciding whether a property or Tagged Value may be edited and returning a message). | A workflow script blocks editing of a Tagged Value. | P4 |
| FR-MGT-332 | The workflow engine shall fill data structures describing the current user, user groups, current item and requested change before calling the script ("filled" structures), and read structures the script fills (for example allowed values or messages). | The script reads the user name and group list. | P4 |
| FR-MGT-333 | The workflow engine shall provide callable functions to the script for querying model data and user information. | The script calls a provided function and gets a value. | P4 |
| FR-MGT-334 | Workflow scripts shall apply only when user security is enabled. | Disable security; workflow checks do not run. | P5 |
| FR-MGT-335 | Workflow scripts shall be reloaded with the Refresh command in the Scripting window without restarting. | Edit and refresh; the new rule applies. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf

## 37. Add-in model and management

Add-ins are in-process extensions registered with Open Architect. They are discovered at start-up, connected, offered menu entries and receive broadcast events.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-336 | On Windows the system shall load COM add-ins registered under the baseline's per-user and per-machine add-in registry keys (Sparx Systems\EAAddins and EAAddins64 equivalents), calling the class named in the registration. [unverified key names] | Register a sample .NET add-in; it loads. | P4 |
| FR-MGT-337 | The system shall provide a cross-platform add-in mechanism (for example a native plugin API or a process-isolated add-in host) exposing the same events and object model. [design choice] | A sample add-in loads on Linux and receives EA_Connect. | P4 |
| FR-MGT-338 | The system shall provide an Add-In Manager listing installed add-ins with load status and an option to enable or disable each at start-up. | Disable an add-in; it is not loaded next start. | P4 |
| FR-MGT-339 | Add-ins shall be able to define menu items in Browser, diagram and main menus, including sub-menus, separators ("-"), and dynamic enabling and checking of items. | A sample add-in's menu appears in the Browser context menu. | P4 |
| FR-MGT-340 | Add-in menus shall be offered under the Specialize command group by default and in a named ribbon category when EA_GetRibbonCategory returns one. | Return "Publish"; the add-in menu appears under that category. | P4 |
| FR-MGT-341 | Add-ins shall be able to provide add-in searches (FR-PUB-289) and tabbed and docked windows (AddTab, AddWindow, ShowAddinWindow) hosting their own controls. | A sample add-in adds a docked window. | P4 |
| FR-MGT-342 | Add-ins shall be deployable by installer registration and shall be recognised without restart where possible. | Install an add-in while running; Load Add-ins picks it up. | P4 |
| FR-MGT-343 | Add-ins shall be able to supply MDG Technologies at runtime (EA_OnInitializeTechnologies). | The add-in's technology appears in the technology list. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 38. Add-in events and broadcasts

The add-in event interface is a fixed set of named methods that Open Architect calls on each add-in. Each is required verbatim, with the documented parameters and return value semantics.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-344 | The system shall call the core add-in events EA_Connect, EA_Disconnect, EA_GetMenuItems, EA_GetMenuItemsLx, EA_GetMenuState, EA_GetRibbonCategory, EA_MenuClick, EA_OnOutputItemClicked, EA_OnOutputItemDoubleClicked, EA_ShowHelp and EA_OnAddinPropertiesTabChanging. | A test add-in logs each call during a scripted session. | P4 |
| FR-MGT-345 | The system shall call the licensing and sharing events EA_AddinLicenseValidate, EA_AddinLicenseGetDescription and EA_GetSharedAddinName. | The test add-in logs each call. | P4 |
| FR-MGT-346 | The system shall call the custom table events EA_OnCustomTableBeginEdit, EA_OnCustomTableEndEdit, EA_OnCustomTableCellUpdated and EA_OnCustomTableSelectionChanged. | Edit an add-in custom table; events fire. | P4 |
| FR-MGT-347 | The system shall call the Schema Composer events EA_GenerateFromSchema, EA_GetProfileInfo and EA_IsSchemaExporter. | A schema exporter add-in is listed and invoked. | P4 |
| FR-MGT-348 | The system shall call the compartment events EA_QueryAvailableCompartments and EA_GetCompartmentData to draw add-in defined compartments on elements. | An add-in compartment appears on an element. | P4 |
| FR-MGT-349 | The system shall call the context item events EA_OnContextItemChanged, EA_OnContextItemDoubleClicked and EA_OnNotifyContextItemModified. | Select and double-click elements; events fire with GUID and type. | P4 |
| FR-MGT-350 | The system shall call the file and session events EA_FileOpen, EA_FileClose, EA_FileNew, EA_OnPostInitialized, EA_OnPreExitInstance, EA_OnRetrieveModelTemplate, EA_OnTabChanged and EA_LoadWindowManager. | Open and close a model; the events fire in order. | P4 |
| FR-MGT-351 | The system shall call the diagram and transformation events EA_OnPostOpenDiagram, EA_OnPostCloseDiagram and EA_OnPostTransform. | Open a diagram; EA_OnPostOpenDiagram fires with its ID. | P4 |
| FR-MGT-352 | The system shall call the model validation events EA_OnInitializeUserRules, EA_OnStartValidation, EA_OnEndValidation, EA_OnRunElementRule, EA_OnRunPackageRule, EA_OnRunDiagramRule, EA_OnRunConnectorRule, EA_OnRunAttributeRule, EA_OnRunMethodRule and EA_OnRunParameterRule, and accept results through Project.PublishResult. | A sample validation add-in reports a rule violation in the output. | P4 |
| FR-MGT-353 | The system shall call the post-new events EA_OnPostNewElement, EA_OnPostNewConnector, EA_OnPostNewDiagram, EA_OnPostNewDiagramObject, EA_OnPostNewAttribute, EA_OnPostNewMethod, EA_OnPostNewPackage and EA_OnPostNewGlossaryTerm, and apply changes made by the add-in when it returns true. | Create an element; the add-in renames it; the new name is shown. | P4 |
| FR-MGT-354 | The system shall call the pre-deletion events EA_OnPreDeleteElement, EA_OnPreDeleteAttribute, EA_OnPreDeleteMethod, EA_OnPreDeleteConnector, EA_OnPreDeleteDiagram, EA_OnPreDeleteDiagramObject, EA_OnPreDeletePackage and EA_OnPreDeleteGlossaryTerm, cancelling the deletion when any add-in returns false. | An add-in returning false prevents deletion. | P4 |
| FR-MGT-355 | The system shall call the pre-new events EA_OnPreNewElement, EA_OnPreNewConnector, EA_OnPreNewDiagram, EA_OnPreNewDiagramObject, EA_OnPreDropFromTree, EA_OnPreNewAttribute, EA_OnPreNewMethod, EA_OnPreNewPackage and EA_OnPreNewGlossaryTerm, cancelling creation when any add-in returns false. | An add-in prevents creation of a Class. | P4 |
| FR-MGT-356 | The system shall call the Tagged Value events EA_OnAttributeTagEdit, EA_OnConnectorTagEdit, EA_OnElementTagEdit and EA_OnMethodTagEdit for Tagged Values of type AddinBroadcast, using the returned value and notes. | Edit an AddinBroadcast tag; the add-in supplies the value. | P4 |
| FR-MGT-357 | The system shall call the technology events EA_OnInitializeTechnologies, EA_OnPreActivateTechnology, EA_OnPostActivateTechnology, EA_OnPreDeleteTechnology, EA_OnDeleteTechnology and EA_OnImportTechnology. | Activate a technology; pre and post events fire. | P4 |
| FR-MGT-358 | The system shall call the technology rule functions EARules_Initialize, EARules_ClosePartitionName, EARules_ElementDisplayName, EARules_GetCompartmentItem, EARules_GetCompartmentName, EARules_GetNameUnderline, EARules_GetPropertyString, EARules_GetShapeScript, EARules_ShowStereotype, EARules_StereotypeDisplayName, EARules_AllowNesting, EARules_AppendChildDiagrams, EARules_AppendChildElements, EARules_CanOverrideStereotype, EARules_CanProxy, EARules_CanReparent, EARules_CreateModel, EARules_EnableElementProperty, EARules_ForceLength, EARules_GetEquivalentDiagram, EARules_IsAdjustable, EARules_PropagateStereotype, EARules_ShowElementProperty, EARules_ShowFrame and EARules_ShowParentFrame on add-ins that implement technology rules. | A rules add-in changes an element's display name. | P4 |
| FR-MGT-359 | The system shall call the workflow add-in events EA_AllowPropertyUpdate, EA_AllowTagUpdate, EA_CanEditProperty and EA_CanEditTag. | See FR-MGT-168. | P4 |
| FR-MGT-360 | Shape scripts shall be able to call add-in methods (#ADDIN:<name>, <method># style calls) to obtain text or values drawn on the shape. | A shape script prints text returned by an add-in. | P4 |
| FR-MGT-361 | Broadcast events shall be delivered to all loaded add-ins and model add-ins in load order, and a failure in one add-in shall be isolated and reported without stopping others. | An add-in throwing an exception does not block another add-in's event. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 39. MDG add-ins, custom views and property extensions

MDG add-ins connect model Packages to external projects (for example code or other tools) for generate, reverse and merge operations. Custom views and docked windows host add-in user interfaces.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-362 | The system shall call the MDG events MDG_BuildProject, MDG_Connect, MDG_Disconnect, MDG_GetConnectedPackages, MDG_GetProperty, MDG_Merge, MDG_NewClass, MDG_PostGenerate, MDG_PostMerge, MDG_PreGenerate, MDG_PreMerge, MDG_PreReverse, MDG_RunExe and MDG_View on MDG add-ins. | A sample MDG add-in connects a Package and receives merge events. | P4 |
| FR-MGT-363 | The system shall provide MDG add-in menu commands (Connect to External Project, Merge, Generate, Reverse, Build, Run, View, Disconnect) on connected Packages, driven by the MDGMenus enumeration. | The commands appear on a connected Package. | P4 |
| FR-MGT-364 | The system shall host add-in custom views in the main work area (AddTab) and custom docked windows (AddWindow), with activation and removal. | A sample add-in creates both kinds. | P4 |
| FR-MGT-365 | The system shall host add-in property pages in element properties through the PropertiesTab class. | An add-in page appears. | P4 |
| FR-MGT-366 | The system shall allow add-ins to write to and react to clicks in their own System Output tabs. | Double-click an add-in output line; EA_OnOutputItemDoubleClicked fires. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 40. Model Add-Ins

Model Add-Ins are add-ins defined inside the model as Classes stereotyped JavascriptAddin, with Receptions for the signals they handle and JavaScript behaviour code. They load for every user of the model without installation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-367 | The system shall provide the JavascriptAddin stereotype and a "Model Add-Ins" toolbox page under a Model Add-Ins perspective. | Drop a JavascriptAddin on a Class diagram. | P4 |
| FR-MGT-368 | The system shall provide a Signal Reference Library, importable as a model pattern, containing a Signal for every add-in event with its parameters. | Import the library; signals such as EA_Connect exist. | P4 |
| FR-MGT-369 | Receptions on a JavascriptAddin for library signals shall define the events it handles, and the Behavior editor shall edit the JavaScript code of each reception, method and property. | Add EA_MenuClick reception code; clicking the menu runs it. | P4 |
| FR-MGT-370 | The system shall enable, disable and list model add-ins in a Manage Add-Ins dialog, requiring model administration rights when security is on. | Enable a model add-in; it loads for all users of the model. | P4 |
| FR-MGT-371 | Model add-ins shall receive the same broadcasts as installed add-ins and use the same automation interface. | A model add-in handles EA_OnPostNewElement. | P4 |
| FR-MGT-372 | The system shall ship original sample model add-ins demonstrating menus, events and validation. | Import a sample; it works. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf

## 41. Custom SQL views

Custom SQL views present repository data in grids defined by SQL.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-373 | The system shall allow MDG Technologies and users to define custom views based on SQL queries (with the macros of FR-PUB-277 to FR-PUB-286) shown as list views and as Model Views. | Define a view listing all Requirements by status. | P4 |
| FR-MGT-374 | Custom SQL views returning CLASSGUID and CLASSTYPE shall support Properties, navigation and context menu scripts on their rows. | Double-click a row; the element opens. | P4 |
| FR-MGT-375 | The system shall allow add-ins to populate custom tables and react to edits through the custom table events (FR-MGT-346). | Edit a cell in an add-in table. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf

## 42. Command line and protocol handlers

Open Architect is launched with a model file, connection string or shortcut, and supports flags for registry profiles and automation registration. Model hyperlinks open model items from documents and other applications.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-376 | The executable shall accept as its first argument a model file path (.qea, .qeax, .eap, .eapx, .feap), a connection string file (.eapx/.eap shortcut) or a Cloud connection, and open it. | Launch with a .qea path; the model opens. | P1 |
| FR-MGT-377 | The executable shall accept /regkey:<name> to store user settings (window layouts and preferences) under an alternative profile name, so that two differently configured instances can run. | Launch with /regkey:alt; layout changes do not affect the default profile. | P4 |
| FR-MGT-378 | The executable shall accept /register and /unregister for automation server registration (Windows). | See FR-MGT-260. | P4 |
| FR-MGT-379 | The executable shall accept flags to run a named script or document generation in batch mode and exit, for unattended publishing. [design choice; not a documented baseline flag] | Run with a script flag in CI; the script output is written and the process exits 0. | P4 |
| FR-MGT-380 | The system shall support model hyperlinks with the schemes $element://{GUID}, $diagram://{GUID}, $package://{GUID}, $feature://{GUID}, $search://<name> and $matrix://<profile> [unverified scheme list], usable in notes, Linked Documents, Hyperlink elements and documents. | Click a $diagram link in notes; the diagram opens. | P3 |
| FR-MGT-381 | The system shall register an operating system URL protocol handler so that links of the form openarchitect://<model>/<GUID> (and compatible EA link formats where documented) open the referenced item in a running or new instance. [design choice; baseline equivalent unverified] | Click such a link in a browser; the item opens. | P5 |
| FR-MGT-382 | The system shall support project shortcuts that open a model and run an initial action (open a diagram, run a search, open a view). | Use a shortcut that runs a search on open. | P4 |
| FR-MGT-383 | Login shortcuts shall be able to execute a Model Search on open. | See FR-PUB-249. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/automation.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

## 43. Server access: OSLC, REST, web clients and SBPI

The baseline's Pro Cloud Server provides HTTP(S) access to repositories with an OSLC Requirements Management provider and a REST style API, hosts WebEA and Prolaborate, and provides Simple Business Process Integration (SBPI). Open Architect shall provide an equivalent server component; repository hosting itself is owned by the repository chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-384 | The server shall provide an OSLC RM 2.0 provider exposing requirements and other elements as OSLC resources with service provider catalog, query capability, creation factory and delegated selection dialogs. | An OSLC client queries requirements and creates one. | P5 |
| FR-MGT-385 | The server shall provide an OSLC-style REST API to read Packages, elements, diagrams (including images), connectors, Tagged Values, discussions and reviews, and to create and update elements and discussions, secured by repository security. | Call the API to create an element; it appears in the desktop client. | P5 |
| FR-MGT-386 | The server shall host a WebEA-equivalent web client offering browsing, diagram viewing, element properties, discussions, reviews, Kanban and Gantt read views, watchlists and limited editing. [interoperability; scope beyond read access unverified] | Browse a model in a web browser. | P5 |
| FR-MGT-387 | The server API shall be sufficient for third-party portals such as Prolaborate to operate against Open Architect repositories. [interoperability, unverified] | A portal lists Packages. | P5 |
| FR-MGT-388 | The server shall provide SBPI: user-defined HTTP integrations (request templates with parameters) callable from scripts through Repository.CallSBPI, InsertSBPIParameter and ExtractSBPIParameter. | A script calls an SBPI service and reads a returned value. | P5 |
| FR-MGT-389 | The server shall support OSLC and REST access over HTTPS with token or user/password authentication. | Access over HTTPS with a token. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 44. External tool integrations

The baseline integrates external tools through Pro Cloud Server integration plug-ins shown in an External Data window: items from the external tool are browsed, linked to model elements, imported as elements and synchronised.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-390 | The system shall provide an External Data window that browses items of a configured external tool, shows their properties, links them to model elements, imports them as elements and refreshes linked elements from the source. | Link a Jira issue to an element; refresh updates its name. | P5 |
| FR-MGT-391 | The system shall provide integration plug-ins for Jira, Confluence, ServiceNow, Azure DevOps / Team Foundation Server, SharePoint, Salesforce, Dropbox, Bugzilla, Wrike, OpenText (Micro Focus) ALM, Autodesk, GitHub, GitLab and other Open Architect repositories, each optional. [unverified full list; GitHub and GitLab are additions] | Configure each plug-in against a test instance; items are listed. | P5 |
| FR-MGT-392 | The system shall support DOORS integration through the DOORS link (FR-MGT-040) and through ReqIF (FR-MGT-039). | See referenced requirements. | P5 |
| FR-MGT-393 | Integration plug-ins shall be configurable per model with connection URL, credentials (stored in the OS credential store) and field mappings. | Configure a plug-in; credentials are not stored in plain text. | P5 |
| FR-MGT-394 | Linked external items shall be identifiable on elements (indicator) and listed in a linked items view. | Link an item; the indicator appears. | P5 |
| FR-MGT-395 | The system shall provide a documented plug-in interface so third parties can add integrations. | A sample plug-in adds a new external tool. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/requirement-models.pdf

## 45. Data Miner and Code Miner

Data Miner imports and transforms external data (files, databases, web services) into the model through scripted actions; Code Miner indexes source code for queries.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-396 | The system shall provide Data Miner configurations that define connections (DMConnection) to external data sources (files such as CSV, XML and JSON, ODBC databases and web services [unverified source list]), scripts (DMScript) that transform data, and actions (DMAction) that create or update model content. | A Data Miner configuration imports a CSV into elements. | P4 |
| FR-MGT-397 | Data Miner shall expose the DataMinerManager, DataMiner, DataSet and DMArray classes to scripts to load, iterate and write data sets. | A script iterates a data set. | P4 |
| FR-MGT-398 | Data Miner configurations shall be stored as model elements and run on demand from their context menu. | Run a configuration from the Browser. | P4 |
| FR-MGT-399 | The system shall provide Code Miner: indexing of source code into a queryable database and a query language accessible through the CMService, CMDataSet, CMDataNode and CMFacet interfaces and the Code Miner example script. | Query the index for all classes in a folder. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf

## 46. Import and export via scripting

All exchange facilities are available programmatically so that custom importers and exporters can be written.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-MGT-400 | Scripts shall perform XMI and native export and import (Project.ExportPackageXMI, ImportPackageXMI), CSV export and import through specifications, and reference data transfer. | A script exports a Package to XMI and reimports it into another Package. | P4 |
| FR-MGT-401 | Scripts shall read and write external files (text, CSV, XML, JSON) through host-provided functions in JavaScript and through standard COM objects in VBScript and JScript on Windows. | A JavaScript script writes a JSON file. | P4 |
| FR-MGT-402 | Scripts shall create elements, connectors and diagrams in bulk with Repository.BatchAppend and EnableUIUpdates to speed up imports. | Import 10 000 elements with BatchAppend in under 60 seconds on the reference hardware. | P4 |
| FR-MGT-403 | Scripts shall generate documents and HTML reports (DocumentGenerator, Project.RunReport, Project.RunHTMLReport). | A script generates a DOCX. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/automation/enterprise-architect-object-model.pdf, https://sparxsystems.com/resources/user-guides/17.2/automation/scripting.pdf
