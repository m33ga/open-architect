//! The project host: where tool calls run.
//!
//! An `oa-app` session holds a SQLite connection, which cannot be shared
//! between threads, and writes must be serialised anyway (FR-MCP-009). The
//! session therefore lives on one thread; transports send that thread jobs
//! through a [`HostHandle`] and await their results.
//!
//! Two kinds of thread own a session:
//!
//! - the headless host of `open-architect mcp` ([`HostHandle::start`]),
//!   whose [`Headless`] workspace opens and creates project files itself;
//! - the desktop application's session thread, which runs the same jobs
//!   against the project the user has open ([`HostHandle::with_executor`]),
//!   so agent edits appear in the window and land in its undo history.
//!
//! A job sees the session through a [`Host`]: the [`Workspace`] that owns
//! the session, the server configuration and the renderer.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;

use oa_app::{Command, OpenMode, Outcome, Queries, Session};
use oa_render::Renderer;
use oa_text::FontDb;
use serde::Serialize;

use crate::config::{Fonts, ServerConfig};
use crate::error::{ToolError, ToolResult};

/// Prefix of the undo step names of MCP writes (FR-MCP-049).
pub const STEP_PREFIX: &str = "MCP: ";

/// What the user sees in the desktop application (live mode).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Selection {
    /// The diagram in front, when one is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagram: Option<String>,
    /// GUIDs of the selected elements.
    pub elements: Vec<String>,
    /// GUIDs of the selected connectors.
    pub connectors: Vec<String>,
}

/// The window side of live mode (FR-MCP-031, FR-MCP-075): implemented by
/// the desktop application.
pub trait Live {
    /// The diagram in front and the selection.
    ///
    /// # Errors
    ///
    /// Fails when the window cannot be asked.
    fn selection(&mut self) -> ToolResult<Selection>;

    /// Brings `diagram` (a GUID) to the front and selects the elements and
    /// connectors (GUIDs) on it.
    ///
    /// # Errors
    ///
    /// Fails when the window cannot be told.
    fn open_diagram(
        &mut self,
        diagram: &str,
        elements: &[String],
        connectors: &[String],
    ) -> ToolResult<()>;
}

/// The owner of the open project.
pub trait Workspace {
    /// The open project.
    fn session(&self) -> Option<&Session>;

    /// The open project, for writing.
    fn session_mut(&mut self) -> Option<&mut Session>;

    /// Opens (or with `create`, creates) the project file `path`, already
    /// checked against the configuration, replacing the open one.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be opened, or the workspace does not
    /// open files for agents (the desktop application).
    fn open(&mut self, path: &Path, create: bool, read_only: bool) -> ToolResult<()>;

    /// The window, in live mode.
    fn live(&mut self) -> Option<&mut dyn Live> {
        None
    }
}

/// The workspace of the headless server: it owns its session.
#[derive(Default)]
pub struct Headless {
    session: Option<Session>,
    renderer: Option<Arc<Renderer>>,
}

impl Workspace for Headless {
    fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    fn session_mut(&mut self) -> Option<&mut Session> {
        self.session.as_mut()
    }

    fn open(&mut self, path: &Path, create: bool, read_only: bool) -> ToolResult<()> {
        // Release the current project before opening another one.
        self.session = None;
        let mode = if read_only {
            OpenMode::ReadOnly
        } else {
            OpenMode::ReadWrite
        };
        let mut session = if create {
            Session::create(path)
        } else {
            Session::open(path, mode)
        }
        .map_err(|e| ToolError::new(format!("{}: {e}", path.display())))?;
        session.set_renderer(self.renderer.clone());
        self.session = Some(session);
        Ok(())
    }
}

/// The view of a project a job gets.
pub struct Host<'a> {
    workspace: &'a mut dyn Workspace,
    config: &'a ServerConfig,
    renderer: &'a Arc<Renderer>,
}

impl<'a> Host<'a> {
    /// A view over `workspace`.
    pub fn new(
        workspace: &'a mut dyn Workspace,
        config: &'a ServerConfig,
        renderer: &'a Arc<Renderer>,
    ) -> Self {
        Self {
            workspace,
            config,
            renderer,
        }
    }

    /// The configuration.
    pub fn config(&self) -> &ServerConfig {
        self.config
    }

    /// The renderer of images returned to clients.
    pub fn renderer(&self) -> &Renderer {
        self.renderer
    }

