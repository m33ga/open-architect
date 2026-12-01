// Takes the application screenshots of the website from the real desktop
// application, in the light and the dark theme, and saves them to
// src/assets/screens/. Windows only (it drives the WebView2 web view through
// its DevTools port, as `cargo xtask e2e` does). Run after
// scripts/showcase.mjs and a debug build of the application:
//
//   cd apps/desktop && npm run tauri build -- --debug --no-bundle
//   cd site && node scripts/showcase.mjs && node scripts/screenshots.mjs
//
// The application runs with its own web view data and agents directory
// under target/site, so the user's settings are neither used nor changed.

import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { createRequire } from "node:module";
import sharp from "sharp";
import { fileURLToPath } from "node:url";
import { connect } from "./mcp-client.mjs";
import { LIFECYCLE_SCRIPT } from "./showcase-script.mjs";

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const root = path.resolve(site, "..");
const require = createRequire(path.join(root, "apps", "desktop", "package.json"));
const { chromium } = require("playwright");

const work = path.join(root, "target", "site");
const exe = path.join(root, "target", "debug", "open-architect-desktop.exe");
const source = path.join(work, "showcase.qea");
const project = path.join(work, "Shop.qea");
const agentsDir = path.join(work, "agents");
const out = path.join(site, "src", "assets", "screens");
const WIDTH = 1440;
const HEIGHT = 900;
// deviceScaleFactor 0 keeps the display's own scale: the diagram canvas sizes its bitmap
// from the native scale factor, so an emulated one would draw it blurred.
const METRICS = { width: WIDTH, height: HEIGHT, deviceScaleFactor: 0, mobile: false };

const step = (text) => console.error(`screenshots: ${text}`);

function freePort() {
  return new Promise((resolve) => {
    const server = net.createServer();
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/** The showcase model without its state machine, which the agent adds live. */
async function prepareProject() {
  fs.copyFileSync(source, project);
  const oa = await connect(exe, [project, "--access", "read-write"]);
  const lifecycle = "Model/Shop/Order lifecycle";
  const diagram = await oa.call("diagram_get", { item: lifecycle });
  await oa.call("diagram_delete", { item: lifecycle });
  for (const object of diagram.objects) {
    await oa.call("element_delete", { item: object.element });
  }
  await oa.close();
}

async function attach(port) {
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

async function run(page) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Emulation.setDeviceMetricsOverride", METRICS);
  const shot = async (name) => {
    await page.waitForTimeout(700);
    const { data } = await cdp.send("Page.captureScreenshot", { format: "png" });
    fs.writeFileSync(path.join(out, `${name}.png`), Buffer.from(data, "base64"));
    step(`saved ${name}.png`);
  };
  const theme = async (t) => {
    await page.evaluate((value) => {
      const key = "oa.preferences.v1";
      const p = JSON.parse(localStorage.getItem(key) ?? "{}");
      localStorage.setItem(key, JSON.stringify({ ...p, theme: value }));
    }, t);
    await page.reload();
    await page.waitForSelector(".shell", { timeout: 30_000 });
  };
  const tree = page.getByRole("tree", { name: "Project" });
  const openDiagram = async (name) => {
    await tree.getByText(name, { exact: true }).first().dblclick();
    await page.getByRole("tab", { name }).waitFor();
    await page.locator("[data-diagram-view]").first().waitFor();
  };

  await page.waitForSelector(".shell", { timeout: 30_000 });
  await page.evaluate(() => localStorage.clear());
  for (const t of ["light", "dark"]) {
    step(`${t}: the window with the class diagram`);
    await invoke("project_close", {}).catch(() => {});
    await invoke("project_open", { path: project, readOnly: false });
    await theme(t);
    await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
    await tree.getByText("Shop", { exact: true }).first().dblclick();
    await openDiagram("Services");
    await openDiagram("Shopping");
    await openDiagram("Domain model");
    await page.locator("[data-diagram-view]").first().click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("Control+Alt+0");
    await tree.getByText("Order", { exact: true }).first().click();
    await shot(`window-${t}`);
  }

  step("agents: switch on and let an agent draw the state machine");
  await page.getByRole("button", { name: "Agents", exact: true }).click();
  await page.getByLabel("Allow agents to connect").check();
  await page.getByText("Agents on").waitFor({ timeout: 15_000 });
  const agent = await connect(exe, ["--app"], {
    env: { OA_AGENTS_DIR: agentsDir },
    client: "showcase script",
  });
  await agent.call("code_run", { name: "Order lifecycle", code: LIFECYCLE_SCRIPT });
  await agent.call("diagram_open", { diagram: "Model/Shop/Order lifecycle" });
  await agent.close();
  await page.getByRole("tab", { name: "Order lifecycle" }).waitFor();
  await page.keyboard.press("Escape");
  for (const t of ["dark", "light"]) {
    await theme(t);
    await page.getByRole("button", { name: "Agents", exact: true }).click();
    await page.getByRole("tab", { name: "Order lifecycle" }).click();
    // The Agents panel and the diagram, without the Inspector.
    if (await page.getByText("Inspector", { exact: true }).first().isVisible()) {
      await page.keyboard.press("Control+Alt+B");
    }
    await page.locator("[data-diagram-view]").first().click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("Control+Alt+0");
    await shot(`agents-${t}`);
  }
  await page.keyboard.press("Control+Alt+B");
  await page.getByLabel("Allow agents to connect").uncheck();
  await cdp.send("Emulation.clearDeviceMetricsOverride");
  await invoke("project_close", {}).catch(() => {});
}

fs.mkdirSync(out, { recursive: true });
fs.rmSync(agentsDir, { recursive: true, force: true });
step("prepare the project");
await prepareProject();
const port = await freePort();
const app = spawn(exe, [], {
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    WEBVIEW2_USER_DATA_FOLDER: path.join(work, "webview"),
    OA_AGENTS_DIR: agentsDir,
  },
  stdio: "ignore",
});
const browser = await attach(port);
const page = browser.contexts()[0].pages()[0];
try {
  await run(page);
} finally {
  await browser.close().catch(() => {});
  app.kill();
}

// Phones get a part of each picture at about the application's own scale
// instead of the whole window shrunk: the middle of the class diagram, and
// the Agents panel. Regions are in CSS pixels of the 1440 by 900 window.
const PHONE_CROPS = [
  ["window", { left: 430, top: 36, width: 400, height: 520 }],
  ["agents", { left: 44, top: 36, width: 352, height: 560 }],
];
for (const [name, region] of PHONE_CROPS) {
  for (const t of ["light", "dark"]) {
    const file = path.join(out, `${name}-${t}.png`);
    const { width = 0 } = await sharp(file).metadata();
    const scale = width / WIDTH;
    await sharp(file)
      .extract({
        left: Math.round(region.left * scale),
        top: Math.round(region.top * scale),
        width: Math.round(region.width * scale),
        height: Math.round(region.height * scale),
      })
      .toFile(path.join(out, `${name}-phone-${t}.png`));
    step(`saved ${name}-phone-${t}.png`);
  }
}
