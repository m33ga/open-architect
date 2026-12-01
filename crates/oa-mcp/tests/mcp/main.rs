//! MCP tests: the real server driven through the `rmcp` client (D-12).
//! Tests are named after the requirement they check (NFR-144).

#![allow(
    clippy::unwrap_used,
    clippy::too_many_lines,
    reason = "test fixtures fail the test on any error; scenarios read top to bottom"
)]

mod code;
mod common;
mod diagrams;
mod docs;
mod eval;
mod http_host;
mod protocol;
mod scenario;
mod tools;
