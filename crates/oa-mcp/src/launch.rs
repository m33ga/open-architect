//! `open-architect mcp`: the stdio entry point MCP clients start
//! (FR-MCP-002, FR-MCP-004, FR-MCP-005). Both the command line executable
//! and the desktop executable accept it, so a client configuration can name
//! either.
//!
//! - `mcp PROJECT`: when the desktop application has PROJECT open with
//!   agent connections on, every call is forwarded to it (edits appear live
//!   and are undoable there, and the file is never opened twice);
//!   otherwise the project is served headless.
//! - `mcp --app`: always forwards, to the project in the application's
//!   front window. Calls made while the application is closed fail with a
//!   message that says how to start it.
//! - `mcp` without either: a headless server that opens and creates
//!   projects inside the `--allow-dir` directories.

use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

use crate::bridge::{self, Remote};
use crate::config::{AccessLevel, Fonts, ServerConfig};
use crate::{ActivityLog, OaServer};

/// Access levels on the command line (FR-MCP-100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AccessChoice {
    /// Every write tool returns an error.
    ReadOnly,
    /// Reads and writes, deletions without confirmation.
    ReadWrite,
    /// Reads and writes; deletions need the user's confirmation (default).
    ConfirmDestructive,
}

/// Fonts on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum FontsChoice {
    /// Installed fonts first, then the bundled substitutes.
    #[default]
    Installed,
    /// Only the bundled fonts: identical images on every machine.
    Bundled,
}

/// Arguments of `mcp`.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct McpArgs {
    /// Project file to serve (`.qea` or `.qeax`). The server is bound to it
    /// and opens no other project. When the desktop application has it open,
    /// calls are forwarded there.
    #[arg(value_name = "PROJECT", conflicts_with = "app")]
    pub project: Option<PathBuf>,
    /// The project file, as an option (same as the positional argument).
    #[arg(
        long = "project",
        value_name = "PROJECT",
        conflicts_with_all = ["project", "app"]
    )]
    pub project_option: Option<PathBuf>,
    /// Work on the project open in the desktop application, whichever it
    /// is.
    #[arg(long)]
    pub app: bool,
    /// Create the project file when it does not exist.
    #[arg(long)]
    pub create: bool,
    /// Refuse every change; the same as `--access read-only`.
    #[arg(long, conflicts_with = "access")]
    pub read_only: bool,
    /// What clients may do (headless; the application has its own
    /// per-project setting).
    #[arg(long, value_enum)]
    pub access: Option<AccessChoice>,
    /// A directory, besides the project's own, that tools may write files
    /// to (diagram exports) and, without a project, open projects in.
    /// Repeatable.
    #[arg(long = "allow-dir", value_name = "DIR")]
    pub allow_dirs: Vec<PathBuf>,
    /// Fonts for rendering.
    #[arg(long, value_enum, default_value_t)]
    pub fonts: FontsChoice,
}

/// An absolute path without resolving links, and without the `\\?\`
/// prefix Windows adds to canonical paths, which other programs reject.
pub fn absolute(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    let text = absolute.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => absolute,
    }
}

/// The absolute path a client configuration names to start this program
/// again (D-10, decision 0011).
///
/// Normally the running executable. Inside an `AppImage` the executable lies
/// in a temporary mount that disappears when the program exits, so the
/// `AppImage` file itself, which its runtime names in `APPIMAGE`, is used.
///
/// # Errors
///
/// Fails when the operating system cannot say where the executable is.
pub fn own_executable() -> std::io::Result<PathBuf> {
    own_executable_from(std::env::var_os("APPIMAGE"), std::env::current_exe)
}

fn own_executable_from(
    appimage: Option<std::ffi::OsString>,
    current_exe: impl FnOnce() -> std::io::Result<PathBuf>,
) -> std::io::Result<PathBuf> {
    match appimage {
        Some(file) if cfg!(target_os = "linux") && !file.is_empty() => {
            Ok(absolute(Path::new(&file)))
        }
        _ => current_exe().map(|exe| absolute(&exe)),
    }
}

