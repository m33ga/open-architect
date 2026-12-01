//! The open project of a window: one `oa-app` session, owned by a worker
//! thread, with the commands that open, create and close project files and
//! the change notifications the user interface refreshes from.
//!
//! A [`oa_app::Session`] is not `Send` (its repository is a trait object),
//! so it lives on a dedicated thread. Tauri commands hand that thread jobs
//! through [`SessionActor::call`] and wait for the answer; the thread runs
//! them one after another, so model changes never interleave.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use oa_app::ModelRead;
use oa_app::{AppError, ChangeEvent, OpenMode, Origin, Session, SessionOptions};
use oa_app::{ChangeKind, ItemRef, ModelChange};
use oa_render::Renderer;
use serde::Serialize;
use ts_rs::TS;

use crate::canvas::ViewCache;

/// Why a project command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BridgeErrorKind {
    /// No project is open.
    NoProject,
    /// The project is open read only.
    ReadOnly,
    /// The file could not be opened or created.
    OpenFailed,
    /// The request breaks a model rule.
    Invalid,
    /// A referenced item does not exist.
    NotFound,
    /// The project storage failed.
    Storage,
    /// An internal failure; the model was not changed.
    Internal,
}

/// A failed project command, with a message that says what happened and
/// what to do next (NFR-104).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct BridgeError {
    /// The failure class.
    pub kind: BridgeErrorKind,
    /// Message for the user.
    pub message: String,
}

impl BridgeError {
    pub(crate) fn new(kind: BridgeErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub(crate) fn no_project() -> Self {
        Self::new(
            BridgeErrorKind::NoProject,
            "No project is open. Open or create a project first.",
        )
    }

    fn internal(message: &str) -> Self {
        Self::new(
            BridgeErrorKind::Internal,
            format!("{message}. Restart the application if this happens again."),
        )
    }
}

/// The first letter upper case, so a command layer message reads as a
/// sentence.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

impl From<AppError> for BridgeError {
    fn from(error: AppError) -> Self {
        let root = error.root();
        let kind = match root {
            AppError::NotFound(_) => BridgeErrorKind::NotFound,
            AppError::Invalid(_) => BridgeErrorKind::Invalid,
            AppError::Repository(_) => BridgeErrorKind::Storage,
            AppError::Panic(_) | AppError::InBatch { .. } => BridgeErrorKind::Internal,
        };
        let message = match root {
            AppError::NotFound(what) => {
                format!(
                    "{} does not exist any more. Refresh the view and try again.",
                    sentence(what).trim_end_matches('.')
                )
            }
            other => sentence(&other.to_string()),
        };
        Self::new(kind, message)
    }
}

impl From<oa_app::RepoError> for BridgeError {
    fn from(error: oa_app::RepoError) -> Self {
        AppError::from(error).into()
    }
}

/// Result of a bridge command.
pub type BridgeResult<T> = Result<T, BridgeError>;

/// The open project as the user interface shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInfo {
    /// Full path of the project file.
    pub path: String,
    /// File name without the folder, for the title bar.
    pub file_name: String,
    /// Name of the first model root.
    pub name: String,
    /// `qea` or `qeax`.
    pub format: String,
    /// Opened read only: no command changes the model.
    pub read_only: bool,
}

/// The undo and redo history of the open project (FR-DGM-047).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct History {
    /// Undoable step names, newest first.
    pub undo: Vec<String>,
    /// Redoable step names, newest first.
    pub redo: Vec<String>,
}

/// What changed, sent to the window after every request that executed,
/// undid or redid steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectChanged {
    /// Model revision after the change; renderings older than it are stale.
    pub revision: u32,
    /// The names of the steps, oldest first.
    pub steps: Vec<String>,
    /// `execute`, `undo` or `redo` of the last step.
    pub origin: String,
    /// Packages, elements, features or diagrams were created, deleted or
    /// changed, so the Browser may show something else.
    pub structure: bool,
    /// The Browser items that were created or changed, with the node they
    /// are listed under now, so the Browser reads again only the levels
    /// that show them; `null` when items were deleted, and every loaded
    /// level must be read again.
    pub browser: Option<Vec<BrowserChange>>,
    /// The history after the change.
    pub history: History,
}

