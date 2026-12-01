# MCP standards research (2026-11-30)

Research note for the Open Architect MCP server (Rust, `rmcp`, pinned 3.11.0).
Date of research: 2026-11-30. Every claim links to a primary source. Where a fact could
not be confirmed, the note says so.

## 1. Specification revisions

**Current revision: `2026-07-28`** (released 2026-07-28). **Previous: `2025-11-25`.**
Versions are date strings that change only on backwards-incompatible changes; a revision is
Draft, Current, or Final. The draft changelog after 2026-07-28 so far only bumps the CIMD
draft reference and restores `_meta` on a few elicitation/sampling/roots param types.

### 1.1 Headline change: stateless core (2026-07-28)

- `initialize` / `notifications/initialized` handshake removed. Every request carries
  `_meta`: `io.modelcontextprotocol/protocolVersion`, `io.modelcontextprotocol/clientCapabilities`
  (both required), `io.modelcontextprotocol/clientInfo` (SHOULD). Servers SHOULD put
  `io.modelcontextprotocol/serverInfo` in each result's `_meta` (SEP-2575).
- New mandatory RPC `server/discover`: servers MUST implement it. Result: `supportedVersions`,
  `capabilities`, `_meta.serverInfo`, optional `instructions` (server instructions now live
  here), plus `ttlMs` and `cacheScope`.
- Version mismatch: server MUST answer `UnsupportedProtocolVersionError`, code `-32022`,
  `data: { supported: [...], requested }`. On HTTP this is `400 Bad Request`.
- Protocol-level sessions and `Mcp-Session-Id` removed (SEP-2567). `tools/list` etc. MUST NOT
  vary per connection (MAY vary by authorization). Cross-call state uses explicit,
  server-minted handles passed as ordinary tool arguments (non-normative "Stateful Tools"
  guidance: opaque IDs, stated lifetime, a tool error on expired handles).
- Multi Round-Trip Requests (MRTR, SEP-2322) replace server-to-client requests. Instead of
  sending `elicitation/create`, `sampling/createMessage`, `roots/list`, the server returns
  `InputRequiredResult` (`resultType: "input_required"`, `inputRequests` map, optional
  opaque `requestState`); the client retries the original request with a new JSON-RPC id plus
  `inputResponses` and `requestState`. Servers MUST NOT send JSON-RPC requests on stdout or
  on SSE streams.
- Every result carries a required `resultType` (`"complete"` or `"input_required"`; the Tasks
  extension adds `"task"`). Clients treat a missing field from old servers as `"complete"`.
- `subscriptions/listen` replaces the HTTP GET stream and `resources/subscribe` /
  `resources/unsubscribe`. Client opts into `toolsListChanged`, `promptsListChanged`,
  `resourcesListChanged`, `resourceSubscriptions`; notifications are tagged with
  `io.modelcontextprotocol/subscriptionId`. Progress and log notifications stay on the
  originating request's own response stream.
- Removed: `ping`, `logging/setLevel`, `notifications/roots/list_changed`, SSE resumability
  (`Last-Event-ID`), `notifications/elicitation/complete` and `elicitationId`.
- Log level is now per request via `_meta` `io.modelcontextprotocol/logLevel`; servers MUST
  NOT emit `notifications/message` for requests without it.
- Cacheable results: `server/discover`, `tools/list`, `prompts/list`, `resources/list`,
  `resources/read`, `resources/templates/list` MUST carry `ttlMs` (ms freshness hint, 0 = stale)
  and `cacheScope` (`"public"` / `"private"`) (SEP-2549).
- Servers SHOULD return `tools/list` in deterministic order (client caching, prompt cache).
- Error code policy: `-32000..-32019` implementation-defined, `-32020..-32099` reserved for
  the spec: `HeaderMismatch -32020`, `MissingRequiredClientCapability -32021`,
  `UnsupportedProtocolVersion -32022`. Resource not found moved from `-32002` to `-32602`
  (SEP-2164).
- `inputSchema`/`outputSchema` may use any JSON Schema 2020-12 keyword (default dialect
  2020-12 when `$schema` absent); `inputSchema` root must stay `type: "object"`;
  `structuredContent` may be any JSON value (SEP-2106).
- OpenTelemetry `traceparent` / `tracestate` / `baggage` keys in `_meta` (SEP-414).
- `extensions` map in client and server capabilities; official extensions include Tasks
  (`io.modelcontextprotocol/tasks`) and MCP Apps (`io.modelcontextprotocol/ui`).
- Deprecated (still functional, at least 12 months): Roots, Sampling, Logging (SEP-2577;
  migrate to tool params/config, direct LLM APIs, stderr or OpenTelemetry), HTTP+SSE
  transport, `includeContext` `thisServer`/`allServers`, Dynamic Client Registration (in
  favour of Client ID Metadata Documents).

### 1.2 What 2025-11-25 had added (still relevant to dual-era servers)

