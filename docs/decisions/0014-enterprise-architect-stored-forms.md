# 0014 Stored forms taken from Enterprise Architect

Status: accepted. Extends [0013](0013-enterprise-architect-reference.md) and D-12. Milestone M6 (Enterprise Architect parity).

## Context

Open Architect writes Enterprise Architect's repository schema. Before Enterprise Architect was available, the values it writes for a new project and for new model items came from sample files and the documentation, and some were inferred. The reference harness ([0013](0013-enterprise-architect-reference.md)) now measures them against Enterprise Architect 17.2: `cargo xtask ea reference` compares a project made by `open-architect new` with Enterprise Architect's base project `EABase.qea`, and the rows each program writes for the same constructs.

Two questions need a decision once, so that every later change follows the same rule: what of Enterprise Architect's base project a new project may reproduce, given that Sparx Systems wrote it, and how an empty text value is stored.

## Decision

### A new project is Enterprise Architect's base project

Enterprise Architect makes a new project by copying `EABase.qea`. A new Open Architect project holds the same rows: every table of the base project that has rows, row for row and column for column, with the exceptions below. `crates/oa-repo/schema/seed.sql` is generated from the base project by `cargo xtask ea seed` and is not edited by hand; `oa_repo` gives the new project its own root package GUID, creation and modification dates and `ProjectGUID` when it creates the file.

What is reproduced, and why it may be:

- **Data types** (`t_datatypes`, 625 rows): the type names of 7 programming languages and 17 database products, with their length, precision and scale limits and the generic type each maps to. These are facts about those languages and products, arranged the way Enterprise Architect needs them to offer its type lists.
- **Stereotypes** (`t_stereotypes`, 120 rows): the names of the built-in stereotypes, what each applies to, the flags, and the fixed GUIDs Enterprise Architect gives them. Stereotype names are vocabulary (most come from the UML standard profile and its profiles), and the GUIDs are identifiers Enterprise Architect relies on to recognize its own stereotypes.
- **Code generation options** (`t_genopt`, 4 rows) and the review lock type (`t_trxtypes`, 1 row): option strings (`key=value` settings and C macro names) that Enterprise Architect reads as settings.
- **System settings** (`usys_system`, 109 rows): the upgrade flags and settings Enterprise Architect checks when it opens a project.
- **The root package** `Model` exactly as the base project stores it, empty texts included.
- The small reference tables the project already reproduced (statuses, complexity, connector, diagram and element types, cardinalities, use case point factors, pick lists).

What is not reproduced:

- **Stereotype descriptions** (`t_stereotypes.Description`): one sentence per stereotype that Sparx wrote to explain it. It is descriptive text, not data Enterprise Architect needs to read a project, so it is written as NULL. Enterprise Architect shows an empty description for these stereotypes.
- **The company and project names** of the base project (`t_constants` `CompanyName` and `ProjectName`): they name the base project's author, so a new project starts with both empty.

Open Architect also adds one row Enterprise Architect does not have: `usys_system` `OA_CreatedBy`, which marks a file Open Architect created, so that it is not backed up before its first change (NFR-027).

These three are the only differences `cargo xtask ea reference` reports between `open-architect new` and `EABase.qea` (`baseline.md`).

### An empty text is stored as NULL

Enterprise Architect stores an empty text column as NULL, not as `''`: across the 66 000 model rows of its example model (packages, elements, attributes, operations, parameters, connectors, diagrams, diagram objects and links, tagged values), no text column holds `''`, and the rows it writes through its automation interface show the same. Open Architect's writers store every empty text as NULL (`t()` in `crates/oa-repo/src/sql.rs`), which is Enterprise Architect's form; a column that must not be NULL (part of a primary key) is the exception and is stored as `''`. The empty texts in the root package of the base project are a property of that file, which the seed reproduces as it is.

### Values for new items come from Enterprise Architect's own rows

The values Open Architect writes for a new package, element, feature, connector or diagram are those Enterprise Architect writes for the same item. Where its automation interface writes a different form from its editor (decision 0013, "What the automation interface builds differently"), the editor's form, taken from Enterprise Architect's example model, wins. Each value is documented with its evidence in [`research/repository-schema.md`](../research/repository-schema.md), and the differences that remain are listed there with their reasons (section 18.1).

Two checks decide between the forms. `cargo xtask ea roundtrip` shows what Enterprise Architect rewrites when it saves an item: a form it keeps is acceptable, a form it rewrites is not. Running the round trip on the project Enterprise Architect built itself (`ea.qea` of `cargo xtask ea reference`) shows which of its automation interface's forms it rewrites too: an operation's `Classifier` NULL becomes `'0'` and a parameter's `Default` `<none>` becomes NULL, so Open Architect keeps `'0'` and NULL. Where both forms survive a save, the editor's majority wins: new elements keep `TPos` 0 (7957 example model elements) although the automation interface leaves it NULL.

## Consequences

- A new Open Architect project offers the same type and stereotype pick lists in Enterprise Architect as one Enterprise Architect made itself.
- `seed.sql` changes only by running `cargo xtask ea seed` against a newer Enterprise Architect; its header says so.
- A rule change about what may be reproduced is made in `xtask/src/ea/seed.rs` (`WITHHELD`, `REPLACED`) and here.

## Verification

- `cargo xtask ea reference` reports 245 differences between `open-architect new` and `EABase.qea`: the 120 stereotype descriptions (each counted once for each side), the two names and `OA_CreatedBy`. Before this decision it reported 859.
- `xtask/src/ea/seed.rs` tests that the generated script reproduces a base project's rows with their storage classes, except the withheld and replaced values; `crates/oa-repo` tests that a new project holds the base project's rows and its root package as stored there.