/// A created or changed Browser item and the node it is listed under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct BrowserChange {
    /// GUID of the item.
    pub item: String,
    /// GUID of the package or element it is listed under; `""` for a
    /// model root.
    pub parent: String,
}

/// The Browser items a set of changes touched, or `None` when items were
/// deleted (their place in the tree went with them) or cannot be read.
fn browser_changes(model: &dyn ModelRead, events: &[ChangeEvent]) -> Option<Vec<BrowserChange>> {
    let mut out: Vec<BrowserChange> = Vec::new();
    let package_guid = |id| model.package(id).ok().map(|p| p.guid.to_string());
    let owner_guid = |package, parent: Option<oa_model::ElementId>| match parent {
        Some(e) => model.element(e).ok().map(|e| e.guid.to_string()),
        None => package_guid(package),
    };
    for change in events.iter().flat_map(|e| e.changes.iter()) {
        let tracked = matches!(
            change.item,
            ItemRef::Package { .. }
                | ItemRef::Element { .. }
                | ItemRef::Attribute { .. }
                | ItemRef::Operation { .. }
                | ItemRef::Diagram { .. }
        );
        if !tracked {
            continue;
        }
        if change.kind == ChangeKind::Deleted {
            return None;
        }
        let entry = match change.item {
            ItemRef::Package { id } => {
                let p = model.package(id).ok()?;
                BrowserChange {
                    item: p.guid.to_string(),
                    parent: match p.parent {
                        Some(parent) => package_guid(parent)?,
                        None => String::new(),
                    },
                }
            }
            ItemRef::Element { id } => {
                let e = model.element(id).ok()?;
                BrowserChange {
                    item: e.guid.to_string(),
                    parent: owner_guid(e.package, e.parent)?,
                }
            }
            ItemRef::Attribute { id } => {
                let a = model.attribute(id).ok()?;
                BrowserChange {
                    item: a.guid.to_string(),
                    parent: model.element(a.owner).ok()?.guid.to_string(),
                }
            }
            ItemRef::Operation { id } => {
                let o = model.operation(id).ok()?;
                BrowserChange {
                    item: o.guid.to_string(),
                    parent: model.element(o.owner).ok()?.guid.to_string(),
                }
            }
            ItemRef::Diagram { id } => {
                let d = model.diagram(id).ok()?;
                BrowserChange {
                    item: d.guid.to_string(),
                    parent: owner_guid(d.package, d.parent)?,
                }
            }
            _ => continue,
        };
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    Some(out)
}

/// The state the worker thread owns.
pub struct Workspace {
    open: Option<OpenProject>,
    revision: Arc<Mutex<u32>>,
    /// Change events recorded during the current job.
    pending: Arc<Mutex<Vec<ChangeEvent>>>,
    notify: Option<Notify>,
    /// Measures element content for the sessions this workspace opens.
    renderer: Option<Arc<Renderer>>,
    /// The changes of the latest revisions, oldest first, so a diagram
    /// rendered at an earlier revision is projected again incrementally.
    log: VecDeque<(u32, Vec<ModelChange>)>,
}

/// Revisions whose changes the workspace keeps.
const LOG_LENGTH: usize = 256;

/// An open project.
pub struct OpenProject {
    /// The session.
    pub session: Session,
    /// What the window shows about it.
    pub info: ProjectInfo,
}

impl Workspace {
    /// The open project, without changing anything (the agent host reads
    /// the session through it).
    pub fn open_project(&self) -> Option<&OpenProject> {
        self.open.as_ref()
    }

    /// The open project.
    ///
    /// # Errors
    ///
    /// Fails when no project is open.
    pub fn project(&mut self) -> BridgeResult<&mut OpenProject> {
        self.open.as_mut().ok_or_else(BridgeError::no_project)
    }

    /// The open project, for a command that changes the model.
    ///
    /// # Errors
    ///
    /// Fails when no project is open or it is read only.
    pub fn writable(&mut self) -> BridgeResult<&mut OpenProject> {
        let project = self.project()?;
        if project.info.read_only {
            return Err(BridgeError::new(
                BridgeErrorKind::ReadOnly,
                format!(
                    "{} is open read only. Close it and open it again without \"Read only\" to change it.",
                    project.info.file_name
                ),
            ));
        }
        Ok(project)
    }

    /// The model revision: the number of changes since the project opened.
    pub fn revision(&self) -> u32 {
        *self.revision.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives the projects opened from now on a renderer, so new elements
    /// and automatic layouts take the size their content needs
    /// (FR-VIS-149); the open project gets it too.
    pub fn set_renderer(&mut self, renderer: Arc<Renderer>) {
        if let Some(open) = &mut self.open {
            open.session.set_renderer(Some(Arc::clone(&renderer)));
        }
        self.renderer = Some(renderer);
    }

    /// The changes made after `revision` up to the current one, oldest
    /// first; None when they are not all known (the project was opened
    /// again, or too many changes happened since).
    pub fn changes_since(&self, revision: u32) -> Option<Vec<ModelChange>> {
        let current = self.revision();
        if revision == current {
            return Some(Vec::new());
        }
        let first = self.log.front()?.0;
        if revision.wrapping_add(1) < first || revision > current {
            return None;
        }
        Some(
            self.log
                .iter()
                .filter(|(r, _)| *r > revision)
                .flat_map(|(_, changes)| changes.iter().cloned())
                .collect(),
        )
    }

    /// Whether a project is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Sends one notification for the change events of the last job.
    fn flush(&mut self) {
        let events: Vec<ChangeEvent> =
            std::mem::take(&mut *self.pending.lock().unwrap_or_else(PoisonError::into_inner));
        let revision = self.revision();
        let count = u32::try_from(events.len()).unwrap_or(u32::MAX);
        for (i, event) in (0_u32..).zip(&events) {
            let at = revision.wrapping_sub(count).wrapping_add(i).wrapping_add(1);
            self.log.push_back((at, event.changes.clone()));
            if self.log.len() > LOG_LENGTH {
                self.log.pop_front();
            }
        }
        let (Some(last), Some(notify), Some(project)) =
            (events.last(), self.notify.as_ref(), self.open.as_ref())
        else {
            return;
        };
        let structure = events.iter().flat_map(|e| e.changes.iter()).any(|c| {
            matches!(
                c.item,
                ItemRef::Package { .. }
                    | ItemRef::Element { .. }
                    | ItemRef::Attribute { .. }
                    | ItemRef::Operation { .. }
                    | ItemRef::Diagram { .. }
            )
        });
        notify(ProjectChanged {
            revision: self.revision(),
            steps: events.iter().map(|e| e.step.clone()).collect(),
            origin: match last.origin {
                Origin::Execute => "execute",
                Origin::Undo => "undo",
                Origin::Redo => "redo",
            }
            .to_owned(),
            structure,
            browser: if structure {
                browser_changes(project.session.model(), &events)
            } else {
                Some(Vec::new())
            },
            history: history_of(&project.session),
        });
    }
}

type Job = Box<dyn FnOnce(&mut Workspace) + Send>;

/// Receives the change notifications of the open project.
pub type Notify = Arc<dyn Fn(ProjectChanged) + Send + Sync>;

/// The worker thread that owns the session of one window.
pub struct SessionActor {
    jobs: Mutex<mpsc::Sender<Job>>,
    revision: Arc<Mutex<u32>>,
}

impl SessionActor {
    /// Starts the worker thread.
    ///
    /// # Panics
    ///
    /// Panics when the operating system cannot start a thread.
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let revision = Arc::new(Mutex::new(0));
        let shared = Arc::clone(&revision);
        thread::Builder::new()
            .name("open-architect-session".into())
            .spawn(move || {
                // The session is not `Send`: it is created and used only on
                // this thread.
                let mut workspace = Workspace {
                    open: None,
                    revision: shared,
                    pending: Arc::new(Mutex::new(Vec::new())),
                    notify: None,
                    renderer: None,
                    log: VecDeque::new(),
                };
                for job in rx {
                    job(&mut workspace);
                    workspace.flush();
                }
            })
            .expect("the session thread starts");
        Self {
            jobs: Mutex::new(tx),
            revision,
        }
    }

    /// Runs `job` on the worker thread and returns its result.
    ///
    /// # Errors
    ///
    /// Fails when the worker thread is gone (it panicked).
    pub fn call<R: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Workspace) -> R + Send + 'static,
    ) -> BridgeResult<R> {
        let (tx, rx) = mpsc::channel();
        let wrapped: Job = Box::new(move |workspace| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(workspace)));
            // The caller may have given up waiting; nothing to do then.
            let _ = tx.send(result);
        });
        self.jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(wrapped)
            .map_err(|_| BridgeError::internal("The project worker stopped"))?;
        match rx.recv() {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(_)) => Err(BridgeError::internal(
                "An internal error interrupted the request; the model was not changed",
            )),
            Err(_) => Err(BridgeError::internal("The project worker stopped")),
        }
    }

    /// The current model revision, without waiting for the worker.
    pub fn revision(&self) -> u32 {
        *self.revision.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Everything the shell keeps for one window: the session worker, the
/// geometry of the diagrams it shows and a project to open on start.
pub struct ProjectHost {
    /// The session worker.
    pub actor: SessionActor,
    /// Geometry and scene index of the rendered project diagrams.
    pub views: Arc<ViewCache>,
}

impl Default for ProjectHost {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectHost {
    /// A host with its own worker thread.
    pub fn new() -> Self {
        Self {
            actor: SessionActor::spawn(),
            views: Arc::new(ViewCache::default()),
        }
    }
}

/// The project hosts of every window, by window label (one session per
/// window).
#[derive(Default)]
pub struct Hosts {
    hosts: Mutex<HashMap<String, Arc<ProjectHost>>>,
    /// A project named on the command line, opened by the first window.
    startup: Mutex<Option<PathBuf>>,
}

impl Hosts {
    /// Hosts with a project to open on start.
    pub fn with_startup(path: Option<PathBuf>) -> Self {
        Self {
            hosts: Mutex::new(HashMap::new()),
            startup: Mutex::new(path),
        }
    }

    /// The host of a window, created on first use.
    pub fn of(&self, window: &str) -> Arc<ProjectHost> {
        let mut hosts = self.hosts.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(
            hosts
                .entry(window.to_owned())
                .or_insert_with(|| Arc::new(ProjectHost::new())),
        )
    }

    /// The project named on the command line, once.
    pub fn take_startup(&self) -> Option<PathBuf> {
        self.startup
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .map_or_else(String::new, |e| e.to_string_lossy().to_ascii_lowercase())
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Checks that a path names a project file the application opens.
fn require_project_file(path: &Path) -> BridgeResult<()> {
    match extension(path).as_str() {
        "qea" | "qeax" => Ok(()),
        _ => Err(BridgeError::new(
            BridgeErrorKind::OpenFailed,
            format!(
                "{} is not a project file. Choose a file ending in .qea or .qeax.",
                path.display()
            ),
        )),
    }
}

fn info_of(session: &Session, path: &Path, read_only: bool) -> BridgeResult<ProjectInfo> {
    let info = session.query().project_info()?;
    Ok(ProjectInfo {
        path: path.display().to_string(),
        file_name: path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        ),
        name: info.name,
        format: info.format,
        read_only,
    })
}

fn history_of(session: &Session) -> History {
    History {
        undo: session.undo_names(),
        redo: session.redo_names(),
    }
}

/// A message for a project file that cannot be opened or created.
fn open_error(path: &Path, create: bool, error: &AppError) -> BridgeError {
    use oa_app::RepoError;
    let file = path.display();
    let message = match error.root() {
        AppError::Repository(RepoError::Locked(_)) => {
            format!("{file} is in use by another program. Close it there, or open it read only.")
        }
        AppError::Repository(RepoError::NotARepository(_)) => format!(
            "{file} is not a project file. Choose a project file created by Open Architect or Enterprise Architect."
        ),
        AppError::Repository(RepoError::Io(e)) => format!(
            "{file} cannot be {}: {e}. Check that the folder exists and that you may {} files there.",
            if create { "created" } else { "opened" },
            if create { "write" } else { "read" }
        ),
        other => format!(
            "{file} cannot be {}: {}",
            if create { "created" } else { "opened" },
            sentence(&other.to_string())
        ),
    };
    BridgeError::new(BridgeErrorKind::OpenFailed, message)
}

/// Opens or creates a project in the workspace, replacing any open one.
///
/// # Errors
///
/// Fails, keeping the open project, when the file cannot be opened.
pub fn open(
    workspace: &mut Workspace,
    path: &Path,
    create: bool,
    read_only: bool,
    notify: Notify,
) -> BridgeResult<ProjectInfo> {
    require_project_file(path)?;
    // Opening the project that is already open opens it again, for
    // example read only; the old session must release the file first.
    if workspace
        .open
        .as_ref()
        .is_some_and(|p| same_file(Path::new(&p.info.path), path))
    {
        close(workspace);
    }
    let session = if create {
        if path.exists() {
            return Err(BridgeError::new(
                BridgeErrorKind::OpenFailed,
                format!(
                    "{} already exists. Choose another name, or open the existing project.",
                    path.display()
                ),
            ));
        }
        Session::create(path)
    } else {
        let mode = if read_only {
            OpenMode::ReadOnly
        } else {
            OpenMode::ReadWrite
        };
        Session::open(path, mode)
    };
    let mut session = session.map_err(|error| open_error(path, create, &error))?;
    session.set_options(SessionOptions {
        author: std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_default(),
        ..SessionOptions::default()
    });
    session.set_renderer(workspace.renderer.clone());
    let info = info_of(&session, path, read_only)?;
    let revision = Arc::clone(&workspace.revision);
    let pending = Arc::clone(&workspace.pending);
    session.subscribe(move |event: &ChangeEvent| {
        let mut r = revision.lock().unwrap_or_else(PoisonError::into_inner);
        *r = r.wrapping_add(1);
        drop(r);
        pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(event.clone());
    });
    // Opening counts as a change, so a rendering of the previous project
    // is never taken as current.
    {
        let mut r = workspace
            .revision
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *r = r.wrapping_add(1);
    }
    workspace.log.clear();
    workspace.open = Some(OpenProject {
        session,
        info: info.clone(),
    });
    workspace.notify = Some(notify);
    Ok(info)
}

/// Closes the open project, if any.
pub fn close(workspace: &mut Workspace) {
    workspace.open = None;
    workspace.log.clear();
    {
        let mut r = workspace
            .revision
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *r = r.wrapping_add(1);
    }
    workspace.notify = None;
    workspace
        .pending
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

/// The history of the open project.
///
/// # Errors
///
/// Fails when no project is open.
pub fn history(workspace: &mut Workspace) -> BridgeResult<History> {
    Ok(history_of(&workspace.project()?.session))
}

/// Undoes (`redo` false) or redoes the newest step; returns its name.
///
/// # Errors
///
/// Fails when no project is open, it is read only, or the stored rows no
/// longer match the step.
pub fn undo_redo(workspace: &mut Workspace, redo: bool) -> BridgeResult<Option<String>> {
    let project = workspace.writable()?;
    let name = if redo {
        project.session.redo()?
    } else {
        project.session.undo()?
    };
    Ok(name)
}