Icons on tools/resources/templates/prompts (SEP-973); tool name guidance (SEP-986); URL-mode
elicitation (SEP-1036); titled/multi-select enums (SEP-1330) and defaults (SEP-1034) in
elicitation; sampling with tools (SEP-1577); CIMD (SEP-991); experimental tasks (SEP-1686);
input validation errors as tool execution errors, not protocol errors (SEP-1303); JSON Schema
2020-12 default (SEP-1613); optional `Implementation.description`; 403 on invalid Origin.

### 1.3 Transports

**stdio**: newline-delimited JSON-RPC, no embedded newlines; server MUST NOT write non-MCP
data to stdout; MAY log anything to stderr. Cancellation: client MUST send
`notifications/cancelled`. Server SHOULD exit when stdin closes. Dual-era clients probe with
`server/discover` first and fall back to `initialize` on any non-modern error or timeout.

**Streamable HTTP**: one MCP endpoint, POST only. Each request answered with
`application/json` or a per-request `text/event-stream`. Notification POST -> `202`.
Required request headers: `MCP-Protocol-Version` (must equal `_meta` version), `Mcp-Method`
(all requests), `Mcp-Name` (`tools/call`, `resources/read`, `prompts/get`; base64 sentinel
`=?base64?...?=` for unsafe values). Mismatch or missing -> `400` + `-32020`. Unknown method
-> `404` + `-32601`. Optional `x-mcp-header` on primitive tool params mirrors them as
`Mcp-Param-{Name}` (never for secrets). Closing the SSE response stream IS cancellation.
Servers SHOULD send `X-Accel-Buffering: no` on SSE. A modern-only server SHOULD answer GET or
DELETE with `405`, ignore `Mcp-Session-Id` and `Last-Event-ID`. Security: MUST validate
`Origin` (invalid -> 403); SHOULD bind to 127.0.0.1 locally; SHOULD authenticate.

**Backward compatibility**: a dual-era server serves `_meta` requests statelessly and treats
`initialize` as selecting legacy semantics for that stdio process or HTTP session. A
modern-only server SHOULD list its supported versions in the error it returns to `initialize`.

### 1.4 Authorization

Authorization is OPTIONAL. HTTP implementations SHOULD follow the spec; stdio SHOULD NOT and
should take credentials from the environment. When implemented, the MCP server is an OAuth
2.1 resource server: MUST implement Protected Resource Metadata (RFC 9728), MUST validate token
audience (RFC 8707), MUST NOT accept or pass through other tokens, 401 for invalid/expired
tokens with `WWW-Authenticate: Bearer resource_metadata=..., scope=...`, 403
`insufficient_scope` for step-up. Tokens MUST travel in the `Authorization` header, never in
the query string. The spec defines no static-API-key profile: a loopback server with a
static bearer token is outside the OAuth profile (it is not "implementing authorization" per
the spec), which is permitted because authorization is optional, but it then does not
advertise PRM and OAuth-capable clients will not discover it. I could not find normative
text that addresses static bearer tokens directly; the Origin, localhost-binding and
"SHOULD authenticate" rules still apply.

### 1.5 Tools

- Tool fields: `name`, `title`, `description`, `icons`, `inputSchema` (required, root
  `type: "object"`; no params -> `{"type":"object","additionalProperties":false}` recommended),
  `outputSchema`, `annotations`, `_meta`. Display precedence: `title`, `annotations.title`,
  `name`.
- Naming (SEP-986, SHOULD-level): 1 to 128 chars, case-sensitive, only `A-Z a-z 0-9 _ - .`,
  no spaces or commas, unique per server. The conformance suite checks
  `^[A-Za-z0-9_.-]+$` and length 128.
- `ToolAnnotations` (all hints, untrusted unless the server is trusted): `title`,
  `readOnlyHint` (default false), `destructiveHint` (default true, meaningful when not
  read-only), `idempotentHint` (default false), `openWorldHint` (default true).
- Output: `content` blocks (text, image, audio, `resource_link`, embedded `resource`, each with
  optional `audience`/`priority`/`lastModified` annotations). If `outputSchema` is given the
  server MUST return conforming `structuredContent`; a tool returning structured content
  SHOULD also return the serialized JSON as a text block.
- Errors: unknown tool / malformed request -> JSON-RPC error (`-32602`); API, validation and
  business errors -> result with `isError: true` and actionable text.
- Servers MUST validate inputs, enforce access control, rate limit, sanitize outputs.

### 1.6 Other primitives and utilities

- **Elicitation**: form mode (flat object schema of string/number/boolean/enum, multi-select
  enum arrays only) and URL mode. Delivered only via MRTR in 2026-07-28. Client declares
  `elicitation: {form:{}, url:{}}` (empty object = form only); server MUST NOT use modes the
  client did not declare; MUST NOT ask for secrets in form mode; must handle decline/cancel.
