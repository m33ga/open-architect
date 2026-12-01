//! `cargo xtask smoke`: installs the bundles `cargo xtask dist` built and
//! checks that the installed program works (docs/decisions/0011). Runs on
//! a developer machine and in the release workflow before anything is
//! published.
//!
//! - Windows: installs the NSIS installer silently into a scratch
//!   directory (`/S /NOPATH /D=...`, so the user's PATH is not touched),
//!   checks the files, runs the installed executables and uninstalls it
//!   again, checking that nothing is left in the directory.
//! - Linux: unpacks the `.deb` and checks the executables, the desktop
//!   entry and the MIME type definition.
//! - macOS: mounts the `.dmg` read only and checks the app bundle.
//!
//! "Runs" means `open-architect --version` prints the release version, and
//! both the command line and the desktop executable answer an MCP
//! `initialize` over stdio, as an agent's client starts them.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::dist::Kind;
use crate::showcase::target_dir;
use crate::version;
use crate::workspace_root;

/// `cargo xtask smoke [--dir DIR]`.
pub(crate) fn run(dir: Option<PathBuf>) -> Result<()> {
    let root = workspace_root();
    let version = version::check(&root)?;
    let target = target_dir(&root)?;
    let dir = dir.unwrap_or_else(|| target.join("dist").join("out"));
    let scratch = target.join("smoke");
    if scratch.exists() {
        std::fs::remove_dir_all(&scratch)
            .with_context(|| format!("clearing {}", scratch.display()))?;
    }
    std::fs::create_dir_all(&scratch)?;
    let find = |kind: Kind| -> Result<PathBuf> {
        let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
            .with_context(|| format!("reading {}; run `cargo xtask dist` first", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with(&format!("open-architect_{version}_"))
                        && Kind::of(n) == Some(kind)
                })
            })
            .collect();
        found.sort();
        found
            .pop()
            .with_context(|| format!("no {kind:?} bundle of {version} in {}", dir.display()))
    };
    if cfg!(windows) {
        windows(&find(Kind::Nsis)?, &scratch, &version)
    } else if cfg!(target_os = "macos") {
        macos(&find(Kind::Dmg)?, &scratch, &version)
    } else {
        linux(&find(Kind::Deb)?, &scratch, &version)
    }?;
    println!("\nsmoke test passed");
    Ok(())
}

fn windows(installer: &Path, scratch: &Path, version: &str) -> Result<()> {
    let install = scratch.join("Open Architect");
    println!(
        "\n==> installing {} into {}",
        installer.display(),
        install.display()
    );
    let mut command = Command::new(installer);
    command.args(["/S", "/NOPATH"]);
    nsis_directory(&mut command, &install);
    let status = command.status().context("starting the installer")?;
    ensure!(status.success(), "the installer failed ({status})");
    let result = check_windows_install(&install, version);
    println!("\n==> uninstalling");
    let uninstaller = install.join("uninstall.exe");
    let status = Command::new(&uninstaller)
        .arg("/S")
        .status()
        .with_context(|| format!("starting {}", uninstaller.display()))?;
    ensure!(status.success(), "the uninstaller failed ({status})");
    // The uninstaller copies itself away and returns at once; wait for the
    // copy to finish. It removes the files first and its registry entries
    // last.
    let uninstall_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Open Architect";
    let started = Instant::now();
    while (install.join("open-architect-desktop.exe").exists() || registry_has(uninstall_key, None))
        && started.elapsed() < Duration::from_secs(120)
    {
        std::thread::sleep(Duration::from_millis(250));
    }
    result?;
    let left: Vec<PathBuf> = if install.exists() {
        crate::dist::files_below(&install)?
    } else {
        Vec::new()
    };
    ensure!(
        left.is_empty(),
        "the uninstaller left files behind: {left:?}"
    );
    forget_install_location(&install)?;
    for key in [
        uninstall_key,
        r"HKCU\Software\Classes\Open Architect project",
        r"HKCU\Software\Open Architect",
    ] {
        ensure!(
            !registry_has(key, None),
            "the uninstaller left {key} behind"
        );
    }
    for extension in [".qea", ".qeax"] {
        let key = format!(r"HKCU\Software\Classes\{extension}");
        ensure!(
            !registry_has(&key, Some("Open Architect project_backup")),
            "the uninstaller left the association backup in {key} behind"
        );
    }
    Ok(())
}

