//! The project host: one thread that owns the open project and runs every
//! tool call in turn.
//!
//! An `oa-app` session holds a SQLite connection, which cannot be shared
//! between threads, and writes must be serialised anyway (FR-MCP-009). The
//! host therefore owns the session on a thread of its own; transports send
//! it jobs and await their results. The same host can serve stdio, the
//! Streamable HTTP transport and, later, the desktop process.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;

use oa_app::{Command, OpenMode, Outcome, Session};
use oa_render::Renderer;
use oa_text::FontDb;

use crate::config::{Fonts, ServerConfig};
use crate::error::{ToolError, ToolResult};

/// Prefix of the undo step names of MCP writes (FR-MCP-049).
pub const STEP_PREFIX: &str = "MCP: ";

/// The state the host thread owns.
pub struct Host {
    config: ServerConfig,
    session: Option<Session>,
    renderer: Arc<Renderer>,
}

impl Host {
    /// A host for `config`, opening or creating its bound project.
    ///
    /// # Errors
    ///
    /// Fails when the bound project cannot be opened or created.
    pub fn new(config: ServerConfig) -> Result<Self, String> {
        let fonts = match config.fonts {
            Fonts::Installed => FontDb::with_installed_fonts(),
            Fonts::Bundled => FontDb::bundled(),
        };
        let mut host = Self {
            session: None,
            renderer: Arc::new(Renderer::new(fonts)),
            config,
        };
        if let Some(path) = host.config.project.clone() {
            let session = if !path.exists() && host.config.create {
                Session::create(&path)
            } else {
                Session::open(&path, host.open_mode())
            }
            .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
            host.install(session);
        }
        Ok(host)
    }

    fn open_mode(&self) -> OpenMode {
        if self.config.access.is_read_only() {
            OpenMode::ReadOnly
        } else {
            OpenMode::ReadWrite
        }
    }

    fn install(&mut self, mut session: Session) {
        session.set_renderer(Some(self.renderer.clone()));
        self.session = Some(session);
    }

    /// The configuration.
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    /// The renderer.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// The open project.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn session(&self) -> ToolResult<&Session> {
        self.session.as_ref().ok_or_else(no_project)
    }

    /// The open project, for writing.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn session_mut(&mut self) -> ToolResult<&mut Session> {
        self.session.as_mut().ok_or_else(no_project)
    }

    /// Runs commands atomically as one undo step named after the tool
    /// (FR-MCP-048, FR-MCP-049).
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when a command fails.
    pub fn execute(&mut self, name: &str, commands: &[Command]) -> ToolResult<Outcome> {
        let step = if commands.len() == 1 && name.is_empty() {
            commands[0].label()
        } else {
            name.to_owned()
        };
        let session = self.session_mut()?;
        Ok(session.execute_batch(&format!("{STEP_PREFIX}{step}"), commands)?)
    }

    /// Opens a project (FR-MCP-021). A bound server only reopens its own
    /// project; an unbound one opens projects inside the allowed
    /// directories.
    ///
    /// # Errors
    ///
    /// Fails for a path the server may not use or a file that cannot be
    /// opened.
    pub fn open(&mut self, path: &Path, create: bool) -> ToolResult<()> {
        let path = self.project_path(path)?;
        if let Some(bound) = &self.config.project
            && self.session.is_some()
            && same_file(bound, &path)
        {
            return if create {
                Err(ToolError::new(
                    "the project already exists and is open; use project_info",
                ))
            } else {
                Ok(())
            };
        }
        if create && self.config.access.is_read_only() {
            return Err(ToolError::new(
                "the server is read only and cannot create projects",
            ));
        }
        // Release the current project before opening another one.
        self.session = None;
        let session = if create {
            Session::create(&path)
        } else {
            Session::open(&path, self.open_mode())
        }
        .map_err(|e| ToolError::new(format!("{}: {e}", path.display())))?;
        self.install(session);
        Ok(())
    }

    /// Checks a project path: a bound server accepts only its project, an
    /// unbound one a `.qea` or `.qeax` file inside an allowed directory.
    fn project_path(&self, path: &Path) -> ToolResult<PathBuf> {
        if let Some(bound) = &self.config.project {
            if same_file(bound, path) {
                return Ok(bound.clone());
            }
            return Err(ToolError::new(format!(
                "this server is bound to {}; it opens no other project file. Start another \
                 server for another project",
                bound.display()
            )));
        }
        let extension = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        if !matches!(extension.as_deref(), Some("qea" | "qeax")) {
            return Err(ToolError::new(
                "project files end in .qea or .qeax; pass such a path",
            ));
        }
        self.confined(path, &self.config.allowed_dirs)
    }

    /// The directories file writing tools may use: the project's own
    /// directory and the configured ones (FR-MCP-102).
    pub fn output_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = self.config.allowed_dirs.clone();
        if let Some(session) = &self.session
            && let Some(parent) = session.repository().location().parent()
            && !parent.as_os_str().is_empty()
        {
            dirs.push(parent.to_path_buf());
        }
        dirs
    }

    /// `path` made absolute when it lies inside one of `dirs` (after
    /// resolving `..` and links), else an error naming the directories.
    ///
    /// # Errors
    ///
    /// Fails for paths outside the directories or whose directory does not
    /// exist.
    pub fn confined(&self, path: &Path, dirs: &[PathBuf]) -> ToolResult<PathBuf> {
        let refuse = || {
            let list: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
            ToolError::new(format!(
                "{} is outside the directories this server may write to ({}); choose a path \
                 inside one of them, or ask the user to start the server with --allow-dir",
                path.display(),
                if list.is_empty() {
                    "none configured".to_owned()
                } else {
                    list.join(", ")
                }
            ))
        };
        let file_name = path.file_name().ok_or_else(refuse)?;
        let parent = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => return Err(refuse()),
        };
        let parent = parent.canonicalize().map_err(|_| {
            ToolError::new(format!(
                "the directory of {} does not exist; create it first or choose another path",
                path.display()
            ))
        })?;
        let resolved = parent.join(file_name);
        // A link must not lead out of the allowed directories.
        let resolved = resolved.canonicalize().unwrap_or(resolved);
        let inside = dirs
            .iter()
            .any(|d| d.canonicalize().is_ok_and(|d| resolved.starts_with(&d)));
        if inside { Ok(resolved) } else { Err(refuse()) }
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

