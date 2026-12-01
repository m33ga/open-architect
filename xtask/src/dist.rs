//! `cargo xtask dist`: builds the installers of one platform the way a
//! release does (docs/decisions/0011, docs/releasing.md), on a developer
//! machine and in the release workflow alike.
//!
//! 1. Checks that every file repeating the version agrees (`version.rs`).
//! 2. Builds the `open-architect` command line executable for the target
//!    (both architectures joined with `lipo` for `universal-apple-darwin`)
//!    and generates the third party notices.
//! 3. Writes `target/dist/tauri.dist.json`, merged over `tauri.conf.json`
//!    by `tauri build --config`: the command line executable (a sidecar
//!    beside the desktop executable on macOS and Linux, `bin\` below it on
//!    Windows so that only it lands on PATH), the notices and licence as
//!    resources, and, only when their secrets are present, the updater
//!    signature and Windows code signing. Without them the build is a
//!    complete, unsigned build.
//! 4. Runs `tauri build` for the target and collects the bundles into
//!    `target/dist/out/` under release names
//!    (`open-architect_<version>_<platform><suffix>`), adds the MCP Bundle
//!    and writes `SHA256SUMS.txt`.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::check::{cargo, ensure_node_modules, npm, step};
use crate::showcase::target_dir;
use crate::version;
use crate::workspace_root;

/// Environment variables that switch on optional signing.
pub(crate) mod env {
    /// Minisign public key of the updater (`tauri signer generate`), as
    /// printed, base64. A repository variable, not a secret.
    pub(crate) const UPDATER_PUBKEY: &str = "OA_UPDATER_PUBKEY";
    /// The matching private key; `tauri build` reads it itself.
    pub(crate) const UPDATER_PRIVATE_KEY: &str = "TAURI_SIGNING_PRIVATE_KEY";
    /// Windows Authenticode signing through Azure Artifact Signing (Trusted
    /// Signing): the service endpoint, account and certificate profile.
    pub(crate) const AZURE_ENDPOINT: &str = "OA_AZURE_SIGNING_ENDPOINT";
    pub(crate) const AZURE_ACCOUNT: &str = "OA_AZURE_SIGNING_ACCOUNT";
    pub(crate) const AZURE_PROFILE: &str = "OA_AZURE_SIGNING_PROFILE";
}

/// The operating system family of a target triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Os {
    Windows,
    Macos,
    Linux,
}

/// A target triple Open Architect is distributed for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Target {
    pub(crate) triple: String,
    pub(crate) os: Os,
    /// `x86_64`, `aarch64` or `universal`.
    pub(crate) arch: &'static str,
}

impl Target {
    pub(crate) fn parse(triple: &str) -> Result<Self> {
        let os = if triple.contains("-windows-") {
            Os::Windows
        } else if triple.ends_with("-apple-darwin") {
            Os::Macos
        } else if triple.contains("-linux-") {
            Os::Linux
        } else {
            bail!("{triple} is not a Windows, macOS or Linux target");
        };
        let arch = match triple.split('-').next() {
            Some("x86_64") => "x86_64",
            Some("aarch64") => "aarch64",
            Some("universal") if os == Os::Macos => "universal",
            _ => bail!("{triple}: only x86_64, aarch64 and universal macOS builds are distributed"),
        };
        Ok(Self {
            triple: triple.to_owned(),
            os,
            arch,
        })
    }

    /// `windows-x86_64`, `macos-universal`, `linux-aarch64`, ...
    pub(crate) fn platform(&self) -> String {
        let os = match self.os {
            Os::Windows => "windows",
            Os::Macos => "macos",
            Os::Linux => "linux",
        };
        format!("{os}-{}", self.arch)
    }

    /// The Rust targets whose command line executables make up this one.
    fn cli_triples(&self) -> Vec<String> {
        if self.arch == "universal" {
            vec!["aarch64-apple-darwin".into(), "x86_64-apple-darwin".into()]
        } else {
            vec![self.triple.clone()]
        }
    }

