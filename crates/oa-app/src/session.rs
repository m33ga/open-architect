//! A session over an open repository: command execution, batches, undo and
//! redo, change events and queries (decision D-04).

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;

use oa_model::Guid;
use oa_notation::NotationRegistry;
use oa_render::Renderer;
use oa_repo::{
    IntegrityReport, ModelChange, ModelRead, ModelWrite, OpenMode, Repository, SqliteRepository,
};

use crate::command::Command;
use crate::error::{AppError, AppResult};
use crate::events::{ChangeEvent, Origin, Subscriber, SubscriptionId};
use crate::exec::{CreatedItem, Exec};
use crate::history::{DEFAULT_HISTORY_LIMIT, History, Step};
use crate::query::Queries;

/// Behaviour switches of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionOptions {
    /// Check new and changed connectors against the UML legality rules
    /// ("Strict Connector Syntax", FR-UML-356). On by default.
    pub strict_syntax: bool,
    /// Author written on new elements and diagrams.
    pub author: String,
    /// Maximum number of undo steps kept (at least 1,000 by default).
    pub history_limit: usize,
}

impl Default for SessionOptions {
    fn default() -> Self {
        Self {
            strict_syntax: true,
            author: String::new(),
            history_limit: DEFAULT_HISTORY_LIMIT,
        }
    }
}

/// The result of a successful command or batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    /// The step name in the undo history.
    pub step: String,
    /// Items created, with their aliases.
    pub created: Vec<CreatedItem>,
    /// What changed.
    pub changes: Vec<ModelChange>,
    /// Where the backup copy of the file is, when one was taken (NFR-027).
    pub backup: Option<PathBuf>,
}

/// An open transaction of [`Session::transaction`]: commands run one by
/// one and queries see their effect. A command that fails marks the whole
/// transaction as failed, because it may have written part of its change;
/// later commands are refused and nothing is committed.
pub struct Transaction<'t> {
    exec: Exec<'t>,
    failed: Option<String>,
}

impl Transaction<'_> {
    /// Runs commands in order and returns the items they created. Aliases
    /// given in earlier commands of the same transaction resolve.
    ///
    /// # Errors
    ///
    /// Fails when a command fails, and for every call after a failure.
    pub fn execute(&mut self, commands: &[Command]) -> AppResult<Vec<CreatedItem>> {
        if let Some(first) = &self.failed {
            return Err(AppError::invalid(format!(
                "an earlier operation failed ({first}); nothing more runs and nothing will be \
                 saved"
            )));
        }
        let before = self.exec.created.len();
        for command in commands {
            if let Err(error) = self.exec.run(command) {
                self.failed = Some(error.to_string());
                return Err(error);
            }
        }
        Ok(self.exec.created[before..].to_vec())
    }

    /// Queries over the current state of the transaction.
    pub fn query(&self) -> Queries<'_> {
        Queries::over(self.exec.model(), self.exec.notation)
    }

    /// Items created so far.
    pub fn created(&self) -> &[CreatedItem] {
        self.exec.created
    }
}

/// A session over one repository.
pub struct Session {
    repo: Box<dyn Repository>,
    notation: Arc<NotationRegistry>,
    options: SessionOptions,
    history: History,
    subscribers: Vec<(SubscriptionId, Subscriber)>,
    next_subscription: u64,
    renderer: Option<Arc<Renderer>>,
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a command panicked".to_owned())
}

impl Session {
    /// A session over `repo` with the built-in UML notation.
    pub fn new(repo: Box<dyn Repository>) -> Self {
        Self::with_notation(repo, Arc::new(NotationRegistry::builtin()))
    }

    /// A session over `repo` validating against the metamodel of
    /// `notation` (decision D-07).
    pub fn with_notation(repo: Box<dyn Repository>, notation: Arc<NotationRegistry>) -> Self {
        let options = SessionOptions::default();
        Self {
            repo,
            notation,
            history: History::new(options.history_limit),
            options,
            subscribers: Vec::new(),
            next_subscription: 0,
            renderer: None,
        }
    }

