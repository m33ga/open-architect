// End to end test of agents in the application (decision 0010), run by
// `cargo xtask e2e` after the other scripts on the same application. It
// switches agents on in the Agents panel, starts `open-architect-desktop
// mcp PROJECT` the way an MCP client does, and checks that the agent's
// calls are forwarded to the window: the open diagram changes live, a
// deletion is confirmed in the application, the activity log lists the
// calls, and "Undo agent changes" takes everything back.
//
// Environment:
//   OA_E2E_PORT        DevTools port of the running application
//   OA_E2E_PROJECT     path of the project file to create
//   OA_E2E_OUT         directory for screenshots
//   OA_E2E_EXE         the desktop executable (it also runs `mcp`)
//   OA_AGENTS_DIR      the agents directory the application uses

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { chromium } from "playwright";

const port = process.env.OA_E2E_PORT;
const project = process.env.OA_E2E_PROJECT;
const out = process.env.OA_E2E_OUT;
const exe = process.env.OA_E2E_EXE;
const agentsDir = process.env.OA_AGENTS_DIR;
if (!port || !project || !out || !exe || !agentsDir) {
  throw new Error(
    "OA_E2E_PORT, OA_E2E_PROJECT, OA_E2E_OUT, OA_E2E_EXE and OA_AGENTS_DIR must be set.",
  );
}

const step = (text) => console.error(`e2e agents: ${text}`);

function check(condition, message) {
  if (!condition) {
    throw new Error(message);
  }
}

