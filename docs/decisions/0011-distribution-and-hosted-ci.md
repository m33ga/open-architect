# 0011 Distribution: installers, GitHub Releases and hosted CI

Status: accepted. Supersedes D-11 ("Quality gate without a hosted pipeline"); refines D-10. Implements NFR-085 and NFR-120 to NFR-127 as far as one Windows development machine can verify them; the release procedure is [`docs/releasing.md`](../releasing.md), the user side [`docs/install.md`](../install.md).

## Why D-11 changes

D-11 kept every check local and the repository free of hosted pipeline definitions. The owner now distributes installers for Windows, macOS and Linux through GitHub Releases. A macOS app bundle and Linux packages cannot be built on a Windows machine, so release builds need hosted runners of each system. Once they exist, running the same gate there before building is cheap insurance that the gate also holds off Windows.

## The local gate stays the source of truth

- `cargo xtask check` remains the one definition of the gate (NFR-145), run by the pre-push hook. `.github/workflows/ci.yml` calls it unchanged and adds no checks of its own, so a green local run and a green hosted run mean the same thing.
- The gate is correct on each system. The canvas agreement test drives Microsoft Edge on Windows and Google Chrome elsewhere (both preinstalled on GitHub's runners). The desktop end to end test drives the application through the DevTools protocol of WebView2, which WebKitGTK and WKWebView do not offer, so the gate skips it off Windows and says so. Everything else runs everywhere.
- Hosted minutes are spent sparingly while the repository is private: pull requests run the gate on Linux only; a manual run of CI can choose all three systems; the release workflow runs it on all three before it builds anything. Concurrent runs of one pull request cancel each other. Cargo and npm caches are kept per system.

## Release workflow

`.github/workflows/release.yml` runs on a version tag (`v1.2.3`, `v1.2.3-beta.1`) or by hand for an existing tag:

1. The gate on Windows, macOS and Linux (the CI workflow, called).
2. One build job per target: `x86_64-pc-windows-msvc`, `universal-apple-darwin` and `x86_64-unknown-linux-gnu`, plus `aarch64-unknown-linux-gnu` when the repository is public (GitHub's arm64 Linux runners are free for public repositories). Each runs `cargo xtask dist` and then `cargo xtask smoke`, which installs what was just built and checks it; nothing is uploaded that did not pass. Linux builds on Ubuntu 22.04 so that the AppImage and packages run on distributions with glibc 2.35 or later.
3. One publish job: release notes from the Conventional Commits since the previous tag (git-cliff, `cliff.toml`), an SPDX SBOM of the repository (Syft), `latest.json`, `server.json` and `SHA256SUMS.txt` (`cargo xtask release-assets`), build provenance and SBOM attestations, and a **draft** GitHub Release with every file. The owner reads the draft and publishes it; nothing reaches users before that.

The same `cargo xtask dist` builds the installers on a developer machine, so a release build is reproducible outside GitHub and the workflow holds no build logic of its own.

Workflow security: every action is pinned to a full commit SHA with its version in a comment; the workflows default to no permissions and grant each job only what it needs (`contents: read` for builds; `contents: write`, `id-token: write` and `attestations: write` for the publish job only); checkouts do not keep credentials; pull requests never see a secret, because only the tag-triggered release job reads secrets, and fork pull requests get none by GitHub's rules; signing secrets are passed only to the build step that uses them.

## Installers

Version: one source, the workspace version in `Cargo.toml`. `tauri.conf.json` has none, so the bundles take Cargo's; the files that must repeat it (`package.json`, `package-lock.json`, the MCP Bundle manifest, `server.json`) are checked by an xtask test and set together by `cargo xtask version X.Y.Z`.

| System | Files | Notes |
|--------|-------|-------|
| Windows x64 | `...-setup.exe` (NSIS), `.msi` (WiX) | NSIS: per user, no administrator rights (NFR-120), `/S` silent, `/D=` directory, `/NOPATH` opt out. MSI: per machine for managed deployment, `ADD_TO_PATH=0` opt out. Both: Start menu entry, uninstaller, `.qea` and `.qeax` associations (also listed in "Open with"), in place upgrades, WebView2 installed by the embedded bootstrapper when missing (NFR-124). |
| macOS universal | `.dmg`, `.app.tar.gz` (updater) | One app bundle for Apple silicon and Intel; `.qea`/`.qeax` document types with an exported type `org.openarchitect.qea`. |
| Linux x64 (arm64 when public) | `.AppImage`, `.deb`, `.rpm` | Desktop entry with the MIME type `application/x-open-architect-project`, defined by `/usr/share/mime/packages/open-architect.xml` in the deb and rpm. |
| All | `.mcpb` | MCP Bundle with the command line executable, per platform, for one-click install in Claude Desktop. |

The WebView2 bootstrapper is embedded (about 1.8 MB) rather than downloaded by the installer, so installation on a machine without the runtime works behind proxies that block the bootstrapper download but allow the runtime's own; the offline runtime (127 MB) would break the 60 MB installer budget (NFR-123).

The release profile builds with one code generation unit, full link time optimisation and stripped symbols. `panic` stays `unwind`, because the command layer catches a panic at the command boundary (NFR-026).

## One command, two executables (refines D-10)

Windows decides at link time whether a program owns a console. A windowed program cannot print to the terminal that started it, and a console program opens a console window when started from Explorer. So the installation holds two executables built from the same crates:

- `open-architect-desktop`: the application, which file associations, shortcuts and the Agents panel use. It also runs `open-architect-desktop mcp ...` headless (decision 0010); its standard handles work when a client starts it with pipes.
- `open-architect`: the command line, console program on Windows, with every headless subcommand (`mcp`, `connect`, `export`, `info`, ...) and `open-architect open [FILE]`, which starts the application installed beside it.

Where they live: Windows `<install dir>\open-architect-desktop.exe` and `<install dir>\bin\open-architect.exe`, with only `bin` on PATH (the install directory also holds the uninstaller, which must not be a command); macOS both in `Open Architect.app/Contents/MacOS/`, with a symlink to the command line executable as the documented (and Homebrew) way onto PATH; deb and rpm both in `/usr/bin`. The AppImage carries both but only the AppImage file itself is a command: `Open_Architect.AppImage mcp --app` runs the server.

A configuration that `connect` or the Agents panel writes names the absolute path of the executable that wrote it (`oa_mcp::launch::own_executable`). Inside an AppImage that path is a temporary mount that disappears when the program exits, so there it is the AppImage file (`$APPIMAGE`).

`open-architect` without arguments keeps printing its help rather than starting the window, so scripts and tests that run it never open one; D-10's "starts the desktop application by default" is `open-architect open`.

## Signing

Every signature is optional and switched on by the presence of its secrets; without them the release is complete and unsigned, and [`docs/install.md`](../install.md) explains what users then see.

- **Updates** (Tauri updater, minisign): the public key is the repository variable `OA_UPDATER_PUBKEY`, the private key and its password are secrets. `cargo xtask dist` enables updater artifacts and compiles the key into the application only when both halves are present.
- **Windows Authenticode**: Azure Artifact Signing (formerly Trusted Signing) through `artifact-signing-cli` as Tauri's sign command. SignPath Foundation's free open source signing is the alternative once the repository is public; it signs after the build through its own GitHub app, so it would replace the sign command, not extend it.
- **macOS**: Developer ID signing and notarisation by `tauri build` itself from the `APPLE_*` secrets.

## Updates in the application

The Tauri updater plugin checks `https://github.com/m33ga/open-architect/releases/latest/download/latest.json`, which only works while the repository is public. The check is opt in (NFR-080, NFR-125): **Help > Check for Updates** runs it on demand; a preference runs it at start. The dialog shows the version and release notes, downloads and verifies the signature, installs and restarts. Builds without an update key, and Linux package manager installations (deb, rpm), say that updates come from elsewhere instead of offering one.

## Alternatives considered

- `tauri-apps/tauri-action` instead of `cargo xtask dist`: it uploads to releases and writes `latest.json` itself, but it would make the workflow the only way to build a release and give a third party action the signing secrets. Rejected.
- Flatpak: the sandbox blocks what the product is for (agents starting `open-architect mcp` from other applications, the loopback server, arbitrary project file paths) unless most of it is opened with static permissions; not offered for now.
- One executable with `AttachConsole` on Windows: the shell does not wait for a windowed program and its prompt interleaves with the output. Rejected.