- **Resources**: `Resource` (`uri`, `name`, `title`, `description`, `mimeType`, `size`,
  `annotations`, `icons`), `ResourceTemplate` (RFC 6570 `uriTemplate`); update notifications
  only through `subscriptions/listen`.
- **Prompts**: unchanged shape (`name`, `title`, `description`, `arguments`, `icons`).
- **Pagination**: opaque `cursor` / `nextCursor`; invalid cursor -> `-32602`.
- **Progress**: `notifications/progress` with `progressToken` (from request `_meta`),
  increasing `progress`, optional `total`, `message`.
- **Cancellation**: stdio `notifications/cancelled {requestId, reason}`; HTTP stream close.
- **Tasks**: now the `io.modelcontextprotocol/tasks` extension (SEP-2663). Server returns
  `CreateTaskResult` (`resultType: "task"`, `taskId`, status, `ttlMs`, `pollIntervalMs`) only
  if the client declared the extension; client polls `tasks/get`, answers `input_required`
  via `tasks/update`, cancels with `tasks/cancel`; statuses `working`, `input_required`,
  `completed`, `failed`, `cancelled`. `tasks/result` and `tasks/list` are gone. Optional for
  every SDK tier.
- **Icons**: `Icon {src, mimeType?, sizes?, theme?: "light"|"dark"}`; clients that render icons
  MUST support PNG and JPEG. `Implementation` has `name`, `title`, `version`, `description`,
  `websiteUrl`, `icons`.

### 1.7 Compliance summary for a server

MUST: `server/discover`; `resultType` on results; reject unsupported versions with `-32022`;
`ttlMs`+`cacheScope` on cacheable results; no server-initiated requests; HTTP header
validation and `Origin` check; conforming `structuredContent` when `outputSchema` is set;
input validation. SHOULD: deterministic tool order, `serverInfo` in result `_meta`, tool name
charset, text mirror of structured output, localhost binding, authentication. OPTIONAL:
OAuth, resources, prompts, completions, MRTR/elicitation, Tasks, icons, `x-mcp-header`.

### Sources

- https://modelcontextprotocol.io/specification/versioning
- https://modelcontextprotocol.io/specification/2026-07-28/changelog.md
- https://modelcontextprotocol.io/specification/draft/changelog
- https://modelcontextprotocol.io/specification/2025-11-25/changelog.md
- https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning.md
- https://modelcontextprotocol.io/specification/2026-07-28/server/discover.md
- https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http.md
- https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio.md
- https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization.md
- https://modelcontextprotocol.io/specification/2026-07-28/server/tools.md
- https://modelcontextprotocol.io/specification/2026-07-28/client/elicitation.md
- https://modelcontextprotocol.io/specification/2026-07-28/schema.md
- https://modelcontextprotocol.io/extensions/tasks/overview.md
- https://blog.modelcontextprotocol.io/posts/2026-07-28/

## 2. Official conformance test suite

- Repo: https://github.com/modelcontextprotocol/conformance, npm
  `@modelcontextprotocol/conformance`. As of 2026-11-30 dist-tags are `latest: 0.1.16` and
  `alpha: 0.2.0-alpha.12`; only the 0.2.0 alpha line knows the 2026-07-28 wire (the frozen
  2026-07-28 requirement set is anchored on `0.2.0-alpha.10`). Pin the alpha.
- Server mode is **HTTP only**: `server` has a required `--url` option; there is no stdio
  launcher for servers (stdio appears only in client-side helpers). Test a stdio-only server
  by also exposing Streamable HTTP, or not at all.

Commands:

```bash
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 list --server
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 list --requirements 2026-07-28
# what conforming to 2026-07-28 requires (replaces --suite/--spec-version/--scenario)
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 server --url http://127.0.0.1:3000/mcp --requirements 2026-07-28
# legacy wire, run separately (a scenario must be run once per wire)
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 server --url http://127.0.0.1:3000/mcp --requirements 2025-11-25
# one scenario, at a given wire
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 server --url http://127.0.0.1:3000/mcp --scenario tools-call-simple-text --spec-version 2026-07-28
# CI with a known-failures baseline
npx @modelcontextprotocol/conformance@0.2.0-alpha.12 server --url http://127.0.0.1:3000/mcp --expected-failures ./conformance-baseline.yml
```

Other options: `--suite active|all|draft|pending`, `--force`, `-o/--output-dir`,
`--timeout <ms>` (default 30000), `--verbose`. A GitHub Action exists
(`modelcontextprotocol/conformance@<tag>` with `mode: server`, `url:`).

