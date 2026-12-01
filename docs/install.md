# Installing Open Architect

Open Architect is distributed as installers on the [GitHub Releases page](https://github.com/m33ga/open-architect/releases). Every release has installers for Windows, macOS and Linux, an MCP Bundle per platform for Claude Desktop, a `SHA256SUMS.txt` file and a software bill of materials (`.spdx.json`).

> The repository is private for now, so the download links below work only for people with access to it. They start working for everyone when the project is made public.

Release files are named `open-architect_<version>_<platform><kind>`:

| System | File | What it is |
|--------|------|------------|
| Windows 10 and 11, x64 | `..._windows-x86_64-setup.exe` | Installer for your user account; no administrator rights needed. Recommended. |
| | `..._windows-x86_64.msi` | Installer for all users of the machine, for managed deployment (Intune, Group Policy, SCCM). Needs administrator rights. |
| macOS 11 or later, Apple silicon and Intel | `..._macos-universal.dmg` | Disk image with the app. |
| Linux x64 | `..._linux-x86_64.deb` | Debian, Ubuntu and derivatives. |
| | `..._linux-x86_64.rpm` | Fedora, openSUSE, RHEL and derivatives. |
| | `..._linux-x86_64.AppImage` | Runs on most distributions without installing. |
| Linux arm64 | `..._linux-aarch64.*` | The same three, from releases made while the repository is public. |
| Any | `..._<platform>.mcpb` | MCP Bundle: connects Claude Desktop to a running Open Architect in one click. |

Other files on a release page are for the updater (`.sig`, `latest.json`, `.app.tar.gz`) and for package registries (`server.json`).

## Windows

1. Download `open-architect_<version>_windows-x86_64-setup.exe` and run it.
2. Windows SmartScreen may say "Windows protected your PC" (see [unsigned builds](#unsigned-builds)). Choose **More info**, check that the publisher and file name are what you expect, then **Run anyway**.
3. The installer puts Open Architect into `%LOCALAPPDATA%\Open Architect` (you can choose another folder), adds a Start menu entry, makes Open Architect the program for `.qea` and `.qeax` project files, and adds the `open-architect` command to your PATH. If Microsoft Edge WebView2 is missing (it is part of Windows 10 and 11 since 2021), the installer installs it.

Open a **new** terminal afterwards and check:

```powershell
open-architect --version
open-architect open            # starts the application
open-architect open model.qea  # starts it with a project
```

What is installed where:

| Path | Contents |
|------|----------|
| `<install folder>\open-architect-desktop.exe` | The application. Agent configurations written by the Agents panel point here. |
| `<install folder>\bin\open-architect.exe` | The command line (`mcp`, `connect`, `export`, `info`, ...). Only this folder is added to PATH. |
| `<install folder>\LICENSE.txt`, `THIRD-PARTY-NOTICES.txt` | Licences, also shown in **Help > About Open Architect**. |
| `%LOCALAPPDATA%\org.openarchitect.desktop` | Window state, the web view's data, and in `agents\` the agent connection settings and token. |

**Upgrading:** run the installer of the new version; it replaces the old one in place and keeps your settings. Or use **Help > Check for Updates** (see [updates](#updates)).

**Uninstalling:** **Settings > Apps > Open Architect > Uninstall**, or run `uninstall.exe` in the install folder. It removes the program, the Start menu entry, the file associations and the PATH entry. Your project files are never touched. To also delete your settings and the agent token, tick the option to delete the application data in the uninstaller (or pass `/DELETEAPPDATA`); otherwise `%LOCALAPPDATA%\org.openarchitect.desktop` stays for a later installation, and so does the registry key `HKEY_CURRENT_USER\Software\Open Architect contributors`, which remembers the install folder.

**Silent and managed installation:**

```powershell
# Per user, silent, without touching PATH, into a chosen folder (/D must come last)
open-architect_1.2.0_windows-x86_64-setup.exe /S /NOPATH /D=C:\Tools\Open Architect
"%LOCALAPPDATA%\Open Architect\uninstall.exe" /S

# All users, with the MSI
msiexec /i open-architect_1.2.0_windows-x86_64.msi /qn
msiexec /i open-architect_1.2.0_windows-x86_64.msi /qn ADD_TO_PATH=0   # without the PATH entry
msiexec /x open-architect_1.2.0_windows-x86_64.msi /qn
```

The NSIS installer accepts `/S` (silent), `/P` (passive, progress only), `/D=<folder>` and `/NOPATH`; the uninstaller `/S` and `/DELETEAPPDATA`. In-app updates remember `/NOPATH`; when you run a newer installer by hand, pass it again.

## macOS

1. Download `open-architect_<version>_macos-universal.dmg`, open it and drag **Open Architect** to **Applications**.
2. Start it from Applications. If the build is not notarised (see [unsigned builds](#unsigned-builds)), macOS says it "cannot be opened because Apple cannot check it for malicious software" or that it "is damaged". Open **System Settings > Privacy & Security**, scroll to the message about Open Architect and choose **Open Anyway**; or, in a terminal:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/Open Architect.app"
   ```

3. Double clicking a `.qea` or `.qeax` file then offers Open Architect, and **Open With** lists it.

The command line lives inside the app. Put it on your PATH once:

```sh
sudo ln -sf "/Applications/Open Architect.app/Contents/MacOS/open-architect" /usr/local/bin/open-architect
open-architect --version
```

With Homebrew, once the project's tap exists (`packaging/README.md`): `brew install --cask m33ga/tap/open-architect` installs the app and links the command for you.

Uninstall by moving the app to the Bin. Settings are in `~/Library/Application Support/Open Architect` and `~/Library/Application Support/org.openarchitect.desktop`; remove them if you want them gone, and the symlink with `sudo rm /usr/local/bin/open-architect`.

## Linux

Debian and Ubuntu:

```sh
sudo apt install ./open-architect_1.2.0_linux-x86_64.deb
```

Fedora, openSUSE and RHEL:

```sh
sudo dnf install ./open-architect_1.2.0_linux-x86_64.rpm
```

Both install `/usr/bin/open-architect-desktop` (the application), `/usr/bin/open-architect` (the command line), a desktop entry, icons and the `application/x-open-architect-project` MIME type for `.qea` and `.qeax` files. They need WebKitGTK 4.1, which the package manager installs. Remove them with `sudo apt remove open-architect` or `sudo dnf remove open-architect`; settings in `~/.local/share/org.openarchitect.desktop` and `~/.local/state/open-architect` stay.

AppImage, without installing:

```sh
chmod +x open-architect_1.2.0_linux-x86_64.AppImage
./open-architect_1.2.0_linux-x86_64.AppImage                 # the application
./open-architect_1.2.0_linux-x86_64.AppImage mcp --app       # the MCP server, for agent configurations
```

The AppImage needs FUSE 2 (`libfuse2`, or `libfuse2t64` on Ubuntu 24.04); without it, run it with `--appimage-extract-and-run`. Keep the AppImage where it is once agents are connected: their configurations name its path. The AppImage has no separate `open-architect` command; use a package for that.

Linux builds target glibc 2.35 (Ubuntu 22.04, Debian 12, Fedora 36) or later.

## Connecting agents

After installing, connect your MCP client from the **Agents** panel or with `open-architect connect <client>`; see [Connect your agent](agents.md). The configuration they write names the installed executable by its absolute path, so reinstalling into another folder means connecting again. For Claude Desktop you can instead install the release's `.mcpb` file for your platform (double click it, or **Settings > Extensions > Install Extension**).

## Updates

**Help > Check for Updates** looks for a newer release, shows its notes, and on **Install and Restart** downloads it, checks its signature against the key built into Open Architect, installs it and restarts. **Settings > Check for Updates at Start** does the check at every start; it is off by default, because Open Architect makes no network request you did not ask for.

The updater works for the Windows installers, the macOS app, the AppImage, and the deb and rpm packages (which ask for your password to install). It needs releases that were signed for it; a build without an update key says so and points to the releases page. While the repository is private the update check cannot reach the releases and reports an error.

## Verifying a download

Every release lists the SHA-256 of each file in `SHA256SUMS.txt`:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt          # Linux
shasum -a 256 --check --ignore-missing SHA256SUMS.txt      # macOS
```

```powershell
(Get-FileHash .\open-architect_1.2.0_windows-x86_64-setup.exe -Algorithm SHA256).Hash
# compare with the line for that file in SHA256SUMS.txt
```

Releases made while the repository is public also carry signed [build provenance](https://docs.github.com/actions/security-for-github-actions/using-artifact-attestations) that proves a file was built by this repository's release workflow from the tagged commit. With the GitHub CLI:

```sh
gh attestation verify open-architect_1.2.0_windows-x86_64-setup.exe --repo m33ga/open-architect
```

The `.spdx.json` file lists every Rust crate and npm package the release was built from.

## Unsigned builds

Code signing certificates cost money and need an organisation behind them; until the project has them, releases may be unsigned. An unsigned build is built by the same public workflow from the same source, and its checksum and provenance can be verified as above. What changes is how the operating system greets it:

- **Windows:** SmartScreen shows "Windows protected your PC" for an unsigned installer, and for a new signed one until it has built up a reputation. **More info > Run anyway** continues. Corporate policies may block unsigned installers entirely.
- **macOS:** Gatekeeper refuses an app that Apple has not notarised. **Privacy & Security > Open Anyway**, or removing the quarantine attribute as shown above, allows it once.
- **Linux:** packages and AppImages are not signed; verify the checksum.

The release notes of each release say which signatures it carries.
