//! Agents: the MCP server hosted by the desktop application (FR-MCP-003,
//! FR-MCP-004, FR-MCP-006, FR-MCP-007, FR-MCP-014, FR-MCP-031, FR-MCP-075,
//! FR-MCP-100, FR-MCP-101, FR-MCP-103, FR-MCP-104; decision 0010).
//!
//! While the user has agent connections switched on, the application
//! serves the same `oa-mcp` server over Streamable HTTP on loopback
//! (`http://127.0.0.1:<port>/mcp`, default port 7421) with the
//! installation's bearer token, plus the private protocol that
//! `open-architect mcp` forwards to. Every tool call runs as a job on the
//! session thread of the window that has the project open, through the
//! same command layer as the user's own edits: changes appear in the window
//! at once and land in its undo history as `MCP: ...` steps.
//!
//! The Agents panel reads [`AgentsStatus`] and the activity log, connects
//! clients ([`ConnectInfo`]), answers confirmation requests, and reverts
//! an agent's changes.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands take their arguments and state by value"
)]

use std::collections::HashMap;
use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oa_mcp::bridge::{self, Bridge, Endpoint, Status};
use oa_mcp::connect::{self, Client, Launch, SERVER_NAME, Scope};
use oa_mcp::host::{Executor, Host, HostHandle, Job, Live, Selection, Workspace as McpWorkspace};
use oa_mcp::{
    AccessLevel, Activity, ActivityLog, Confirmer, Fonts, OaServer, ServerConfig, ToolError,
    ToolResult,
};
use oa_render::Renderer;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::project::{BridgeError, BridgeErrorKind, BridgeResult, Hosts, ProjectHost, Workspace};

/// Event with every finished agent call ([`ActivityEntry`]).
pub const ACTIVITY: &str = "agents://activity";
/// Event whenever [`AgentsStatus`] may have changed.
pub const STATUS: &str = "agents://status";
/// Event asking the window to confirm a destructive call
/// ([`ConfirmRequest`]).
pub const CONFIRM: &str = "agents://confirm";
/// Event asking the window to show a diagram ([`OpenDiagram`]).
pub const OPEN_DIAGRAM: &str = "agents://open-diagram";

/// How long a confirmation waits for the user.
const CONFIRM_TIMEOUT: Duration = Duration::from_secs(120);

/// What agents may do with a project (FR-MCP-100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum AgentAccess {
    /// Agents see nothing of this project.
    Off,
    /// Agents may read only.
    ReadOnly,
    /// Agents may read and change, deletions without asking.
    ReadWrite,
    /// Agents may read and change; deletions are confirmed here (default).
    #[default]
    ConfirmDestructive,
}

impl AgentAccess {
    fn level(self) -> AccessLevel {
        match self {
            Self::Off | Self::ReadOnly => AccessLevel::ReadOnly,
            Self::ReadWrite => AccessLevel::ReadWrite,
            Self::ConfirmDestructive => AccessLevel::ConfirmDestructive,
        }
    }
}

/// The persisted settings (`settings.json` in the agents directory).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Off until the user switches it on (FR-MCP-007).
    enabled: bool,
    port: u16,
    /// Access per project file.
    access: HashMap<String, AgentAccess>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: oa_mcp::http::DEFAULT_PORT,
            access: HashMap::new(),
        }
    }
}

fn key(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_owned())
        .display()
        .to_string()
        .to_lowercase()
}

/// The running server.
struct Running {
    port: u16,
    shutdown: tokio::sync::watch::Sender<bool>,
    endpoint: Endpoint,
}

/// The state of the agent connection, shared by every window.
pub struct Agents {
    dir: Option<PathBuf>,
    settings: Mutex<Settings>,
    running: Mutex<Option<Running>>,
    error: Mutex<Option<String>>,
    activity: ActivityLog,
    busy: Arc<AtomicUsize>,
    /// Window labels, the one used last first.
    focus: Mutex<Vec<String>>,
    /// The selection each window reported (live mode).
    selections: Mutex<HashMap<String, Selection>>,
    pending: Mutex<HashMap<u32, tokio::sync::oneshot::Sender<bool>>>,
    next_question: AtomicUsize,
    renderer: Mutex<Option<Arc<Renderer>>>,
}

