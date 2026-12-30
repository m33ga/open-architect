//! The machine wide lock for heavy work.
//!
//! Tasks that drive a window, a browser or Enterprise Architect (`e2e`,
//! `agreement`, `fuzz`, `perf`, `ea ...`, and those steps of `check`) must
//! never run twice at the same time on one machine: they compete for the
//! screen, for the single Enterprise Architect automation server and for the
//! processor, and parallel runs make each other flaky. Each of them takes
//! this lock first and waits, saying so, while another process holds it.
//!
//! The lock is an operating system file lock on
//! `%LOCALAPPDATA%\open-architect-heavy.lock` (in the temporary directory
//! where `LOCALAPPDATA` is not set). `File::lock` locks the whole file, so it
//! excludes, and is excluded by, any other process locking a byte range of
//! the same file, such as a wrapper script calling .NET's
//! `FileStream.Lock(0, 1)`. The operating system releases the lock when the
//! process ends, so a crashed task never leaves it held.
//!
//! A process started by a holder of the lock sees `OA_HEAVY_LOCK_HELD=1` and
//! does not lock again. Inside one process the lock is reentrant: `check`
//! holds it around the agreement and end to end steps, which take it
//! themselves.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result};

/// The variable that says the lock is already held by a parent process.
pub(crate) const HELD_VARIABLE: &str = "OA_HEAVY_LOCK_HELD";

/// How many guards of this process are alive, and the locked file while any
/// is (`None` when a parent process holds the lock).
static HELD: Mutex<(usize, Option<File>)> = Mutex::new((0, None));

/// Holds the machine wide lock until dropped.
#[must_use = "the lock is released when the guard is dropped"]
pub(crate) struct HeavyLock(());

impl Drop for HeavyLock {
    fn drop(&mut self) {
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        held.0 -= 1;
        if held.0 == 0 {
            // Closing the file releases the lock.
            held.1 = None;
        }
    }
}

/// Path of the lock file.
pub(crate) fn lock_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("open-architect-heavy.lock")
}

/// Takes the lock for `task`, waiting while another process holds it.
pub(crate) fn acquire(task: &str) -> Result<HeavyLock> {
    let inherited = std::env::var_os(HELD_VARIABLE).is_some_and(|v| v == "1");
    acquire_at(task, &lock_path(), inherited)
}

/// Takes the lock on `path`, unless a parent process holds it
/// (`inherited`) or this process does already.
fn acquire_at(task: &str, path: &Path, inherited: bool) -> Result<HeavyLock> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if held.0 == 0 && !inherited {
        held.1 = Some(lock_file(task, path)?);
    }
    held.0 += 1;
    Ok(HeavyLock(()))
}

fn open(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

fn lock_file(task: &str, path: &Path) -> Result<File> {
    let file =
        open(path).with_context(|| format!("opening the heavy work lock {}", path.display()))?;
    match file.try_lock() {
        Ok(()) => return Ok(file),
        Err(TryLockError::WouldBlock) => {}
        Err(TryLockError::Error(error)) => {
            return Err(error)
                .with_context(|| format!("locking the heavy work lock {}", path.display()));
        }
    }
    println!(
        "{task}: waiting for another heavy task (Enterprise Architect, end to end test, \
         agreement test or quality gate) to finish; lock {}",
        path.display()
    );
    file.lock()
        .with_context(|| format!("locking the heavy work lock {}", path.display()))?;
    println!("{task}: lock taken");
    Ok(file)
}

#[cfg(test)]
mod tests {
    use std::fs::TryLockError;
    use std::sync::PoisonError;

    use super::{HELD, acquire_at, open};

    #[test]
    fn a_held_lock_excludes_another_handle() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let path = dir.path().join("heavy.lock");
        let first = open(&path).expect("lock file opens");
        first.lock().expect("first handle locks");
        let second = open(&path).expect("lock file opens");
        assert!(matches!(second.try_lock(), Err(TryLockError::WouldBlock)));
        drop(first);
        second
            .try_lock()
            .expect("free once the first handle is closed");
    }

    #[test]
    fn the_lock_is_reentrant_inside_one_process() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let path = dir.path().join("heavy.lock");
        let outer = acquire_at("test", &path, false).expect("first guard");
        let inner = acquire_at("test", &path, false).expect("nested guard");
        drop(inner);
        let probe = open(&path).expect("lock file opens");
        assert!(
            matches!(probe.try_lock(), Err(TryLockError::WouldBlock)),
            "the outer guard still holds the lock"
        );
        drop(outer);
        assert!(
            HELD.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .1
                .is_none()
        );
        probe.try_lock().expect("free after the last guard");
    }
}
