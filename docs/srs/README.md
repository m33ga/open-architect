# Open Architect - Software Requirements Specification

This specification defines what Open Architect must do. The functional baseline is Sparx Systems Enterprise Architect 17.2, Ultimate edition, as documented by its public user guide (edition dated 28 May 2026). Start with the [introduction](01-introduction.md); the authoring rules are in [CONVENTIONS.md](CONVENTIONS.md).

## Chapters

| Chapter | Area | Requirements | P1 | P2 | P3 | P4 | P5 |
|---------|------|-------------:|---:|---:|---:|---:|---:|
| [1 Introduction](01-introduction.md) | CON | 8 constraints | - | - | - | - | - |
| [2 Model repository and project management](02-repository.md) | REPO | 620 | 125 | 197 | 14 | 13 | 271 |
| [3 UML and EA extended catalogue](03-uml-languages.md) | UML | 464 | 298 | 134 | 14 | 16 | 2 |
| [4 Non-UML languages and MDG Technologies](04-other-languages.md) | LANG | 1,513 | 1 | 1,386 | 81 | 43 | 2 |
| [5 Diagram visual appearance](05-diagram-appearance.md) | VIS | 317 | 265 | 38 | 5 | 8 | 1 |
| [6 Diagram creation, editing and layout](06-diagram-editing.md) | DGM | 713 | 313 | 293 | 58 | 34 | 15 |
| [7 Properties, profiles and extension](07-elements-and-extension.md) | ELM | 568 | 152 | 310 | 54 | 43 | 9 |
| [8 Engineering](08-engineering.md) | ENG | 678 | 0 | 0 | 633 | 38 | 7 |
| [9 Publishing, search and analysis](09-publishing-and-analysis.md) | PUB | 375 | 10 | 9 | 308 | 37 | 11 |
| [10 Management, simulation and automation](10-management-simulation-automation.md) | MGT | 403 | 1 | 3 | 2 | 365 | 32 |
| [11 Application shell and user interface](11-user-interface.md) | UI | 1,631 | 897 | 102 | 321 | 230 | 81 |
| [12 MCP integration](12-mcp-integration.md) | MCP | 78 | 52 | 17 | 3 | 4 | 2 |
| [13 Non-functional requirements and distribution](13-non-functional.md) | NFR | 58 | 45 | 12 | 0 | 1 | 0 |
| **Total** | | **7,418** | **2,159** | **2,501** | **1,493** | **832** | **433** |

## How to read the markers

- `[unverified]`: the behaviour could not be confirmed from a public source. The requirement stands; the detail is confirmed against the baseline product before the requirement is implemented.
- `[design choice]`: the requirement deliberately goes beyond the baseline.
- In chapter 5, every colour and size carries a provenance tag: `documented` (stated by the vendor), `measured` (taken from a named public screenshot) or `inferred`. Measured and inferred values are provisional until calibrated against the baseline product.

## Known open points

1. **Default diagram look.** The public guide shows four distinct diagram looks and does not say which is the default of the baseline version. Chapter 5 specifies all four as visual profiles and provisionally selects one. Calibration against a running copy of the baseline settles this and the other provisional values of chapter 5.
2. **Repository columns and encodings.** The user guide does not document the repository tables. They are specified separately in [`docs/research/repository-schema.md`](../research/repository-schema.md), derived from the vendor's public repository scripts and public sample files.
3. **User security.** No security volume of the 17.2 guide is public; chapter 2 sections 2.40 to 2.44 are based on the 15.2 edition.
4. **Toolbox contents shown only as images.** Several toolbox item lists in chapter 4 come from the governing standards instead of the guide and are marked `[unverified]`.
5. **Languages outside the baseline.** SysML v2 and code engineering for Go, Rust, TypeScript and Swift are not part of the 17.2 baseline and are not required by this version of the SRS.

## Traceability

Every requirement of phase P1 is covered by at least one automated test that names its ID (NFR-144). Implementation plans under `docs/plans/` list the requirement IDs each milestone delivers.
