//! Command line entry points of Open Architect.
//!
//! Decision D-10: Open Architect ships as one executable, `open-architect`.
//! Headless subcommands run without a web view. This crate parses the command
//! line and dispatches to `oa-app` and `oa-mcp`; it holds no model logic.
//!
//! Milestone M1 adds project inspection: `new`, `info`, `tree`, `show` and
//! `check`, each with `--json` output built from `oa-app` queries. `mcp` and
//! `export` remain placeholders for later milestones.
//!
//! Layering: a front end adapter. Depends on `oa-mcp` and `oa-app`; no other
//! workspace crate may depend on it.

use std::fmt;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use serde::Serialize;

use oa_app::{AppError, Details, OpenMode, Ref, Session, TreeNode};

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
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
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
    /// Run the MCP server over stdio for a project file.
    Mcp,
    /// Export diagrams of a project file as SVG or PNG.
    Export,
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
            Self::Mcp => "mcp",
            Self::Export => "export",
        }
    }

    /// The delivery milestone that implements this subcommand.
    pub const fn milestone(&self) -> &'static str {
        match self {
            Self::Mcp => "M3",
            Self::Export => "M2",
            _ => "M1",
        }
    }
}

/// An error returned by a subcommand.
#[derive(Debug)]
pub enum Error {
    /// The subcommand exists but has not been implemented yet.
    NotImplemented(Command),
    /// The command layer failed.
    App(AppError),
    /// Writing the output failed.
    Io(std::io::Error),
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
            Self::App(e) => e.fmt(f),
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
/// Returns [`Error::NotImplemented`] for subcommands of later milestones and
/// [`Error::App`] when the project cannot be opened or the item resolved.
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
        } => {
            let remaining = if *recover {
                let mut session = Session::open(file, OpenMode::ReadWrite)?;
                let recovered = session.recover_integrity()?.0;
                // Some findings disappear with the fix of another one, so
                // what remains is what a fresh check still finds.
                let remaining = session.check_integrity()?;
                if output.json {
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
                if output.json {
                    json(out, &report)?;
                } else {
                    out.write_all(report.to_log().as_bytes())?;
                }
                report
            };
            if !remaining.is_clean() {
                return Ok(Status::Findings);
            }
        }
        Command::Mcp => {
            // The server identity is already defined; the transport is not.
            let _server = oa_mcp::Implementation::current();
            return Err(Error::NotImplemented(Command::Mcp));
        }
        Command::Export => return Err(Error::NotImplemented(Command::Export)),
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
        let mcp = Cli::try_parse_from(["open-architect", "mcp"]).unwrap();
        assert_eq!(mcp.command, Command::Mcp);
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
    fn placeholder_subcommands_report_not_implemented() {
        for command in [Command::Mcp, Command::Export] {
            let error = run(
                &Cli {
                    command: command.clone(),
                },
                &mut Vec::new(),
            )
            .unwrap_err();
            assert!(matches!(error, Error::NotImplemented(_)));
            let message = error.to_string();
            assert!(message.contains("not implemented yet"), "{message}");
            assert!(message.contains(command.name()), "{message}");
        }
    }
}
