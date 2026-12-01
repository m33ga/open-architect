# M3 MCP server: requirement coverage

Milestone M3 (architecture section 6) delivers the MCP server, completed by the agents work of decisions 0009 and 0010 (code mode, hosting in the application, forwarding, connecting six clients): `oa-mcp` on the official `rmcp` SDK, `open-architect mcp` over stdio, the Streamable HTTP host as a library, `open-architect connect`, the layered automatic layout, and the evaluation suite skeleton. Design decisions are in [`docs/decisions/0004-mcp-server.md`](../decisions/0004-mcp-server.md); usage and the tool reference in [`docs/mcp.md`](../mcp.md).

Tests drive the real server through the `rmcp` client (D-12) and are named after the requirement they check, so `rg fr_mcp_065 crates` finds them. Test locations:

- `crates/oa-mcp/tests/mcp/`: `protocol.rs`, `tools.rs`, `scenario.rs`, `http_host.rs`, `docs.rs`, `eval.rs`, `code.rs` (one test binary, `cargo test -p oa-mcp --test mcp`).
- `apps/desktop/e2e/agents.e2e.mjs` (run by `cargo xtask e2e`) and `apps/desktop/src/agents/model.test.ts`: agents in the application.
- `crates/oa-mcp/src/`: unit tests in `paging.rs`, `connect.rs`, `activity.rs`, `instructions.rs`, `prompts.rs`, `eval.rs`, `tools/args.rs`.
- `crates/oa-cli/tests/mcp.rs`: the `open-architect` executable as a child process.
- `crates/oa-app/tests/layout.rs` and `crates/oa-layout/src/layered.rs`: placement, layout and copies.
- Golden image: `tests/golden/mcp-class-diagram.svg` (`UPDATE_GOLDEN=1` refreshes it).

"Partial" names what is missing; "Not done" rows are listed again at the end.

## P1 requirements of chapter 12

