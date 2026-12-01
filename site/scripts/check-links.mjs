// Checks every internal link of the built site in dist/: each href and src
// that points into the site must name a file that exists, and each
// fragment (#id) must name an element of the target page. Links to other
// sites are not fetched. Fails with the list of broken links.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { BASE_PATH, SITE_URL } from "../site.config.mjs";

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const dist = path.join(site, "dist");

function htmlFiles(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) {
      return htmlFiles(full);
    }
    return e.name.endsWith(".html") ? [full] : [];
  });
}

const ids = new Map();
function idsOf(file) {
  if (!ids.has(file)) {
    const html = fs.readFileSync(file, "utf8");
    ids.set(file, new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
  }
  return ids.get(file);
}

/** The file a site path is served from, or null. */
function target(sitePath) {
  if (!sitePath.startsWith(`${BASE_PATH}/`) && sitePath !== BASE_PATH) {
    return null;
  }
  const rel = decodeURIComponent(sitePath.slice(BASE_PATH.length)).replace(/^\/+/, "");
  const full = path.join(dist, rel);
  if (rel === "" || rel.endsWith("/")) {
    const index = path.join(full, "index.html");
    return fs.existsSync(index) ? index : null;
  }
  if (fs.existsSync(full) && fs.statSync(full).isFile()) {
    return full;
  }
  return null;
}

const broken = [];
let checked = 0;
const origin = new URL(SITE_URL).origin;
for (const file of htmlFiles(dist)) {
  // A canonical link names the page itself, also for the 404 page that has no URL of its own.
  const html = fs.readFileSync(file, "utf8").replace(/<link rel="canonical"[^>]*>/g, "");
  const page = `/${path.relative(dist, file).split(path.sep).join("/")}`.replace(/index\.html$/, "");
  const here = `${BASE_PATH}${page}`;
  for (const m of html.matchAll(/\s(?:href|src)="([^"]+)"|\ssrcset="([^"]+)"/g)) {
    const values = m[1] !== undefined ? [m[1]] : m[2].split(",").map((s) => s.trim().split(/\s+/)[0]);
    for (const raw of values) {
      const value = raw.replaceAll("&amp;", "&");
      if (/^(mailto:|data:|javascript:)/.test(value)) {
        continue;
      }
      let url;
      try {
        url = new URL(value, `${origin}${here}`);
      } catch {
        broken.push(`${page}: unreadable link ${value}`);
        continue;
      }
      if (url.origin !== origin || !url.pathname.startsWith(BASE_PATH || "/")) {
        continue;
      }
      checked += 1;
      const dest = target(url.pathname);
      if (dest === null) {
        broken.push(`${page}: ${value} does not exist`);
        continue;
      }
      if (url.hash.length > 1 && dest.endsWith(".html")) {
        const id = decodeURIComponent(url.hash.slice(1));
        if (!idsOf(dest).has(id)) {
          broken.push(`${page}: ${value} names a missing anchor`);
        }
      }
    }
  }
}

if (broken.length > 0) {
  console.error(`check-links: ${broken.length} broken internal link(s):`);
  for (const b of [...new Set(broken)]) {
    console.error(`  ${b}`);
  }
  process.exit(1);
}
console.log(`check-links: ${checked} internal links resolve`);
