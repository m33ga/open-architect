//! `cargo xtask ea`: the Enterprise Architect reference harness (milestone
//! M6; the Enterprise Architect reference harness section of
//! CONTRIBUTING.md).
//!
//! Enterprise Architect 17.2 is the reference for what Open Architect
//! stores and draws. This developer tool drives a locally installed
//! Enterprise Architect through its automation interface (`EA.Repository`
//! over COM) to export diagrams and read projects, so that Open Architect's
//! output can be measured against it. It runs on Windows only, needs
//! Enterprise Architect, and is never part of CI or of `cargo xtask check`;
//! elsewhere every command says that it is unavailable.
//!
//! COM cannot be called from Rust without `unsafe`, which the workspace
//! forbids (NFR-142), so the Enterprise Architect side is a set of
//! PowerShell scripts tracked in `xtask/ea/`. This module is the bridge:
//!
//! - [`Ea::locate`] finds Enterprise Architect from the registration of the
//!   `EA.Repository` automation class.
//! - [`Ea::run`] runs one script with arguments and a time limit and returns
//!   the JSON the script wrote to its `-Result` file. Whatever happens (the
//!   script fails, hangs past the limit or xtask fails), the automation
//!   server the script started (`EA.exe -Embedding`) is given time to exit
//!   and is then killed, so no Enterprise Architect process is left behind.
//!   Enterprise Architect windows the user opened are never touched.
//! - Every Enterprise Architect run holds the machine wide heavy work lock
//!   ([`crate::heavy`]), so two Enterprise Architect runs, or one and an
//!   end to end test, never overlap. Open Architect's exports and the
//!   comparisons run without it.
//!
//! # Adding a command
//!
//! 1. Write the script as `xtask/ea/<name>.ps1`. Dot-source `common.ps1`,
//!    take `-Result <file>` plus your own parameters, open the project with
//!    `Invoke-EaProject` (it always closes the project and exits
//!    Enterprise Architect) and write the answer with `Write-EaResult`.
//!    Never open a file the user may care about: work on a copy, as
//!    [`work_copy`] makes.
//! 2. Add a variant to [`Command`] with its arguments and documentation,
//!    and a module `xtask/src/ea/<name>.rs` with a `run` function that calls
//!    [`Ea::run`] with the script name and parses its result.
//! 3. Dispatch it in [`run`], and describe it in the Enterprise Architect
//!    reference harness section of `CONTRIBUTING.md`.

mod compare;
mod corpus;
mod diff;
mod dump;
mod geometry;
mod image;
mod mcp;
mod reference;
mod render;
mod report;
mod roundtrip;
mod rows;
mod seed;
mod settings;
mod watermark;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use clap::Subcommand;
use serde_json::Value;

use crate::{heavy, workspace_root};

