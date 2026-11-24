# SRS authoring conventions

These rules apply to every file under `docs/srs/`.

## Baseline

The functional baseline is the current public release of Sparx Systems Enterprise Architect (EA), Ultimate edition, as described by the public Enterprise Architect User Guide on sparxsystems.com. Each chapter states the exact guide version it was written against. Open Architect must provide every function of that baseline. The only area where Open Architect is free to differ is the application shell: menus, ribbons, window chrome, dialogs layout and navigation. Diagram content (shapes, colours, fonts, line styles, notation, layout results) must be visually identical to the baseline.

## Sources and intellectual property

- Use only public sources: the Sparx user guide, Sparx white papers and public web pages, OMG and other standards bodies' specifications, public screenshots and publicly documented file formats.
- Never copy guide text. State every requirement in original wording.
- Never include or reference Sparx binaries, icons, images or other assets as deliverables. Open Architect ships its own original artwork.
- Do not decompile or disassemble EA.

## Requirement format

Group requirements into numbered sections by feature. Each section starts with one short paragraph that explains the feature, followed by a table:

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|

- **ID**: `FR-<AREA>-<NNN>`, three digit number, unique and never reused. Number in steps of 1 within the chapter. `<AREA>` is the chapter's area code. A chapter with more than 999 requirements continues with four digits (`FR-LANG-1000`). Non-functional requirements use `NFR-<NNN>` and product constraints use `CON-<NNN>`.
- **Requirement**: one testable statement using "shall". One behaviour per row. Name concrete values (types, options, defaults, limits, keyboard shortcuts) instead of saying "as in EA".
- **Acceptance**: how a tester verifies it, concretely.
- **Phase**: delivery phase, one of:
  - `P1` core modeling: repository file, browser, UML structural and behavioural diagrams, faithful rendering, basic editing, image export, MCP server, installer.
  - `P2` full language coverage and interchange: all remaining diagram types and languages, profiles and MDG technologies, XMI and native import and export, EA repository file compatibility.
  - `P3` engineering and publishing: code, database and schema engineering, transformations, document and HTML reports, search, matrix, traceability.
  - `P4` management and behaviour: requirements, project management, testing, reviews, collaboration, simulation, scripting and automation, add-ins.
  - `P5` enterprise: DBMS and cloud repositories, security, version control integration, auditing, baselines, integrations with external tools.

End every section with a `Sources:` line listing the public URLs used.

## Style

- Plain technical English. No marketing language.
- Use the plain hyphen `-`. Never use the em dash character.
- Use EA's own terms for model concepts (Package, Element, Connector, Diagram, Tagged Value, Stereotype, MDG Technology, Browser, Toolbox) so that EA users recognise them.
- When a fact could not be confirmed from a public source, still write the requirement and append `[unverified]` to the Requirement cell.
- When a requirement deliberately goes beyond the baseline (for example cross-platform support for a function the baseline offers on Windows only), append `[design choice]` to the Requirement cell.
- Completeness matters more than brevity. A missing EA function is a defect in the SRS.
