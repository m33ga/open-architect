# Security policy

## Supported versions

Security fixes go into the latest release. Before 1.0 only the latest minor version is supported. Update from the [Releases page](https://github.com/m33ga/open-architect/releases), or through **Help > Check for Updates** in a release signed for updates (0.1.0 is not, so it is updated by hand).

## Reporting a vulnerability

Please do not report security problems in public issues, discussions or pull requests.

Report them privately through GitHub: on the repository's **Security** tab choose **Report a vulnerability** ([private vulnerability reporting](https://docs.github.com/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability)). Include what is affected (version, operating system, installer), how to reproduce it, and what an attacker gains.

You can expect an acknowledgement within seven days and an assessment within fourteen. A confirmed problem is fixed in a new release, and a GitHub security advisory credits you unless you ask otherwise. Please give us 90 days, or until a fix is released if that is sooner, before disclosing it.

## Scope

Of particular interest:

- Opening a project file, XMI file, technology or image that runs code or writes outside the user's choice (NFR-082).
- The MCP server: the loopback HTTP server of the application (token, origin and host checks), forwarding from `open-architect mcp`, and code mode's script sandbox (decisions 0009 and 0010).
- The client configuration files `open-architect connect` and the Agents panel write.
- The installers, the in-app updater and its signature check, and the release workflow (decision 0011).

## Verifying releases

Each release lists SHA-256 checksums in `SHA256SUMS.txt` and carries signed build provenance (`gh attestation verify <file> --repo m33ga/open-architect`). The installers of 0.1.0 are not code signed; the release notes of each release say which signatures it carries. When a release is signed for updates, the in-app updater installs only files signed with the project's update key. See [docs/install.md](docs/install.md#verifying-a-download).