impl Agents {
    /// The state, reading the settings from the agents directory.
    pub fn new() -> Self {
        let dir = bridge::agents_dir();
        let settings = dir
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join("settings.json")).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            dir,
            settings: Mutex::new(settings),
            running: Mutex::new(None),
            error: Mutex::new(None),
            activity: ActivityLog::new(false),
            busy: Arc::default(),
            focus: Mutex::new(Vec::new()),
            selections: Mutex::new(HashMap::new()),
            pending: Mutex::new(HashMap::new()),
            next_question: AtomicUsize::new(1),
            renderer: Mutex::new(None),
        }
    }

    fn settings(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn save(&self, change: impl FnOnce(&mut Settings)) -> BridgeResult<()> {
        let text = {
            let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
            change(&mut settings);
            serde_json::to_string_pretty(&*settings).unwrap_or_default()
        };
        let dir = self.dir()?;
        bridge::write_private(&dir.join("settings.json"), &text).map_err(|e| {
            BridgeError::new(
                BridgeErrorKind::Storage,
                format!(
                    "The agent settings cannot be saved in {}: {e}.",
                    dir.display()
                ),
            )
        })
    }

    fn dir(&self) -> BridgeResult<PathBuf> {
        self.dir.clone().ok_or_else(|| {
            BridgeError::new(
                BridgeErrorKind::Internal,
                "The folder for agent settings cannot be found (no user profile folder).",
            )
        })
    }

    fn access_of(&self, project: &Path) -> AgentAccess {
        self.settings()
            .access
            .get(&key(project))
            .copied()
            .unwrap_or_default()
    }

    fn renderer(&self) -> Arc<Renderer> {
        let mut slot = self.renderer.lock().unwrap_or_else(PoisonError::into_inner);
        slot.get_or_insert_with(|| oa_mcp::host::renderer_for(Fonts::Installed))
            .clone()
    }

    /// Records that `label` was used last.
    fn focused(&self, label: &str) {
        let mut focus = self.focus.lock().unwrap_or_else(PoisonError::into_inner);
        focus.retain(|l| l != label);
        focus.insert(0, label.to_owned());
    }

    fn forget(&self, label: &str) {
        self.focus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|l| l != label);
        self.selections
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(label);
    }
}

impl Default for Agents {
    fn default() -> Self {
        Self::new()
    }
}

/// The project open in a window, asked on its session thread.
fn project_of(host: &ProjectHost) -> Option<PathBuf> {
    host.actor
        .call(|ws: &mut Workspace| ws.open_project().map(|p| PathBuf::from(&p.info.path)))
        .ok()
        .flatten()
}

/// Which window a server works on.
#[derive(Debug, Clone)]
enum Target {
    /// The window the user used last that has a project open.
    Active,
    /// The window that has this project open.
    Project(PathBuf),
}

/// Finds the window of `target`: its label, host and project file.
fn resolve(app: &AppHandle, target: &Target) -> Option<(String, Arc<ProjectHost>, PathBuf)> {
    let agents = app.state::<Agents>();
    let hosts = app.state::<Hosts>();
    let mut labels = agents
        .focus
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    for label in app.webview_windows().keys() {
        if !labels.contains(label) {
            labels.push(label.clone());
        }
    }
    labels.into_iter().find_map(|label| {
        let host = hosts.of(&label);
        let path = project_of(&host)?;
        match target {
            Target::Project(wanted) if key(wanted) != key(&path) => None,
            _ => Some((label, host, path)),
        }
    })
}

/// The open projects, the active one first.
fn open_projects(app: &AppHandle) -> Status {
    let active = resolve(app, &Target::Active).map(|(_, _, p)| p.display().to_string());
    let hosts = app.state::<Hosts>();
    let mut projects: Vec<String> = app
        .webview_windows()
        .keys()
        .filter_map(|label| project_of(&hosts.of(label)))
        .map(|p| p.display().to_string())
        .collect();
    projects.dedup();
    Status {
        version: oa_app::AppInfo::current().version.to_owned(),
        projects,
        active,
    }
}

/// The window side of live mode.
struct LiveWindow {
    app: AppHandle,
    label: String,
}

