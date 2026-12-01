# 13. Non-functional requirements and distribution

Area code: `NFR`. These requirements apply across all functional chapters. The reference machine for performance figures is a 4 core x64 laptop with 8 GB RAM and an SSD, running Windows 11.

## 13.1 Performance

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-001 | The application shall show its main window ready for input within 2 seconds of a cold start. | Measured from process start to first interactive frame, median of 10 runs. | P1 |
| NFR-002 | A local project with 100,000 elements shall open, with the Browser root expanded, within 3 seconds. | Measured with the large reference model. | P1 |
| NFR-003 | A diagram with 500 elements and 1,000 connectors shall open within 1 second and shall pan and zoom at 60 frames per second. | Frame timing trace on the reference diagram. | P1 |
| NFR-004 | Moving a selection of 50 elements shall update at 60 frames per second, including connector rerouting. | Frame timing trace. | P1 |
| NFR-005 | A model search by name over 100,000 elements shall return within 300 ms. | Measured with the large reference model. | P1 |
| NFR-006 | Idle memory use with an empty project shall not exceed 300 MB, and with the large reference model open shall not exceed 1.5 GB. | Process working set measurement. | P1 |
| NFR-007 | Automatic layout of a 200 element diagram shall finish within 2 seconds and shall run off the UI thread with a cancel control. | Timing and a responsive window during layout. | P1 |
| NFR-008 | PNG export of a 500 element diagram at scale 1.0 shall finish within 2 seconds. | Timing. | P1 |
| NFR-009 | An MCP read tool call on a local project shall answer within 100 ms at the 95th percentile, excluding rendering. | Benchmark of the MCP evaluation suite. | P1 |
| NFR-010 | XMI import of a 10,000 element package shall finish within 30 seconds with progress shown. | Timing. | P2 |

## 13.2 Reliability and data safety

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-020 | Every model change shall be committed in a transaction; a crash or power loss shall never leave a project file unreadable or half written. | Fault injection test kills the process during writes 1,000 times; the file opens every time. | P1 |
| NFR-021 | Unsaved diagram layout changes shall be journaled so that after a crash the application offers to restore them. | Kill the process with unsaved layout changes; restart offers recovery. | P1 |
| NFR-022 | Undo and redo shall cover every model and diagram change made through the user interface or MCP, with at least 1,000 steps per session. | Property test applies random commands then undoes all; the model equals the start state. | P1 |
| NFR-023 | A file written by Open Architect shall pass the project integrity check with zero findings. | Integrity check after the random command test. | P1 |
| NFR-024 | Opening a project file created by the baseline and saving it without edits shall not lose or alter any row the application did not need to change. | Row level diff of the file before and after. | P2 |
| NFR-025 | Unknown data in a project file (tables, columns, style strings, tagged values from unknown technologies) shall be preserved on save. | Round trip test with unknown content. | P2 |
| NFR-026 | A panic in one command shall be caught at the command boundary, reported to the user with a copyable report, and shall not terminate the application or corrupt the open project. | Fault injection in a command. | P1 |
| NFR-027 | The application shall take a backup copy of a baseline created project file before the first write to it, and tell the user where it is. | Backup exists after first save. | P2 |

## 13.3 Rendering fidelity and determinism

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-040 | The renderer shall pass the fidelity rule of section 1.7 for every diagram in the reference set. | Automated image comparison in the test suite. | P1 |
| NFR-041 | The renderer shall produce byte identical SVG for the same input on Windows, macOS and Linux. | Golden file tests run on all three. | P1 |
| NFR-042 | Text measurement shall be done by the product's own bundled font and shaping stack, not by the operating system, so that label sizes and line breaks do not vary by platform. | Text metrics golden tests. | P1 |
| NFR-043 | The fonts needed to reproduce baseline diagrams shall be available on every platform: where the baseline's default font cannot be redistributed, the product shall bundle a metric compatible open font and substitute it only when the original is not installed. | A diagram renders with identical line breaks with and without the original font installed. | P1 |
| NFR-044 | The on-screen canvas, image export, print output and MCP rendering shall all use the same display list produced by the Rust renderer. | Architecture test: one renderer entry point. | P1 |
| NFR-045 | Rendering shall remain correct at display scale factors from 100 to 400 percent and zoom levels from 10 to 400 percent. | Visual tests at 100, 150, 200 and 400 percent. | P1 |

## 13.4 Compatibility and interoperability

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-060 | The product shall open project files of the baseline's current file format and of the two preceding major versions. | Reference files of each version open with all diagrams intact. | P2 |
| NFR-061 | XMI written by the product shall import into the baseline without errors, and XMI written by the baseline shall import into the product without loss of model content or diagram layout. | Round trip of the interchange reference set in both directions. | P2 |
| NFR-062 | MDG Technology files, UML profiles and Shape Scripts written for the baseline shall load unchanged. | The technology reference set loads and renders. | P2 |
| NFR-063 | Scripts written against the baseline's automation object model in JavaScript shall run unchanged against the product's scripting API for the members this SRS specifies. | The script reference set runs with equal results. | P4 |
| NFR-064 | The MCP server shall pass the official MCP conformance tests for the protocol revisions it negotiates. | Conformance run in the test suite. | P1 |