/// The commands of `cargo xtask ea`.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Say where Enterprise Architect and its example model and base
    /// project are installed.
    Locate,
    /// Export every diagram of a project as a PNG with Enterprise
    /// Architect, with `index.json` listing each diagram's id, GUID, path,
    /// name, type and image size. Works on a copy of the project.
    Render {
        /// The project file (`.qea` or `.qeax`).
        project: PathBuf,
        /// Output directory.
        #[arg(long)]
        out: PathBuf,
        /// Which diagrams.
        #[command(flatten)]
        select: render::Selection,
        /// Enterprise Architect's export settings for the run.
        #[command(flatten)]
        export: settings::ExportSettings,
        /// Longest time Enterprise Architect may take, in seconds.
        #[arg(long, default_value_t = 1800)]
        timeout: u64,
    },
    /// Compare Enterprise Architect's images of a project's diagrams with
    /// Open Architect's, at Enterprise Architect's export settings and
    /// with its trial watermark painted under Open Architect's content.
    /// Writes both images, side by side, difference and overlay images per
    /// diagram, `report.json` and `report.html` (worst first).
    Compare {
        /// The project file (`.qea` or `.qeax`).
        project: PathBuf,
        /// Output directory; cleared first.
        #[arg(long)]
        out: PathBuf,
        /// Which diagrams.
        #[command(flatten)]
        select: render::Selection,
        /// Enterprise Architect's export settings for the run.
        #[command(flatten)]
        export: settings::ExportSettings,
        /// Scale of Open Architect's exports; Enterprise Architect's "Scale
        /// Saved Bitmaps" factor when omitted. The scale Enterprise
        /// Architect actually draws at is measured and reported per diagram.
        #[arg(long)]
        scale: Option<f64>,
        /// Longest time each Enterprise Architect run may take, in seconds.
        #[arg(long, default_value_t = 1800)]
        timeout: u64,
        /// Reuse Enterprise Architect's images and watermark capture from an
        /// earlier run into the same output directory instead of starting
        /// Enterprise Architect: only Open Architect exports and compares
        /// again, the quick loop while changing how Open Architect draws.
        /// `--diagram` and `--types` pick from the earlier run's diagrams.
        #[arg(long)]
        reuse_ea: bool,
    },
    /// Build the standard comparison corpus (Enterprise Architect's
    /// example model and base project, the website's showcase model and
    /// the MCP golden diagrams, both built through MCP) and compare every
    /// diagram of it, with a summary per diagram type.
    Corpus {
        /// Output directory; `target/ea` when omitted.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Only these corpus projects (comma separated): ea-example,
        /// ea-base, showcase, mcp-diagrams.
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// Which diagrams.
        #[command(flatten)]
        select: render::Selection,
        /// Enterprise Architect's export settings for the run.
        #[command(flatten)]
        export: settings::ExportSettings,
        /// Scale of Open Architect's exports; Enterprise Architect's "Scale
        /// Saved Bitmaps" factor when omitted. The scale Enterprise
        /// Architect actually draws at is measured and reported per diagram.
        #[arg(long)]
        scale: Option<f64>,
        /// Longest time each Enterprise Architect run may take, in seconds.
        #[arg(long, default_value_t = 1800)]
        timeout: u64,
    },
    /// Read a project with Enterprise Architect's automation interface and
    /// with Open Architect, and list every property the two read
    /// differently. Writes `ea.json`, `oa.json` and `differences.md`.
    /// Works on a copy of the project.
    Dump {
        /// The project file (`.qea` or `.qeax`).
        project: PathBuf,
        /// Output directory [default: target/ea/dump].
        #[arg(long, short)]
        out: Option<PathBuf>,
        /// Read at most this many elements with Enterprise Architect, for
        /// large models (the automation interface reads about 25 elements a
        /// second); 0 reads them all.
        #[arg(long, default_value_t = 0)]
        max_elements: u32,
        /// Longest time Enterprise Architect may take, in seconds.
        #[arg(long, default_value_t = 3600)]
        timeout: u64,
    },
    /// Build one of every construct Open Architect supports
    /// (`xtask/ea/reference.json`) with Enterprise Architect and with Open
    /// Architect and compare the two projects table by table, row by row
    /// and column by column; also compare `open-architect new` with
    /// Enterprise Architect's base project.
    Reference {
        /// Output directory [default: target/ea/reference].
        #[arg(long, short)]
        out: Option<PathBuf>,
        /// Longest time Enterprise Architect may take, in seconds.
        #[arg(long, default_value_t = 900)]
        timeout: u64,
        /// Reuse Enterprise Architect's build (`ea.qea`, `ea-log.json`) from an
        /// earlier run in the output directory instead of building it again:
        /// Enterprise Architect's side changes only with the specification,
        /// so iterating on Open Architect's writer needs no Enterprise
        /// Architect run.
        #[arg(long)]
        reuse_ea: bool,
    },
    /// Let Enterprise Architect open, check, touch and save a copy of a
    /// project, then read the saved copy back with Open Architect; report
    /// every row Enterprise Architect changed and everything Open
    /// Architect failed to read.
    Roundtrip {
        /// The project file (`.qea` or `.qeax`), normally one Open
        /// Architect wrote.
        project: PathBuf,
        /// Output directory [default: target/ea/roundtrip].
        #[arg(long, short)]
        out: Option<PathBuf>,
        /// Longest time Enterprise Architect may take, in seconds.
        #[arg(long, default_value_t = 1800)]
        timeout: u64,
    },
    /// Write `crates/oa-repo/schema/seed.sql`, the rows a new Open
    /// Architect project starts with, from Enterprise Architect's base
    /// project (`EABase.qea`; decision 0014).
    Seed,
}

