# 0009 Code mode: one script, one atomic step

Status: accepted. Extends D-04, D-09 and decision 0004. Background in [`docs/research/mcp-standards.md`](../research/mcp-standards.md), sections 5 and 6.

## Why

An agent that builds a 40 class model with the one-operation tools makes well over a hundred tool calls, and every intermediate result passes through its context. Current practice (Anthropic's "Code execution with MCP", Cloudflare's Code Mode) is to offer a small discovery tool and an execution tool: the agent reads a typed API, writes one script that loops, reads and decides, and gets back only what it returns. Models write ordinary code far more reliably than long chains of tool calls.

## What

- Two tools alongside the full tool list, so code mode works as soon as the server is connected: `code_search` finds functions by words with progressive detail (`names`, `summary`, `full` TypeScript declarations), and `code_run` runs a script. The whole API is also the resource `oa://code-mode/api.d.ts`.
- The script API is generated from the tool table: every reading tool and every tool that translates into commands is `oa.<tool>(args)` with the tool's own input schema; reads return the tool's structured result, writes return `{id, created}`. Tools that need the host itself (opening projects, rendering, exporting files, undo, the window) are not in the API. A new tool appears in code mode with its schema by construction, and a unit test checks the generated declarations.
- Scripts are JavaScript (ES2023, synchronous). The script is the body of a function on the first line of `script.js`, so `return` works and error lines are the lines the agent wrote.

## Atomicity

The whole script is one transaction and one undo step named `MCP: <name>` (`Script` by default). `oa_app::Session::transaction` opens a repository transaction in which every command is visible to the queries that follow; it commits when the script returns and rolls back when the script throws. A failed operation fails the whole script even when the script catches the exception, because the failed command may have written part of its change; the transaction refuses later commands. `dry_run` runs everything and rolls back; the result lists what would have been created.

## The sandbox

Chosen: QuickJS through `rquickjs` 0.15 (QuickJS-NG, MIT, `cargo deny` clean, pre-generated bindings for Windows, macOS and Linux, compiled with the platform C compiler the desktop build already needs).

| Candidate | Verdict |
|-----------|---------|
| QuickJS (`rquickjs`) | **Chosen.** A complete, maintained ECMAScript engine; models know JavaScript well. Hard limits the engine enforces itself: a heap limit (allocation fails with an exception, the process is unaffected), a stack limit, and an interrupt handler polled during execution, including regular expressions. No I/O exists unless the host adds it. |
| Boa (pure Rust JavaScript) | Rejected for now. Pure Rust is attractive, but it has no heap limit: `"x".repeat(1e9)` or a growing array exhausts the process. Loop and recursion limits do not bound wall time of native built-ins. |
| Rhai | Rejected. Excellent sandboxing, but a language no model has seen much of; scripts would be less correct. |
| WebAssembly (wasmtime with a JS engine inside) | Rejected. Strong isolation, but a large dependency and build for little gain over an engine that already has no I/O. |
| A JavaScript runtime with permissions (Deno) | Rejected. Very large, and it starts from ambient authority that must be taken away. |

What a script can reach:

- The context has only the language: `Object`, `Array`, `Math`, `JSON`, `RegExp`, `Map` and `Set`, typed errors and the like. `Date`, `Promise`, `WeakRef`, `FinalizationRegistry`, `performance`, timers and modules are not added, so there is no clock and no job queue; `Math.random` is a fixed-seed generator so a script gives the same result every run. There is no file system, network or process API at all; the test `code_mode_sandbox_has_no_ambient_authority` lists the global object and checks that nothing else is there.
- `oa` (frozen) and `console`. The native bridge functions are removed from the global object before the script runs.
- The interpreter runs on a thread of its own with a fresh runtime per script; it talks to the project thread only through a channel of operation requests, so the session never leaves its thread and no unsafe code or lifetime tricks are needed.

Limits (`oa_mcp::code::Limits`): 30 s of wall time by default (1 to 120 s by `timeout_seconds`), 64 MB heap, 512 KB interpreter stack, 10,000 model operations, 20,000 characters of console output and 50,000 characters of returned value (both cut with a note). A cancelled MCP request interrupts the script. Each limit fails the script with a message that names it, and nothing is changed.

## Access

Code mode follows the server's access level: on a read only server scripts may read and every write function fails; under the default level a script that deletes needs `confirm: true`, which the error asks the agent to set only after the user agreed. `code_run` is annotated destructive, because a script may delete.

## Errors

Errors are tool results that start with the script line: `line 4: oa.element_create: ... Nothing was changed.` followed by the console output before the error, so the agent can fix the script and run it again.
