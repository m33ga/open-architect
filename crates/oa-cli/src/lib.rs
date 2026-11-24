//! Command line entry points of Open Architect.
//!
//! Decision D-10: Open Architect ships as one executable, `open-architect`.
//! Headless subcommands such as `mcp` and `export` run without a web view.
//! This crate parses the command line and dispatches to `oa-app`, `oa-mcp`
//! and, for scene export, `oa-render`.
//!
//! `open-architect export --scene <scene.json>` renders a serialized diagram
//! scene to SVG or PNG without a repository (milestone M2). Exporting the
//! diagrams of a project file needs the repository layer and stays not
//! implemented until `oa-app` provides it. `mcp` is still a placeholder.
//!
//! Layering: a front end adapter. Depends on `oa-mcp`, `oa-app` and
//! `oa-render`; no other workspace crate may depend on it.

mod export;

use std::fmt;

use clap::{Parser, Subcommand};

pub use export::{
    DEFAULT_SCALE, ExportArgs, ExportFormat, FontChoice, SvgTextChoice, export_scene,
};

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
#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum Command {
    /// Run the MCP server over stdio for a project file.
    Mcp,
    /// Export a diagram as SVG or PNG. With `--scene`, renders a serialized
    /// diagram scene; exporting from a project file is not implemented yet.
    Export(ExportArgs),
}

impl Command {
    /// The subcommand name as typed on the command line.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::Export(_) => "export",
        }
    }
}

/// An error returned by a subcommand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The subcommand exists but has not been implemented yet.
    NotImplemented {
        /// The subcommand as typed.
        command: &'static str,
        /// What is missing.
        detail: &'static str,
    },
    /// Exporting a scene failed.
    Export(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented { command, detail } => write!(
                f,
                "`open-architect {command}` is not implemented yet ({detail})"
            ),
            Self::Export(message) => write!(f, "export failed: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// Runs a parsed command line.
///
/// # Errors
///
/// Returns [`Error::NotImplemented`] for `mcp` and for export without
/// `--scene`, and [`Error::Export`] when a scene cannot be read or rendered.
pub fn run(cli: &Cli) -> Result<(), Error> {
    match &cli.command {
        Command::Mcp => {
            // The server identity is already defined; the transport is not.
            let _server = oa_mcp::Implementation::current();
            Err(Error::NotImplemented {
                command: "mcp",
                detail: "planned for milestone M3",
            })
        }
        Command::Export(args) if args.scene.is_some() => export_scene(args).map_err(Error::Export),
        Command::Export(_) => {
            // Repository based export needs the application layer.
            let _app = oa_app::AppInfo::current();
            Err(Error::NotImplemented {
                command: "export",
                detail: "exporting from a project file needs the repository layer; \
                         use --scene to render a scene file",
            })
        }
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
    fn parses_subcommands() {
        let mcp = Cli::try_parse_from(["open-architect", "mcp"]).unwrap();
        assert_eq!(mcp.command, Command::Mcp);
        let export = Cli::try_parse_from(["open-architect", "export"]).unwrap();
        assert_eq!(export.command.name(), "export");
        let scene = Cli::try_parse_from([
            "open-architect",
            "export",
            "--scene",
            "a.json",
            "--format",
            "png",
            "--scale",
            "2",
            "--profile",
            "VP-B",
            "-o",
            "a.png",
        ])
        .unwrap();
        let Command::Export(args) = scene.command else {
            panic!("export expected");
        };
        assert!((args.scale.unwrap() - 2.0).abs() < f64::EPSILON);
        assert_eq!(args.profile.as_deref(), Some("VP-B"));
    }

    #[test]
    fn rejects_unknown_subcommands() {
        assert!(Cli::try_parse_from(["open-architect", "frobnicate"]).is_err());
    }

    #[test]
    fn placeholders_report_not_implemented() {
        for args in [
            vec!["open-architect", "mcp"],
            vec!["open-architect", "export"],
        ] {
            let cli = Cli::try_parse_from(args).unwrap();
            let error = run(&cli).unwrap_err();
            assert!(matches!(error, Error::NotImplemented { .. }));
            let message = error.to_string();
            assert!(message.contains("not implemented yet"), "{message}");
            assert!(message.contains(cli.command.name()), "{message}");
        }
    }
}
