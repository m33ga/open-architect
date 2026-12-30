// Copies the repository's Markdown documentation into the site's content
// collection, so the documentation has one source: the files under docs/
// (and CONTRIBUTING.md, SECURITY.md), which also read well on GitHub.
//
// For each page it takes the first heading as the title and the first
// paragraph as the description, adds an edit link to the source file,
// splits long files into several pages where PAGES says so, and rewrites
// links: links between documentation files point to their pages, links to
// other repository files to GitHub. The output under src/content/docs/docs/
// is generated and ignored by git; `npm run build` and `npm run dev` run
// this script first.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import GithubSlugger from "github-slugger";
import { BRANCH, href, REPO } from "../site.config.mjs";

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const root = path.resolve(site, "..");
const out = path.join(site, "src", "content", "docs", "docs");

/**
 * Every documentation page of the site. `source` is relative to the
 * repository root. A source with `split` becomes several pages: `intro`
 * takes the text before the first second-level heading, `sections` the
 * named second-level sections in their order. A page with exactly one
 * section and no intro takes that section's heading as its title.
 */
export const PAGES = [
  { source: "docs/getting-started.md", slug: "docs" },
  { source: "docs/install.md", slug: "docs/install" },
  { source: "docs/guide/projects.md", slug: "docs/guide/projects" },
  { source: "docs/guide/window.md", slug: "docs/guide/window" },
  { source: "docs/guide/browser.md", slug: "docs/guide/browser" },
  { source: "docs/guide/diagrams.md", slug: "docs/guide/diagrams" },
  { source: "docs/guide/inspector.md", slug: "docs/guide/inspector" },
  { source: "docs/guide/shortcuts.md", slug: "docs/guide/shortcuts" },
  { source: "docs/diagrams.md", slug: "docs/diagrams" },
  { source: "docs/agents.md", slug: "docs/agents" },
  {
    source: "docs/mcp.md",
    split: [
      {
        slug: "docs/mcp",
        intro: true,
        sections: [
          "Protocol",
          "Running the server",
          "How agents use it",
          "Safety",
          "Resources and prompts",
          "Checking the server",
        ],
      },
      { slug: "docs/code-mode", sections: ["Code mode"] },
      { slug: "docs/examples", sections: ["Worked examples"] },
      { slug: "docs/tools", sections: ["Tool reference"] },
    ],
  },
  { source: "docs/cli.md", slug: "docs/cli" },
  { source: "docs/file-format.md", slug: "docs/file-format" },
  { source: "docs/status.md", slug: "docs/status" },
  { source: "docs/faq.md", slug: "docs/faq" },
  {
    source: "CONTRIBUTING.md",
    split: [
      {
        slug: "docs/build",
        title: "Build from source",
        sections: ["Prerequisites", "Setup", "Repository layout", "Running the application"],
      },
      {
        slug: "docs/contributing",
        intro: true,
        sections: [
          "The quality gate",
          "The website",
          "The Enterprise Architect reference harness",
          "Releases and installers",
          "Commit rules",
          "Crate layering rule",
        ],
      },
    ],
  },
  { source: "docs/releasing.md", slug: "docs/releasing" },
  { source: "SECURITY.md", slug: "docs/security" },
  { source: "docs/architecture.md", slug: "docs/architecture" },
  ...fs
    .readdirSync(path.join(root, "docs", "decisions"))
    .filter((f) => f.endsWith(".md"))
    .sort()
    .map((f) => ({ source: `docs/decisions/${f}`, slug: `docs/decisions/${f.slice(0, -3)}` })),
  { source: "docs/brand.md", slug: "docs/brand" },
];

/** Splits Markdown into lines, marking those inside fenced code blocks. */
function lines(text) {
  let fence = null;
  return text.split("\n").map((line) => {
    const m = /^(\s*)(`{3,}|~{3,})/.exec(line);
    if (fence === null && m) {
      fence = m[2];
      return { line, code: true };
    }
    if (fence !== null) {
      if (m && m[2].startsWith(fence[0]) && m[2].length >= fence.length && line.trim() === m[2]) {
        fence = null;
      }
      return { line, code: true };
    }
    return { line, code: false };
  });
}

/** The document's title, the text before its first section and its sections. */
function parse(text) {
  const all = lines(text.replace(/\r\n/g, "\n"));
  let title = null;
  const intro = [];
  const sections = [];
  for (const l of all) {
    if (!l.code && title === null && /^# /.test(l.line)) {
      title = l.line.slice(2).trim();
      continue;
    }
    if (!l.code && /^## /.test(l.line)) {
      sections.push({ heading: l.line.slice(3).trim(), body: [] });
      continue;
    }
    (sections.at(-1)?.body ?? intro).push(l);
  }
  return { title, intro, sections };
}

/** Anchors of the headings in some lines, as the site's slugger makes them. */
function anchors(heading, body) {
  const slugger = new GithubSlugger();
  const found = heading ? [slugger.slug(heading)] : [];
  for (const l of body) {
    const m = !l.code && /^#{2,6}\s+(.*)$/.exec(l.line);
    if (m) {
      found.push(slugger.slug(m[1].replace(/`/g, "").trim()));
    }
  }
  return found;
}