/// Payload of [`OPEN_DIAGRAM`].
#[derive(Debug, Clone, Serialize, TS)]
pub struct OpenDiagram {
    /// The diagram GUID.
    pub diagram: String,
    /// Element GUIDs to select.
    pub elements: Vec<String>,
    /// Connector GUIDs to select.
    pub connectors: Vec<String>,
}

impl Live for LiveWindow {
    fn selection(&mut self) -> ToolResult<Selection> {
        let agents = self.app.state::<Agents>();
        let selections = agents
            .selections
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Ok(selections.get(&self.label).cloned().unwrap_or_default())
    }

    fn open_diagram(
        &mut self,
        diagram: &str,
        elements: &[String],
        connectors: &[String],
    ) -> ToolResult<()> {
        self.app
            .emit_to(
                self.label.as_str(),
                OPEN_DIAGRAM,
                OpenDiagram {
                    diagram: diagram.to_owned(),
                    elements: elements.to_vec(),
                    connectors: connectors.to_vec(),
                },
            )
            .map_err(|e| ToolError::new(format!("the window cannot be told: {e}")))
    }
}

/// The desktop session seen as an `oa-mcp` workspace.
struct DesktopWorkspace<'a> {
    workspace: &'a mut Workspace,
    live: LiveWindow,
}

impl McpWorkspace for DesktopWorkspace<'_> {
    fn session(&self) -> Option<&oa_app::Session> {
        self.workspace.open_project().map(|p| &p.session)
    }

    fn session_mut(&mut self) -> Option<&mut oa_app::Session> {
        self.workspace.project().ok().map(|p| &mut p.session)
    }

    fn open(&mut self, _path: &Path, _create: bool, _read_only: bool) -> ToolResult<()> {
        Err(ToolError::new(
            "the agent works on the project open in Open Architect; the user opens and creates \
             projects there",
        ))
    }

    fn live(&mut self) -> Option<&mut dyn Live> {
        Some(&mut self.live)
    }
}

/// Runs jobs on the session thread of the target window.
struct DesktopExecutor {
    app: AppHandle,
    target: Target,
}

impl Executor for DesktopExecutor {
    fn submit(&self, job: Job) -> ToolResult<()> {
        let (label, host, path) = resolve(&self.app, &self.target).ok_or_else(|| {
            ToolError::new(match &self.target {
                Target::Active => {
                    "no project is open in Open Architect; ask the user to open one".to_owned()
                }
                Target::Project(p) => format!(
                    "{} is no longer open in Open Architect; ask the user to open it again",
                    p.display()
                ),
            })
        })?;
        let agents = self.app.state::<Agents>();
        let access = agents.access_of(&path);
        if access == AgentAccess::Off {
            return Err(ToolError::new(
                "the user has switched agents off for this project in Open Architect",
            ));
        }
        let config = ServerConfig {
            project: Some(path),
            create: false,
            access: access.level(),
            allowed_dirs: Vec::new(),
            fonts: Fonts::Installed,
        };
        let renderer = agents.renderer();
        let busy = agents.busy.clone();
        let app = self.app.clone();
        busy.fetch_add(1, Ordering::SeqCst);
        let _ = app.emit(STATUS, ());
        tauri::async_runtime::spawn_blocking(move || {
            let live = LiveWindow {
                app: app.clone(),
                label,
            };
            // A job the session thread cannot run (it stopped) is dropped,
            // and its caller learns that the thread stopped.
            let _ = host.actor.call(move |ws: &mut Workspace| {
                let mut workspace = DesktopWorkspace {
                    workspace: ws,
                    live,
                };
                let mut host = Host::new(&mut workspace, &config, &renderer);
                job(&mut host);
            });
            busy.fetch_sub(1, Ordering::SeqCst);
            let _ = app.emit(STATUS, ());
        });
        Ok(())
    }
}

/// Payload of [`CONFIRM`].
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConfirmRequest {
    /// Identifies the question in [`agents_confirm`].
    pub id: u32,
    /// The client asking.
    pub client: String,
    /// What the agent wants to do.
    pub message: String,
}

/// Asks the user in the application (FR-MCP-101, live mode).
struct AppConfirmer {
    app: AppHandle,
}