fn no_project() -> ToolError {
    ToolError::new(
        "no project is open; call project_open or project_create first (or start the server \
         with a project file)",
    )
}

type Job = Box<dyn FnOnce(&mut Host) + Send>;

/// A handle to the host thread. Cloning it shares the thread.
#[derive(Clone)]
pub struct HostHandle {
    jobs: mpsc::Sender<Job>,
}

impl HostHandle {
    /// Starts the host thread and opens the bound project.
    ///
    /// # Errors
    ///
    /// Fails when the bound project cannot be opened or the thread cannot
    /// start.
    pub fn start(config: ServerConfig) -> Result<Self, String> {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel::<Result<(), String>>();
        std::thread::Builder::new()
            .name("oa-mcp-host".to_owned())
            .spawn(move || {
                let mut host = match Host::new(config) {
                    Ok(host) => {
                        let _ = ready.send(Ok(()));
                        host
                    }
                    Err(e) => {
                        let _ = ready.send(Err(e));
                        return;
                    }
                };
                while let Ok(job) = inbox.recv() {
                    job(&mut host);
                }
            })
            .map_err(|e| format!("cannot start the project thread: {e}"))?;
        started
            .recv()
            .map_err(|_| "the project thread stopped while starting".to_owned())??;
        Ok(Self { jobs })
    }

    /// Runs `job` on the host thread and returns its result.
    ///
    /// # Errors
    ///
    /// Fails when the host thread has stopped.
    pub async fn run<R: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Host) -> R + Send + 'static,
    ) -> ToolResult<R> {
        let (reply, result) = tokio::sync::oneshot::channel();
        self.jobs
            .send(Box::new(move |host: &mut Host| {
                let _ = reply.send(job(host));
            }))
            .map_err(|_| ToolError::new("the project thread has stopped"))?;
        result
            .await
            .map_err(|_| ToolError::new("the project thread stopped during the call"))
    }

    /// Runs `job` on the host thread, blocking the calling thread.
    ///
    /// # Errors
    ///
    /// Fails when the host thread has stopped.
    pub fn run_blocking<R: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Host) -> R + Send + 'static,
    ) -> ToolResult<R> {
        let (reply, result) = mpsc::channel();
        self.jobs
            .send(Box::new(move |host: &mut Host| {
                let _ = reply.send(job(host));
            }))
            .map_err(|_| ToolError::new("the project thread has stopped"))?;
        result
            .recv()
            .map_err(|_| ToolError::new("the project thread stopped during the call"))
    }
}
