# M1 Model and storage: requirement coverage

This plan records what milestone M1 (architecture section 6) delivers against the SRS: the requirement IDs it implements, where they are verified, the design choices that later milestones build on, and the P1 repository items that remain. Test names and doc comments reference the requirement IDs (D-12, NFR-144), so `rg FR-REPO-146 crates` finds the code and the tests for a requirement.

## 1. What M1 contains

| Crate | Content |
|-------|---------|
| `oa-model` | Domain types (Package, Element, Attribute, Operation, Parameter, Connector with two ConnectorEnds, Diagram, DiagramObject, DiagramLink, TaggedValue, Stereotype lists, Constraint), integer ids and EA style GUIDs, open type vocabularies (element, connector and diagram types that keep unknown strings), and the `codec` module: byte exact parsers and writers for every encoded string of the research (key=value lists, COLORREF colours, ObjectStyle with typed appearance overrides, link Style, Geometry with label slots, Path, diagram PDATA/StyleEx/Swimlanes, `t_xref` stereotype lists and custom properties, run states). |
| `oa-repo` | `ModelRead`, `ModelWrite` and `Repository` traits, and `SqliteRepository` for `.qea` and `.qeax` files: schema and seed creation, opening with locking, typed CRUD with the storage invariants, tagged values, stereotypes, constraints, search, the integrity check with recovery, backups, and journaled transactions whose change sets undo and redo exactly. |
| `oa-app` | `Session` (command execution, atomic batches with aliases, named undo and redo, panic isolation, change events), the typed `Command` set, validation against the metamodel of the `oa-notation` registry (moved there from the M1 `Notation` trait at the merge with the rendering core, docs/decisions/0003), and `Queries` (project info, package tree, element, connector and diagram details, search, relationships). |
| `oa-cli` | `open-architect new`, `info`, `tree`, `show` and `check`, each with `--json`. |

## 2. Requirements implemented

"Full" means the storage and command or query side of the requirement is implemented and tested; user interface parts belong to M4 and MCP tool wiring to M3. "Partial" names what is missing.

### Repository (chapter 2)

