//! The Open Architect desktop executable. See the library for details.
//!
//! `open-architect-desktop mcp ...` runs the MCP stdio server instead of
//! the window (D-10), with the same arguments as `open-architect mcp`, so
//! the client configurations the Agents panel writes need only this
//! executable. It forwards to the running application when that has the
//! project open.

// Release builds are GUI applications without a console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use clap::Parser;

/// `open-architect-desktop mcp ...`.
#[derive(Debug, Parser)]
#[command(name = "open-architect-desktop", version)]
enum Headless {
    /// Run the MCP server over stdio (what MCP clients start).
    Mcp(oa_mcp::launch::McpArgs),
}

fn main() {
    if std::env::args_os().nth(1).is_some_and(|a| a == "mcp") {
        let Headless::Mcp(args) = Headless::parse();
        if let Err(message) = oa_mcp::launch::run(&args) {
            eprintln!("open-architect: error: {message}");
            std::process::exit(1);
        }
        return;
    }
    open_architect_desktop::run();
}