impl Confirmer for AppConfirmer {
    fn confirm(&self, client: &str, message: &str) -> Pin<Box<dyn Future<Output = bool> + Send>> {
        let agents = self.app.state::<Agents>();
        let id =
            u32::try_from(agents.next_question.fetch_add(1, Ordering::SeqCst)).unwrap_or(u32::MAX);
        let (tx, rx) = tokio::sync::oneshot::channel();
        agents
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, tx);
        let request = ConfirmRequest {
            id,
            client: client.to_owned(),
            message: message.to_owned(),
        };
        let sent = self.app.emit(CONFIRM, request).is_ok();
        let app = self.app.clone();
        Box::pin(async move {
            let answer = if sent {
                tokio::time::timeout(CONFIRM_TIMEOUT, rx)
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(false)
            } else {
                false
            };
            app.state::<Agents>()
                .pending
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&id);
            answer
        })
    }
}

fn server(app: &AppHandle, target: Target) -> OaServer {
    let access = {
        let app = app.clone();
        let target = target.clone();
        Arc::new(move || {
            resolve(&app, &target).map_or(AccessLevel::ReadOnly, |(_, _, path)| {
                app.state::<Agents>().access_of(&path).level()
            })
        })
    };
    OaServer::hosted(
        HostHandle::with_executor(Arc::new(DesktopExecutor {
            app: app.clone(),
            target,
        })),
        access,
        app.state::<Agents>().activity.clone(),
        Some(Arc::new(AppConfirmer { app: app.clone() })),
    )
}

/// The private protocol of `open-architect mcp`.
struct AppBridge {
    app: AppHandle,
}

impl Bridge for AppBridge {
    fn status(&self) -> Status {
        open_projects(&self.app)
    }

    fn server(&self, project: Option<&Path>) -> Result<OaServer, String> {
        let target = match project {
            Some(p) => {
                if resolve(&self.app, &Target::Project(p.to_owned())).is_none() {
                    return Err(format!(
                        "{} is not open in Open Architect; ask the user to open it",
                        p.display()
                    ));
                }
                Target::Project(p.to_owned())
            }
            None => Target::Active,
        };
        Ok(server(&self.app, target))
    }
}

/// Starts or stops the server to match the settings.
fn apply(app: &AppHandle) {
    let agents = app.state::<Agents>();
    let settings = agents.settings();
    let mut running = agents
        .running
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let wanted = settings.enabled.then_some(settings.port);
    if running.as_ref().map(|r| r.port) == wanted {
        return;
    }
    if let Some(old) = running.take() {
        let _ = old.shutdown.send(true);
        if let Some(dir) = &agents.dir {
            old.endpoint.remove(dir);
        }
    }
    *agents.error.lock().unwrap_or_else(PoisonError::into_inner) = None;
    let Some(port) = wanted else {
        let _ = app.emit(STATUS, ());
        return;
    };
    let token = match agents.dir.as_deref().map(bridge::installation_token) {
        Some(Ok(token)) => token,
        Some(Err(e)) => return fail(app, format!("The agent token cannot be stored: {e}.")),
        None => {
            return fail(
                app,
                "The folder for agent settings cannot be found.".to_owned(),
            );
        }
    };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    // Bound here, synchronously, so a port in use is reported at once;
    // always loopback (FR-MCP-007). Commands may run inside the async
    // runtime, where blocking on a future is not allowed.
    let bound = std::net::TcpListener::bind(address).and_then(|l| {
        l.set_nonblocking(true)?;
        Ok(l)
    });
    let listener = match bound {
        Ok(listener) => listener,
        Err(e) => {
            return fail(
                app,
                format!(
                    "Port {port} cannot be used ({e}). Another program may use it; choose \
                     another port."
                ),
            );
        }
    };
    let endpoint = Endpoint {
        port,
        pid: std::process::id(),
        version: oa_app::AppInfo::current().version.to_owned(),
    };
    if let Some(dir) = &agents.dir
        && let Err(e) = endpoint.write(dir)
    {
        return fail(app, format!("The agent endpoint cannot be recorded: {e}."));
    }
    let (shutdown, stopped) = tokio::sync::watch::channel(false);
    let mcp = server(app, Target::Active);
    let bridge: Arc<dyn Bridge> = Arc::new(AppBridge { app: app.clone() });
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        let served = match tokio::net::TcpListener::from_std(listener) {
            Ok(listener) => oa_mcp::http::serve(mcp, Some(bridge), listener, token, stopped).await,
            Err(e) => Err(e),
        };
        if let Err(e) = served {
            fail(&app2, format!("The agent connection stopped: {e}."));
        }
    });
    *running = Some(Running {
        port,
        shutdown,
        endpoint,
    });
    drop(running);
    let _ = app.emit(STATUS, ());
}