/** An MCP client over stdio, as Claude Code starts the server. */
function startAgent() {
  const child = spawn(exe, ["mcp", project], {
    env: { ...process.env, OA_AGENTS_DIR: agentsDir },
    stdio: ["pipe", "pipe", "pipe"],
  });
  const log = [];
  child.stderr.on("data", (d) => log.push(String(d)));
  const lines = readline.createInterface({ input: child.stdout });
  const waiting = new Map();
  lines.on("line", (line) => {
    const message = JSON.parse(line);
    if (message.id !== undefined && waiting.has(message.id)) {
      waiting.get(message.id)(message);
      waiting.delete(message.id);
    }
  });
  let next = 1;
  const request = (method, params) =>
    new Promise((resolve, reject) => {
      const id = next++;
      const timer = setTimeout(
        () => reject(new Error(`${method} timed out: ${log.join("")}`)),
        60_000,
      );
      waiting.set(id, (message) => {
        clearTimeout(timer);
        resolve(message);
      });
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    });
  const notify = (method, params) =>
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method, params })}\n`);
  const call = async (name, args) => {
    const reply = await request("tools/call", { name, arguments: args });
    check(reply.result !== undefined, `${name}: ${JSON.stringify(reply.error)}`);
    return reply.result;
  };
  return { child, log, request, notify, call };
}

async function scenario(page, shot) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);

  await page.waitForSelector(".shell", { timeout: 30_000 });
  await page.evaluate(() => localStorage.clear());

  step("create the project and open an empty class diagram");
  fs.rmSync(project, { force: true });
  await invoke("project_new", { path: project });
  const root = (await invoke("browser_children", { parent: null }))[0];
  await invoke("edit_model", { op: { op: "createPackage", parent: root.guid, name: "Shop" } });
  const shop = (await invoke("browser_children", { parent: root.guid })).find(
    (n) => n.name === "Shop",
  );
  const created = await invoke("edit_model", {
    op: { op: "createDiagram", owner: shop.guid, diagramType: "Logical", name: "Domain" },
  });
  const diagram = created.created.find((c) => c.kind === "diagram").guid;
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  const tree = page.getByRole("tree", { name: "Project" });
  await tree.getByText("Shop", { exact: true }).dblclick();
  await tree.getByText("Domain", { exact: true }).dblclick();
  await page.getByRole("tab", { name: "Domain" }).waitFor();
  await page.locator("[data-diagram-view]").waitFor();

  step("open the Agents panel and switch agents on");
  await page.getByRole("button", { name: "Agents", exact: true }).click();
  await page.getByText("Allow agents to connect").waitFor();
  await page.waitForTimeout(300);
  await shot("agents-off");
  await page.getByLabel("Allow agents to connect").check();
  for (let i = 0; i < 50; i += 1) {
    const status = await invoke("agents_status", {});
    if (status.running) {
      break;
    }
    check(status.error === null, `agents do not start: ${status.error}`);
    await page.waitForTimeout(100);
  }
  check((await invoke("agents_status", {})).running, "agents did not start");
  await page.getByText("Agents on, waiting").first().waitFor();
  const overflow = await page.evaluate(() => {
    const body = document.querySelector(".agents");
    const right = body.getBoundingClientRect().right;
    return [...body.querySelectorAll("*")]
      .filter((e) => e.getBoundingClientRect().right > right + 1)
      .map((e) => `${e.tagName}.${e.className}`);
  });
  check(overflow.length === 0, `the Agents panel overflows: ${overflow.join(", ")}`);
  await shot("agents-on");

  step("the connection details of a client show the exact change");
  const claudeCode = page.locator(".agents-client", { hasText: "Claude Code" });
  await claudeCode.getByRole("button", { name: "Connect" }).click();
  await claudeCode.getByRole("button", { name: "This project", exact: true }).click();
  await claudeCode.getByText("Creates").waitFor();
  await shot("agents-connect");
  await claudeCode.getByRole("button", { name: "Hide" }).click();

  step("an agent connects over stdio and is forwarded to the window");
  const agent = startAgent();
  try {
    const init = await agent.request("initialize", {
      protocolVersion: "2025-11-25",
      capabilities: {},
      clientInfo: { name: "e2e-agent", version: "1.0.0" },
    });
    check(init.result?.serverInfo?.name === "open-architect", JSON.stringify(init));
    agent.notify("notifications/initialized", {});
    check(
      agent.log.join("").includes("forwarding"),
      `the server did not forward: ${agent.log.join("")}`,
    );
    const info = await agent.call("project_info", {});
    check(
      info.structuredContent.path.toLowerCase() === project.toLowerCase(),
      `wrong project: ${JSON.stringify(info.structuredContent)}`,
    );

    step("a code mode script adds three classes to the open diagram");
    const script = await agent.call("code_run", {
      name: "Add the order classes",
      code: `
        const ids = ["Customer", "Order", "OrderLine"].map(name =>
          oa.element_create({owner: "Model/Shop", type: "Class", name,
                             diagram: "Model/Shop/Domain"}).id);
        oa.connector_create({type: "Association", source: ids[0], target: ids[1]});
        oa.connector_create({type: "Composition", source: ids[2], target: ids[1]});
        oa.diagram_layout({diagram: "Model/Shop/Domain"});
        return ids.length;`,
    });
    check(!script.isError, `code_run failed: ${JSON.stringify(script.content)}`);
    let shown = { elements: [] };
    for (let i = 0; i < 50 && shown.elements.length < 3; i += 1) {
      await page.waitForTimeout(100);
      shown = await invoke("items_within", { diagram, rect: null });
    }
    check(shown.elements.length === 3, `the diagram shows ${JSON.stringify(shown)}`);
    check(shown.connectors.length === 2, `the connectors: ${JSON.stringify(shown)}`);
    const history = await invoke("history", {});
    check(history.undo[0] === "MCP: Add the order classes", JSON.stringify(history));
    await page.waitForTimeout(800);
    await shot("agents-live-edit");

    step("a deletion is confirmed in the application");
    const deleting = agent.call("element_delete", { item: "Model/Shop/OrderLine" });
    const dialog = page.getByRole("dialog");
    await dialog.getByText("e2e-agent wants to delete").waitFor({ timeout: 10_000 });
    await shot("agents-confirm");
    await dialog.getByRole("button", { name: "Allow" }).click();
    const deleted = await deleting;
    check(!deleted.isError, `the deletion failed: ${JSON.stringify(deleted.content)}`);

    step("live mode tools: the selection and opening a diagram");
    const order = (
      await agent.call("model_search", { query: "Order", kinds: ["element"] })
    ).structuredContent.hits.find((h) => h.name === "Order").id;
    await agent.call("diagram_open", { diagram: "Model/Shop/Domain", select: [order] });
    await page.waitForTimeout(500);
    const selection = (await agent.call("selection_get", {})).structuredContent;
    check(
      selection.elements.length === 1 && selection.elements[0] === order,
      `selection: ${JSON.stringify(selection)}`,
    );

    step("the activity log lists the calls");
    await page.getByText("Activity", { exact: true }).scrollIntoViewIfNeeded();
    await page.getByRole("list", { name: "Agent calls" }).getByText("code run").waitFor();
    await page.waitForTimeout(300);
    await shot("agents-activity");
    const activity = await invoke("agents_activity", {});
    check(
      activity.some((a) => a.tool === "code_run" && a.elements.length >= 3),
      `activity: ${JSON.stringify(activity.map((a) => [a.tool, a.elements.length]))}`,
    );
    check(
      activity.every((a) => a.client === "e2e-agent"),
      "the client name travels through forwarding",
    );
    const status = await invoke("agents_status", {});
    check(status.revertible === 2, `revertible: ${status.revertible}`);
  } finally {
    agent.child.stdin.end();
    agent.child.kill();
  }

  step("undo agent changes takes back everything agents did");
  await page.getByRole("button", { name: /Undo agent changes/ }).click();
  let undone = await invoke("history", {});
  for (let i = 0; i < 50 && undone.undo.some((s) => s.startsWith("MCP: ")); i += 1) {
    await page.waitForTimeout(100);
    undone = await invoke("history", {});
  }
  check(
    !undone.undo.some((s) => s.startsWith("MCP: ")),
    `agent steps left: ${JSON.stringify(undone.undo)}`,
  );
  // The canvas geometry follows once the window has drawn the change.
  let after = { elements: [null] };
  for (let i = 0; i < 50 && after.elements.length > 0; i += 1) {
    await page.waitForTimeout(100);
    after = await invoke("items_within", { diagram, rect: null });
  }
  check(after.elements.length === 0, `left on the diagram: ${JSON.stringify(after)}`);
  await shot("agents-reverted");

  step("switch agents off");
  await page.getByLabel("Allow agents to connect").uncheck();
  await page.waitForTimeout(300);
  check(!(await invoke("agents_status", {})).running, "agents still running");
  check(!fs.existsSync(path.join(agentsDir, "endpoint.json")), "the endpoint record remains");
  return { diagram };
}

async function connect() {
  const deadline = Date.now() + 60_000;
  for (;;) {
    try {
      return await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
    } catch (error) {
      if (Date.now() > deadline) {
        throw error;
      }
      await new Promise((r) => setTimeout(r, 500));
    }
  }
}

const browser = await connect();
const context = browser.contexts()[0];
const page = context.pages()[0];
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
const shot = (name) => page.screenshot({ path: path.join(out, `${name}.png`) });
try {
  const result = await scenario(page, shot);
  if (errors.length > 0) {
    throw new Error(`the page reported errors: ${errors.join("; ")}`);
  }
  console.log(JSON.stringify(result));
} catch (error) {
  await shot("agents-failure").catch(() => {});
  throw error;
} finally {
  await browser.close();
}
