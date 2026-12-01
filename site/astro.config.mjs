// The Open Architect website: a landing page (src/pages/index.astro) and the
// documentation (Starlight), built to static files for GitHub Pages.

import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";
import starlightLinksValidator from "starlight-links-validator";
import { BASE_PATH, REPO, SITE_URL } from "./site.config.mjs";

const decisions = (await import("node:fs"))
  .readdirSync(new URL("../docs/decisions/", import.meta.url))
  .filter((f) => f.endsWith(".md"))
  .sort()
  .map((f) => `docs/decisions/${f.slice(0, -3)}`);

export default defineConfig({
  site: SITE_URL,
  base: BASE_PATH === "" ? "/" : BASE_PATH,
  trailingSlash: "always",
  build: { format: "directory" },
  // No telemetry, no external requests at build time.
  devToolbar: { enabled: false },
  integrations: [
    starlight({
      title: "Open Architect",
      description:
        "Open source UML modeling with Enterprise Architect compatible files and diagrams, and a built-in MCP server for AI agents.",
      logo: {
        src: "./src/assets/brand/logo-mark.svg",
        alt: "",
      },
      favicon: "/favicon.svg",
      head: [
        { tag: "link", attrs: { rel: "icon", type: "image/png", sizes: "32x32", href: `${BASE_PATH}/favicon-32.png` } },
        { tag: "link", attrs: { rel: "apple-touch-icon", href: `${BASE_PATH}/apple-touch-icon.png` } },
        { tag: "meta", attrs: { property: "og:image", content: `${SITE_URL}${BASE_PATH}/social-card.png` } },
        { tag: "meta", attrs: { property: "og:image:width", content: "1200" } },
        { tag: "meta", attrs: { property: "og:image:height", content: "630" } },
        { tag: "meta", attrs: { name: "twitter:card", content: "summary_large_image" } },
      ],
      social: [{ icon: "github", label: "GitHub", href: REPO }],
      editLink: { baseUrl: `${REPO}/edit/main/` },
      lastUpdated: false,
      // The 404 page is src/pages/404.astro.
      disable404Route: true,
      pagination: true,
      customCss: ["./src/styles/tokens.css", "./src/styles/docs.css"],
      components: {
        SiteTitle: "./src/components/DocsSiteTitle.astro",
        Footer: "./src/components/DocsFooter.astro",
      },
      tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 },
      sidebar: [
        {
          label: "Start here",
          items: [
            { label: "Getting started", slug: "docs" },
            { label: "Install", slug: "docs/install" },
            { label: "Status and roadmap", slug: "docs/status" },
            { label: "FAQ", slug: "docs/faq" },
          ],
        },
        {
          label: "User guide",
          items: [
            { label: "The window", slug: "docs/guide/window" },
            { label: "Projects", slug: "docs/guide/projects" },
            { label: "The Browser", slug: "docs/guide/browser" },
            { label: "Drawing and editing", slug: "docs/guide/diagrams" },
            { label: "The Inspector", slug: "docs/guide/inspector" },
            { label: "Commands and shortcuts", slug: "docs/guide/shortcuts" },
            { label: "Diagram types", slug: "docs/diagrams" },
          ],
        },
        {
          label: "AI agents",
          items: [
            { label: "Connect your agent", slug: "docs/agents" },
            { label: "The MCP server", slug: "docs/mcp" },
            { label: "Code mode", slug: "docs/code-mode" },
            { label: "Worked examples", slug: "docs/examples" },
            { label: "Tool reference", slug: "docs/tools" },
          ],
        },
        {
          label: "Reference",
          items: [
            { label: "Command line", slug: "docs/cli" },
            { label: "File format", slug: "docs/file-format" },
          ],
        },
        {
          label: "Contributing",
          items: [
            { label: "Build from source", slug: "docs/build" },
            { label: "Contributing", slug: "docs/contributing" },
            { label: "Releasing", slug: "docs/releasing" },
            { label: "Security", slug: "docs/security" },
            { label: "Architecture", slug: "docs/architecture" },
            { label: "Decisions", collapsed: true, items: decisions },
            { label: "Brand", slug: "docs/brand" },
          ],
        },
      ],
      plugins: [
        starlightLinksValidator({
          errorOnRelativeLinks: false,
          errorOnLocalLinks: true,
          // The landing page is not a documentation page; scripts/check-links.mjs
          // checks every link of the built site, this one included.
          exclude: [BASE_PATH === "" ? "/" : `${BASE_PATH}/`],
        }),
      ],
    }),
  ],
});
