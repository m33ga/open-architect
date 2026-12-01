// @vitest-environment node
/// <reference types="node" />
// The command and shortcut reference in docs/guide/shortcuts.md is generated
// from the command registry and the keymaps, so it cannot drift from the
// application (NFR-148). Regenerate it with `UPDATE_DOCS=1 npm test`.

import { readFileSync, writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { shellCommands } from "../shell/commands";
import { KEYMAPS, type KeymapId } from "./keymaps";

const DOC = new URL("../../../../docs/guide/shortcuts.md", import.meta.url);
const WHAT = "command reference";

function keys(keymap: KeymapId, command: string): string {
  const bindings = KEYMAPS[keymap].bindings.filter((b) => b.command === command);
  if (bindings.length === 0) {
    return "";
  }
  const inDiagram = bindings.every((b) => b.when === "diagramFocus");
  const list = bindings.map((b) => `\`${b.key}\``).join(", ");
  return inDiagram ? `${list} (diagram)` : list;
}

function reference(): string {
  const commands = shellCommands();
  const categories = [...new Set(commands.map((c) => c.category))];
  const out: string[] = [];
  for (const category of categories) {
    out.push(`### ${category}`, "");
    out.push("| Command | Modern | EA |", "|---------|--------|----|");
    for (const c of commands.filter((x) => x.category === category)) {
      const title = c.title.replace(/\.\.\.$/, "").replace(/\|/g, "\\|");
      out.push(`| ${title} | ${keys("modern", c.id)} | ${keys("ea", c.id)} |`);
    }
    out.push("");
  }
  return out.join("\n");
}

describe("docs/guide/shortcuts.md", () => {
  it("lists every command with its keys in both keymaps", () => {
    const text = readFileSync(DOC, "utf8").replace(/\r\n/g, "\n");
    const start = `<!-- ${WHAT}: generated, do not edit -->\n`;
    const end = `<!-- end of ${WHAT} -->`;
    const begin = text.indexOf(start) + start.length;
    const finish = text.indexOf(end);
    expect(begin).toBeGreaterThanOrEqual(start.length);
    expect(finish).toBeGreaterThanOrEqual(begin);
    const generated = `\n${reference()}`;
    if (process.env["UPDATE_DOCS"] !== undefined) {
      writeFileSync(DOC, `${text.slice(0, begin)}${generated}${text.slice(finish)}`);
      return;
    }
    expect(
      text.slice(begin, finish),
      `the ${WHAT} in docs/guide/shortcuts.md is stale; rerun with UPDATE_DOCS=1 npm test`,
    ).toBe(generated);
  });
});