fn fail(app: &AppHandle, message: String) {
    *app.state::<Agents>()
        .error
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(message);
    let _ = app.emit(STATUS, ());
}

/// Starts serving when the user switched agents on in an earlier session,
/// and forwards activity to the windows.
pub fn start(app: &AppHandle) {
    let agents = app.state::<Agents>();
    let emitter = app.clone();
    agents.activity.listen(move |activity| {
        let _ = emitter.emit(ACTIVITY, ActivityEntry::from(activity));
    });
    apply(app);
}

/// Stops serving and removes the endpoint record (on exit).
pub fn stop(app: &AppHandle) {
    let agents = app.state::<Agents>();
    if let Some(old) = agents
        .running
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    {
        let _ = old.shutdown.send(true);
        if let Some(dir) = &agents.dir {
            old.endpoint.remove(dir);
        }
    }
}

/// Follows a window's focus, so agents work on the project the user used
/// last, and forgets the window when it closes.
pub fn attach(window: &tauri::WebviewWindow) {
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    app.state::<Agents>().focused(&label);
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::Focused(true) => app.state::<Agents>().focused(&label),
        tauri::WindowEvent::Destroyed => app.state::<Agents>().forget(&label),
        _ => {}
    });
}

// ------------------------------------------------------------- commands

/// A client seen recently.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecentClient {
    /// The name the client gave.
    pub name: String,
    /// Its last call, milliseconds since the Unix epoch.
    pub last_seen: f64,
    /// Calls in the log.
    pub calls: u32,
}

/// The agent connection as the Agents panel shows it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentsStatus {
    /// The user switched agent connections on.
    pub enabled: bool,
    /// The server listens.
    pub running: bool,
    /// The port it listens on, or will.
    pub port: u16,
    /// `http://127.0.0.1:<port>/mcp`.
    pub url: String,
    /// Why it does not run, when it should.
    pub error: Option<String>,
    /// Calls running now.
    pub busy: u32,
    /// The window's project, when one is open.
    pub project: Option<String>,
    /// What agents may do with it.
    pub access: AgentAccess,
    /// Clients that called in the last 30 minutes, latest first.
    pub clients: Vec<RecentClient>,
    /// Consecutive agent steps at the top of the window's undo history.
    pub revertible: u32,
}

/// One entry of the activity log, for the panel.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    /// Sequence number.
    pub seq: f64,
    /// Start, milliseconds since the Unix epoch.
    pub time: f64,
    /// Client name.
    pub client: String,
    /// Tool.
    pub tool: String,
    /// Arguments, shortened.
    pub arguments: String,
    /// The call succeeded.
    pub ok: bool,
    /// Why it failed.
    pub error: Option<String>,
    /// Duration in milliseconds.
    pub millis: f64,
    /// Elements created or changed (GUIDs).
    pub elements: Vec<String>,
    /// Connectors created or changed (GUIDs).
    pub connectors: Vec<String>,
    /// Diagrams created or changed (GUIDs).
    pub diagrams: Vec<String>,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "times and counts stay far below 2^53"
)]
impl From<&Activity> for ActivityEntry {
    fn from(a: &Activity) -> Self {
        let of = |kind: &str| -> Vec<String> {
            a.items
                .iter()
                .filter(|i| i.kind == kind)
                .map(|i| i.id.clone())
                .collect()
        };
        Self {
            seq: a.seq as f64,
            time: a.time as f64,
            client: a.client.clone(),
            tool: a.tool.clone(),
            arguments: a.arguments.clone(),
            ok: a.ok,
            error: a.error.clone(),
            millis: a.millis as f64,
            elements: of("element"),
            connectors: of("connector"),
            diagrams: of("diagram"),
        }
    }
}

