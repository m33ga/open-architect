//! `open-architect open [FILE]` and `open-architect` without arguments:
//! start the desktop application (D-10, decision 0011).
//!
//! The command line executable is a console program and the desktop
//! executable a windowed one, because Windows decides at link time whether a
//! program owns a console. Installers put both into one installation: the
//! command line executable beside the desktop executable (macOS app bundle,
//! Linux packages, development builds) or in a `bin` directory below it
//! (Windows, so that only `open-architect` is added to PATH). This module
//! finds the desktop executable there and starts it detached.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// File name of the desktop executable.
pub(crate) const DESKTOP_EXECUTABLE: &str = if cfg!(windows) {
    "open-architect-desktop.exe"
} else {
    "open-architect-desktop"
};

/// The desktop executable of the installation `cli` belongs to: beside it,
/// or one directory up.
pub(crate) fn desktop_executable(cli: &Path, is_file: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let dir = cli.parent()?;
    [Some(dir), dir.parent()]
        .into_iter()
        .flatten()
        .map(|d| d.join(DESKTOP_EXECUTABLE))
        .find(|candidate| is_file(candidate))
}

/// Starts the desktop application, with `file` open when given, and returns
/// without waiting for it.
///
/// # Errors
///
/// Fails when the desktop executable is not installed beside this one or
/// cannot be started.
pub(crate) fn open_desktop(file: Option<&Path>) -> Result<(), String> {
    let cli = std::env::current_exe().map_err(|e| format!("cannot find this executable: {e}"))?;
    let Some(desktop) = desktop_executable(&cli, Path::is_file) else {
        return Err(format!(
            "the desktop application ({DESKTOP_EXECUTABLE}) is not installed beside {}; \
             run `open-architect --help` for the command line functions",
            cli.display()
        ));
    };
    let mut command = Command::new(&desktop);
    if let Some(file) = file {
        command.arg(crate::absolute(file));
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach(&mut command);
    command
        .spawn()
        .map(drop)
        .map_err(|e| format!("cannot start {}: {e}", desktop.display()))
}

/// Keeps the application running when the terminal that started it closes.
#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

/// A windowed program does not share the terminal's console, and closing
/// the terminal does not end it.
#[cfg(not(unix))]
fn detach(_command: &mut Command) {}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{DESKTOP_EXECUTABLE, desktop_executable};

    fn install(root: &str) -> PathBuf {
        Path::new(root).join(DESKTOP_EXECUTABLE)
    }

    #[test]
    fn finds_the_desktop_executable_beside_the_command() {
        let cli = Path::new("/usr/bin/open-architect");
        let found = desktop_executable(cli, |p| p == install("/usr/bin"));
        assert_eq!(found, Some(install("/usr/bin")));
    }

    #[test]
    fn finds_the_desktop_executable_above_a_bin_directory() {
        let cli = Path::new("/apps/Open Architect/bin/open-architect.exe");
        let found = desktop_executable(cli, |p| p == install("/apps/Open Architect"));
        assert_eq!(found, Some(install("/apps/Open Architect")));
    }

    #[test]
    fn reports_a_missing_desktop_executable() {
        assert_eq!(
            desktop_executable(Path::new("/x/bin/open-architect"), |_| false),
            None
        );
    }
}
