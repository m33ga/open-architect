# M3 MCP server: requirement coverage

Milestone M3 (architecture section 6) delivers the MCP server: `oa-mcp` on the official `rmcp` SDK, `open-architect mcp` over stdio, the Streamable HTTP host as a library, `open-architect connect-claude`, the layered automatic layout, and the evaluation suite skeleton. Design decisions are in [`docs/decisions/0004-mcp-server.md`](../decisions/0004-mcp-server.md); usage and the tool reference in [`docs/mcp.md`](../mcp.md).

Tests drive the real server through the `rmcp` client (D-12) and are named after the requirement they check, so `rg fr_mcp_065 crates` finds them. Test locations:

- `crates/oa-mcp/tests/mcp/`: `protocol.rs`, `tools.rs`, `scenario.rs`, `http_host.rs`, `docs.rs`, `eval.rs` (one test binary, `cargo test -p oa-mcp --test mcp`).
- `crates/oa-mcp/src/`: unit tests in `paging.rs`, `connect.rs`, `activity.rs`, `instructions.rs`, `prompts.rs`, `eval.rs`, `tools/args.rs`.
- `crates/oa-cli/tests/mcp.rs`: the `open-architect` executable as a child process.
- `crates/oa-app/tests/layout.rs` and `crates/oa-layout/src/layered.rs`: placement, layout and copies.
- Golden image: `tests/golden/mcp-class-diagram.svg` (`UPDATE_GOLDEN=1` refreshes it).

"Partial" names what is missing; "Not done" rows are listed again at the end.

## P1 requirements of chapter 12

| ID | Status | Verified by |
|----|--------|-------------|
| FR-MCP-001 | Full: the SDK's lifecycle, negotiation and framing; tools, resources and prompts listed. Not yet run against the MCP Inspector | `fr_mcp_001_lifecycle_and_fr_mcp_010_identity`, `fr_mcp_002_stdio_server_speaks_only_json_rpc` |
| FR-MCP-002 | Full: `open-architect mcp PROJECT` (also `--project PROJECT`); only protocol messages on stdout, the activity log on stderr | `fr_mcp_002_stdio_server_speaks_only_json_rpc`, `mcp_fails_clearly_for_a_missing_project` |
| FR-MCP-003 | Partial: `oa_mcp::http::serve` hosts the server at `/mcp` on loopback (default port 7421) and a client calls a tool over it; the desktop application does not host it yet | `fr_mcp_006_token_origin_and_a_tool_call_over_http` |
| FR-MCP-004 | Not done: forwarding to a running application needs the desktop host (design in decision 0004) | |
| FR-MCP-005 | Full: projects are created, filled, saved and reopened and images exported without a window | `fr_mcp_021_unbound_server_creates_and_reopens_projects`, `fr_mcp_002_stdio_server_speaks_only_json_rpc` |
| FR-MCP-006 | Partial: bearer token (401 without it), Origin validation (403 for a foreign origin), token generator; storing the token per installation is desktop work | `fr_mcp_006_token_origin_and_a_tool_call_over_http`, `tokens_are_long_and_unique` |
| FR-MCP-007 | Partial: loopback only unless explicitly allowed; the settings switch is desktop work | `fr_mcp_007_non_loopback_needs_permission` |
| FR-MCP-010 | Full | `fr_mcp_001_lifecycle_and_fr_mcp_010_identity`, `identity_matches_the_application` |
| FR-MCP-011 | Full: title, input and output schemas, `readOnlyHint`, `destructiveHint`, `idempotentHint` (and `openWorldHint: false`) on every tool | `fr_mcp_011_tool_definitions` |
| FR-MCP-012 | Full | `fr_mcp_012_errors_are_actionable_tool_results` |
| FR-MCP-013 | Full: opaque cursors, 100 per page, `limit` on every list tool | `fr_mcp_013_lists_are_paginated`, `fr_mcp_013_pages_and_cursors` |
| FR-MCP-014 | Partial: `open-architect connect-claude` prints both configurations and merges into Claude Desktop's file or `.mcp.json` after a backup; the one click action with confirmation is desktop work | `fr_mcp_014_connect_claude_prints_and_installs`, `fr_mcp_014_merge_keeps_other_entries`, `fr_mcp_014_install_backs_up_and_merges` |
| FR-MCP-020 | Full: "unsaved changes" is always false because every call commits; technologies are `UML` until MDG technologies exist | `every_tool_runs_through_the_client` |
| FR-MCP-021 | Full in headless mode: a bound server reopens only its project, an unbound one opens and creates inside `--allow-dir` | `fr_mcp_021_unbound_server_creates_and_reopens_projects`, `fr_mcp_102_file_access_is_confined` |
| FR-MCP-022 | Full (a flat list in browser order with depth and parent) | `every_tool_runs_through_the_client`, `fr_mcp_013_lists_are_paginated` |
| FR-MCP-023 | Partial: everything but scenarios, which the model does not store yet | `every_tool_runs_through_the_client` |
| FR-MCP-024 | Full | `every_tool_runs_through_the_client`, `fr_mcp_068_class_diagram_end_to_end` |
| FR-MCP-025 | Full | `every_tool_runs_through_the_client`, `fr_mcp_030_resources` |
| FR-MCP-026 | Full | `every_tool_runs_through_the_client` (found by notes), `fr_mcp_013_lists_are_paginated` |
| FR-MCP-029 | Full | `fr_mcp_029_metamodel_describes_class_diagrams`, `fr_mcp_029_toolboxes_name_registered_types` |
| FR-MCP-030 | Full | `fr_mcp_030_resources` |
| FR-MCP-031 | Not done: `selection_get` needs the desktop application | |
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
| FR-MCP-075 | Not done: `diagram_open` needs the desktop application | |
| FR-MCP-091 | Partial: instructions and descriptions teach the inspect, build, verify order; the evaluation run with a live model has not been done | `fr_mcp_091_instructions_teach_the_workflow` |
| FR-MCP-100 | Partial: read only, read and write, and confirmed deletions (default) on the command line; the per project setting and "off" belong to the desktop settings | `fr_mcp_100_read_only_refuses_every_write` |
| FR-MCP-101 | Full in headless mode: elicitation, else `confirm: true` | `fr_mcp_101_deletion_needs_confirmation_without_elicitation`, `fr_mcp_101_deletion_is_confirmed_through_elicitation` |
| FR-MCP-102 | Full | `fr_mcp_102_file_access_is_confined` |
| FR-MCP-103 | Partial: every call is logged with time, client, tool, arguments, status and duration (stderr and `ActivityLog`); the panel is desktop work | `fr_mcp_103_calls_are_logged_in_order`, `fr_mcp_002_stdio_server_speaks_only_json_rpc` |
| FR-MCP-104 | Not done: status indicator, highlighting and "revert all changes of this session" are desktop work (`changes_list` and `undo` exist) | |
| FR-MCP-106 | Full | `fr_mcp_106_model_content_is_not_instructions`, `fr_mcp_001_lifecycle_and_fr_mcp_010_identity` |
| FR-MCP-107 | Full by construction: no outbound network code; the HTTP host listens on loopback only | review |