| ID | Status | Where verified |
|----|--------|----------------|
| FR-REPO-001 | Partial: `.qea` and `.qeax` only; other extensions are P2 formats | `fr_repo_001_create_close_reopen`, CLI `fr_repo_001_new_creates_a_project` |
| FR-REPO-002 | Partial: EA's small reference tables plus an original minimal seed for data types and stereotypes (section 4) | `fr_repo_002_new_project_holds_default_reference_data` |
| FR-REPO-003 | Partial: the seed is authored by Open Architect and embedded in `oa-repo`; no template files are installed yet | `crates/oa-repo/schema/` |
| FR-REPO-023 | Full | `fr_repo_023_created_schema_matches_the_research_ddl` |
| FR-REPO-024, FR-REPO-025 | Full (shared locking by extension, no conversion) | `fr_repo_024_qeax_files_are_shared` |
| FR-REPO-026 | Full (exclusive lock for the session) | `fr_repo_026_qea_files_are_opened_single_user` |
| FR-REPO-034, FR-REPO-124 | Full by construction (no path dependent state in the file) | sample tests work on copies |
| FR-REPO-105 to FR-REPO-110 | Full: the six checks, report and recover modes, `_Recovered_` package, log text, structure only | `fr_repo_107_integrity_check_finds_and_recovers_faults`, CLI `fr_repo_106_check_reports_and_recovers` |
| FR-REPO-141 (P2) | Full for `.qea`: the schema equals EA's own files | `fr_repo_141_created_schema_matches_ea_sample_files` |
| FR-REPO-144 (P2) | Full: minimal column updates, codecs that round trip, unknown tables, columns and rows untouched | `nfr_025_unknown_data_survives_edits`, sample tests |
| FR-REPO-145 | Full: generation follows EA's observed case (lower case third group, research section 5.1), reading accepts any case; see section 5 | `random_guids_use_eas_case_pattern`, `comparison_ignores_case` |
| FR-REPO-146, FR-REPO-147 | Full | `fr_repo_146_packages_keep_their_element_twin_in_sync` |
| FR-REPO-148, FR-REPO-149, FR-REPO-152, FR-REPO-153 | Full for the listed columns | `fr_repo_152_*`, `fr_repo_153_*`, `fr_repo_150_*` |
| FR-REPO-150 | Full (y-down model, EA's negative y in storage) | `fr_repo_150_diagram_objects_use_eas_coordinates`, `rect_converts_from_negative_y` |
| FR-REPO-151 (P2) | Full for reading and writing the encodings; rendering is M2 | codec tests, `link_strings_round_trip` |
| FR-REPO-154 (P2) | Partial: elements, attributes, operations, connectors, connector ends and parameters; diagram tags are refused because their storage was never observed | `fr_repo_154_tagged_values_live_in_the_owner_tables` |
| FR-REPO-155 (P2) | Full for stereotype lists and custom properties; template, clone and parent `t_xref` kinds are preserved but not interpreted | `fr_repo_155_stereotype_lists_use_t_xref`, `parses_custom_properties` |
| FR-REPO-163 | Full for packages, elements and diagrams (the tables that have the column) | `nfr_025_unknown_data_survives_edits` |
| FR-REPO-164 (P2) | Full by construction (`usys_schema` with column `V1558` and the upgrade flags of EA's seed) | `fr_repo_002_*` (schema version) |
| FR-REPO-168, FR-REPO-169, FR-REPO-173, FR-REPO-174, FR-REPO-175, FR-REPO-176 | Full (commands `create_root`, `create_package`, `update_package`, `delete_package` with the empty root rule) | `ownership_and_cycle_rules`, `fr_repo_146_*` |
| FR-REPO-207, FR-REPO-208 | Full (position, then name; `reorder_element`) | `fr_repo_207_children_are_ordered_by_position_then_name`, property test |
| FR-REPO-236, FR-REPO-241, FR-REPO-242, FR-REPO-243, FR-REPO-253 | Full for moves (GUIDs kept, nesting rules, cycles refused); copy and paste are not done | `ownership_and_cycle_rules`, `fr_repo_153_*`, `moving_an_element_moves_what_it_owns` |
| FR-REPO-412, FR-REPO-414 | Full | `fr_repo_002_*` |

### UML, elements and connectors (chapters 3 and 7)

| ID | Status |
|----|--------|
| FR-UML-250, FR-UML-251, FR-UML-258, FR-UML-261 | Storage of the flags and owned features is complete; owned behaviours and receptions are stored as elements and operations without dedicated commands |
| FR-UML-259 | Full (`IsLiteral=1;` and `enum` stereotype; `literal_flag_lives_in_style_ex`) |
| FR-UML-286, FR-UML-287 | Partial: name, type, classifier, scope, stereotypes, initial value, static, const, derived, containment, multiplicity, literal; property implementations, redefinition and subsetting are not modeled |
| FR-UML-289 | Full (attributes default to `int`) |
| FR-UML-290, FR-UML-293 | Partial: the common properties; raised exceptions, redefinition and behaviour references are stored columns without commands |
| FR-UML-292 | Partial: pre and post conditions; body conditions are not stored (their table is not known) |
| FR-UML-294 | Parser only (`parse_parameter_list`); commands take structured parameters |
| FR-UML-295, FR-ELM-241 | Full (`reorder_feature`, contiguous positions) |
| FR-UML-300, FR-UML-301, FR-UML-303, FR-UML-304 | Full for name, type, stereotypes, notes, ends, direction, role name, multiplicity, access, navigability (both stored forms), aggregation, ordered, owned, role notes, constraints and tags on connectors and ends; connector alias and role constraints (`t_roleconstraint`) have no commands |
| FR-UML-305, FR-ELM-273, FR-ELM-274 | Full (`reverse_connector`, `change_connector_type`, `set_connector_ends`; diagram links follow) |
| FR-UML-307, FR-UML-309, FR-UML-313 | Full (virtual inheritance stored; aggregation defaults to shared; composition stores `Strong` and the target diamond; associations default to Unspecified as EA writes them) |
| FR-UML-356, FR-UML-357, FR-UML-358, FR-UML-360 | Full except Role Binding, whose storage is not known (`fr_uml_357_connector_legality_table`, `fr_mcp_045_*`, `fr_uml_360_generalization_rules`) |
| FR-ELM-017, FR-ELM-321 | Full for storage of several stereotypes with profile names |
| FR-ELM-018, FR-ELM-019, FR-ELM-027 to FR-ELM-031 | Full for storage (defaults of research section 7.4) |
| FR-ELM-046 | Full for elements, packages, connectors, diagrams, features, parameters and constraints |
| FR-ELM-117, FR-ELM-129 | Full except diagram owners; memo convention above 255 characters |
| FR-ELM-211 | Full (interface attributes are public) |

### Command and query capability for the MCP chapter (served in M3)

| ID | Status |
|----|--------|
| FR-MCP-020, FR-MCP-022 to FR-MCP-026 | Full as `oa-app` queries; the CLI exposes them |
| FR-MCP-028 (P2) | Full (`relationships`, 1 to 5 hops, type and direction filters) |
| FR-MCP-040 to FR-MCP-044, FR-MCP-046 | Full as commands |
| FR-MCP-045 | Full (strict syntax, owner rules, cycle rules) |
| FR-MCP-047 (P2) | Partial: qualified names stored; profile tagged values and appearance need the profile registry |
| FR-MCP-048, FR-MCP-049 | Full (atomic batches, aliases, one undo step per batch) |
| FR-MCP-060, FR-MCP-062, FR-MCP-063, FR-MCP-064, FR-MCP-067 | Full without layout and rendering (automatic non overlapping placement by a grid scan) |
| FR-MCP-061 | Partial: update and delete; diagram copy is not done |

### Non-functional (chapter 13)

| ID | Status | Where verified |
|----|--------|----------------|
| NFR-020 | Every command, batch, undo and redo is one SQLite transaction; failures and panics roll back | `nfr_020_failed_transactions_write_nothing` (the crash injection run of the acceptance test is not automated) |
| NFR-022 | Full: 10,000 steps by default, random sequences undo to an identical stored model | `nfr_022_random_commands_then_undo_all_restore_the_model`, `nfr_022_more_than_a_thousand_undo_steps`, `nfr_022_change_sets_undo_and_redo_exactly` |
| NFR-023 | Full: the integrity check is clean after every random command, after undo and after redo | same property test |
| NFR-024 (P2) | Full for the sample files: reading changes no byte; an edit changes only its rows | `nfr_024_reading_a_sample_changes_no_byte`, `nfr_025_editing_a_sample_changes_only_the_edited_rows`, CLI `nfr_024_inspection_commands_never_write` |
| NFR-025 (P2) | Full | `nfr_025_unknown_data_survives_edits` |
| NFR-026 | Full: panics are caught at the command boundary; the report is the error message | `nfr_026_panics_do_not_corrupt_the_session` |
| NFR-027 (P2) | Full: files Open Architect did not create are copied to `<name>.oa-backup-<time>.<ext>` before the first write; the path is in the command outcome and `info` | `nfr_027_backup_before_first_write_to_a_foreign_file` |

## 3. Design decisions with lasting effect

- **Row journal instead of SQLite sessions.** Undo and redo replay full before and after row images (with rowids) recorded by the writer, plus the `sqlite_sequence` rows. The SQLite session extension was the first choice but needs libclang at build time through `bindgen`, which contributors should not need. The journal also restores rowids of tables with composite keys, which sessions do not.
- **Minimal updates.** An update compares the mapped columns of the stored and the new value and writes only the differences, so columns that Open Architect does not model, and modeled columns whose text it would format differently, keep their bytes.
- **Codecs preserve, accessors interpret.** Style strings stay as ordered pieces; typed accessors read and set single keys. Block lists (`@STEREO`, `@PROP`, `@VAR`) only parse when writing back reproduces the input exactly.
- **References.** Commands address items by GUID, path (`Model/Package/Element`) or batch alias (`$name`). Ambiguous paths are refused.
- **Notation seam.** M1 validated through a small `oa_app::Notation` trait. Since the merge with the rendering core the rules of FR-UML-356 to FR-UML-360 and the nesting rules are data in the `oa-notation` metamodel (docs/decisions/0003), and new diagram objects take the Table VIS-T4 default sizes of the registry.
- **Locking.** `.qea` files are held with an exclusive lock for the whole session after one `BEGIN EXCLUSIVE; COMMIT` that writes nothing; `.qeax` files and read only sessions use normal locking. The journal mode stays `DELETE` as in EA files.
- **Created by marker.** New files get a `usys_system` row `OA_CreatedBy`, which decides whether a backup is due (NFR-027).
- **Diagram defaults.** New placements go behind existing ones (z-order max + 1) so that adding an element rewrites no other row; connectors appear automatically on diagrams that show both ends, with EA's fresh link `Style` and `Geometry`.
- **Strict connector syntax** is on by default, as in the baseline.

## 4. Seed data (no vendor data copied)

`crates/oa-repo/schema/qea-1558.sql` is the DDL of the research file, `seed.sql` its seed rows with `CompanyName` and `ProjectName` left empty, and `oa-seed.sql` an original minimal set in place of the three large vendor authored data sets: the primitive type names of Java, C#, C++ and SQLite in `t_datatypes`, 40 standard stereotypes (analysis, UML 2.5 standard profile, dependency and use case keywords) in `t_stereotypes` with GUIDs minted for Open Architect, and no long `t_genopt` option strings. Whether EA accepts a file without its own data type and stereotype lists is untested (research section 20, item 1). Milestone M6 replaced both files with `seed.sql` generated from Enterprise Architect 17.2's base project, so that a new project holds its data types, stereotypes and options too ([decision 0014](../decisions/0014-enterprise-architect-stored-forms.md)).

## 5. Research corrections and additions

The first two corrections and the GUID case are applied to `docs/research/repository-schema.md` and SRS row FR-REPO-145 since the merge with the rendering core.

- Section 13.3 gives `tcol=12370374` as `0xBCC0C6` = RGB(198,192,188). The value is `0xBCC1C6` = RGB(198,193,188).
- Section 5.3 read 89 of 138 links as stale. In the samples, 23 diagram objects carry two `DUID` keys, the first after a leading space; links refer to the first one (67 of 67 resolvable links), so `ObjectStyle::duid` returns the first occurrence. 71 of the 139 links still match no `DUID` in their file, so link ends are resolved through the connector's element ids.
- `PRAGMA table_xinfo` and index signatures of a project created by Open Architect are identical to all seven sample files, which confirms the research DDL.
- FR-REPO-145 asked for upper case GUIDs; Open Architect writes EA's mixed case form so that its rows look like EA's, and the SRS row now says so. Reading accepts any case.

## 6. P1 repository items that remain

- Desktop and Browser behaviour of chapter 2 (FR-REPO-008 to FR-REPO-019, FR-REPO-180 to FR-REPO-277 user interface rows, FR-REPO-405 to FR-REPO-411 reference data dialogs, FR-REPO-619 client preferences): M4.
- View icons and the default View set (FR-REPO-170 to FR-REPO-172) and the Model Builder with original patterns (FR-REPO-007, FR-REPO-270 to FR-REPO-277).
- Copy, paste and duplication with new GUIDs (FR-REPO-245 to FR-REPO-252) and diagram copy (FR-MCP-061).
- Compaction of `.qea` files (FR-REPO-117, FR-REPO-118).
- Reload of project, package and diagram (FR-REPO-017 to FR-REPO-019) for shared `.qeax` use.
- Editing cardinality and other reference data lists (FR-REPO-410, FR-REPO-411, FR-REPO-432).
- Template parameters and bindings (FR-UML-252, FR-UML-306), operation body conditions (FR-UML-292), receptions from signals (FR-UML-262, FR-UML-263), qualifiers (FR-UML-296, FR-UML-297), run state commands (FR-UML-270), Role Binding legality (FR-UML-357).
- Diagram tagged values (FR-MCP-046) once their storage is observed in baseline files.
- Verification on Linux and macOS (FR-REPO-036) and a crash injection run for NFR-020.