/// Tauri's uninstaller keeps the installation directory in
/// `HKCU\Software\<publisher>\<product>` for a later installation, unless the
/// user deletes the application data, which the smoke test must not do to a
/// developer's real data. The key is removed here when it names the scratch
/// installation and nothing else.
fn forget_install_location(install: &Path) -> Result<()> {
    const PUBLISHER: &str = r"HKCU\Software\Open Architect contributors";
    let product = format!(r"{PUBLISHER}\Open Architect");
    let output = Command::new("reg")
        .args(["query", &product, "/s"])
        .output()
        .context("running reg query")?;
    if !output.status.success() {
        return Ok(());
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    let values: Vec<&str> = listing
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("HKEY_"))
        .collect();
    let remembered = install.display().to_string();
    ensure!(
        values.len() == 1 && values[0].ends_with(&remembered),
        "{product} holds more than the scratch installation directory: {values:?}"
    );
    for key in [product.as_str(), PUBLISHER] {
        // The publisher key goes only when nothing else is left in it.
        let empty = key == product
            || Command::new("reg")
                .args(["query", key])
                .output()
                .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == key);
        if empty {
            let status = Command::new("reg")
                .args(["delete", key, "/f"])
                .stdout(Stdio::null())
                .status()
                .context("running reg delete")?;
            ensure!(status.success(), "could not remove {key}");
        }
    }
    Ok(())
}

/// NSIS takes `/D=` last and unquoted, even with spaces, which the standard
/// argument quoting would add.
#[cfg(windows)]
fn nsis_directory(command: &mut Command, dir: &Path) {
    use std::os::windows::process::CommandExt;
    command.raw_arg(format!("/D={}", dir.display()));
}

#[cfg(not(windows))]
fn nsis_directory(command: &mut Command, dir: &Path) {
    command.arg(format!("/D={}", dir.display()));
}

