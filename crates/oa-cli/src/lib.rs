//! Command line entry points of Open Architect.
//!
//! Decision D-10: Open Architect ships as one executable, `open-architect`.
//! Headless subcommands run without a web view. This crate parses the command
//! line and dispatches to `oa-app`, `oa-mcp` and, for scene export,
//! `oa-render`; it holds no model logic.
//!
//! Milestone M1 adds project inspection: `new`, `info`, `tree`, `show` and
//! `check`, each with `--json` output built from `oa-app` queries.
//!
//! `open-architect export` renders diagrams to SVG, PNG or a display list:
//! one diagram of a project file (`--diagram`), every diagram of it
//! (`--all --out-dir`), or a serialized scene without a repository
//! (`--scene`). `diagrams` lists the diagrams of a project.
//!
//! `open-architect open [FILE]` starts the desktop application installed
//! beside this executable (decision 0011).
//!
//! `open-architect mcp PROJECT` runs the MCP server over stdio (milestone
//! M3, FR-MCP-002), and `open-architect connect CLIENT [PROJECT]` prints or
//! installs the configuration for Claude Desktop and Claude Code
//! (FR-MCP-014).
//!
//! Layering: a front end adapter. Depends on `oa-mcp`, `oa-app`,
//! `oa-render`, `oa-notation` and `oa-text`; no other workspace crate may
//! depend on it.

mod export;
mod mcp;
mod open;

use std::fmt;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use serde::Serialize;

use oa_app::{AppError, Details, OpenMode, Ref, Session, TreeNode};

pub use export::{
    DEFAULT_SCALE, ExportArgs, ExportFormat, FontChoice, SvgTextChoice, export_project,
    export_scene, file_stem, unique_name,
};
pub use mcp::{
    AccessChoice, ClientChoice, ConnectArgs, McpArgs, ScopeChoice, absolute, run_connect, run_mcp,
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

/// Options shared by the inspection subcommands.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct Output {
    /// Print machine readable JSON instead of text.
    #[arg(long)]
    pub json: bool,
}

