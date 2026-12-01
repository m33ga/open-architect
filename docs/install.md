# Installing Open Architect

Open Architect is distributed as installers on the [GitHub Releases page](https://github.com/m33ga/open-architect/releases). Every release has installers for Windows, macOS and Linux (x64 and arm64), an MCP Bundle per platform for Claude Desktop, a `SHA256SUMS.txt` file with the checksum of every file, and a software bill of materials (`.spdx.json`).

> **Version 0.1.0 is not signed.** It has no Windows code signature, is neither signed nor notarised for macOS, and carries no update signature, so it cannot update itself. Windows and macOS therefore ask before the first start; each section below shows what you see and how to continue safely. [Unsigned builds](#unsigned-builds) explains why, and [Verifying a download](#verifying-a-download) shows how to check a file before you run it.

Release files are named `open-architect_<version>_<platform><kind>`. Version 0.1.0 has these:

| System | File | What it is |
|--------|------|------------|
| Windows 10 and 11, x64 | `open-architect_0.1.0_windows-x86_64-setup.exe` | Installer for your user account; no administrator rights needed. Recommended. |
| | `open-architect_0.1.0_windows-x86_64.msi` | Installer for all users of the machine, for managed deployment (Intune, Group Policy, SCCM). Needs administrator rights. |
| macOS 11 or later, Apple silicon and Intel | `open-architect_0.1.0_macos-universal.dmg` | Disk image with the app. |
| Linux x64 | `open-architect_0.1.0_linux-x86_64.deb` | Debian, Ubuntu and derivatives. |
| | `open-architect_0.1.0_linux-x86_64.rpm` | Fedora, openSUSE, RHEL and derivatives. |
| | `open-architect_0.1.0_linux-x86_64.AppImage` | Runs on most distributions without installing. |
| Linux arm64 | `open-architect_0.1.0_linux-aarch64.deb`, `.rpm`, `.AppImage` | The same three for 64-bit Arm. |
| Any | `open-architect_0.1.0_<platform>.mcpb` | MCP Bundle, one for each platform above: connects Claude Desktop to a running Open Architect in one click. |
| | `SHA256SUMS.txt` | The SHA-256 checksum of every other file. |
| | `open-architect_v0.1.0.spdx.json` | Software bill of materials. |
| | `server.json` | The entry for the MCP registry. |

A release that is signed for in-app updates also carries updater files (`.sig`, `latest.json` and the macOS `.app.tar.gz`); 0.1.0 has none.

## What has been tested

- **Windows:** the per-user installer (`-setup.exe`) has been installed, upgraded and uninstalled on a real Windows machine. The release build also installs it silently, runs the installed program and uninstalls it again. The MSI is built by the same workflow but has not been installed by a person.
- **macOS and Linux:** the release build checks the packages automatically (it opens the disk image and checks the app, and unpacks the `.deb` and runs the command line and the MCP server from it), but nobody has installed them on a real Mac or Linux machine yet. The `.rpm` and the AppImage are built but not checked. If something does not work, please [open an issue](https://github.com/m33ga/open-architect/issues).

## Windows

1. Download `open-architect_0.1.0_windows-x86_64-setup.exe`. Your browser may say that the file is not commonly downloaded; choose **Keep** (in Edge, under **...**, then **Keep anyway**).
2. Run it. Because the installer is not signed, Windows SmartScreen says "Windows protected your PC". Choose **More info**: the publisher shows as "Unknown publisher". Check that the file name is the one you downloaded from the Releases page (and, if you like, its checksum), then choose **Run anyway**.
3. The installer puts Open Architect into `%LOCALAPPDATA%\Open Architect` (you can choose another folder), adds a Start menu entry, makes Open Architect the program for `.qea` and `.qeax` project files, and adds the `open-architect` command to your PATH. If Microsoft Edge WebView2 is missing (it is part of Windows 10 and 11 since 2021), the installer installs it.

On Windows 11 with **Smart App Control** switched on, unsigned installers are blocked and there is no **Run anyway**; 0.1.0 cannot be installed there while Smart App Control is on. Some company policies block unsigned installers in the same way.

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

**Upgrading:** run the installer of the new version; it replaces the old one in place and keeps your settings. 0.1.0 cannot update itself (see [Updates](#updates)).

**Uninstalling:** **Settings > Apps > Open Architect > Uninstall**, or run `uninstall.exe` in the install folder. It removes the program, the Start menu entry, the file associations and the PATH entry. Your project files are never touched. To also delete your settings and the agent token, tick the option to delete the application data in the uninstaller (or pass `/DELETEAPPDATA`); otherwise `%LOCALAPPDATA%\org.openarchitect.desktop` stays for a later installation, and so does the registry key `HKEY_CURRENT_USER\Software\Open Architect contributors`, which remembers the install folder.

**Silent and managed installation:**

```powershell
# Per user, silent, without touching PATH, into a chosen folder (/D must come last)
open-architect_0.1.0_windows-x86_64-setup.exe /S /NOPATH /D=C:\Tools\Open Architect
"%LOCALAPPDATA%\Open Architect\uninstall.exe" /S

# All users, with the MSI
msiexec /i open-architect_0.1.0_windows-x86_64.msi /qn
msiexec /i open-architect_0.1.0_windows-x86_64.msi /qn ADD_TO_PATH=0   # without the PATH entry
msiexec /x open-architect_0.1.0_windows-x86_64.msi /qn
```

The NSIS installer accepts `/S` (silent), `/P` (passive, progress only), `/D=<folder>` and `/NOPATH`; the uninstaller `/S` and `/DELETEAPPDATA`. When you run a newer installer by hand, pass `/NOPATH` again if you used it before.

## macOS

1. Download `open-architect_0.1.0_macos-universal.dmg`, open it and drag **Open Architect** to **Applications**.
2. Start it from Applications. Because the app is not signed or notarised, macOS does not open it the first time. What it says depends on the macOS version:
   - "Apple could not verify "Open Architect" is free of malware" (or "cannot be opened because the developer cannot be verified"): choose **Done**, open **System Settings > Privacy & Security**, scroll to the message about Open Architect, choose **Open Anyway** and confirm with your password. On macOS 14 and earlier, right-clicking the app and choosing **Open** also works.
   - ""Open Architect" is damaged and can't be opened": the app is not damaged; macOS says this about unsigned apps that carry the download quarantine flag. Do not move it to the Bin. Check the download's checksum (see [Verifying a download](#verifying-a-download)), then remove the flag in a terminal:

     ```sh
     xattr -dr com.apple.quarantine "/Applications/Open Architect.app"
     ```

   Either way macOS asks only once. The same `xattr` command also helps if the command line below is refused when you run it from a terminal.
3. Double clicking a `.qea` or `.qeax` file then offers Open Architect, and **Open With** lists it.

The command line lives inside the app. Put it on your PATH once:

```sh
sudo ln -sf "/Applications/Open Architect.app/Contents/MacOS/open-architect" /usr/local/bin/open-architect
open-architect --version
```

Uninstall by moving the app to the Bin. Settings are in `~/Library/Application Support/Open Architect` and `~/Library/Application Support/org.openarchitect.desktop`; remove them if you want them gone, and the symlink with `sudo rm /usr/local/bin/open-architect`.

## Linux

Linux shows no warning for unsigned software. The packages and the AppImage are not signed, so check the checksum if you want to be sure of a download. On 64-bit Arm, use the `aarch64` files instead of the `x86_64` ones below.

Debian and Ubuntu:

```sh
sudo apt install ./open-architect_0.1.0_linux-x86_64.deb
```

Fedora, openSUSE and RHEL:

```sh
sudo dnf install ./open-architect_0.1.0_linux-x86_64.rpm
```

Both install `/usr/bin/open-architect-desktop` (the application), `/usr/bin/open-architect` (the command line), a desktop entry, icons and the `application/x-open-architect-project` MIME type for `.qea` and `.qeax` files. They need WebKitGTK 4.1, which the package manager installs. Remove them with `sudo apt remove open-architect` or `sudo dnf remove open-architect`; settings in `~/.local/share/org.openarchitect.desktop` and `~/.local/state/open-architect` stay.

AppImage, without installing:

```sh
chmod +x open-architect_0.1.0_linux-x86_64.AppImage
./open-architect_0.1.0_linux-x86_64.AppImage                 # the application
./open-architect_0.1.0_linux-x86_64.AppImage mcp --app       # the MCP server, for agent configurations
```

The AppImage needs FUSE 2 (`libfuse2`, or `libfuse2t64` on Ubuntu 24.04); without it, run it with `--appimage-extract-and-run`. Keep the AppImage where it is once agents are connected: their configurations name its path. The AppImage runs the application and the MCP server (`mcp`) only; for the other `open-architect` commands, install a package.

Linux builds target glibc 2.35 (Ubuntu 22.04, Debian 12, Fedora 36) or later.

## Connecting agents

After installing, connect your MCP client from the **Agents** panel or with `open-architect connect <client>`; see [Connect your agent](agents.md). The configuration they write names the installed executable by its absolute path, so reinstalling into another folder means connecting again. For Claude Desktop you can instead install the release's `.mcpb` file for your platform (double click it, or **Settings > Extensions > Install Extension**).

## Updates

Version 0.1.0 was built without an update key, so it cannot update itself. **Help > Check for Updates** says so and points to the [Releases page](https://github.com/m33ga/open-architect/releases), and **Settings > Check for Updates at Start** (off by default) finds nothing to offer. To move to a newer version, download its installer and run it over the old one, as described above for each system; settings and projects stay.

A release that is signed for updates has working in-app updates: **Help > Check for Updates** then looks for a newer release, shows its notes, and on **Install and Restart** downloads it, checks its signature against the key built into Open Architect, installs it and restarts. That works for the Windows installers, the macOS app, the AppImage, and the deb and rpm packages (which ask for your password to install). An installation of 0.1.0 has no key, so it has to be upgraded by hand at least once. The release notes of each release say whether it can update itself.

## Verifying a download

Every release lists the SHA-256 of each file in `SHA256SUMS.txt`. Download it into the folder that holds the file you want to check:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt          # Linux
shasum -a 256 --check --ignore-missing SHA256SUMS.txt      # macOS
```

```powershell
(Get-FileHash .\open-architect_0.1.0_windows-x86_64-setup.exe -Algorithm SHA256).Hash
# compare with the line for that file in SHA256SUMS.txt
```

Releases also carry signed [build provenance](https://docs.github.com/actions/security-for-github-actions/using-artifact-attestations) that proves a file was built by this repository's release workflow from the tagged commit. With the GitHub CLI:

```sh
gh attestation verify open-architect_0.1.0_windows-x86_64-setup.exe --repo m33ga/open-architect
```

For an unsigned release this is the strongest check available: it ties the file you downloaded to the public source and the public build log.

The `.spdx.json` file lists every Rust crate and npm package the release was built from.

## Unsigned builds

Code signing certificates cost money and need an identity check of the person or organisation behind them; the project does not have them yet, so 0.1.0 is unsigned on every system. An unsigned build is built by the same public workflow from the same source, and its checksum and provenance can be verified as above. What changes is how the operating system greets it:

- **Windows:** SmartScreen shows "Windows protected your PC" with "Unknown publisher". **More info > Run anyway** continues. Smart App Control and some company policies block unsigned installers entirely.
- **macOS:** Gatekeeper refuses an app that Apple has not notarised. **Privacy & Security > Open Anyway**, or removing the quarantine attribute as shown above, allows it once.
- **Linux:** nothing is shown; packages and AppImages are not signed. Verify the checksum.
- **Updates:** without an update signature there are no in-app updates; install newer versions by hand.

The release notes of each release say which signatures it carries.