    /// Opens a project file.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be opened (missing, locked, not a project).
    pub fn open(path: &Path, mode: OpenMode) -> AppResult<Self> {
        Ok(Self::new(Box::new(SqliteRepository::open(path, mode)?)))
    }

    /// Creates a project file and opens it.
    ///
    /// # Errors
    ///
    /// Fails when the file exists or cannot be written.
    pub fn create(path: &Path) -> AppResult<Self> {
        Ok(Self::new(Box::new(SqliteRepository::create(path)?)))
    }

    /// A session over a new in-memory project.
    ///
    /// # Errors
    ///
    /// Fails when SQLite cannot build the schema.
    pub fn in_memory() -> AppResult<Self> {
        Ok(Self::new(Box::new(SqliteRepository::create_in_memory()?)))
    }

    /// The session options.
    pub fn options(&self) -> &SessionOptions {
        &self.options
    }

    /// Changes the session options.
    pub fn set_options(&mut self, options: SessionOptions) {
        self.history.set_limit(options.history_limit);
        self.options = options;
    }

    /// Gives the session a renderer to measure element content with. With
    /// one, elements placed without a size and automatic layouts enlarge
    /// objects to fit their visible content (FR-MCP-062, FR-VIS-149);
    /// without one, new objects take the default size of their type.
    pub fn set_renderer(&mut self, renderer: Option<Arc<Renderer>>) {
        self.renderer = renderer;
    }

    /// The renderer used to measure element content, if any.
    pub fn renderer(&self) -> Option<&Arc<Renderer>> {
        self.renderer.as_ref()
    }

    /// The notation registry commands are validated against and diagrams
    /// are projected with.
    pub fn notation(&self) -> &NotationRegistry {
        &self.notation
    }

    /// Read access to the model.
    pub fn model(&self) -> &dyn ModelRead {
        &*self.repo
    }

    /// The repository.
    pub fn repository(&self) -> &dyn Repository {
        &*self.repo
    }