type AgentsState<'a> = tauri::State<'a, Agents>;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[expect(clippy::cast_precision_loss, reason = "times stay far below 2^53")]
fn recent_clients(activity: &[Activity]) -> Vec<RecentClient> {
    let since = now_ms().saturating_sub(30 * 60 * 1000);
    let mut clients: Vec<RecentClient> = Vec::new();
    for a in activity.iter().filter(|a| a.time >= since) {
        let name = if a.client.is_empty() {
            "Unnamed client".to_owned()
        } else {
            a.client.clone()
        };
        match clients.iter_mut().find(|c| c.name == name) {
            Some(c) => {
                c.last_seen = c.last_seen.max(a.time as f64);
                c.calls += 1;
            }
            None => clients.push(RecentClient {
                name,
                last_seen: a.time as f64,
                calls: 1,
            }),
        }
    }
    clients.sort_by(|a, b| b.last_seen.total_cmp(&a.last_seen));
    clients
}

fn agent_steps(names: &[String]) -> u32 {
    u32::try_from(
        names
            .iter()
            .take_while(|n| n.starts_with(oa_mcp::host::STEP_PREFIX))
            .count(),
    )
    .unwrap_or(u32::MAX)
}

fn status_of(agents: &Agents, host: &ProjectHost) -> AgentsStatus {
    let settings = agents.settings();
    let running = agents
        .running
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some();
    let (project, revertible) = host
        .actor
        .call(|ws: &mut Workspace| {
            ws.open_project()
                .map(|p| (p.info.path.clone(), agent_steps(&p.session.undo_names())))
        })
        .ok()
        .flatten()
        .map_or((None, 0), |(p, n)| (Some(p), n));
    AgentsStatus {
        enabled: settings.enabled,
        running,
        port: settings.port,
        url: format!("http://127.0.0.1:{}{}", settings.port, oa_mcp::http::PATH),
        error: agents
            .error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
        busy: u32::try_from(agents.busy.load(Ordering::SeqCst)).unwrap_or(u32::MAX),
        access: project
            .as_deref()
            .map_or_else(AgentAccess::default, |p| agents.access_of(Path::new(p))),
        project,
        clients: recent_clients(&agents.activity.entries()),
        revertible,
    }
}

/// The agent connection seen from this window.
#[tauri::command(async)]
pub fn agents_status(
    window: tauri::Window,
    agents: AgentsState<'_>,
    hosts: tauri::State<'_, Hosts>,
) -> AgentsStatus {
    status_of(&agents, &hosts.of(window.label()))
}

/// Switches agent connections on or off, on a port (FR-MCP-007).
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_set_enabled(
    app: AppHandle,
    window: tauri::Window,
    agents: AgentsState<'_>,
    hosts: tauri::State<'_, Hosts>,
    enabled: bool,
    port: u16,
) -> BridgeResult<AgentsStatus> {
    if port < 1024 {
        return Err(BridgeError::new(
            BridgeErrorKind::Invalid,
            "Choose a port from 1024 to 65535.",
        ));
    }
    agents.save(|s| {
        s.enabled = enabled;
        s.port = port;
    })?;
    apply(&app);
    Ok(status_of(&agents, &hosts.of(window.label())))
}

/// Sets what agents may do with the window's project (FR-MCP-100).
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_set_access(
    app: AppHandle,
    window: tauri::Window,
    agents: AgentsState<'_>,
    hosts: tauri::State<'_, Hosts>,
    access: AgentAccess,
) -> BridgeResult<AgentsStatus> {
    let host = hosts.of(window.label());
    let path = project_of(&host).ok_or_else(BridgeError::no_project)?;
    agents.save(|s| {
        s.access.insert(key(&path), access);
    })?;
    let _ = app.emit(STATUS, ());
    Ok(status_of(&agents, &host))
}

/// The activity log, oldest first (FR-MCP-103).
#[tauri::command(async)]
pub fn agents_activity(agents: AgentsState<'_>) -> Vec<ActivityEntry> {
    agents
        .activity
        .entries()
        .iter()
        .map(ActivityEntry::from)
        .collect()
}

/// Clears the activity log.
#[tauri::command(async)]
pub fn agents_clear_activity(app: AppHandle, agents: AgentsState<'_>) {
    agents.activity.clear();
    let _ = app.emit(STATUS, ());
}

/// The window's selection, reported by the window for `selection_get`.
#[tauri::command(async)]
pub fn agents_selection(
    window: tauri::Window,
    agents: AgentsState<'_>,
    diagram: Option<String>,
    elements: Vec<String>,
    connectors: Vec<String>,
) {
    agents
        .selections
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(
            window.label().to_owned(),
            Selection {
                diagram,
                elements,
                connectors,
            },
        );
}