/// Runs an `ea` command.
#[expect(clippy::too_many_lines, reason = "one arm per command")]
pub(crate) fn run(command: Command) -> Result<()> {
    let ea = Ea::locate()?;
    if matches!(command, Command::Locate) {
        println!("Enterprise Architect: {}", ea.exe.display());
        for model in ["EAExample.qea", "EABase.qea"] {
            let path = ea.install_dir().join(model);
            let state = if path.is_file() { "" } else { " (missing)" };
            println!("{model}: {}{state}", path.display());
        }
        return Ok(());
    }
    match command {
        Command::Locate => Ok(()),
        Command::Seed => seed::run(&ea),
        Command::Render {
            project,
            out,
            select,
            export,
            timeout,
        } => render::run(
            &ea,
            &project,
            &out,
            &select,
            export,
            Duration::from_secs(timeout),
        )
        .map(|_| ()),
        Command::Compare {
            project,
            out,
            select,
            export,
            scale,
            timeout,
            reuse_ea,
        } => {
            let timeout = Duration::from_secs(timeout);
            let session = compare::Session::start(
                &ea,
                &out.join("watermark"),
                export,
                scale,
                timeout,
                reuse_ea,
            )?;
            compare::run(&ea, &session, &project, &select, &out, timeout).map(|_| ())
        }
        Command::Corpus {
            out,
            only,
            select,
            export,
            scale,
            timeout,
        } => {
            let out = match out {
                Some(out) => out,
                None => corpus::default_out()?,
            };
            corpus::run(
                &ea,
                &out,
                &only,
                &select,
                export,
                scale,
                Duration::from_secs(timeout),
            )
        }
        Command::Dump {
            project,
            out,
            max_elements,
            timeout,
        } => dump::run(
            &ea,
            &project,
            &output_dir(out, "dump")?,
            max_elements,
            Duration::from_secs(timeout),
        )
        .map(|_| ()),
        Command::Reference {
            out,
            timeout,
            reuse_ea,
        } => reference::run(
            &ea,
            &compare::build_cli()?,
            &output_dir(out, "reference")?,
            Duration::from_secs(timeout),
            reuse_ea,
        ),
        Command::Roundtrip {
            project,
            out,
            timeout,
        } => roundtrip::run(
            &ea,
            &compare::build_cli()?,
            &project,
            &output_dir(out, "roundtrip")?,
            Duration::from_secs(timeout),
        ),
    }
}

/// `out`, or `target/ea/<command>` when it is not given, as an absolute
/// path: the scripts hand it to Enterprise Architect, which runs in its own
/// folder.
fn output_dir(out: Option<PathBuf>, command: &str) -> Result<PathBuf> {
    let out = match out {
        Some(out) => out,
        None => corpus::default_out()?.join(command),
    };
    std::path::absolute(&out).with_context(|| format!("resolving {}", out.display()))
}

