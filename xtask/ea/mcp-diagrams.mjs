// Builds one project holding every diagram type the MCP golden tests build
// (crates/oa-mcp/tests/mcp/diagrams.json: one `diagram_build` description
// per type), through Open Architect's MCP server the way an agent would.
// Part of the Enterprise Architect reference corpus (`cargo xtask ea
// corpus`).
//
//   node xtask/ea/mcp-diagrams.mjs <open-architect executable> <project.qea>

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { connect } from "../../site/scripts/mcp-client.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const [exe, project] = process.argv.slice(2);
if (!exe || !project) {
  console.error("usage: node xtask/ea/mcp-diagrams.mjs <open-architect> <project.qea>");
  process.exit(2);
}
const descriptions = JSON.parse(
  fs.readFileSync(path.join(root, "crates", "oa-mcp", "tests", "mcp", "diagrams.json"), "utf8"),
);

fs.mkdirSync(path.dirname(project), { recursive: true });
fs.rmSync(project, { force: true });
const oa = await connect(exe, [project, "--create", "--access", "read-write"], { client: "ea-corpus" });
try {
  for (const [kind, description] of Object.entries(descriptions)) {
    const name = kind.charAt(0).toUpperCase() + kind.slice(1);
    await oa.call("package_create", { parent: "Model", name });
    await oa.call("diagram_build", { ...description, package: `Model/${name}`, image: "none" });
    console.log(`built ${kind}`);
  }
} finally {
  await oa.close();
}