Scenarios (2026-07-28 required server set): `server-stateless`, `completion-complete`,
`tools-list`, `tools-call-simple-text|image|audio|embedded-resource|mixed-content|error|with-progress`,
`server-sse-multiple-streams`, `resources-list`, `resources-read-text|binary`,
`resources-templates-read`, `sep-2164-resource-not-found`, `prompts-list`,
`prompts-get-simple|with-args|embedded-resource|with-image`, `dns-rebinding-protection`,
`caching`, and 15 `input-required-result-*` MRTR scenarios. The 2025-11-25 set instead has
`server-initialize`, `logging-set-level`, `ping`, `tools-call-with-logging|sampling|elicitation`,
`elicitation-sep1034-defaults`, `elicitation-sep1330-enums`, `resources-subscribe|unsubscribe`.
Tasks (`tasks-*`), HTTP header validation and skills scenarios also exist; extensions are run
but `not_scored`.

**Fixture names**: the scenarios call fixed names that the reference "everything server"
implements. A server must expose these to pass the corresponding scenarios:
tools `test_simple_text`, `test_image_content`, `test_audio_content`,
`test_embedded_resource`, `test_multiple_content_types`, `test_tool_with_logging`,
`test_tool_with_progress`, `test_error_handling`, `test_sampling`, `test_elicitation`,
`test_elicitation_sep1034_defaults`, `test_elicitation_sep1330_enums`, `test_dynamic_tool`,
and `test_input_required_result_*` (elicitation, sampling, list_roots, request_state,
multiple_inputs, multi_round, capabilities, tampered_state, prompt); resources
`test://static-text`, `test://static-binary`, template `test://template/{id}/data`,
`test://watched-resource`; prompts `test_simple_prompt`, `test_prompt_with_arguments(arg1,
arg2)`, `test_prompt_with_embedded_resource(resourceUri)`, `test_prompt_with_image`. SDKs
satisfy this with a dedicated conformance server binary (rust-sdk has a `conformance`
directory), not with their production server.

Output: `results/server-<scenario>-<timestamp>/checks.json` (array of checks with pass/fail);
every scenario also emits `wire-schema-valid` (your messages vs the JSON schema). Exit codes
with a baseline: unexpected failure 1, stale baseline entry 1, otherwise 0. Baselines can name
single checks as `<scenario>:<check-id>`.

### Sources

- https://github.com/modelcontextprotocol/conformance (README, `requirements/2026-07-28.yaml`,
  `requirements/2025-11-25.yaml`, `src/index.ts`, `src/scenarios/server/`,
  `examples/servers/typescript/README.md`, commit of 2026-11-10)
- https://www.npmjs.com/package/@modelcontextprotocol/conformance (dist-tags via `npm view`)
- https://modelcontextprotocol.io/community/sdk-tiers.md

## 3. MCP Inspector CLI

Package `@modelcontextprotocol/inspector`, **latest 2.17.0** (npm, modified 2026-11-27; `v1-latest`
is 1.0.7). Node `^22.23.4 || ^24.22.1 || >=26.12.1`. v2 changed exit codes, argument order and
the `--` separator versus v1. Modes: default web UI, `--cli`, `--tui`.

```bash
# stdio: list / call / resources / prompts
npx @modelcontextprotocol/inspector --cli ./open-architect --mcp-stdio --method tools/list
npx @modelcontextprotocol/inspector --cli ./open-architect --method tools/call --tool-name get_element --tool-arg id=E1
npx @modelcontextprotocol/inspector --cli ./open-architect --method tools/call --tool-name search --tool-args-json '{"query":"Order"}'
npx @modelcontextprotocol/inspector --cli ./open-architect --method resources/list
npx @modelcontextprotocol/inspector --cli ./open-architect --method resources/read --uri oa://model/root
npx @modelcontextprotocol/inspector --cli ./open-architect --method prompts/list
# env for a stdio server
npx @modelcontextprotocol/inspector --cli -e OA_TOKEN=xyz --method tools/list -- ./open-architect
# Streamable HTTP with bearer header (path ending in /mcp is detected; else add --transport http)
npx @modelcontextprotocol/inspector --cli http://127.0.0.1:7777/mcp --method tools/list --header "Authorization: Bearer $OA_TOKEN"
npx @modelcontextprotocol/inspector --cli --server-url http://127.0.0.1:7777 --transport http --method tools/list --header "Authorization: Bearer $OA_TOKEN"
# machine-readable, protocol era
npx @modelcontextprotocol/inspector --cli <target> --method tools/list --format json --protocol-era modern
```

(`./open-architect` and its flags are illustrative.) Other useful flags: `--strict` on
`tools/list` reports tool-schema portability problems (exit 6); `--method initialize` is a
connect-only probe returning serverInfo, protocolVersion, capabilities, instructions;
`--config <file> --server <name>`; `--protocol-era legacy|auto|modern`. A server flag that the
Inspector also defines must go before `--` when the line starts with the target. Exit codes:
0 ok, 1 usage/unexpected, 3 auth, 4 unreachable, 5 tool error (`isError` or unknown tool),
6 `--strict` error, 11 HTTP 429.

### Sources

