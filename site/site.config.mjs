// Where the site is published. GitHub Pages serves the project site at
// https://m33ga.github.io/open-architect/; for a custom domain set
// SITE_URL=https://example.org and BASE_PATH=/ when building.

export const SITE_URL = process.env.SITE_URL ?? "https://m33ga.github.io";
export const BASE_PATH = normalizeBase(process.env.BASE_PATH ?? "/open-architect");

/** The repository the site documents. */
export const REPO = "https://github.com/m33ga/open-architect";
/** The branch the documentation is read from and edit links point to. */
export const BRANCH = "main";

/** A base path with one leading and no trailing slash, or "" for the root. */
function normalizeBase(base) {
  const trimmed = base.replace(/^\/+|\/+$/g, "");
  return trimmed === "" ? "" : `/${trimmed}`;
}

/** An absolute path on the site for a path below the base, such as "docs/install/". */
export function href(path) {
  return `${BASE_PATH}/${path.replace(/^\/+/, "")}`;
}
