// Prepares the generated inputs of the site before `astro build` or
// `astro dev`: the documentation pages (scripts/sync-docs.mjs), and the
// brand files, favicons and social card from assets/brand/, the one source
// of the logo. Everything written here is ignored by git.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import "./sync-docs.mjs";

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const root = path.resolve(site, "..");
const brand = path.join(root, "assets", "brand");
const assets = path.join(site, "src", "assets", "brand");
const pub = path.join(site, "public");

fs.mkdirSync(assets, { recursive: true });
for (const file of fs.readdirSync(brand).filter((f) => f.endsWith(".svg"))) {
  fs.copyFileSync(path.join(brand, file), path.join(assets, file));
}

fs.mkdirSync(pub, { recursive: true });
// The colour mark follows the viewer's light or dark preference by itself.
fs.copyFileSync(path.join(brand, "logo-mark.svg"), path.join(pub, "favicon.svg"));
const icon = fs.readFileSync(path.join(root, "apps", "desktop", "assets", "app-icon.svg"));
const small = fs.readFileSync(path.join(root, "apps", "desktop", "assets", "app-icon-small.svg"));
await sharp(small, { density: 300 }).resize(32, 32).png().toFile(path.join(pub, "favicon-32.png"));
await sharp(icon, { density: 300 }).resize(180, 180).png().toFile(path.join(pub, "apple-touch-icon.png"));

// Social card: the reversed lockup on graphite, with the handle teal as a
// rule along the bottom edge.
const lockup = fs
  .readFileSync(path.join(brand, "logo-horizontal-reversed.svg"), "utf8")
  .replace(/<\?xml[^>]*>/, "");
const width = 1200;
const height = 630;
const lockupWidth = 760;
const lockupHeight = Math.round((lockupWidth * 256) / 1277);
const card = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">
  <rect width="${width}" height="${height}" fill="#151B23"/>
  <rect y="${height - 16}" width="${width}" height="16" fill="#2BC4B0"/>
</svg>`;
const mark = await sharp(Buffer.from(lockup), { density: 300 })
  .resize(lockupWidth, lockupHeight)
  .png()
  .toBuffer();
await sharp(Buffer.from(card))
  .composite([
    {
      input: mark,
      left: Math.round((width - lockupWidth) / 2),
      top: Math.round((height - 16 - lockupHeight) / 2),
    },
  ])
  .png()
  .toFile(path.join(pub, "social-card.png"));
console.log("prepare: brand files, favicons and social card");