- https://github.com/modelcontextprotocol/inspector (README, `clients/cli/README.md`,
  `docs/cli-smoke-testing.md`, `docs/mcp-server-configuration.md`, commit of 2026-11-27)
- https://www.npmjs.com/package/@modelcontextprotocol/inspector (`npm view`)

## 4. rmcp (official Rust SDK)

- **Latest: `rmcp` 3.12.0, released 2026-11-26** (3.11.0 was 2026-11-17; 3.0.0 shipped
  2026-07-28 with the spec). MSRV in 3.11.0 `Cargo.toml`: 1.88.
- Protocol support: README states it implements the stable `2026-07-28` spec and stays
  compatible with `2025-11-25` and earlier. `ProtocolVersion` knows 2024-11-05, 2025-03-26,
  2025-06-18, 2025-11-25, 2026-07-28 (`LATEST = 2026-07-28`). It is dual-era: `initialize`
  selects legacy semantics; Streamable HTTP serves 2026-07-28 statelessly and keeps legacy
  sessions behind `StreamableHttpServerConfig::with_legacy_session_mode(bool)`. HTTP+SSE
  (2024-11-05) is a stated non-goal. It implements the Tasks extension (`TaskManager`).
- Tier: the official tiers page delegates per-SDK status to the SDKs page, which I did not
  fetch; the 2026-07-28 announcement called Rust "beta" for the new spec at release time, and a
  third-party post reports a Tier 1 promotion in August 2026. Unconfirmed from a primary source.
- 3.12.0 changes: chrono made optional (default feature); fixes for numeric cache TTL typing,
  keeping unknown capability fields, `400` for malformed Streamable HTTP bodies, omitting cache
  hints for legacy peers, macros keeping doc-comment descriptions when other attributes
  follow, client pagination caps, SSE resume cache, same-origin issuer handling.
- Verdict: upgrading 3.11.0 -> 3.12.0 is worthwhile and low-risk (semver-minor, all fixes; the
  legacy-peer cache-hint fix and the 400-on-malformed-body fix are wire-conformance fixes, and
  the macro doc-comment fix affects generated tool descriptions).
- Security-relevant defaults in 3.11.0: `StreamableHttpServerConfig.allowed_hosts` defaults to
  `localhost`, `127.0.0.1`, `::1` (Host check against DNS rebinding), with
  `with_allowed_origins`, `with_json_response`, `with_max_request_body_bytes`.

### Sources

- https://crates.io/crates/rmcp (API: max_version 3.12.0)
- https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.12.0
- https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.11.0
- https://github.com/modelcontextprotocol/rust-sdk (README)
- local source `rmcp-3.11.0/src/model.rs`, `src/transport/streamable_http_server/tower.rs`,
  `CHANGELOG.md`
- https://blog.modelcontextprotocol.io/posts/2026-07-28/

## 5. Anthropic tool-design guidance

**"Writing effective tools for AI agents - with agents" (2025-09-11)**
- Few, high-impact tools; consolidate multi-step workflows (`schedule_event` instead of
  `list_users`+`list_events`+`create_event`; `search_logs` instead of `read_logs`;
  `get_customer_context`). Avoid overlapping tools.
- Namespace by service and resource (`asana_search`, `asana_projects_search`); test prefix vs
  suffix in evals.
- Return high-signal fields; resolve UUIDs to names or small indices; offer a
  `response_format` enum (`concise` vs `detailed`, 72 vs 206 tokens in the Slack example) and
  keep IDs needed for follow-ups.
- Token efficiency: pagination, range selection, filtering, truncation with sensible defaults;
  Claude Code caps tool output at 25,000 tokens by default; when truncating, tell the agent how
  to narrow the query.
- Errors: say what to fix and show a correct example, no opaque codes or tracebacks.
- Descriptions written like onboarding a new hire; unambiguous params (`user_id`); strict
  input/output models.
- Evaluation-driven: prototype locally, generate realistic multi-call tasks with verifiable
  outcomes, run simple agent loops, track accuracy, tool calls, tokens, errors, runtime, read
  transcripts, let Claude refactor tools, keep a held-out set.

**"Code execution with MCP" (2025-11-04)**
- Problems: tool definitions flood context; intermediate results pass through the model
  (example 150,000 -> 2,000 tokens, 98.7% less).
- Present servers as a filesystem of code (`servers/<server>/<tool>.ts`) the agent browses;
  progressive disclosure via a `search_tools` tool with a detail level (name, +description,
  full schema).
- Filter and aggregate in code; loops/conditionals in code; PII tokenization in the harness;
  persist state and reusable `skills/` (with `SKILL.md`).
- Caveat: agent-written code needs sandboxing, resource limits and monitoring.

**Advanced tool use (anthropic.com/engineering/advanced-tool-use, 2025-11-24)**: Tool Search Tool (`defer_loading`),
Programmatic Tool Calling (`allowed_callers`, code calls tools), Tool Use Examples
(`input_examples`). Advice to MCP authors: clear names and descriptions (search matches on
them), document return fields and types (code parses them), idempotent tools suit programmatic
orchestration.