    fn exe_suffix(&self) -> &'static str {
        if self.os == Os::Windows { ".exe" } else { "" }
    }

    /// The bundles built by default.
    pub(crate) fn default_bundles(&self) -> &'static str {
        match self.os {
            Os::Windows => "nsis,msi",
            Os::Macos => "app,dmg",
            Os::Linux => "appimage,deb,rpm",
        }
    }
}

/// What a file produced by `tauri build` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Nsis,
    Msi,
    Dmg,
    AppArchive,
    AppImage,
    Deb,
    Rpm,
}

impl Kind {
    /// Recognises a bundle by its file name; `None` for anything else.
    pub(crate) fn of(file_name: &str) -> Option<Self> {
        let name = file_name.to_ascii_lowercase();
        [
            ("-setup.exe", Self::Nsis),
            (".msi", Self::Msi),
            (".dmg", Self::Dmg),
            (".app.tar.gz", Self::AppArchive),
            (".appimage", Self::AppImage),
            (".deb", Self::Deb),
            (".rpm", Self::Rpm),
        ]
        .into_iter()
        .find_map(|(end, kind)| name.ends_with(end).then_some(kind))
    }

    pub(crate) const fn suffix(self) -> &'static str {
        match self {
            Self::Nsis => "-setup.exe",
            Self::Msi => ".msi",
            Self::Dmg => ".dmg",
            Self::AppArchive => ".app.tar.gz",
            Self::AppImage => ".AppImage",
            Self::Deb => ".deb",
            Self::Rpm => ".rpm",
        }
    }

    /// The installer name the updater looks up (`{os}-{arch}-{installer}`).
    pub(crate) const fn updater_installer(self) -> Option<&'static str> {
        match self {
            Self::Nsis => Some("nsis"),
            Self::Msi => Some("msi"),
            Self::AppArchive => Some("app"),
            Self::AppImage => Some("appimage"),
            Self::Deb => Some("deb"),
            Self::Rpm => Some("rpm"),
            Self::Dmg => None,
        }
    }
}

/// The release name of a bundle.
pub(crate) fn asset_name(version: &str, target: &Target, kind: Kind) -> String {
    format!(
        "open-architect_{version}_{}{}",
        target.platform(),
        kind.suffix()
    )
}

/// `cargo xtask dist`.
pub(crate) fn run(target: Option<&str>, bundles: Option<&str>) -> Result<()> {
    let root = workspace_root();
    let version = version::check(&root)?;
    let target = Target::parse(&match target {
        Some(t) => t.to_owned(),
        None => host_triple()?,
    })?;
    let bundles = bundles.unwrap_or_else(|| target.default_bundles());
    let dist = target_dir(&root)?.join("dist");
    let stage = dist.join("stage").join(target.platform());
    let out = dist.join("out");
    for dir in [&stage, &out] {
        if dir.exists() {
            std::fs::remove_dir_all(dir).with_context(|| format!("clearing {}", dir.display()))?;
        }
        std::fs::create_dir_all(dir)?;
    }
    println!(
        "\n==> dist: Open Architect {version} for {}",
        target.platform()
    );

    let cli = build_cli(&root, &target, &stage)?;
    let notices = stage.join(crate::notices::FILE_NAME);
    crate::notices::generate(&root, &notices)?;
    let licence = stage.join("LICENSE.txt");
    std::fs::copy(root.join("LICENSE"), &licence).context("copying LICENSE")?;

    let config = dist_config(&target, &cli, &notices, &licence, &Secrets::from_env());
    let config_file = dist.join("tauri.dist.json");
    std::fs::write(&config_file, serde_json::to_string_pretty(&config)?)?;

    // Bundles of an earlier build or version must not be collected.
    let bundle_dir = target_dir(&root)?
        .join(&target.triple)
        .join("release")
        .join("bundle");
    if bundle_dir.exists() {
        std::fs::remove_dir_all(&bundle_dir)
            .with_context(|| format!("clearing {}", bundle_dir.display()))?;
    }
    let desktop = root.join("apps").join("desktop");
    ensure_node_modules(&desktop)?;
    step(
        "tauri build",
        npm(&desktop)
            .args(["run", "tauri", "--", "build", "--ci", "--target"])
            .arg(&target.triple)
            .args(["--bundles", bundles, "--config"])
            .arg(&config_file),
    )?;

    let mut assets = collect(&bundle_dir, &version, &target, &out)?;
    let cli_name = format!("open-architect{}", target.exe_suffix());
    let mcpb = out.join(version::mcpb_asset(&version, &target.platform()));
    write_mcpb(&root, &cli.join(&cli_name), &cli_name, &target, &mcpb)?;
    assets.push(mcpb);
    write_checksums(&out)?;
    println!(
        "\ninstallers for {} in {}:",
        target.platform(),
        out.display()
    );
    for asset in &assets {
        let size = std::fs::metadata(asset).map_or(0, |m| m.len());
        println!(
            "  {:>8.1} MB  {}",
            mb(size),
            asset.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "a size for display")]
fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn host_triple() -> Result<String> {
    let output = Command::new("rustc")
        .arg("-vV")
        .output()
        .context("running rustc -vV")?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("host: ").map(str::to_owned))
        .context("rustc -vV printed no host")
}