| ID | Status | Verified by |
|----|--------|-------------|
| FR-MCP-001 | Full: the SDK's lifecycle, negotiation (2026-07-28 and 2025-11-25 down to 2024-11-05) and framing; the MCP Inspector CLI lists tools (strict), resources and prompts and calls tools; the official conformance suite passes outside its fixture scenarios (`cargo xtask mcp-conformance`) | `fr_mcp_001_lifecycle_and_fr_mcp_010_identity`, `fr_mcp_002_stdio_server_speaks_only_json_rpc` |
| FR-MCP-002 | Full: `open-architect mcp PROJECT` (also `--project PROJECT`); only protocol messages on stdout, the activity log on stderr | `fr_mcp_002_stdio_server_speaks_only_json_rpc`, `mcp_fails_clearly_for_a_missing_project` |
| FR-MCP-003 | Full: the desktop application hosts the server at `http://127.0.0.1:7421/mcp` (port setting) while agents are switched on; calls run on the open project's session (decision 0010) | `fr_mcp_006_token_origin_and_a_tool_call_over_http`, desktop end to end `agents.e2e.mjs` |
| FR-MCP-004 | Full: `open-architect mcp PROJECT` forwards to the application when it has PROJECT open; `--app` follows the open project | desktop end to end `agents.e2e.mjs` (an agent over stdio changes the open diagram) |
| FR-MCP-005 | Full: projects are created, filled, saved and reopened and images exported without a window | `fr_mcp_021_unbound_server_creates_and_reopens_projects`, `fr_mcp_002_stdio_server_speaks_only_json_rpc` |
| FR-MCP-006 | Full: bearer token per installation in the user's agents directory (401 without it), `Origin` and `Host` validation, reset from the panel | `fr_mcp_006_token_origin_and_a_tool_call_over_http`, `tokens_are_long_and_unique`, `the_token_is_created_once_and_can_be_reset` |
| FR-MCP-007 | Full: off until switched on in the Agents panel; loopback only | `fr_mcp_007_non_loopback_needs_permission`, `agents.e2e.mjs` |
| FR-MCP-010 | Full | `fr_mcp_001_lifecycle_and_fr_mcp_010_identity`, `identity_matches_the_application` |
| FR-MCP-011 | Full: title, input and output schemas, `readOnlyHint`, `destructiveHint`, `idempotentHint` (and `openWorldHint: false`) on every tool | `fr_mcp_011_tool_definitions` |
| FR-MCP-012 | Full | `fr_mcp_012_errors_are_actionable_tool_results` |
| FR-MCP-013 | Full: opaque cursors, 100 per page, `limit` on every list tool | `fr_mcp_013_lists_are_paginated`, `fr_mcp_013_pages_and_cursors` |
| FR-MCP-014 | Full: Claude Code, Claude Desktop, Cursor, VS Code, Codex CLI and Gemini CLI in their own formats, from the Agents panel (preview of the exact change, backup, merge) or `open-architect connect` | `fr_mcp_014_*` in `connect.rs` and `crates/oa-cli/tests/mcp.rs` |
| FR-MCP-020 | Full: "unsaved changes" is always false because every call commits; technologies are `UML` until MDG technologies exist | `every_tool_runs_through_the_client` |
| FR-MCP-021 | Full in headless mode: a bound server reopens only its project, an unbound one opens and creates inside `--allow-dir` | `fr_mcp_021_unbound_server_creates_and_reopens_projects`, `fr_mcp_102_file_access_is_confined` |
| FR-MCP-022 | Full (a flat list in browser order with depth and parent) | `every_tool_runs_through_the_client`, `fr_mcp_013_lists_are_paginated` |
| FR-MCP-023 | Partial: everything but scenarios, which the model does not store yet | `every_tool_runs_through_the_client` |
| FR-MCP-024 | Full | `every_tool_runs_through_the_client`, `fr_mcp_068_class_diagram_end_to_end` |
| FR-MCP-025 | Full | `every_tool_runs_through_the_client`, `fr_mcp_030_resources` |
| FR-MCP-026 | Full | `every_tool_runs_through_the_client` (found by notes), `fr_mcp_013_lists_are_paginated` |
| FR-MCP-029 | Full | `fr_mcp_029_metamodel_describes_class_diagrams`, `fr_mcp_029_toolboxes_name_registered_types` |
| FR-MCP-030 | Full | `fr_mcp_030_resources` |
| FR-MCP-031 | Full: `selection_get` in live mode | `agents.e2e.mjs` |
| FR-MCP-040 | Full | `every_tool_runs_through_the_client` |
| FR-MCP-041 | Full | `every_tool_runs_through_the_client` |
| FR-MCP-042 | Full | `every_tool_runs_through_the_client` |
| FR-MCP-043 | Full | `every_tool_runs_through_the_client` |
| FR-MCP-044 | Full | `every_tool_runs_through_the_client`, `fr_mcp_068_class_diagram_end_to_end` (composition with `1..*`) |
| FR-MCP-045 | Full for the command layer's rules (legality table, ownership, generalization self, leaf and root rules); locks are P5 | `fr_mcp_012_errors_are_actionable_tool_results` |
| FR-MCP-046 | Partial: every owner but diagrams, whose tagged value storage was never observed (M1) | `every_tool_runs_through_the_client` |
| FR-MCP-048 | Full | `fr_mcp_048_batches_are_atomic` |
| FR-MCP-049 | Full: one step per call named `MCP: ...` | `fr_mcp_049_one_call_is_one_undo_step`, `fr_mcp_048_batches_are_atomic` |
| FR-MCP-060 | Full | `every_tool_runs_through_the_client` |
| FR-MCP-061 | Full: shallow and deep copies | `fr_mcp_061_shallow_and_deep_diagram_copies`, `every_tool_runs_through_the_client` |
| FR-MCP-062 | Full | `fr_mcp_062_placement_sizes_objects_to_their_content` |
| FR-MCP-063 | Full | `every_tool_runs_through_the_client`, `fr_mcp_068_class_diagram_end_to_end` (all nine connectors shown) |
| FR-MCP-064 | Partial: position, size and z-order; nesting is changed with `element_move` | `every_tool_runs_through_the_client` |
| FR-MCP-065 | Partial: the layered (Digraph) layout with its options, whole diagram or selection, undoable; the other chapter 6 algorithms are P2 | `fr_mcp_065_layout_builds_a_tidy_tree_and_undoes_in_one_step`, `fr_mcp_065_layout_of_a_selection`, `fr_mcp_065_thirty_classes_without_overlaps`, `fr_mcp_065_layouts_never_overlap` |
| FR-MCP-066 | Full: PNG (scale, 4096 pixel limit) and SVG from the export renderer; a region renders the elements it intersects | `fr_mcp_066_render_limits_and_regions`, `fr_mcp_068_class_diagram_end_to_end` |
| FR-MCP-067 | Partial: fill, border colour and width, font family, bold, italic and the diagram display options; font size (unknown unit) and per object compartment visibility are missing | `fr_mcp_067_display_options`, `every_tool_runs_through_the_client` |
| FR-MCP-068 | Full | `fr_mcp_068_class_diagram_end_to_end` |
| FR-MCP-069 | Not done: sequence diagrams belong to M5 | |
| FR-MCP-072 | Partial: notes attached to elements, texts, boundaries; legends and notes attached to connectors are missing | `every_tool_runs_through_the_client`, `fr_mcp_068_class_diagram_end_to_end` |
| FR-MCP-074 | Full for PNG and SVG, the formats the renderer has | `fr_mcp_102_file_access_is_confined`, `every_tool_runs_through_the_client` |
| FR-MCP-075 | Full: `diagram_open` in live mode | `agents.e2e.mjs` |
| FR-MCP-091 | Partial: instructions and descriptions teach the inspect, build, verify order; the evaluation run with a live model has not been done | `fr_mcp_091_instructions_teach_the_workflow` |
| FR-MCP-100 | Full: off, read only, read and write, confirmed deletions per project in the Agents panel; command line levels headless | `fr_mcp_100_read_only_refuses_every_write`, `code_mode_respects_access_levels` |
| FR-MCP-101 | Full: in the application the user confirms in a dialog; headless through elicitation, else `confirm: true` | `fr_mcp_101_*`, `agents.e2e.mjs` |
| FR-MCP-102 | Full | `fr_mcp_102_file_access_is_confined` |
| FR-MCP-103 | Full: the Agents panel lists every call with client, tool, arguments, result, duration and the items changed, with filters | `fr_mcp_103_calls_are_logged_in_order`, `src/agents/model.test.ts`, `agents.e2e.mjs` |
| FR-MCP-104 | Partial: status bar indicator, "Undo agent changes" (the agent steps above the user's last edit), selecting a call's items on the canvas; a persistent highlight of everything an agent changed is not done | `only_agent_steps_at_the_top_are_revertible`, `agents.e2e.mjs` |
| FR-MCP-106 | Full | `fr_mcp_106_model_content_is_not_instructions`, `fr_mcp_001_lifecycle_and_fr_mcp_010_identity` |
| FR-MCP-107 | Full by construction: no outbound network code; the HTTP host listens on loopback only | review |

## Delivered beyond P1

| ID | Status |
|----|--------|
| Code mode (decision 0009) | `code_search` and `code_run`: a sandboxed JavaScript API generated from the tool table, one atomic undo step per script, dry runs; tests in `crates/oa-mcp/tests/mcp/code.rs` including a 200 element model in one call |
| FR-MCP-015 (P2) | Partial: the MCPB manifest `apps/desktop/mcpb/manifest.json` and the registry `server.json`; building, signing and publishing the bundle is release work |
| FR-MCP-108 (P2) | Partial: a cancelled request stops a running script; progress notifications are not sent |
| FR-MCP-028 (P2) | `element_relationships` with hops, types and direction |
| FR-MCP-047 (P2) | Partial: `stereotype_apply` and `stereotype_remove`; profile defaults are not applied |
| FR-MCP-050 (P2) | Partial: `undo`, `redo`, `changes_list` over the session history (one client per headless server) |
| FR-MCP-051 (P2) | Partial: `model_validate` runs the integrity check |
| FR-MCP-090 (P2) | Five prompts (`fr_mcp_090_prompts`) |
| FR-MCP-092 (P2) | Full: 33 tasks (three for code mode), scorer, `cargo xtask mcp-eval` runs them end to end through Claude Code with its own credentials and skips without it; two tasks run against a live model scored 1.00 (`fr_mcp_092_suite_has_thirty_valid_tasks`, `fr_mcp_092_scorer_rates_reference_solutions`) |
| FR-DGM-626, FR-DGM-637, FR-DGM-638 | The layered layout and its options (`crates/oa-layout/src/layered.rs`) |

## Not done in M3

| ID | Why | Planned |
|----|-----|---------|
| FR-MCP-104 (persistent highlight) | The canvas has no highlight layer for "changed by an agent" yet | UI design pass |
| FR-MCP-069 | Sequence diagram notation and editing rules | M5 |
| FR-MCP-008 (P2) | Subscriptions moved to `subscriptions/listen` in the SDK; needs live change events | M4 |
| NFR-009 | Read latency not benchmarked | M6 |