**Claude Code specifics**: default `MAX_MCP_OUTPUT_TOKENS` 25,000 (warning at 10,000);
text results over 50,000 chars are saved to a file unless the tool sets
`_meta["anthropic/maxResultSizeChars"]` (ceiling 500,000); `isError` text over ~11,000 chars is
trimmed to first/last 5,000; HTTP responses over 16 MiB fail; tool search is on by default.

### Sources

- https://www.anthropic.com/engineering/writing-tools-for-agents
- https://www.anthropic.com/engineering/code-execution-with-mcp
- https://www.anthropic.com/engineering/advanced-tool-use
- https://code.claude.com/docs/en/mcp

## 6. Cloudflare Code Mode and the code-mode pattern

**"Code Mode: the better way to use MCP" (2025-09-26, Kenton Varda, Sunil Pai)**
- Convert MCP tool schemas into a TypeScript API (interfaces plus doc comments from the
  schemas); the model gets one "run code" tool and writes code against the API. Rationale:
  models have seen far more TypeScript than tool-call transcripts, and chained calls avoid
  copying outputs through the model.
- Sandbox: fresh V8 isolate per snippet via the Worker Loader API (milliseconds, a few MB).
- No network: `fetch()`/`connect()` throw; `globalOutbound: null`. MCP servers are reached via
  **bindings** (live objects in `env`), pre-authorized by the supervisor, so keys never enter
  generated code.
- SDK: `codemode()` from `agents/codemode/ai` wraps tools and system prompt.