/// Builds the command line executable into `stage/cli/`, named as the
/// bundle configuration expects, and returns that directory.
fn build_cli(root: &Path, target: &Target, stage: &Path) -> Result<PathBuf> {
    let cli_dir = stage.join("cli");
    std::fs::create_dir_all(&cli_dir)?;
    let exe = format!("open-architect{}", target.exe_suffix());
    let target_root = target_dir(root)?;
    let mut built = Vec::new();
    for triple in target.cli_triples() {
        step(
            &format!("open-architect for {triple}"),
            cargo(root).args([
                "build",
                "--release",
                "--locked",
                "-p",
                "oa-cli",
                "--target",
                &triple,
            ]),
        )?;
        let one = target_root.join(&triple).join("release").join(&exe);
        // A universal build compiles the application once per architecture,
        // and each of those builds looks for the sidecar of its own triple.
        let per_triple = cli_dir.join(format!("open-architect-{triple}{}", target.exe_suffix()));
        std::fs::copy(&one, &per_triple).with_context(|| format!("copying {}", one.display()))?;
        built.push(one);
    }
    let staged = cli_dir.join(&exe);
    if let [one] = built.as_slice() {
        std::fs::copy(one, &staged).with_context(|| format!("copying {}", one.display()))?;
    } else {
        step(
            "lipo (universal open-architect)",
            Command::new("lipo")
                .arg("-create")
                .args(&built)
                .arg("-output")
                .arg(&staged),
        )?;
    }
    // A sidecar is looked up as `<name>-<target triple>`.
    let sidecar = cli_dir.join(format!(
        "open-architect-{}{}",
        target.triple,
        target.exe_suffix()
    ));
    if !sidecar.exists() {
        std::fs::copy(&staged, &sidecar)?;
    }
    Ok(cli_dir)
}

/// Signing material taken from the environment; each part is optional.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Secrets {
    pub(crate) updater_pubkey: Option<String>,
    pub(crate) updater_private_key: bool,
    /// Endpoint, account and certificate profile of Azure Artifact Signing.
    pub(crate) azure: Option<(String, String, String)>,
}

impl Secrets {
    fn from_env() -> Self {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let azure = match (
            var(env::AZURE_ENDPOINT),
            var(env::AZURE_ACCOUNT),
            var(env::AZURE_PROFILE),
        ) {
            (Some(e), Some(a), Some(p)) => Some((e, a, p)),
            _ => None,
        };
        Self {
            updater_pubkey: var(env::UPDATER_PUBKEY),
            updater_private_key: var(env::UPDATER_PRIVATE_KEY).is_some(),
            azure,
        }
    }
}

