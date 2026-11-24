# 1. Introduction

## 1.1 Purpose

This Software Requirements Specification (SRS) defines what Open Architect must do. It is the contract the implementation is planned, built and tested against. It is written for the people and agents who design, implement, test and review Open Architect.

## 1.2 Product

Open Architect is an open source, installable desktop application for model based engineering, written in Rust. Its functional baseline is Sparx Systems Enterprise Architect (EA), Ultimate edition:

1. **Same functions.** Every function of the baseline is a requirement of Open Architect.
2. **Same diagrams.** A diagram drawn in Open Architect is visually identical to the same diagram drawn in the baseline: shapes, colours, gradients, fonts, line styles, markers, label placement and layout results.
3. **Better shell.** The application shell (menus, toolbars, panels, dialogs, navigation, keyboard model) is the one area that may differ from the baseline, and is expected to be more coherent and faster to use. No baseline function may become unreachable.
4. **AI access.** Open Architect includes a Model Context Protocol (MCP) server so that Claude and other MCP clients can read, create and change models and diagrams.

## 1.3 Scope of this document

| Chapter | Area code | Content |
|---------|-----------|---------|
| [1 Introduction](01-introduction.md) | - | Purpose, scope, definitions, users, constraints |
| [2 Model repository and project management](02-repository.md) | REPO | Project files, repository data model, Browser, import and export, baselines, version control, security |
| [3 UML and EA extended catalogue](03-uml-languages.md) | UML | Diagram, element and connector types of UML and the EA extended notations |
| [4 Non-UML languages and MDG Technologies](04-other-languages.md) | LANG | SysML, BPMN, ArchiMate and every other built-in language and framework |
| [5 Diagram visual appearance](05-diagram-appearance.md) | VIS | The rendering specification: colours, fonts, geometry, connectors, export |
| [6 Diagram creation, editing and layout](06-diagram-editing.md) | DGM | Everything a user does on a diagram |
| [7 Properties, profiles and extension](07-elements-and-extension.md) | ELM | Element, feature and connector properties, stereotypes, profiles, Shape Scripts, MDG Technologies |
| [8 Engineering](08-engineering.md) | ENG | Code, database and schema engineering, transformations, execution analysis |
| [9 Publishing, search and analysis](09-publishing-and-analysis.md) | PUB | Document and HTML reports, charts, search, matrix, traceability |
| [10 Management, simulation and automation](10-management-simulation-automation.md) | MGT | Requirements, project management, collaboration, simulation, scripting, add-ins |
| [11 Application shell and user interface](11-user-interface.md) | UI | Inventory of baseline commands and the improved shell |
| [12 MCP integration](12-mcp-integration.md) | MCP | The built-in MCP server for Claude and other AI clients |
| [13 Non-functional requirements and distribution](13-non-functional.md) | NFR | Performance, reliability, security, portability, installer, licensing, quality gates |

Authoring rules, the requirement format and the delivery phases are defined in [CONVENTIONS.md](CONVENTIONS.md).

## 1.4 Definitions

| Term | Meaning |
|------|---------|
| Baseline | The current public release of Enterprise Architect Ultimate edition, as documented by its public user guide. Each chapter names the guide version it used. |
| Repository | The persistent store of one model: packages, elements, connectors, diagrams and reference data. |
| Project file | A repository stored as a single local file. |
| Browser | The tree view of the repository content. |
| Element | A model object such as a Class, Actor, Activity or Requirement. |
| Connector | A relationship between two elements. |
| Diagram | A view that shows selected elements and connectors with a layout. |
| Diagram object | The placement (position, size, appearance overrides) of one element on one diagram. |
| Tagged Value | A named, typed property added to a model item. |
| Stereotype | A UML extension mechanism that specialises an element, connector or feature. |
| Profile | A set of stereotypes, tagged values and constraints that defines a modeling language extension. |
| MDG Technology | A package of profiles, diagram types, toolboxes, patterns, templates and scripts that adds a modeling language or tool integration. |
| Shape Script | A small drawing language that defines the appearance of a stereotyped element or connector. |
| MCP | Model Context Protocol, an open protocol through which AI applications call tools and read resources offered by a server. |
| Shell | The application frame around the model content: menus, toolbars, panels, dialogs, shortcuts. |