/// The user's answer to a confirmation request.
#[tauri::command(async)]
pub fn agents_confirm(agents: AgentsState<'_>, id: u32, allow: bool) {
    if let Some(answer) = agents
        .pending
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&id)
    {
        let _ = answer.send(allow);
    }
}

/// What reverting did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Reverted {
    /// Agent steps undone.
    pub steps: u32,
    /// Agent steps left below a step of the user's (they are not undone).
    pub left: u32,
}

/// Undoes the agent steps at the top of the window's undo history
/// (FR-MCP-104): everything the agents did since the user's last own edit.
/// Each step stays redoable.
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_revert(
    app: AppHandle,
    window: tauri::Window,
    hosts: tauri::State<'_, Hosts>,
) -> BridgeResult<Reverted> {
    let reverted = hosts.of(window.label()).actor.call(|ws: &mut Workspace| {
        let project = ws.writable()?;
        let mut steps = 0;
        while agent_steps(&project.session.undo_names()) > 0 {
            project.session.undo()?;
            steps += 1;
        }
        let left = u32::try_from(
            project
                .session
                .undo_names()
                .iter()
                .filter(|n| n.starts_with(oa_mcp::host::STEP_PREFIX))
                .count(),
        )
        .unwrap_or(u32::MAX);
        BridgeResult::Ok(Reverted { steps, left })
    })??;
    let _ = app.emit(STATUS, ());
    Ok(reverted)
}

/// A new installation token; connected HTTP clients must reconnect.
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_reset_token(app: AppHandle, agents: AgentsState<'_>) -> BridgeResult<()> {
    let dir = agents.dir()?;
    bridge::reset_token(&dir).map_err(|e| {
        BridgeError::new(
            BridgeErrorKind::Storage,
            format!("The token cannot be replaced: {e}."),
        )
    })?;
    // Restart with the new token.
    stop(&app);
    apply(&app);
    Ok(())
}

/// How to connect one client (FR-MCP-014).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectInfo {
    /// `claude-code`, `claude-desktop`, `cursor`, `vscode`, `codex` or
    /// `gemini`.
    pub client: String,
    /// The product name.
    pub label: String,
    /// `user` or `project`.
    pub scope: String,
    /// The configuration file that would change.
    pub file: Option<String>,
    /// That file exists now.
    pub exists: bool,
    /// The file's content before.
    pub before: Option<String>,
    /// The file's content after the change, every other entry kept.
    pub after: Option<String>,
    /// The client's own command, for copying.
    pub command: Option<String>,
    /// The entry alone, for copying into the file by hand.
    pub snippet: Option<String>,
    /// The file already has this exact entry.
    pub installed: bool,
    /// Open Architect can make the change itself.
    pub can_install: bool,
    /// How to load the change.
    pub hint: String,
    /// Why the file cannot be changed, when it cannot.
    pub problem: Option<String>,
}

fn client_of(id: &str) -> BridgeResult<Client> {
    Client::from_id(id)
        .ok_or_else(|| BridgeError::new(BridgeErrorKind::Invalid, format!("Unknown client {id}.")))
}

fn scope_of(scope: &str) -> Scope {
    if scope == "project" {
        Scope::Project
    } else {
        Scope::User
    }
}

/// The launch command for `scope`: the user scope follows the project in
/// front (`mcp --app`); the project scope is bound to the window's project
/// and works headless while the application is closed.
fn launch(scope: Scope, project: Option<&Path>) -> BridgeResult<Launch> {
    let exe = std::env::current_exe().map_err(|e| {
        BridgeError::new(
            BridgeErrorKind::Internal,
            format!("The application's own location is unknown: {e}."),
        )
    })?;
    let exe = oa_mcp::launch::absolute(&exe);
    Ok(match (scope, project) {
        (Scope::Project, Some(project)) => Launch::mcp(exe, project, &[]),
        _ => Launch::app(exe, &[]),
    })
}