/// Whether the registry has `key`, or its `value`, by `reg query`.
fn registry_has(key: &str, value: Option<&str>) -> bool {
    let mut query = Command::new("reg");
    query.args(["query", key]);
    if let Some(value) = value {
        query.args(["/v", value]);
    }
    query
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn check_windows_install(install: &Path, version: &str) -> Result<()> {
    for file in [
        "open-architect-desktop.exe",
        "bin/open-architect.exe",
        "THIRD-PARTY-NOTICES.txt",
        "LICENSE.txt",
        "uninstall.exe",
    ] {
        ensure!(
            install.join(file).is_file(),
            "the installation has no {file}"
        );
    }
    let bin: Vec<_> = std::fs::read_dir(install.join("bin"))?
        .filter_map(|e| e.ok().map(|e| e.file_name()))
        .collect();
    ensure!(
        bin.len() == 1,
        "bin\\ holds more than open-architect.exe: {bin:?}"
    );
    check_executables(
        &install.join("bin").join("open-architect.exe"),
        &install.join("open-architect-desktop.exe"),
        version,
    )
}

fn linux(deb: &Path, scratch: &Path, version: &str) -> Result<()> {
    let root = scratch.join("deb");
    println!("\n==> unpacking {}", deb.display());
    let status = Command::new("dpkg-deb")
        .arg("-x")
        .arg(deb)
        .arg(&root)
        .status()
        .context("starting dpkg-deb")?;
    ensure!(status.success(), "dpkg-deb failed ({status})");
    let desktop_file = root.join("usr/share/applications/Open Architect.desktop");
    let entry = std::fs::read_to_string(&desktop_file)
        .or_else(|_| {
            // The entry's file name follows the product name; take any.
            let dir = root.join("usr/share/applications");
            let file = std::fs::read_dir(&dir)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .find(|p| p.extension().is_some_and(|e| e == "desktop"))
                .ok_or_else(|| std::io::Error::other("no desktop entry"))?;
            std::fs::read_to_string(file)
        })
        .context("reading the desktop entry")?;
    ensure!(
        entry.contains("application/x-open-architect-project"),
        "the desktop entry does not declare the project MIME type:\n{entry}"
    );
    ensure!(
        root.join("usr/share/mime/packages/open-architect.xml")
            .is_file(),
        "the package has no MIME type definition"
    );
    check_executables(
        &root.join("usr/bin/open-architect"),
        &root.join("usr/bin/open-architect-desktop"),
        version,
    )
}

fn macos(dmg: &Path, scratch: &Path, version: &str) -> Result<()> {
    let mount = scratch.join("dmg");
    std::fs::create_dir_all(&mount)?;
    println!("\n==> mounting {}", dmg.display());
    // The image carries the licence, which hdiutil pages through and then
    // asks to accept; `cat` prints it at once and the answer comes on stdin.
    let mut attach = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-mountpoint"])
        .arg(&mount)
        .arg(dmg)
        .env("PAGER", "cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .context("starting hdiutil")?;
    if let Some(mut stdin) = attach.stdin.take() {
        // An image without a licence never reads this.
        let _ = stdin.write_all(b"Y\n");
    }
    let status = attach.wait().context("waiting for hdiutil")?;
    ensure!(status.success(), "hdiutil attach failed ({status})");
    let app = mount.join("Open Architect.app").join("Contents");
    let result = (|| {
        let plist = std::fs::read_to_string(app.join("Info.plist"))?;
        ensure!(
            plist.contains("qea"),
            "Info.plist declares no .qea document type"
        );
        ensure!(
            plist.contains(&format!("<string>{version}</string>")),
            "Info.plist does not carry version {version}"
        );
        check_executables(
            &app.join("MacOS").join("open-architect"),
            &app.join("MacOS").join("open-architect-desktop"),
            version,
        )
    })();
    let detach = Command::new("hdiutil").arg("detach").arg(&mount).status();
    result?;
    ensure!(detach.is_ok_and(|s| s.success()), "hdiutil detach failed");
    Ok(())
}

/// `--version` of the command line executable and an MCP `initialize` with
/// both executables.
fn check_executables(cli: &Path, desktop: &Path, version: &str) -> Result<()> {
    let output = Command::new(cli)
        .arg("--version")
        .output()
        .with_context(|| format!("running {} --version", cli.display()))?;
    let printed = String::from_utf8_lossy(&output.stdout);
    ensure!(
        output.status.success() && printed.trim() == format!("open-architect {version}"),
        "{} --version printed {printed:?} ({})",
        cli.display(),
        output.status
    );
    println!("  {} --version: {}", cli.display(), printed.trim());
    for exe in [cli, desktop] {
        let server = mcp_initialize(exe)?;
        ensure!(
            server["name"] == "open-architect" && server["version"] == version,
            "{} mcp answered as {server}",
            exe.display()
        );
        println!("  {} mcp --app: initialize answered", exe.display());
    }
    Ok(())
}

/// Starts `exe mcp --app`, sends `initialize` and returns `serverInfo`.
fn mcp_initialize(exe: &Path) -> Result<Value> {
    let agents = std::env::temp_dir().join(format!("oa-smoke-agents-{}", std::process::id()));
    let mut child = Command::new(exe)
        .args(["mcp", "--app"])
        // Never the user's own agent settings or a running application.
        .env("OA_AGENTS_DIR", &agents)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("starting {} mcp --app", exe.display()))?;
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "open-architect-smoke", "version": "1"}}});
    let answer = (|| -> Result<Value> {
        let mut stdin = child.stdin.take().context("no stdin")?;
        writeln!(stdin, "{request}")?;
        stdin.flush()?;
        let stdout = child.stdout.take().context("no stdout")?;
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = BufReader::new(stdout).read_line(&mut line);
            let _ = send.send(line);
        });
        let line = receive
            .recv_timeout(Duration::from_secs(30))
            .context("no answer to initialize within 30 seconds")?;
        drop(stdin);
        let answer: Value = serde_json::from_str(&line)
            .with_context(|| format!("the answer is not JSON: {line:?}"))?;
        Ok(answer["result"]["serverInfo"].clone())
    })();
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&agents);
    let server = answer?;
    if server.is_null() {
        bail!("{} mcp answered without serverInfo", exe.display());
    }
    Ok(server)
}