/// Writes `value` to `path` as indented JSON.
pub(crate) fn write_json(path: &Path, value: &Value) -> Result<()> {
    let text = serde_json::to_string_pretty(value).context("serializing JSON")?;
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

/// A located Enterprise Architect installation.
#[derive(Debug, Clone)]
pub(crate) struct Ea {
    exe: PathBuf,
}

impl Ea {
    /// Finds Enterprise Architect: the executable registered as the local
    /// server of the `EA.Repository` automation class, which is the one
    /// automation starts.
    pub(crate) fn locate() -> Result<Self> {
        if !cfg!(windows) {
            bail!(
                "the Enterprise Architect reference harness is unavailable here: it needs \
                 Windows with Enterprise Architect installed"
            );
        }
        let clsid = registry_default(r"HKCR\EA.Repository\CLSID").context(
            "the Enterprise Architect reference harness is unavailable: Enterprise Architect's \
             automation interface (EA.Repository) is not registered; install Enterprise \
             Architect",
        )?;
        let server = registry_default(&format!(r"HKCR\CLSID\{clsid}\LocalServer32"))
            .with_context(|| format!("reading the automation server of {clsid}"))?;
        let exe = PathBuf::from(executable_of(&server));
        if !exe.is_file() {
            bail!(
                "Enterprise Architect is registered at {}, but that file does not exist; \
                 reinstall Enterprise Architect",
                exe.display()
            );
        }
        Ok(Self { exe })
    }

    /// The installation folder, which holds the example model
    /// (`EAExample.qea`) and the base project (`EABase.qea`).
    pub(crate) fn install_dir(&self) -> &Path {
        self.exe.parent().unwrap_or(&self.exe)
    }

    /// Runs `xtask/ea/<script>.ps1` with `args` and returns the JSON it
    /// wrote to its `-Result` file. Fails when the script fails or takes
    /// longer than `timeout`. Afterwards no automation server started
    /// during the run is left running.
    #[expect(
        clippy::unused_self,
        reason = "a located installation is what makes running a script possible"
    )]
    pub(crate) fn run(&self, script: &str, args: &[OsString], timeout: Duration) -> Result<Value> {
        let path = workspace_root()
            .join("xtask")
            .join("ea")
            .join(format!("{script}.ps1"));
        // Only Enterprise Architect itself is heavy work: Open Architect's
        // exports and the comparisons run without the lock.
        let _lock = heavy::acquire("ea")?;
        let result = result_file(script);
        let _servers = Servers::watch()?;
        let started = Instant::now();
        let mut child = Process::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&path)
            .arg("-Result")
            .arg(&result)
            .args(args)
            .stdin(Stdio::null())
            .spawn()
            .context("starting Windows PowerShell")?;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if started.elapsed() > timeout {
                let _ = child.kill();
                let _ = child.wait();
                bail!(
                    "Enterprise Architect script {script} did not finish within {timeout:?}; it \
                     was stopped"
                );
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        if !status.success() {
            let _ = std::fs::remove_file(&result);
            bail!("Enterprise Architect script {script} failed ({status}); see its output above");
        }
        let text = std::fs::read_to_string(&result)
            .with_context(|| format!("reading the result of {script}"))?;
        let _ = std::fs::remove_file(&result);
        serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .with_context(|| format!("parsing the result of {script}"))
    }
}

/// A unique result file for one script run.
fn result_file(script: &str) -> PathBuf {
    static RUNS: AtomicU32 = AtomicU32::new(0);
    let n = RUNS.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("oa-ea-{}-{n}-{script}.json", std::process::id()))
}

/// Copies `project` to `dir` and returns the copy's path. Enterprise
/// Architect may write to a project it opens, so scripts work on copies.
pub(crate) fn work_copy(project: &Path, dir: &Path) -> Result<PathBuf> {
    let name = project
        .file_name()
        .with_context(|| format!("{} is not a file", project.display()))?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let copy = dir.join(name);
    std::fs::copy(project, &copy)
        .with_context(|| format!("copying {} to {}", project.display(), copy.display()))?;
    Ok(copy)
}