## 1.5 Users

| User | Goal |
|------|------|
| Software architect or developer | Model structure and behaviour in UML, generate and reverse engineer code. |
| Systems engineer | Model systems in SysML, trace requirements, run simulations. |
| Business analyst | Model processes in BPMN, manage requirements, produce documents. |
| Enterprise architect | Model the enterprise in ArchiMate and frameworks, analyse impact. |
| Database designer | Model, generate and compare database schemas. |
| Student or teacher | Draw standard conforming UML diagrams with a free tool. |
| Existing EA user | Open existing EA models, keep working with unchanged diagrams, exchange files with EA users. |
| AI assistant (through MCP) | Read a model, answer questions about it, create and lay out diagrams on request of the human user. |
| Tool builder | Extend the tool with profiles, technologies, scripts and add-ins. |

## 1.6 Product constraints

| ID | Constraint |
|----|------------|
| CON-001 | The core (model, repository, rendering, layout, interchange, MCP server) shall be implemented in Rust. |
| CON-002 | The product shall be distributed as an installable desktop application for Windows 10 and later (x64), macOS 12 and later (Apple silicon and Intel) and Linux (x64, glibc 2.31 and later). Windows is the first supported platform. |
| CON-003 | The product shall be open source under the Apache License 2.0, and every dependency shall have a license compatible with it. |
| CON-004 | The product shall not contain code, images, icons, fonts, templates or documentation text copied from the baseline product. Compatibility shall be reached through public documentation, public standards and publicly observable file formats and behaviour. |
| CON-005 | Diagram rendering shall be deterministic: the same model, diagram and options shall produce byte identical vector output on every supported platform. |
| CON-006 | All functions shall work offline. Network access shall only occur for functions whose purpose requires it (shared repositories, version control, integrations, update checks the user enabled). |
| CON-007 | The product shall read and write the baseline's file based repository format, so that an existing model opens without conversion and a model saved by Open Architect opens in the baseline. |
| CON-008 | The names "Enterprise Architect" and "Sparx" shall only be used descriptively (compatibility statements). The product's name, logo and artwork shall be original. |

## 1.7 Fidelity rule for diagrams

A diagram rendering requirement is met when, for the reference diagram set kept under `tests/fidelity/`, the Open Architect rendering matches the baseline rendering of the same model at 100 percent zoom within these tolerances: element and label geometry within 1 pixel, colours within 2 units per RGB channel, text using the same font family, size and style with line breaks at the same positions, and identical line dash patterns and end markers. Chapter 5 defines the values. Where chapter 5 marks a value as measured or inferred, the value is refined against the baseline during calibration and the reference set is the final authority.

## 1.8 Delivery phases

The requirements are delivered in the five phases defined in [CONVENTIONS.md](CONVENTIONS.md). Phase P1 produces an installable application that covers the core UML modeling workflow, faithful rendering and the MCP server. Each later phase adds a complete functional area. A requirement's phase states when it is delivered, not whether: all requirements in this SRS are in scope.

## 1.9 References

- Sparx Systems, Enterprise Architect User Guide (public web edition), https://sparxsystems.com/enterprise_architect_user_guide/
- OMG Unified Modeling Language 2.5.1, https://www.omg.org/spec/UML/2.5.1
- OMG XML Metadata Interchange 2.5.1, https://www.omg.org/spec/XMI/2.5.1
- OMG Systems Modeling Language 1.6 and 2.0, https://www.omg.org/spec/SysML
- OMG Business Process Model and Notation 2.0.2, https://www.omg.org/spec/BPMN/2.0.2
- The Open Group, ArchiMate 3.2 Specification, https://pubs.opengroup.org/architecture/archimate3-doc/
- Model Context Protocol specification, https://modelcontextprotocol.io/specification
- ISO/IEC/IEEE 29148:2018, Requirements engineering