/// Forward slashes: Tauri reads these paths on every platform.
fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The configuration merged over `tauri.conf.json` for a distributed build.
pub(crate) fn dist_config(
    target: &Target,
    cli_dir: &Path,
    notices: &Path,
    licence: &Path,
    secrets: &Secrets,
) -> Value {
    let mut resources = serde_json::Map::new();
    resources.insert(slash(notices), crate::notices::FILE_NAME.into());
    resources.insert(slash(licence), "LICENSE.txt".into());
    let mut bundle = json!({ "licenseFile": slash(licence) });
    if target.os == Os::Windows {
        // `bin\open-architect.exe`, alone in the directory added to PATH.
        resources.insert(
            slash(&cli_dir.join("open-architect.exe")),
            "bin/open-architect.exe".into(),
        );
    } else {
        bundle["externalBin"] = json!([slash(&cli_dir.join("open-architect"))]);
    }
    bundle["resources"] = Value::Object(resources);
    let mut config = json!({ "bundle": bundle });

    // Updates are signed only when both keys are there; a key pair split
    // across builds would ship an updater that rejects every update.
    match (&secrets.updater_pubkey, secrets.updater_private_key) {
        (Some(pubkey), true) => {
            config["bundle"]["createUpdaterArtifacts"] = true.into();
            config["plugins"] = json!({ "updater": { "pubkey": pubkey } });
        }
        (Some(_), false) | (None, true) => println!(
            "warning: only one of {} and {} is set; building without updates",
            env::UPDATER_PUBKEY,
            env::UPDATER_PRIVATE_KEY
        ),
        (None, false) => {}
    }
    if target.os == Os::Windows
        && let Some((endpoint, account, profile)) = &secrets.azure
    {
        // `artifact-signing-cli` reads AZURE_CLIENT_ID, AZURE_CLIENT_SECRET
        // and AZURE_TENANT_ID from the environment.
        config["bundle"]["windows"] = json!({
            "signCommand": {
                "cmd": "artifact-signing-cli",
                "args": ["-e", endpoint, "-a", account, "-c", profile, "%1"]
            }
        });
    }
    config
}

/// Copies every bundle (and its updater signature) under its release name.
fn collect(bundle_dir: &Path, version: &str, target: &Target, out: &Path) -> Result<Vec<PathBuf>> {
    let mut assets = Vec::new();
    for file in files_below(bundle_dir)? {
        let name = file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (base, signature) = match name.strip_suffix(".sig") {
            Some(base) => (base.to_owned(), true),
            None => (name.clone(), false),
        };
        let Some(kind) = Kind::of(&base) else {
            continue;
        };
        let mut release = asset_name(version, target, kind);
        if signature {
            release.push_str(".sig");
        }
        let dest = out.join(&release);
        ensure!(!dest.exists(), "two bundles are both named {release}");
        std::fs::copy(&file, &dest).with_context(|| format!("copying {}", file.display()))?;
        assets.push(dest);
    }
    ensure!(
        assets
            .iter()
            .any(|a| !a.to_string_lossy().ends_with(".sig")),
        "tauri build left no bundles in {}",
        bundle_dir.display()
    );
    assets.sort();
    Ok(assets)
}