**"Code Mode: give agents an entire API in 1,000 tokens" (2026-02-20, Matt Carey)**
- Server-side code mode: the Cloudflare API MCP server exposes only `search()` and
  `execute()`. `search` runs model-written JS against the OpenAPI spec (`spec` object, `$ref`s
  pre-resolved) and returns only matching operations; `execute` runs JS against a
  `cloudflare.request()` client in a Dynamic Worker isolate (pagination and chaining in one
  call). About 1,000 tokens vs about 1.17M for a tool per endpoint (the page also cites "over 2
  million"; figures inconsistent on the page).
- Security: no filesystem, no env vars, outbound fetch disabled by default; OAuth 2.1 with
  downscoped tokens. Code Mode SDK open-sourced in the Agents SDK (`packages/codemode`).
- Follow-up: MCP server portals can enable code mode by appending
  `?codemode=search_and_execute` (changelog 2026-03-26).

The 2025-2026 pattern for large APIs is therefore: one discovery tool (search the API surface,
progressive detail) plus one execution tool (sandboxed code calling a typed client), with
capability-scoped bindings instead of ambient network or credentials.

### Sources

- https://blog.cloudflare.com/code-mode/
- https://blog.cloudflare.com/code-mode-mcp/
- https://developers.cloudflare.com/changelog/post/2026-03-26-mcp-portal-code-mode/
- https://developers.cloudflare.com/agents/model-context-protocol/codemode/

## 7. Client registration of a local server

**Claude Desktop** - `claude_desktop_config.json`: macOS
`~/Library/Application Support/Claude/claude_desktop_config.json`, Windows
`%APPDATA%\Claude\claude_desktop_config.json`, Linux `~/.config/Claude/claude_desktop_config.json`.
Logs in `~/Library/Logs/Claude`, `%APPDATA%\Claude\logs` (`mcp-server-<name>.log` = stderr).

```json
{ "mcpServers": { "open-architect": { "command": "C:\\Program Files\\Open Architect\\oa.exe",
  "args": ["--mcp-stdio"], "env": { "OA_LOG": "info" } } } }
```

The documented file shape is stdio only; I could not confirm `url`/HTTP entries in this file
(remote servers go through the Connectors UI per the linked remote guide, not verified here).

**MCPB bundles** (`.mcpb`, formerly DXT): a zip with `manifest.json`. CLI
`npm i -g @anthropic-ai/mcpb` (2.1.2): `mcpb init`, `validate`, `pack`, `sign`, `verify`,
`info`, `unsign`. MANIFEST.md says current version `0.3` (updated 2025-12-02) while schemas for
`0.4` exist (needed for `server.type: "uv"`). Required: `manifest_version`, `name`, `version`,
`description`, `author.name`, `server`. `server.type` is `node`, `python`, `binary` or `uv`;
`mcp_config` with `command`, `args`, `env`, `platform_overrides` (`win32`, `darwin`);
substitutions `${__dirname}`, `${user_config.KEY}`; optional `user_config`, `tools`,
`tools_generated`, `compatibility` (`claude_desktop`, `platforms`), `icons`.

```json
{ "manifest_version": "0.3", "name": "open-architect", "version": "1.0.0",
  "description": "UML modeling tools", "author": { "name": "Open Architect" },
  "server": { "type": "binary", "entry_point": "server/oa-mcp",
    "mcp_config": { "command": "${__dirname}/server/oa-mcp", "args": ["--mcp-stdio"],
      "platform_overrides": { "win32": { "command": "${__dirname}/server/oa-mcp.exe" } } } },
  "compatibility": { "platforms": ["darwin", "win32", "linux"] } }
```

**Claude Code**

```bash
claude mcp add --transport stdio --env OA_LOG=info open-architect -- oa --mcp-stdio
claude mcp add --transport http open-architect http://127.0.0.1:7777/mcp --header "Authorization: Bearer $OA_TOKEN"
claude mcp add --scope project ...      # local (default) | project | user
claude mcp add-json open-architect '{"type":"http","url":"http://127.0.0.1:7777/mcp","headers":{"Authorization":"Bearer ${OA_TOKEN}"}}'
claude mcp list | get <name> | remove <name>; claude mcp add-from-claude-desktop
```

Scopes: `local` and `user` in `~/.claude.json`, `project` in `.mcp.json` at the repo root.
`.mcp.json`: `{"mcpServers": {"oa": {"type":"http","url":"...","headers":{...}}}}` or stdio
`command`/`args`/`env` (type optional); `${VAR}` and `${VAR:-default}` expand; optional
per-server `timeout` ms. Claude Code declares `elicitation: {form:{}, url:{}}` on 2026-07-28
connections.

**Cursor** - `~/.cursor/mcp.json` (global) and `.cursor/mcp.json` (project):
`{"mcpServers": {"oa": {"type":"stdio","command":"oa","args":["--mcp-stdio"],"env":{}}}}` or
`{"mcpServers": {"oa": {"url":"http://127.0.0.1:7777/mcp","headers":{"Authorization":"Bearer ${env:OA_TOKEN}"}}}}`.
Interpolation: `${env:NAME}`, `${userHome}`, `${workspaceFolder}`; `envFile` stdio only.

**VS Code** - two formats now. Native Copilot format: `~/.copilot/mcp-config.json`
(`$COPILOT_HOME`) and workspace `.mcp.json`, key `mcpServers`, entries
`{"type":"stdio","command":...,"args":[...],"tools":["*"]}` or `{"type":"http","url":...}`,
`${NAME}` references. Editor-managed format (Local harness, deprecated, removed February 2027):
`.vscode/mcp.json` and user-profile `mcp.json`, top-level **`servers`** (not `mcpServers`) plus
`inputs`:

```json
{ "inputs": [{ "type": "promptString", "id": "oa-token", "description": "OA token", "password": true }],
  "servers": { "oa": { "type": "http", "url": "http://127.0.0.1:7777/mcp",
    "headers": { "Authorization": "Bearer ${input:oa-token}" } } } }
```

CLI: `code --add-mcp '{"name":"oa","command":"oa","args":["--mcp-stdio"]}'`.

**OpenAI Codex CLI** - `~/.codex/config.toml` (or `.codex/config.toml` in trusted projects):

```toml
[mcp_servers.open_architect]
command = "oa"
args = ["--mcp-stdio"]
startup_timeout_sec = 10   # default 10; tool_timeout_sec default 60

[mcp_servers.open_architect_http]
url = "http://127.0.0.1:7777/mcp"
bearer_token_env_var = "OA_TOKEN"
```

Also `env`, `env_vars`, `cwd`, `http_headers`, `env_http_headers`, `enabled`,
`enabled_tools`, `disabled_tools`. CLI: `codex mcp add <name> --env K=V -- <cmd>`,
`codex mcp add <name> --url <url>`, `codex mcp list`, `codex mcp login <name>`.

**Gemini CLI** - `~/.gemini/settings.json` (user), `.gemini/settings.json` (project):
`{"mcpServers": {"oa": {"httpUrl": "http://127.0.0.1:7777/mcp", "headers": {"Authorization": "Bearer $OA_TOKEN"}, "timeout": 600000}}}`
(stdio: `command`, `args`, `env`, `cwd`; `url` means SSE). `gemini mcp add --transport http
--header "Authorization: Bearer x" oa http://127.0.0.1:7777/mcp` (`-s user|project`, default
project). Tool FQN `mcp_{server}_{tool}`, truncated at 63 chars; avoid `_` in server names.

**MCP Registry `server.json`** - schema
`https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json` (latest dated; a
draft adds templated URLs). Required `name` (reverse-DNS, e.g. `io.github.user/server`),
`description`, `version`; optional `title`, `websiteUrl`, `repository`, `icons`, `packages[]`
(`registryType` npm/pypi/nuget/oci/mcpb/cargo, `identifier`, `version`, `transport`
{`type`: stdio | streamable-http | sse}, `runtimeHint`, `runtimeArguments`,
`packageArguments`, `environmentVariables`, `fileSha256` for mcpb), `remotes[]` (`type`, `url`,
`headers`). Cargo is supported: ownership proven by a visible `mcp-name: <server name>` line in
the crates.io README (HTML comments are stripped there). MCPB must be hosted on GitHub or
GitLab releases. Only `_meta` key `io.modelcontextprotocol.registry/publisher-provided` is kept.

```json
{ "$schema": "https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json",
  "name": "io.github.example/open-architect", "description": "UML modeling over MCP",
  "version": "1.0.0", "packages": [{ "registryType": "mcpb",
    "identifier": "https://github.com/example/open-architect/releases/download/v1.0.0/oa.mcpb",
    "fileSha256": "<sha256>", "transport": { "type": "stdio" } }] }
```

### Sources

- https://modelcontextprotocol.io/docs/develop/connect-local-servers
- https://github.com/modelcontextprotocol/mcpb (README, MANIFEST.md, CLI.md, `src/schemas/`)
- https://code.claude.com/docs/en/mcp
- https://cursor.com/docs/context/mcp
- https://code.visualstudio.com/docs/agents/reference/mcp-configuration
- https://code.visualstudio.com/docs/copilot/customization/mcp-servers
- https://learn.chatgpt.com/docs/extend/mcp?surface=cli (redirect target of developers.openai.com/codex/mcp)
- https://geminicli.com/docs/tools/mcp-server/
- https://github.com/modelcontextprotocol/registry (`docs/reference/server-json/`,
  `docs/modelcontextprotocol-io/package-types.mdx`)

