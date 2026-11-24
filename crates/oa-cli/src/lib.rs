//! Command line entry points of Open Architect.
//!
//! Decision D-10: Open Architect ships as one executable, `open-architect`.
//! Headless subcommands such as `mcp` and `export` run without a web view.
//! This crate parses the command line and dispatches to `oa-app` and
//! `oa-mcp`. In milestone M0 the subcommands are placeholders that report
//! that they are not implemented yet.
//!
//! Layering: a front end adapter. Depends on `oa-mcp` and `oa-app`; no other
//! workspace crate may depend on it.

use std::fmt;

use clap::{Parser, Subcommand};

/// The `open-architect` command line.
#[derive(Debug, Parser)]
#[command(
    name = "open-architect",
    version,
    about = "Open Architect: an open source modeling tool with a built-in MCP server.",
    arg_required_else_help = true
)]
pub struct Cli {
    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Subcommands of `open-architect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// Run the MCP server over stdio for a project file.
    Mcp,
    /// Export diagrams of a project file as SVG or PNG.
    Export,
}

impl Command {
    /// The subcommand name as typed on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::Export => "export",
        }
    }

    /// The delivery milestone that implements this subcommand.
    pub const fn milestone(self) -> &'static str {
        match self {
            Self::Mcp => "M3",
            Self::Export => "M2",
        }
    }
}

/// An error returned by a subcommand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The subcommand exists but has not been implemented yet.
    NotImplemented(Command),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented(command) => write!(
                f,
                "`open-architect {}` is not implemented yet (planned for milestone {})",
                command.name(),
                command.milestone()
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Runs a parsed command line.
///
/// # Errors
///
/// Returns [`Error::NotImplemented`] for every subcommand until the milestone
/// that implements it lands.
pub fn run(cli: &Cli) -> Result<(), Error> {
    match cli.command {
        Command::Mcp => {
            // The server identity is already defined; the transport is not.
            let _server = oa_mcp::Implementation::current();
            Err(Error::NotImplemented(Command::Mcp))
        }
        Command::Export => Err(Error::NotImplemented(Command::Export)),
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    use super::{Cli, Command, Error, run};

    #[test]
    fn command_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn version_matches_the_application() {
        assert_eq!(
            Cli::command().get_version(),
            Some(oa_app::AppInfo::current().version)
        );
    }

    #[test]
    fn parses_placeholder_subcommands() {
        let mcp = Cli::try_parse_from(["open-architect", "mcp"]).unwrap();
        assert_eq!(mcp.command, Command::Mcp);
        let export = Cli::try_parse_from(["open-architect", "export"]).unwrap();
        assert_eq!(export.command, Command::Export);
    }

    #[test]
    fn rejects_unknown_subcommands() {
        assert!(Cli::try_parse_from(["open-architect", "frobnicate"]).is_err());
    }

    #[test]
    fn placeholder_subcommands_report_not_implemented() {
        for command in [Command::Mcp, Command::Export] {
            let error = run(&Cli { command }).unwrap_err();
            assert_eq!(error, Error::NotImplemented(command));
            let message = error.to_string();
            assert!(message.contains("not implemented yet"), "{message}");
            assert!(message.contains(command.name()), "{message}");
        }
    }
}