impl McpArgs {
    /// The headless server configuration.
    ///
    /// # Errors
    ///
    /// Fails for an allowed directory that does not exist.
    pub fn config(&self) -> Result<ServerConfig, String> {
        let access = match (self.read_only, self.access) {
            (true, _) | (_, Some(AccessChoice::ReadOnly)) => AccessLevel::ReadOnly,
            (_, Some(AccessChoice::ReadWrite)) => AccessLevel::ReadWrite,
            (_, Some(AccessChoice::ConfirmDestructive) | None) => AccessLevel::ConfirmDestructive,
        };
        let project = self
            .project
            .clone()
            .or_else(|| self.project_option.clone())
            .map(|p| absolute(&p));
        if self.create && project.is_none() {
            return Err("--create needs a project file".to_owned());
        }
        let mut allowed_dirs = Vec::new();
        for dir in &self.allow_dirs {
            if !dir.is_dir() {
                return Err(format!(
                    "--allow-dir {}: not an existing directory",
                    dir.display()
                ));
            }
            allowed_dirs.push(absolute(dir));
        }
        Ok(ServerConfig {
            project,
            create: self.create,
            access,
            allowed_dirs,
            fonts: match self.fonts {
                FontsChoice::Installed => Fonts::Installed,
                FontsChoice::Bundled => Fonts::Bundled,
            },
        })
    }
}

async fn serve(server: OaServer) -> Result<(), String> {
    use rmcp::ServiceExt as _;
    let running = server
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|e| format!("the MCP connection failed to start: {e}"))?;
    running
        .waiting()
        .await
        .map_err(|e| format!("the MCP connection failed: {e}"))?;
    Ok(())
}

/// Whether the application has `project` open; `false` when it is not
/// running or not reachable.
async fn app_has(dir: &Path, project: &Path) -> bool {
    Remote::new(dir.to_owned(), None)
        .status()
        .await
        .is_ok_and(|status| status.has(project))
}

/// Runs the stdio server until the client disconnects. Standard output
/// carries only MCP messages; diagnostics go to standard error.
///
/// # Errors
///
/// Fails when the configuration is invalid, the project cannot be opened
/// or the transport fails.
pub fn run(args: &McpArgs) -> Result<(), String> {
    let config = args.config()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("cannot start the async runtime: {e}"))?;
    runtime.block_on(async {
        let dir = bridge::agents_dir();
        if args.app {
            let dir = dir.ok_or("cannot locate the Open Architect agents directory")?;
            eprintln!("open-architect: MCP server for the project open in Open Architect");
            return serve(OaServer::remote(
                Remote::new(dir, None),
                ActivityLog::new(true),
            ))
            .await;
        }
        if let (Some(project), Some(dir)) = (&config.project, &dir)
            && app_has(dir, project).await
        {
            eprintln!(
                "open-architect: {} is open in Open Architect; forwarding to it",
                project.display()
            );
            let remote = Remote::new(dir.clone(), Some(project.clone()));
            return serve(OaServer::remote(remote, ActivityLog::new(true))).await;
        }
        match &config.project {
            Some(p) => eprintln!(
                "open-architect: MCP server for {} ({} access)",
                p.display(),
                config.access.name()
            ),
            None => eprintln!(
                "open-architect: MCP server without a project ({} access)",
                config.access.name()
            ),
        }
        let server = OaServer::start(config, ActivityLog::new(true)).map_err(|e| {
            if e.contains("locked") || e.contains("in use") {
                format!(
                    "{e}. Another program has the project open; if it is Open Architect, switch \
                     on agent connections in its Agents panel so this server can forward to it"
                )
            } else {
                e
            }
        })?;
        serve(server).await
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{absolute, own_executable_from};

    #[expect(
        clippy::unnecessary_wraps,
        reason = "stands in for `std::env::current_exe`"
    )]
    fn installed() -> std::io::Result<PathBuf> {
        Ok(PathBuf::from("/opt/open-architect/open-architect-desktop"))
    }

    #[test]
    fn own_executable_is_the_running_executable() {
        assert_eq!(
            own_executable_from(None, installed).unwrap(),
            absolute(Path::new("/opt/open-architect/open-architect-desktop"))
        );
        assert_eq!(
            own_executable_from(Some("".into()), installed).unwrap(),
            absolute(Path::new("/opt/open-architect/open-architect-desktop"))
        );
    }

    #[test]
    fn own_executable_inside_an_appimage_is_the_appimage() {
        let found = own_executable_from(Some("/home/u/Open_Architect.AppImage".into()), || {
            Ok(PathBuf::from(
                "/tmp/.mount_OpenAr1/usr/bin/open-architect-desktop",
            ))
        })
        .unwrap();
        if cfg!(target_os = "linux") {
            assert_eq!(found, Path::new("/home/u/Open_Architect.AppImage"));
        } else {
            // `APPIMAGE` means nothing outside Linux.
            assert!(found.ends_with("open-architect-desktop"));
        }
    }
}
