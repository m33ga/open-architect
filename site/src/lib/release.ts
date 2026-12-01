// The latest published release, read from GitHub when the site is built, so
// the download links point at real files; when it cannot be read, the page
// links to the Releases page instead. OA_SITE_OFFLINE=1 skips the request
// (the local quality gate builds the site without network access).

import { REPO } from "../../site.config.mjs";

export interface Download {
  label: string;
  detail: string;
  url: string;
}

export interface Release {
  version: string;
  url: string;
  windows: Download[];
  macos: Download[];
  linux: Download[];
}

interface Asset {
  name: string;
  browser_download_url: string;
}

const KINDS: [RegExp, keyof Omit<Release, "version" | "url">, string, string][] = [
  [/_windows-x86_64-setup\.exe$/, "windows", "Installer (.exe)", "For your user account, no administrator rights"],
  [/_windows-x86_64\.msi$/, "windows", "MSI package", "For all users, managed deployment"],
  [/_macos-universal\.dmg$/, "macos", "Disk image (.dmg)", "Apple silicon and Intel, macOS 11 or later"],
  [/_linux-x86_64\.deb$/, "linux", "Debian package (.deb)", "Debian, Ubuntu and derivatives, x64"],
  [/_linux-x86_64\.rpm$/, "linux", "RPM package (.rpm)", "Fedora, openSUSE, RHEL, x64"],
  [/_linux-x86_64\.AppImage$/, "linux", "AppImage", "Most distributions, no installation, x64"],
  [/_linux-aarch64\.deb$/, "linux", "Debian package, arm64", "Debian, Ubuntu and derivatives, arm64"],
  [/_linux-aarch64\.rpm$/, "linux", "RPM package, arm64", "Fedora, openSUSE, RHEL, arm64"],
  [/_linux-aarch64\.AppImage$/, "linux", "AppImage, arm64", "Most distributions, no installation, arm64"],
];

export async function latestRelease(): Promise<Release | null> {
  if (process.env["OA_SITE_OFFLINE"] === "1") {
    return null;
  }
  const api = REPO.replace("https://github.com/", "https://api.github.com/repos/");
  try {
    const response = await fetch(`${api}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json", "User-Agent": "open-architect-site" },
      signal: AbortSignal.timeout(8000),
    });
    if (!response.ok) {
      return null;
    }
    const data = (await response.json()) as { tag_name: string; html_url: string; assets: Asset[] };
    const release: Release = {
      version: data.tag_name.replace(/^v/, ""),
      url: data.html_url,
      windows: [],
      macos: [],
      linux: [],
    };
    for (const asset of data.assets) {
      const kind = KINDS.find(([pattern]) => pattern.test(asset.name));
      if (kind) {
        release[kind[1]].push({ label: kind[2], detail: kind[3], url: asset.browser_download_url });
      }
    }
    return release;
  } catch {
    return null;
  }
}