/// The default value of a registry key, through `reg query`.
fn registry_default(key: &str) -> Result<String> {
    let output = Process::new("reg")
        .args(["query", key, "/ve"])
        .stdin(Stdio::null())
        .output()
        .context("running reg")?;
    if !output.status.success() {
        bail!("registry key {key} not found");
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.split_once("REG_SZ").map(|(_, v)| v.trim().to_owned()))
        .filter(|v| !v.is_empty())
        .with_context(|| format!("registry key {key} has no default value"))
}

/// The executable of a `LocalServer32` command line: the quoted or first
/// word, without switches such as `/automation`.
fn executable_of(command: &str) -> &str {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        rest.split('"').next().unwrap_or(rest)
    } else {
        command
            .split(" /")
            .next()
            .unwrap_or(command)
            .split(" -")
            .next()
            .unwrap_or(command)
            .trim()
    }
}

/// Watches the Enterprise Architect automation servers (`EA.exe
/// -Embedding`) around a script run; when dropped, waits for those started
/// since to exit and kills those that do not.
struct Servers;

/// How long an automation server may take to exit after the script ends.
const EXIT_GRACE: Duration = Duration::from_secs(30);

impl Servers {
    /// Starts watching. Called with the heavy work lock held: every
    /// Enterprise Architect run holds it, so an automation server that is
    /// already running belongs to no run (one whose xtask was killed) and
    /// is killed first.
    fn watch() -> Result<Self> {
        let orphans = automation_servers()?;
        if !orphans.is_empty() {
            println!(
                "ea: Enterprise Architect automation servers left over by an earlier run \
                 (process {}); killing them",
                join_ids(&orphans)
            );
            kill(&orphans);
        }
        Ok(Self)
    }
}

impl Drop for Servers {
    fn drop(&mut self) {
        let waited = Instant::now();
        let mut left = automation_servers().unwrap_or_default();
        while !left.is_empty() && waited.elapsed() < EXIT_GRACE {
            std::thread::sleep(Duration::from_secs(1));
            left = automation_servers().unwrap_or_default();
        }
        if left.is_empty() {
            return;
        }
        println!(
            "ea: Enterprise Architect (process {}) did not exit; killing it",
            join_ids(&left)
        );
        kill(&left);
    }
}

/// Kills the processes `ids` with their children.
fn kill(ids: &[u32]) {
    for id in ids {
        let _ = Process::new("taskkill")
            .args(["/F", "/T", "/PID", &id.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status();
    }
}

fn join_ids(ids: &[u32]) -> String {
    ids.iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Process ids of the running Enterprise Architect automation servers: the
/// `EA.exe` processes COM started with `-Embedding`. Enterprise Architect
/// windows the user opened have no such switch.
fn automation_servers() -> Result<Vec<u32>> {
    let output = Process::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_Process -Filter \"Name='EA.exe'\" | \
             Where-Object { $_.CommandLine -match '(?i)[-/]Embedding' } | \
             ForEach-Object { $_.ProcessId }",
        ])
        .stdin(Stdio::null())
        .output()
        .context("listing Enterprise Architect processes")?;
    if !output.status.success() {
        bail!(
            "listing Enterprise Architect processes failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect())
}

/// Width and height of a PNG file.
pub(crate) fn png_size(path: &Path) -> Result<(u32, u32)> {
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .with_context(|| format!("reading {}", path.display()))?;
    let info = reader.info();
    Ok((info.width, info.height))
}

#[cfg(test)]
mod tests {
    use super::executable_of;

    #[test]
    fn the_server_executable_is_read_from_its_command_line() {
        assert_eq!(
            executable_of(r#""C:\Program Files\Sparx Systems\EA Trial\EA.exe""#),
            r"C:\Program Files\Sparx Systems\EA Trial\EA.exe"
        );
        assert_eq!(
            executable_of(r#""C:\Program Files\Sparx Systems\EA\EA.exe" /automation"#),
            r"C:\Program Files\Sparx Systems\EA\EA.exe"
        );
        assert_eq!(executable_of(r"C:\EA\EA.exe /automation"), r"C:\EA\EA.exe");
    }
}