fn connect_info(client: Client, scope: Scope, project: Option<&Path>) -> BridgeResult<ConnectInfo> {
    let launch = launch(scope, project)?;
    let dir = project
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let how = connect::instructions(
        client,
        scope,
        &launch,
        SERVER_NAME,
        &dir,
        &connect::process_env,
    );
    let entry = launch.entry(client);
    let mut info = ConnectInfo {
        client: client.id().to_owned(),
        label: client.label().to_owned(),
        scope: scope.name().to_owned(),
        file: how.file.as_ref().map(|f| f.display().to_string()),
        exists: how.file.as_ref().is_some_and(|f| f.exists()),
        before: None,
        after: None,
        command: how.command.clone(),
        snippet: how.snippet.clone(),
        installed: false,
        can_install: how.file.is_some() || (client == Client::ClaudeCode && scope == Scope::User),
        hint: how.hint.to_owned(),
        problem: None,
    };
    if scope == Scope::Project && project.is_none() {
        info.can_install = false;
        info.problem = Some("Open a project first: the file goes into its folder.".to_owned());
    }
    if let Some(file) = &how.file {
        match connect::preview(file, client.format(), SERVER_NAME, &entry) {
            Ok((before, merged)) => {
                info.installed = !merged.changed;
                info.before = before;
                info.after = Some(merged.text);
            }
            Err(e) => {
                info.can_install = false;
                info.problem = Some(e);
            }
        }
    }
    Ok(info)
}

fn window_project(window: &tauri::Window, hosts: &Hosts) -> Option<PathBuf> {
    project_of(&hosts.of(window.label()))
}

/// How to connect `client` in `scope`, with the exact change to its file.
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_connect_info(
    window: tauri::Window,
    hosts: tauri::State<'_, Hosts>,
    client: String,
    scope: String,
) -> BridgeResult<ConnectInfo> {
    let project = window_project(&window, &hosts);
    connect_info(client_of(&client)?, scope_of(&scope), project.as_deref())
}

/// What a connection changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Connected {
    /// What happened, for the user.
    pub message: String,
    /// The backup of the previous file.
    pub backup: Option<String>,
}

/// Writes the entry into the client's configuration after a backup
/// (FR-MCP-014).
///
/// # Errors
///
/// Fails, with a message for the user, when the request cannot be carried out.
#[tauri::command(async)]
pub fn agents_connect(
    window: tauri::Window,
    hosts: tauri::State<'_, Hosts>,
    client: String,
    scope: String,
) -> BridgeResult<Connected> {
    let client = client_of(&client)?;
    let scope = scope_of(&scope);
    let project = window_project(&window, &hosts);
    let launch = launch(scope, project.as_deref())?;
    let failed = |e: String| BridgeError::new(BridgeErrorKind::Storage, format!("{e}."));
    if client == Client::ClaudeCode && scope == Scope::User {
        connect::install_claude_code_user(&launch, SERVER_NAME).map_err(failed)?;
        return Ok(Connected {
            message: format!("Added to Claude Code. {}", client.reload_hint()),
            backup: None,
        });
    }
    let info = connect_info(client, scope, project.as_deref())?;
    if let Some(problem) = info.problem {
        return Err(BridgeError::new(BridgeErrorKind::Invalid, problem));
    }
    let file = info.file.map(PathBuf::from).ok_or_else(|| {
        BridgeError::new(
            BridgeErrorKind::Invalid,
            format!(
                "{} has no {} configuration file.",
                client.label(),
                scope.name()
            ),
        )
    })?;
    let done = connect::install(&file, client.format(), SERVER_NAME, &launch.entry(client))
        .map_err(failed)?;
    Ok(Connected {
        message: if done.changed {
            format!(
                "{} {}. {}",
                if done.replaced { "Updated" } else { "Added to" },
                file.display(),
                client.reload_hint()
            )
        } else {
            format!("{} already has this entry.", file.display())
        },
        backup: done.backup.map(|b| b.display().to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::{agent_steps, recent_clients};

    #[test]
    fn only_agent_steps_at_the_top_are_revertible() {
        let names = |n: &[&str]| n.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            agent_steps(&names(&["MCP: A", "MCP: B", "Move", "MCP: C"])),
            2
        );
        assert_eq!(agent_steps(&names(&["Move", "MCP: C"])), 0);
        assert_eq!(agent_steps(&[]), 0);
    }

    #[test]
    fn recent_clients_are_grouped_latest_first() {
        assert_eq!(recent_clients(&[]).len(), 0);
    }
}