/** Plans every page: its title, its lines and the anchors it holds. */
function plan() {
  const pages = [];
  for (const entry of PAGES) {
    const file = path.join(root, entry.source);
    const doc = parse(fs.readFileSync(file, "utf8"));
    if (doc.title === null) {
      throw new Error(`${entry.source} has no title heading`);
    }
    if (!entry.split) {
      const body = [...doc.intro];
      for (const s of doc.sections) {
        body.push({ line: `## ${s.heading}`, code: false }, ...s.body);
      }
      pages.push({ ...entry, title: doc.title, body, anchors: anchors(null, body) });
      continue;
    }
    const used = new Set();
    for (const part of entry.split) {
      const body = part.intro ? [...doc.intro] : [];
      const chosen = part.sections.map((name) => {
        const s = doc.sections.find((x) => x.heading === name);
        if (!s) {
          throw new Error(`${entry.source} has no section "${name}"`);
        }
        used.add(name);
        return s;
      });
      let title = part.title ?? doc.title;
      if (!part.intro && chosen.length === 1) {
        // One section becomes the page: its heading is the title and its
        // subsections move up a level.
        title = part.title ?? chosen[0].heading;
        body.push(
          ...chosen[0].body.map((l) =>
            !l.code && /^###+ /.test(l.line) ? { ...l, line: l.line.slice(1) } : l,
          ),
        );
      } else {
        for (const s of chosen) {
          body.push({ line: `## ${s.heading}`, code: false }, ...s.body);
        }
      }
      // A link to a section that became a page's title goes to the page.
      const titled = !part.intro && chosen.length === 1 ? [new GithubSlugger().slug(chosen[0].heading)] : [];
      pages.push({ ...entry, slug: part.slug, title, body, anchors: anchors(null, body), titled });
    }
    const left = doc.sections.map((s) => s.heading).filter((h) => !used.has(h));
    if (left.length > 0) {
      throw new Error(`${entry.source}: sections not placed on any page: ${left.join(", ")}`);
    }
  }
  return pages;
}

/** The page (and anchor on it) of a repository file and anchor, or null when it is not a page. */
function pageFor(pages, source, anchor) {
  const candidates = pages.filter((p) => p.source === source);
  if (candidates.length === 0) {
    return null;
  }
  if (anchor) {
    const titled = candidates.find((p) => p.titled?.includes(anchor));
    if (titled) {
      return { page: titled, anchor: "" };
    }
    const hit = candidates.find((p) => p.anchors.includes(anchor));
    if (hit) {
      return { page: hit, anchor };
    }
  }
  return { page: candidates[0], anchor };
}

/** Rewrites the links of one page. */
function rewrite(pages, page, text) {
  const dir = path.posix.dirname(page.source);
  return text.replace(/\]\(([^)\s]+)((?:\s+"[^"]*")?)\)/g, (match, target, titlePart) => {
    if (/^[a-z][a-z0-9+.-]*:/i.test(target)) {
      return match;
    }
    const [file, anchor = ""] = target.split("#");
    let resolved;
    if (file === "") {
      resolved = page.source;
    } else {
      resolved = path.posix.normalize(path.posix.join(dir, file)).replace(/\/$/, "");
    }
    const found = pageFor(pages, resolved, anchor);
    if (found) {
      const { page: linked, anchor: hash } = found;
      if (linked === page && hash) {
        return `](#${hash}${titlePart})`;
      }
      return `](${href(`${linked.slug}/`)}${hash ? `#${hash}` : ""}${titlePart})`;
    }
    if (resolved.startsWith("..")) {
      throw new Error(`${page.source}: link ${target} leaves the repository`);
    }
    const full = path.join(root, resolved);
    const kind = fs.existsSync(full) && fs.statSync(full).isDirectory() ? "tree" : "blob";
    if (!fs.existsSync(full)) {
      throw new Error(`${page.source}: link ${target} names a missing file`);
    }
    return `](${REPO}/${kind}/${BRANCH}/${resolved}${anchor ? `#${anchor}` : ""}${titlePart})`;
  });
}

/** The first paragraph as plain text, for the page description. */
function description(body) {
  const paragraph = [];
  for (const l of body) {
    if (l.code || /^(#|\||>|<!--|- |\d+\. )/.test(l.line.trim())) {
      if (paragraph.length > 0) {
        break;
      }
      continue;
    }
    if (l.line.trim() === "") {
      if (paragraph.length > 0) {
        break;
      }
      continue;
    }
    paragraph.push(l.line.trim());
  }
  let text = paragraph
    .join(" ")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/[*_`]/g, "");
  if (text.length > 200) {
    text = `${text.slice(0, text.lastIndexOf(" ", 197))}...`;
  }
  return text;
}

function write() {
  const pages = plan();
  fs.rmSync(out, { recursive: true, force: true });
  for (const page of pages) {
    const text = page.body
      .map((l) => (l.code ? l.line : rewrite(pages, page, l.line)))
      .join("\n")
      .trim();
    const front = [
      "---",
      `title: ${JSON.stringify(page.title)}`,
      `description: ${JSON.stringify(description(page.body))}`,
      `editUrl: ${JSON.stringify(`${REPO}/edit/${BRANCH}/${page.source}`)}`,
      "---",
      "",
      `<!-- Generated from ${page.source} by scripts/sync-docs.mjs; edit the source. -->`,
      "",
    ].join("\n");
    const rel = page.slug === "docs" ? "index.md" : `${page.slug.slice("docs/".length)}.md`;
    const file = path.join(out, rel);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, `${front}${text}\n`);
  }
  console.log(`sync-docs: ${pages.length} pages from the repository documentation`);
}

write();