    /// Typed queries over the model.
    pub fn query(&self) -> Queries<'_> {
        Queries::new(&*self.repo, &self.notation)
    }

    /// Checks, without changing anything, whether a connector of
    /// `connector_type` may join `source` to `target` under the rules the
    /// create command applies (FR-UML-356, FR-UML-360), so an editor can
    /// refuse a connection while the user still drags it.
    ///
    /// # Errors
    ///
    /// Returns the reason the connection is not allowed, or why an end
    /// does not resolve.
    pub fn check_connection(
        &self,
        connector_type: &oa_model::ConnectorType,
        stereotype: &str,
        source: &crate::Ref,
        target: &crate::Ref,
    ) -> AppResult<()> {
        let resolver = crate::Resolver::new(self.model(), None);
        let source = resolver.element(source)?;
        let target = resolver.element(target)?;
        crate::exec::check_connection(
            &self.notation,
            self.options.strict_syntax,
            connector_type,
            stereotype,
            &source,
            &target,
        )
    }

    /// Runs one command as one undo step.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when the command is invalid or panics.
    pub fn execute(&mut self, command: &Command) -> AppResult<Outcome> {
        let name = command.label();
        self.execute_batch(&name, std::slice::from_ref(command))
            .map_err(|e| match e {
                AppError::InBatch { error, .. } => *error,
                other => other,
            })
    }

    /// Runs commands atomically as one undo step named `name`; later
    /// commands may refer to items created earlier through their aliases
    /// (FR-MCP-048, FR-MCP-049).
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when any command fails; the error names the
    /// position of the failing command.
    pub fn execute_batch(&mut self, name: &str, commands: &[Command]) -> AppResult<Outcome> {
        let Self {
            repo,
            notation,
            options,
            renderer,
            ..
        } = self;
        let renderer = renderer.as_deref();
        let mut aliases: HashMap<String, Guid> = HashMap::new();
        let mut created = Vec::new();
        let mut failure = None;
        let result = catch_unwind(AssertUnwindSafe(|| {
            repo.transact(&mut |w| {
                let mut exec = Exec {
                    w,
                    notation,
                    options,
                    renderer,
                    aliases: &mut aliases,
                    created: &mut created,
                };
                for (index, command) in commands.iter().enumerate() {
                    if let Err(error) = exec.run(command) {
                        failure = Some(AppError::InBatch {
                            index,
                            error: Box::new(error),
                        });
                        return Err(oa_repo::Error::Invalid("batch aborted".to_owned()));
                    }
                }
                Ok(())
            })
        }));
        self.finish(name, result, failure, created)
    }

    /// Runs custom write code as one undo step. This is the extension point
    /// for functional areas that add their own operations (decision D-02);
    /// the same transaction, panic and history rules apply.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when `work` fails or panics.
    pub fn run(
        &mut self,
        name: &str,
        work: &mut dyn FnMut(&mut dyn ModelWrite) -> AppResult<()>,
    ) -> AppResult<Outcome> {
        let mut failure = None;
        let repo = &mut self.repo;
        let result = catch_unwind(AssertUnwindSafe(|| {
            repo.transact(&mut |w| {
                work(w).map_err(|e| {
                    failure = Some(e);
                    oa_repo::Error::Invalid("aborted".to_owned())
                })
            })
        }));
        self.finish(name, result, failure, Vec::new())
    }

    /// Runs `work` inside one open transaction that becomes one undo step
    /// named `name`. Unlike [`Session::execute_batch`], `work` decides what
    /// to run next from what it reads: every command it executes through
    /// [`Transaction::execute`] is visible to the queries that follow. This
    /// is how a script of many operations becomes one atomic step (decision
    /// 0009).
    ///
    /// With `commit` false the transaction is rolled back even when `work`
    /// succeeds (a dry run); the outcome then lists the items that would
    /// have been created and no changes.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when `work` fails, when a command executed
    /// in it failed (even if `work` recovered from that), or on a panic.
    pub fn transaction<T>(
        &mut self,
        name: &str,
        commit: bool,
        work: impl FnOnce(&mut Transaction<'_>) -> AppResult<T>,
    ) -> AppResult<(T, Outcome)> {
        let Self {
            repo,
            notation,
            options,
            renderer,
            ..
        } = self;
        let renderer = renderer.as_deref();
        let mut aliases: HashMap<String, Guid> = HashMap::new();
        let mut created = Vec::new();
        let mut work = Some(work);
        let mut value = None;
        let mut failure = None;
        let result = catch_unwind(AssertUnwindSafe(|| {
            repo.transact(&mut |w| {
                let Some(work) = work.take() else {
                    return Err(oa_repo::Error::Invalid("transaction retried".to_owned()));
                };
                let mut tx = Transaction {
                    exec: Exec {
                        w,
                        notation,
                        options,
                        renderer,
                        aliases: &mut aliases,
                        created: &mut created,
                    },
                    failed: None,
                };
                let abort = || Err(oa_repo::Error::Invalid("transaction aborted".to_owned()));
                match work(&mut tx) {
                    Ok(_) if tx.failed.is_some() => {
                        failure = tx.failed.take().map(AppError::Invalid);
                        abort()
                    }
                    Ok(v) => {
                        value = Some(v);
                        if commit { Ok(()) } else { abort() }
                    }
                    Err(e) => {
                        failure = Some(e);
                        abort()
                    }
                }
            })
        }));
        if let Err(payload) = &result {
            return Err(AppError::Panic(panic_message(&**payload)));
        }
        if !commit
            && failure.is_none()
            && let Some(v) = value.take()
        {
            let outcome = Outcome {
                step: name.to_owned(),
                created,
                changes: Vec::new(),
                backup: None,
            };
            return Ok((v, outcome));
        }
        let outcome = self.finish(name, result, failure, created)?;
        let value = value.ok_or_else(|| AppError::invalid("the transaction produced no result"))?;
        Ok((value, outcome))
    }

    fn finish(
        &mut self,
        name: &str,
        result: std::thread::Result<oa_repo::Result<oa_repo::ChangeSet>>,
        failure: Option<AppError>,
        created: Vec<CreatedItem>,
    ) -> AppResult<Outcome> {
        let changes = match result {
            Err(payload) => return Err(AppError::Panic(panic_message(&*payload))),
            Ok(Err(error)) => return Err(failure.unwrap_or_else(|| error.into())),
            Ok(Ok(changes)) => changes,
        };
        let outcome = Outcome {
            step: name.to_owned(),
            created,
            changes: changes.changes().to_vec(),
            backup: self.repo.backup_path().map(Path::to_path_buf),
        };
        if !changes.is_empty() {
            self.history.record(Step {
                name: name.to_owned(),
                changes,
            });
            self.notify(&ChangeEvent {
                step: name.to_owned(),
                origin: Origin::Execute,
                changes: outcome.changes.clone(),
            });
        }
        Ok(outcome)
    }

    /// Undoes the newest step. Returns its name, or `None` when there is
    /// nothing to undo.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when the stored rows no longer match.
    pub fn undo(&mut self) -> AppResult<Option<String>> {
        let Some(step) = self.history.peek_undo() else {
            return Ok(None);
        };
        let name = step.name.clone();
        let changes = self.repo.apply(&step.changes, true)?;
        self.history.undone();
        self.notify(&ChangeEvent {
            step: name.clone(),
            origin: Origin::Undo,
            changes,
        });
        Ok(Some(name))
    }

    /// Redoes the newest undone step. Returns its name, or `None` when there
    /// is nothing to redo.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when the stored rows no longer match.
    pub fn redo(&mut self) -> AppResult<Option<String>> {
        let Some(step) = self.history.peek_redo() else {
            return Ok(None);
        };
        let name = step.name.clone();
        let changes = self.repo.apply(&step.changes, false)?;
        self.history.redone();
        self.notify(&ChangeEvent {
            step: name.clone(),
            origin: Origin::Redo,
            changes,
        });
        Ok(Some(name))
    }

    /// Names of the undoable steps, newest first.
    pub fn undo_names(&self) -> Vec<String> {
        self.history.undo_names()
    }

    /// Names of the redoable steps, newest first.
    pub fn redo_names(&self) -> Vec<String> {
        self.history.redo_names()
    }

    /// Calls `callback` after every executed, undone or redone step.
    pub fn subscribe(
        &mut self,
        callback: impl FnMut(&ChangeEvent) + Send + 'static,
    ) -> SubscriptionId {
        let id = SubscriptionId(self.next_subscription);
        self.next_subscription += 1;
        self.subscribers.push((id, Box::new(callback)));
        id
    }

    /// Cancels a subscription. Returns whether it existed.
    pub fn unsubscribe(&mut self, id: SubscriptionId) -> bool {
        let before = self.subscribers.len();
        self.subscribers.retain(|(s, _)| *s != id);
        self.subscribers.len() != before
    }

    fn notify(&mut self, event: &ChangeEvent) {
        for (_, subscriber) in &mut self.subscribers {
            subscriber(event);
        }
    }

    /// Runs the integrity check in report only mode (FR-REPO-106).
    ///
    /// # Errors
    ///
    /// Fails when the repository cannot be read.
    pub fn check_integrity(&self) -> AppResult<IntegrityReport> {
        Ok(self.repo.check_integrity()?)
    }

    /// Runs the integrity check in recover mode as one undo step.
    ///
    /// # Errors
    ///
    /// Fails, changing nothing, when a fix fails.
    pub fn recover_integrity(&mut self) -> AppResult<(IntegrityReport, Outcome)> {
        let mut report = None;
        let outcome = self.run("Recover integrity", &mut |w| {
            report = Some(w.recover_integrity()?);
            Ok(())
        })?;
        Ok((report.unwrap_or_default(), outcome))
    }
}