## Delivered beyond P1

| ID | Status |
|----|--------|
| FR-MCP-028 (P2) | `element_relationships` with hops, types and direction |
| FR-MCP-047 (P2) | Partial: `stereotype_apply` and `stereotype_remove`; profile defaults are not applied |
| FR-MCP-050 (P2) | Partial: `undo`, `redo`, `changes_list` over the session history (one client per headless server) |
| FR-MCP-051 (P2) | Partial: `model_validate` runs the integrity check |
| FR-MCP-090 (P2) | Five prompts (`fr_mcp_090_prompts`) |
| FR-MCP-092 (P2) | Skeleton: 30 tasks, scorer, `mcp_eval` example (`fr_mcp_092_suite_has_thirty_valid_tasks`, `fr_mcp_092_scorer_rates_reference_solutions`) |
| FR-DGM-626, FR-DGM-637, FR-DGM-638 | The layered layout and its options (`crates/oa-layout/src/layered.rs`) |

## Not done in M3

| ID | Why | Planned |
|----|-----|---------|
| FR-MCP-003 (hosting), FR-MCP-004, FR-MCP-006 (token storage), FR-MCP-007 (setting), FR-MCP-014 (one click), FR-MCP-031, FR-MCP-075, FR-MCP-100 (setting), FR-MCP-103 (panel), FR-MCP-104 | Need the desktop application to host the server (live mode) | M4 |
| FR-MCP-069 | Sequence diagram notation and editing rules | M5 |
| FR-MCP-008 (P2) | Subscriptions moved to `subscriptions/listen` in the SDK; needs live change events | M4 |
| NFR-064 | The MCP conformance suite has not been run | M6 |
| NFR-009 | Read latency not benchmarked | M6 |