## Implications for Open Architect

Protocol
- Upgrade `rmcp` to 3.12.0 and stay dual-era: serve 2026-07-28 statelessly and keep
  `initialize` support, since many clients still speak 2025-11-25.
- Implement `server/discover` with `instructions`, `serverInfo` (`title`, `description`,
  `websiteUrl`, PNG `icons`), `ttlMs`/`cacheScope` (`"private"` for model-specific lists).
- Return tools in a fixed, deterministic order; keep `tools/list` independent of connection.
- Replace any session-scoped state (open model, selection, transaction) with explicit opaque
  handles in tool args, document their lifetime, and return an `isError` result on expired
  handles.
- Do not adopt Roots, Sampling or Logging; log to stderr (stdio) or tracing/OpenTelemetry.
  Use MRTR elicitation (form mode) only for confirmations of destructive edits, gated on the
  declared client capability.
- Long operations (export, layout, validation of large models): send progress
  notifications when a `progressToken` is present, honour cancellation, and consider the Tasks
  extension only behind client opt-in.
- Loopback HTTP: bind to 127.0.0.1, keep `allowed_hosts` loopback-only, validate `Origin`
  (403), require a static bearer token in `Authorization`, accept `Mcp-Method`/`Mcp-Name`
  header validation as rmcp implements it, answer GET/DELETE per the legacy/modern rules.
  Do not advertise OAuth PRM unless real OAuth is implemented.

Tool design
- Few consolidated, workflow-level tools with names in `[A-Za-z0-9_.-]`, max 128, namespaced
  (`model_search`, `diagram_layout`, ...); keep FQNs short enough for Gemini's 63-char limit.
- Set annotations honestly (`readOnlyHint` on queries, `destructiveHint`/`idempotentHint` on
  edits). Provide `outputSchema` + `structuredContent` plus a text mirror.
- Return names over UUIDs, a `response_format` (`concise`/`detailed`), pagination with cursors
  and explicit truncation hints; keep text results under 25,000 tokens / 50,000 chars or set
  `_meta["anthropic/maxResultSizeChars"]` deliberately.
- Validation failures as `isError: true` with a corrected example; JSON-RPC errors only for
  protocol faults; resource not found as `-32602`.
- Build an eval set (realistic multi-step UML tasks with verifiable model diffs) and iterate on
  descriptions with transcripts.

Code mode
- For the full metamodel API, offer a search tool (progressive detail over the typed API
  surface) plus an execute tool that runs scripts in a sandbox with no filesystem or network,
  where the model API is injected as a capability binding, with CPU/memory/time limits and a
  transactional, undoable commit of changes.
- Generate the typed API description from the same Rust types that produce `inputSchema` so
  the two never drift.

Client connection and testing
- Ship config snippets for Claude Desktop, Claude Code (`claude mcp add`), Cursor, VS Code (both
  formats), Codex (`bearer_token_env_var`) and Gemini (`httpUrl`).
- Package an `.mcpb` (`server.type: "binary"`, `platform_overrides` for win32) and publish a
  registry `server.json` (mcpb on GitHub releases, or cargo with the `mcp-name:` README line).
- CI: run Inspector CLI smoke tests (`--format json`, `--strict`) and the conformance suite
  pinned at `0.2.0-alpha.12` with `--requirements 2026-07-28` and `--requirements 2025-11-25`
  against a separate conformance fixture binary exposing the `test_*` names, with a per-check
  expected-failures baseline for optional features the app does not implement.