/// Subcommands of `open-architect`.
#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum Command {
    /// Create a new, empty project file (FR-REPO-001).
    New {
        /// The file to create (`.qea` or `.qeax`).
        file: PathBuf,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// Print project information and counts (FR-MCP-020).
    Info {
        /// The project file.
        file: PathBuf,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// Print the package tree (FR-MCP-022).
    Tree {
        /// The project file.
        file: PathBuf,
        /// Start at this package or element (GUID or path) instead of the roots.
        #[arg(long)]
        from: Option<String>,
        /// Number of levels to print.
        #[arg(long, default_value_t = 3)]
        depth: usize,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// Print a package, element, connector or diagram (FR-MCP-023 to 025).
    Show {
        /// The project file.
        file: PathBuf,
        /// GUID (`{...}`) or path (`Model/Package/Element`).
        item: String,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// Run the project integrity check (FR-REPO-105 to FR-REPO-109).
    Check {
        /// The project file.
        file: PathBuf,
        /// Fix what can be fixed (Recover/Clean mode); writes to the file.
        #[arg(long)]
        recover: bool,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// List the diagrams of a project with their paths and types.
    Diagrams {
        /// The project file.
        file: PathBuf,
        /// Output format.
        #[command(flatten)]
        output: Output,
    },
    /// Run the MCP server over stdio for a project file (Claude Desktop and
    /// Claude Code start this). Standard output carries only MCP messages.
    Mcp(McpArgs),
    /// Print how to connect an MCP client (Claude Code, Claude Desktop,
    /// Cursor, VS Code, Codex CLI, Gemini CLI) to Open Architect, or write
    /// the entry into its configuration with `--install` (FR-MCP-014).
    Connect(ConnectArgs),
    /// Export diagrams as SVG, PNG or display list: one diagram of a project
    /// (`PROJECT --diagram X -o FILE`), all of them (`PROJECT --all
    /// --out-dir DIR`) or a scene file (`--scene FILE -o FILE`).
    Export(ExportArgs),
    /// Start the desktop application, with FILE open when given. The
    /// application must be installed beside this executable.
    Open {
        /// A project file (`.qea` or `.qeax`) to open.
        file: Option<PathBuf>,
    },
}

impl Command {
    /// The subcommand name as typed on the command line.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::New { .. } => "new",
            Self::Info { .. } => "info",
            Self::Tree { .. } => "tree",
            Self::Show { .. } => "show",
            Self::Check { .. } => "check",
            Self::Diagrams { .. } => "diagrams",
            Self::Mcp(_) => "mcp",
            Self::Connect(_) => "connect",
            Self::Export(_) => "export",
            Self::Open { .. } => "open",
        }
    }
}

/// An error returned by a subcommand.
#[derive(Debug)]
pub enum Error {
    /// The MCP server or the client configuration failed.
    Mcp(String),
    /// The command layer failed.
    App(AppError),
    /// Exporting a diagram failed.
    Export(String),
    /// The desktop application could not be started.
    Open(String),
    /// Writing the output failed.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mcp(message) | Self::Open(message) => f.write_str(message),
            Self::App(e) => e.fmt(f),
            Self::Export(message) => write!(f, "export failed: {message}"),
            Self::Io(e) => write!(f, "cannot write output: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<AppError> for Error {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

/// How a successful run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Everything was fine.
    Success,
    /// The integrity check reported findings (exit code 2).
    Findings,
}

fn json(out: &mut dyn Write, value: &impl Serialize) -> Result<(), Error> {
    serde_json::to_writer_pretty(&mut *out, value)
        .map_err(|e| Error::Io(std::io::Error::other(e)))?;
    writeln!(out)?;
    Ok(())
}

fn tree_text(text: &mut String, node: &TreeNode, depth: usize) {
    let stereotype = if node.stereotype.is_empty() {
        String::new()
    } else {
        format!(" \u{ab}{}\u{bb}", node.stereotype)
    };
    let more = if node.children.is_empty() && node.child_count > 0 {
        format!(" (+{})", node.child_count)
    } else {
        String::new()
    };
    let _ = writeln!(
        text,
        "{}{} [{}]{stereotype}{more}  {}",
        "  ".repeat(depth),
        node.name,
        node.item_type,
        node.guid
    );
    for child in &node.children {
        tree_text(text, child, depth + 1);
    }
}

fn details_text(details: &Details) -> String {
    let mut t = String::new();
    match details {
        Details::Package(node) => tree_text(&mut t, node, 0),
        Details::Element(e) => {
            let s = &e.summary;
            let _ = writeln!(t, "{} [{}]  {}", s.name, s.item_type, s.guid);
            let _ = writeln!(t, "path: {}", s.path);
            if !e.stereotypes.is_empty() {
                let _ = writeln!(t, "stereotypes: {}", e.stereotypes.join(", "));
            }
            let _ = writeln!(
                t,
                "status: {}  version: {}  scope: {}",
                e.status, e.version, e.scope
            );
            if !e.notes.is_empty() {
                let _ = writeln!(t, "notes: {}", e.notes);
            }
            for a in &e.attributes {
                let _ = writeln!(
                    t,
                    "  attribute {} : {} [{}] {}",
                    a.name, a.type_name, a.multiplicity, a.scope
                );
            }
            for o in &e.operations {
                let params: Vec<String> = o
                    .parameters
                    .iter()
                    .map(|p| format!("{} {}: {}", p.kind, p.name, p.type_name))
                    .collect();
                let _ = writeln!(
                    t,
                    "  operation {}({}) : {}",
                    o.name,
                    params.join(", "),
                    o.return_type
                );
            }
            for tag in &e.tags {
                let _ = writeln!(t, "  tag {} = {}", tag.name, tag.value);
            }
            for c in &e.connectors {
                let arrow = if c.role == "source" { "->" } else { "<-" };
                let _ = writeln!(
                    t,
                    "  {} {arrow} {} ({})",
                    c.connector_type, c.other.name, c.other.path
                );
            }
            for d in &e.diagrams {
                let _ = writeln!(t, "  on diagram {}", d.path);
            }
        }
        Details::Connector(c) => {
            let _ = writeln!(t, "{} {}  {}", c.connector_type, c.name, c.guid);
            let _ = writeln!(t, "direction: {}", c.direction);
            for (label, end) in [("source", &c.source), ("target", &c.target)] {
                let _ = writeln!(
                    t,
                    "{label}: {} role '{}' multiplicity '{}' {:?} {:?}",
                    end.element.path, end.role, end.multiplicity, end.aggregation, end.navigability
                );
            }
        }
        Details::Diagram(d) => {
            let s = &d.summary;
            let _ = writeln!(t, "{} [{}]  {}", s.name, s.item_type, s.guid);
            let _ = writeln!(t, "path: {}", s.path);
            for o in &d.objects {
                let _ = writeln!(
                    t,
                    "  {} [{}] at ({}, {}) size {}x{} z {}",
                    o.element.name, o.element.item_type, o.x, o.y, o.width, o.height, o.z_order
                );
            }
            for l in &d.links {
                let _ = writeln!(
                    t,
                    "  {} {} -> {}{}",
                    l.connector_type,
                    l.source,
                    l.target,
                    if l.hidden { " (hidden)" } else { "" }
                );
            }
        }
    }
    t
}

fn check(
    file: &std::path::Path,
    recover: bool,
    as_json: bool,
    out: &mut dyn Write,
) -> Result<Status, Error> {
    let remaining = if recover {
        let mut session = Session::open(file, OpenMode::ReadWrite)?;
        let recovered = session.recover_integrity()?.0;
        // Some findings disappear with the fix of another one, so what
        // remains is what a fresh check still finds.
        let remaining = session.check_integrity()?;
        if as_json {
            json(
                out,
                &serde_json::json!({ "recovered": recovered, "remaining": remaining }),
            )?;
        } else {
            out.write_all(recovered.to_log().as_bytes())?;
            writeln!(out, "{} finding(s) remain", remaining.findings.len())?;
        }
        remaining
    } else {
        let report = Session::open(file, OpenMode::ReadOnly)?.check_integrity()?;
        if as_json {
            json(out, &report)?;
        } else {
            out.write_all(report.to_log().as_bytes())?;
        }
        report
    };
    Ok(if remaining.is_clean() {
        Status::Success
    } else {
        Status::Findings
    })
}

fn info(file: &std::path::Path, as_json: bool, out: &mut dyn Write) -> Result<(), Error> {
    let session = Session::open(file, OpenMode::ReadOnly)?;
    let info = session.query().project_info()?;
    if as_json {
        return json(out, &info);
    }
    let s = &info.stats;
    let roots: Vec<&str> = info.roots.iter().map(|r| r.name.as_str()).collect();
    writeln!(out, "project: {}", info.path.display())?;
    writeln!(out, "format: {}", info.format)?;
    writeln!(
        out,
        "schema: {}",
        s.schema_version.as_deref().unwrap_or("unknown")
    )?;
    writeln!(out, "roots: {}", roots.join(", "))?;
    writeln!(
        out,
        "packages: {}  elements: {}  connectors: {}  diagrams: {}  attributes: {}  operations: {}",
        s.packages, s.elements, s.connectors, s.diagrams, s.attributes, s.operations
    )?;
    Ok(())
}

/// Runs a parsed command line, writing results to `out`.
///
/// # Errors
///
/// Returns [`Error::App`] when the project cannot be opened or the item
/// resolved, [`Error::Export`] when a diagram or scene cannot be read,
/// rendered or written, and [`Error::Mcp`] when the MCP server or the
/// client configuration fails.
pub fn run(cli: &Cli, out: &mut dyn Write) -> Result<Status, Error> {
    match &cli.command {
        Command::New { file, output } => {
            let session = Session::create(file)?;
            let info = session.query().project_info()?;
            if output.json {
                json(out, &info)?;
            } else {
                writeln!(out, "created {} with root {}", file.display(), info.name)?;
            }
        }
        Command::Info { file, output } => info(file, output.json, out)?,
        Command::Tree {
            file,
            from,
            depth,
            output,
        } => {
            let session = Session::open(file, OpenMode::ReadOnly)?;
            let start = from.as_deref().map(Ref::parse);
            let tree = session.query().package_tree(start.as_ref(), *depth)?;
            if output.json {
                json(out, &tree)?;
            } else {
                let mut text = String::new();
                for node in &tree {
                    tree_text(&mut text, node, 0);
                }
                out.write_all(text.as_bytes())?;
            }
        }
        Command::Show { file, item, output } => {
            let session = Session::open(file, OpenMode::ReadOnly)?;
            let details = session.query().details(&Ref::parse(item))?;
            if output.json {
                json(out, &details)?;
            } else {
                out.write_all(details_text(&details).as_bytes())?;
            }
        }
        Command::Check {
            file,
            recover,
            output,
        } => return check(file, *recover, output.json, out),
        Command::Mcp(args) => run_mcp(args).map_err(Error::Mcp)?,
        Command::Connect(args) => run_connect(args, out).map_err(Error::Mcp)?,
        Command::Diagrams { file, output } => {
            let session = Session::open(file, OpenMode::ReadOnly)?;
            let diagrams = session.query().diagrams()?;
            if output.json {
                json(out, &diagrams)?;
            } else {
                for d in &diagrams {
                    writeln!(out, "{} [{}]  {}", d.path, d.item_type, d.guid)?;
                }
            }
        }
        Command::Export(args) if args.scene.is_some() => {
            export_scene(args).map_err(Error::Export)?;
        }
        Command::Export(args) if args.project.is_some() => {
            export_project(args, out).map_err(Error::Export)?;
        }
        Command::Open { file } => open::open_desktop(file.as_deref()).map_err(Error::Open)?,
        Command::Export(_) => {
            return Err(Error::Export(
                "name a project file (with --diagram or --all) or a --scene file".to_owned(),
            ));
        }
    }
    Ok(Status::Success)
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
        let mcp = Cli::try_parse_from(["open-architect", "mcp", "m.qea", "--read-only"]).unwrap();
        let Command::Mcp(args) = &mcp.command else {
            panic!("mcp expected");
        };
        assert!(args.read_only);
        assert_eq!(args.project.as_deref(), Some(std::path::Path::new("m.qea")));
        assert!(
            Cli::try_parse_from([
                "open-architect",
                "mcp",
                "--read-only",
                "--access",
                "read-write"
            ])
            .is_err()
        );
        let export = Cli::try_parse_from(["open-architect", "export"]).unwrap();
        assert_eq!(export.command.name(), "export");
        assert!(run(&export, &mut Vec::new()).is_err(), "nothing to export");
        let all = Cli::try_parse_from([
            "open-architect",
            "export",
            "m.qea",
            "--all",
            "--out-dir",
            "out",
        ])
        .unwrap();
        let Command::Export(args) = all.command else {
            panic!("export expected");
        };
        assert!(args.all && args.project.is_some());
        // --all needs an output directory and excludes --diagram and -o.
        for bad in [
            vec!["open-architect", "export", "m.qea", "--all"],
            vec![
                "open-architect",
                "export",
                "m.qea",
                "--all",
                "--out-dir",
                "o",
                "--diagram",
                "d",
            ],
            vec!["open-architect", "export", "m.qea", "--scene", "s.json"],
            vec!["open-architect", "export", "--diagram", "d", "-o", "x.svg"],
        ] {
            assert!(Cli::try_parse_from(&bad).is_err(), "{bad:?}");
        }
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
        let tree =
            Cli::try_parse_from(["open-architect", "tree", "m.qea", "--depth", "2", "--json"])
                .unwrap();
        let Command::Tree { depth, output, .. } = tree.command else {
            panic!("not a tree command");
        };
        assert_eq!(depth, 2);
        assert!(output.json);
    }

    #[test]
    fn rejects_unknown_subcommands() {
        assert!(Cli::try_parse_from(["open-architect", "frobnicate"]).is_err());
    }

    #[test]
    fn mcp_configuration_from_arguments() {
        let cli = Cli::try_parse_from(["open-architect", "mcp", "--create"]).unwrap();
        let Command::Mcp(args) = &cli.command else {
            panic!("mcp expected");
        };
        assert!(args.config().is_err(), "--create needs a project");
        let error = run(&cli, &mut Vec::new()).unwrap_err();
        assert!(matches!(error, Error::Mcp(_)));
        let cli = Cli::try_parse_from([
            "open-architect",
            "mcp",
            "--project",
            "p.qea",
            "--access",
            "read-write",
        ])
        .unwrap();
        let Command::Mcp(args) = &cli.command else {
            panic!("mcp expected");
        };
        let config = args.config().unwrap();
        assert_eq!(config.access, oa_mcp::AccessLevel::ReadWrite);
        assert!(config.project.unwrap().is_absolute());
    }
}