## 13.5 Security and privacy

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-080 | The product shall collect no telemetry and make no network request unless a function the user invoked requires it. | Network capture of a full offline session is empty. | P1 |
| NFR-081 | The web view shall run with a strict content security policy, no remote content and no access to Rust commands other than through the typed command interface with per command validation. | Security review checklist and automated policy test. | P1 |
| NFR-082 | Opening a project file, XMI file, MDG Technology or image from an untrusted source shall never execute code; scripts, add-ins and analyzer commands contained in or referenced by a model shall run only after explicit user approval per project. | A model with a script set to run on open does nothing until approved. | P1 |
| NFR-083 | Parsers of external formats shall be fuzz tested and shall be free of panics on malformed input. | Fuzz targets for project file, XMI, profile, Shape Script and MCP input run in the test suite. | P2 |
| NFR-084 | Stored credentials (repository connections, version control, MCP token) shall be kept in the operating system credential store, never in plain text files. | Inspection of the configuration directory. | P1 |
| NFR-085 | Release binaries shall be built reproducibly from a tagged commit, with a published SBOM and checksums, and dependencies shall be audited for known vulnerabilities and license compliance on every change. | `cargo deny` and `cargo audit` pass; SBOM attached to the release. Releases built by the release workflow carry SHA-256 checksums and, from a public repository, build provenance attestations. | P1 |

## 13.6 Usability and accessibility

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-100 | Every command shall be reachable by keyboard alone. | Keyboard only walkthrough of the core workflows. | P1 |
| NFR-101 | The shell shall meet WCAG 2.1 level AA for contrast, focus visibility and names of controls. | Automated accessibility audit plus manual screen reader check. | P2 |
| NFR-102 | A new user shall be able to create a class diagram with three classes and two relationships within 2 minutes of first start, without reading documentation. | Usability test with five participants. | P1 |
| NFR-103 | All user visible text of the shell shall be externalised for translation; English is the first language. | No hard coded user text outside resource files (lint). | P1 |
| NFR-104 | Every error message shall state what happened and what the user can do next. | Review of the message catalogue. | P1 |
| NFR-105 | The product shall include user documentation for every function, available offline from the application. | Documentation coverage check against the command registry. | P2 |

## 13.7 Distribution and installation

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-120 | The product shall be delivered for Windows as a per user installer (no administrator rights needed) and as an MSI for managed deployment, both for x64. | Install on a clean Windows 10 and Windows 11 machine as a standard user. | P1 |
| NFR-121 | The Windows installer shall register file associations for the project file types, a Start menu entry, an uninstaller, and the `open-architect` command on the user PATH. | After install, double clicking a project file opens it; `open-architect --version` works in a new terminal. | P1 |
| NFR-122 | The product shall be delivered for macOS as a signed and notarised universal DMG, and for Linux as AppImage, deb and rpm packages. | Install and start on each platform. | P2 |
| NFR-123 | The installer size shall not exceed 60 MB and the installed size shall not exceed 200 MB, excluding optional technology packs. | Size check in the release build. | P1 |
| NFR-124 | The product shall run without any separately installed runtime other than the operating system's web view component, which the Windows installer shall install when missing. | Install on a machine without the web view runtime. | P1 |
| NFR-125 | The product shall support an opt-in update check that verifies update signatures before installing, and a portable mode that keeps all settings beside the executable. | Update from the previous version; portable copy runs from a USB drive. | P2 |
| NFR-126 | Uninstalling shall remove the application and, on request, the user settings, and shall never remove project files. | Uninstall test. | P1 |
| NFR-127 | The same executable shall provide the desktop application, the headless MCP server and command line operations (export diagram images, import and export XMI, generate reports, validate a model), so that they can be used in scripts and build pipelines. | Each command line operation runs on a machine without a display. | P1 |

## 13.8 Maintainability and engineering quality

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| NFR-140 | The code base shall be a Cargo workspace of focused crates with a strict dependency direction: model and repository at the bottom, rendering and layout above them, the command layer above those, and the desktop shell, MCP server and command line as thin adapters on top. | Dependency direction test in the workspace. | P1 |
| NFR-141 | No crate below the shell shall depend on the web view or any user interface toolkit. | Dependency check. | P1 |
| NFR-142 | Rust code shall compile without warnings, pass `cargo fmt --check` and `cargo clippy` with warnings denied, and contain no `unsafe` outside crates that document and test each use. | The local quality gate passes. | P1 |
| NFR-143 | Front end code shall pass type checking in strict mode, linting and formatting checks. | The local quality gate passes. | P1 |
| NFR-144 | Line coverage of the core crates shall be at least 85 percent, and every requirement of phase P1 shall be covered by at least one automated test that names its requirement ID. | Coverage report and requirement trace report. | P1 |
| NFR-145 | The complete quality gate (format, lint, type check, tests, dependency audit, fidelity tests) shall run locally from one command and through a git pre-push hook. Hosted CI shall run that same command on Windows, macOS and Linux and shall add no checks of its own, so the local command remains the definition of the gate. [design choice] | `cargo xtask check` passes on a fresh clone; the CI workflow runs exactly that command (decision 0011). | P1 |
| NFR-146 | Commits shall follow the Conventional Commits specification, enforced by a commit message hook. | A non-conforming message is rejected locally. | P1 |
| NFR-147 | Every architecture decision shall be recorded as a decision record under `docs/decisions/`. | Decision log review. | P1 |
| NFR-148 | Public APIs of the core crates and the MCP tool schemas shall be documented and versioned with semantic versioning; a tool schema change that breaks clients shall require a major version. | Schema snapshot tests. | P1 |