    /// The open project.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn session(&self) -> ToolResult<&Session> {
        self.workspace.session().ok_or_else(no_project)
    }

    /// The open project, for writing.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn session_mut(&mut self) -> ToolResult<&mut Session> {
        self.workspace.session_mut().ok_or_else(no_project)
    }

    /// Queries over the open project.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn query(&self) -> ToolResult<Queries<'_>> {
        Ok(self.session()?.query())
    }

    /// The window, in live mode.
    ///
    /// # Errors
    ///
    /// Fails, saying what to do instead, in headless mode.
    pub fn live(&mut self) -> ToolResult<&mut dyn Live> {
        self.workspace.live().ok_or_else(|| {
            ToolError::new(
                "this works only while the Open Architect application has the project open \
                 (live mode); this server runs headless. Use diagram_render to see a diagram",
            )
        })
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
            && self.workspace.session().is_some()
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
        let read_only = self.config.access.is_read_only();
        self.workspace.open(&path, create, read_only)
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
        if let Some(session) = self.workspace.session()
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

pub(crate) fn no_project() -> ToolError {
    ToolError::new(
        "no project is open; call project_open or project_create first (or start the server \
         with a project file)",
    )
}

/// The renderer of a configuration's fonts.
pub fn renderer_for(fonts: Fonts) -> Arc<Renderer> {
    Arc::new(Renderer::new(match fonts {
        Fonts::Installed => FontDb::with_installed_fonts(),
        Fonts::Bundled => FontDb::bundled(),
    }))
}

/// A unit of work for the thread that owns the session.
pub type Job = Box<dyn FnOnce(&mut Host<'_>) + Send>;

/// Runs jobs on the thread that owns the session, one after another.
pub trait Executor: Send + Sync {
    /// Queues `job`.
    ///
    /// # Errors
    ///
    /// Fails when the thread has stopped.
    fn submit(&self, job: Job) -> ToolResult<()>;
}

/// The headless host thread.
struct HeadlessExecutor {
    jobs: std::sync::Mutex<mpsc::Sender<Job>>,
}

impl Executor for HeadlessExecutor {
    fn submit(&self, job: Job) -> ToolResult<()> {
        self.jobs
            .lock()
            .map_err(|_| ToolError::new("the project thread has stopped"))?
            .send(job)
            .map_err(|_| ToolError::new("the project thread has stopped"))
    }
}

/// A handle to the thread that owns the project. Cloning it shares the
/// thread.
#[derive(Clone)]
pub struct HostHandle {
    executor: Arc<dyn Executor>,
}

impl HostHandle {
    /// Starts a headless host thread and opens the bound project.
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
                let renderer = renderer_for(config.fonts);
                let mut workspace = Headless {
                    session: None,
                    renderer: Some(renderer.clone()),
                };
                if let Some(path) = config.project.clone() {
                    let create = !path.exists() && config.create;
                    let read_only = config.access.is_read_only();
                    if let Err(e) = workspace.open(&path, create, read_only) {
                        let _ = ready.send(Err(format!("cannot open {e}")));
                        return;
                    }
                }
                let _ = ready.send(Ok(()));
                while let Ok(job) = inbox.recv() {
                    let mut host = Host::new(&mut workspace, &config, &renderer);
                    job(&mut host);
                }
            })
            .map_err(|e| format!("cannot start the project thread: {e}"))?;
        started
            .recv()
            .map_err(|_| "the project thread stopped while starting".to_owned())??;
        Ok(Self::with_executor(Arc::new(HeadlessExecutor {
            jobs: std::sync::Mutex::new(jobs),
        })))
    }

    /// A handle that runs jobs through another host, such as the desktop
    /// application's session thread.
    pub fn with_executor(executor: Arc<dyn Executor>) -> Self {
        Self { executor }
    }

    /// Runs `job` on the host thread and returns its result.
    ///
    /// # Errors
    ///
    /// Fails when the host thread has stopped.
    pub async fn run<R: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Host<'_>) -> R + Send + 'static,
    ) -> ToolResult<R> {
        let (reply, result) = tokio::sync::oneshot::channel();
        self.executor.submit(Box::new(move |host: &mut Host<'_>| {
            let _ = reply.send(job(host));
        }))?;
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
        job: impl FnOnce(&mut Host<'_>) -> R + Send + 'static,
    ) -> ToolResult<R> {
        let (reply, result) = mpsc::channel();
        self.executor.submit(Box::new(move |host: &mut Host<'_>| {
            let _ = reply.send(job(host));
        }))?;
        result
            .recv()
            .map_err(|_| ToolError::new("the project thread stopped during the call"))
    }
}