pub(crate) fn files_below(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in
            std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?
        {
            let path = entry?.path();
            // A macOS `.app` is a directory; its archive is collected instead.
            if path.is_dir() && path.extension().is_none_or(|e| e != "app") {
                pending.push(path);
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The bundle icon, next to the manifest that names it.
const MCPB_ICON: &str = "icon.png";

/// The MCP Bundle for one platform: the manifest of `apps/desktop/mcpb`,
/// limited to that platform, its icon, and the command line executable as
/// `server/open-architect`.
fn write_mcpb(root: &Path, cli: &Path, cli_name: &str, target: &Target, out: &Path) -> Result<()> {
    let dir = root.join("apps").join("desktop").join("mcpb");
    let manifest = mcpb_manifest(&version::json(&dir.join("manifest.json"))?, target.os);
    let file = std::fs::File::create(out).with_context(|| format!("creating {}", out.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let text = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    zip.start_file("manifest.json", text)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
    let icon = dir.join(MCPB_ICON);
    zip.start_file(MCPB_ICON, text)?;
    zip.write_all(&std::fs::read(&icon).with_context(|| format!("reading {}", icon.display()))?)?;
    zip.start_file(format!("server/{cli_name}"), text.unix_permissions(0o755))?;
    zip.write_all(&std::fs::read(cli).with_context(|| format!("reading {}", cli.display()))?)?;
    zip.start_file("LICENSE.txt", text)?;
    zip.write_all(&std::fs::read(root.join("LICENSE"))?)?;
    zip.finish()?;
    Ok(())
}

/// The bundle manifest for one operating system.
pub(crate) fn mcpb_manifest(template: &Value, os: Os) -> Value {
    let mut manifest = template.clone();
    let platform = match os {
        Os::Windows => "win32",
        Os::Macos => "darwin",
        Os::Linux => "linux",
    };
    manifest["compatibility"]["platforms"] = json!([platform]);
    if os == Os::Windows {
        manifest["server"]["entry_point"] = "server/open-architect.exe".into();
    }
    manifest
}

/// `SHA256SUMS.txt` over every other file of `dir`, in the format
/// `sha256sum -c` reads.
pub(crate) fn write_checksums(dir: &Path) -> Result<()> {
    let mut lines = String::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.file_name().is_some_and(|n| n != "SHA256SUMS.txt"))
        .collect();
    files.sort();
    for file in files {
        let _ = writeln!(
            lines,
            "{}  {}",
            sha256_hex(&file)?,
            file.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    std::fs::write(dir.join("SHA256SUMS.txt"), lines)?;
    Ok(())
}

pub(crate) fn sha256_hex(file: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut reader =
        std::fs::File::open(file).with_context(|| format!("opening {}", file.display()))?;
    std::io::copy(&mut reader, &mut hasher)?;
    Ok(hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        }))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::{Kind, Os, Secrets, Target, asset_name, dist_config, mcpb_manifest};

    #[test]
    fn targets() {
        let windows = Target::parse("x86_64-pc-windows-msvc").unwrap();
        assert_eq!(windows.platform(), "windows-x86_64");
        assert_eq!(windows.cli_triples(), ["x86_64-pc-windows-msvc"]);
        let mac = Target::parse("universal-apple-darwin").unwrap();
        assert_eq!(mac.platform(), "macos-universal");
        assert_eq!(
            mac.cli_triples(),
            ["aarch64-apple-darwin", "x86_64-apple-darwin"]
        );
        assert_eq!(
            Target::parse("aarch64-unknown-linux-gnu")
                .unwrap()
                .platform(),
            "linux-aarch64"
        );
        assert!(Target::parse("wasm32-unknown-unknown").is_err());
        assert!(Target::parse("i686-pc-windows-msvc").is_err());
        assert!(Target::parse("universal-unknown-linux-gnu").is_err());
    }

    #[test]
    fn bundles_get_release_names() {
        let windows = Target::parse("x86_64-pc-windows-msvc").unwrap();
        let kind = Kind::of("Open Architect_0.1.0_x64-setup.exe").unwrap();
        assert_eq!(kind, Kind::Nsis);
        assert_eq!(
            asset_name("0.1.0", &windows, kind),
            "open-architect_0.1.0_windows-x86_64-setup.exe"
        );
        assert_eq!(
            Kind::of("Open Architect_0.1.0_x64_en-US.msi"),
            Some(Kind::Msi)
        );
        assert_eq!(
            Kind::of("Open Architect.app.tar.gz"),
            Some(Kind::AppArchive)
        );
        assert_eq!(
            Kind::of("open-architect_0.1.0_amd64.AppImage"),
            Some(Kind::AppImage)
        );
        assert_eq!(
            Kind::of("open-architect-0.1.0-1.x86_64.rpm"),
            Some(Kind::Rpm)
        );
        assert_eq!(Kind::of("open-architect-desktop.exe"), None);
        assert_eq!(Kind::of("latest.json"), None);
    }

    #[test]
    fn unsigned_windows_config() {
        let windows = Target::parse("x86_64-pc-windows-msvc").unwrap();
        let config = dist_config(
            &windows,
            Path::new("D:/t/cli"),
            Path::new("D:/t/N.txt"),
            Path::new("D:/t/LICENSE.txt"),
            &Secrets::default(),
        );
        assert_eq!(
            config["bundle"]["resources"]["D:/t/cli/open-architect.exe"],
            "bin/open-architect.exe"
        );
        assert!(config["bundle"]["externalBin"].is_null());
        assert!(config["bundle"]["createUpdaterArtifacts"].is_null());
        assert!(config["plugins"].is_null());
        assert!(config["bundle"]["windows"].is_null());
    }

    #[test]
    fn signed_builds_only_with_every_secret() {
        let mac = Target::parse("universal-apple-darwin").unwrap();
        let both = Secrets {
            updater_pubkey: Some("KEY".into()),
            updater_private_key: true,
            azure: Some(("e".into(), "a".into(), "p".into())),
        };
        let paths = (Path::new("/t/cli"), Path::new("/t/N"), Path::new("/t/L"));
        let config = dist_config(&mac, paths.0, paths.1, paths.2, &both);
        assert_eq!(
            config["bundle"]["externalBin"],
            json!(["/t/cli/open-architect"])
        );
        assert_eq!(config["bundle"]["createUpdaterArtifacts"], true);
        assert_eq!(config["plugins"]["updater"]["pubkey"], "KEY");
        assert!(
            config["bundle"]["windows"].is_null(),
            "Azure signs Windows only"
        );
        let windows = Target::parse("x86_64-pc-windows-msvc").unwrap();
        let config = dist_config(&windows, paths.0, paths.1, paths.2, &both);
        assert_eq!(
            config["bundle"]["windows"]["signCommand"]["cmd"],
            "artifact-signing-cli"
        );
        let half = Secrets {
            updater_pubkey: Some("KEY".into()),
            ..Secrets::default()
        };
        let config = dist_config(&mac, paths.0, paths.1, paths.2, &half);
        assert!(config["plugins"].is_null());
        assert!(config["bundle"]["createUpdaterArtifacts"].is_null());
    }

    #[test]
    fn mcpb_manifest_per_platform() {
        let template =
            crate::version::json(&crate::workspace_root().join("apps/desktop/mcpb/manifest.json"))
                .unwrap();
        let windows = mcpb_manifest(&template, Os::Windows);
        assert_eq!(windows["compatibility"]["platforms"], json!(["win32"]));
        assert_eq!(
            windows["server"]["entry_point"],
            "server/open-architect.exe"
        );
        assert_eq!(
            windows["server"]["mcp_config"]["platform_overrides"]["win32"]["command"],
            "${__dirname}/server/open-architect.exe"
        );
        assert_eq!(windows["icon"], super::MCPB_ICON);
        assert!(
            crate::workspace_root()
                .join("apps/desktop/mcpb")
                .join(super::MCPB_ICON)
                .is_file()
        );
        let linux = mcpb_manifest(&template, Os::Linux);
        assert_eq!(linux["server"]["entry_point"], "server/open-architect");
        assert_eq!(
            linux["server"]["mcp_config"]["args"],
            json!(["mcp", "--app"])
        );
    }
}
