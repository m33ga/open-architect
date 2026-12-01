// Screen tour of the application chrome, run by `cargo xtask e2e` after the
// other scripts on the same application (decision 0012). It visits every
// major screen in the light and the dark theme at 1280 by 720 CSS pixels,
// saves a screenshot of each to OA_E2E_OUT/screens, and checks that no
// screen scrolls or overflows the window, also at a small window size. The
// screenshots are the evidence for reviewing the shell's design; the
// diagram canvas itself is checked by the agreement and pixel tests.
//
// Environment:
//   OA_E2E_PORT      DevTools port of the running application
//   OA_E2E_PROJECT   path of the project file to create
//   OA_E2E_OUT       directory for the screenshots
//   OA_E2E_EXE       the desktop executable (its `mcp` subcommand fills the project)
//   OA_AGENTS_DIR    the agents directory the application uses

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { chromium } from "playwright";

const port = process.env.OA_E2E_PORT;
const project = process.env.OA_E2E_PROJECT;
const out = process.env.OA_E2E_OUT;
const exe = process.env.OA_E2E_EXE;
if (!port || !project || !out || !exe) {
  throw new Error("OA_E2E_PORT, OA_E2E_PROJECT, OA_E2E_OUT and OA_E2E_EXE must be set.");
}
const dir = path.join(out, "screens");
fs.mkdirSync(dir, { recursive: true });

const step = (text) => console.error(`e2e screens: ${text}`);
const problems = [];

/** Builds the tour's model headless, through the stdio server, before the window opens it. */
async function fillProject() {
  fs.rmSync(project, { force: true });
  const child = spawn(exe, ["mcp", project, "--create", "--access", "read-write"], {
    stdio: ["pipe", "pipe", "pipe"],
  });
  const log = [];
  child.stderr.on("data", (d) => log.push(String(d)));
  const lines = readline.createInterface({ input: child.stdout });
  const waiting = new Map();
  lines.on("line", (line) => {
    const message = JSON.parse(line);
    waiting.get(message.id)?.(message);
  });
  let next = 1;
  const request = (method, params) =>
    new Promise((resolve, reject) => {
      const id = next++;
      const timer = setTimeout(() => reject(new Error(`${method}: ${log.join("")}`)), 60_000);
      waiting.set(id, (m) => {
        clearTimeout(timer);
        resolve(m);
      });
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    });
  const call = async (name, args) => {
    const reply = await request("tools/call", { name, arguments: args });
    if (reply.result === undefined || reply.result.isError) {
      throw new Error(`${name}: ${JSON.stringify(reply.error ?? reply.result)}`);
    }
  };
  await request("initialize", {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "e2e-screens", version: "1" },
  });
  child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
  await call("package_create", { parent: "Model", name: "Shop" });
  await call("diagram_build", {
    package: "Model/Shop",
    name: "Domain model",
    elements: [
      { name: "Customer", attributes: [{ name: "name", type: "String" }] },
      {
        name: "Order",
        attributes: [{ name: "placedAt", type: "DateTime" }],
        operations: [{ name: "total", return_type: "Money" }],
      },
      { name: "OrderLine", attributes: [{ name: "quantity", type: "int" }] },
      { name: "Payment", is_abstract: true },
      { name: "CardPayment" },
      { name: "Shippable", type: "Interface" },
    ],
    connectors: [
      {
        type: "Association",
        source: "Customer",
        target: "Order",
        source_end: { multiplicity: "1" },
        target_end: { multiplicity: "0..*", role: "orders" },
      },
      { type: "Composition", source: "OrderLine", target: "Order" },
      { type: "Generalization", source: "CardPayment", target: "Payment" },
      { type: "Realization", source: "Order", target: "Shippable" },
    ],
  });
  await call("diagram_build", {
    package: "Model/Shop",
    name: "Checkout",
    type: "Use Case",
    elements: [
      { name: "Shopper", type: "Actor" },
      { name: "Place order", type: "UseCase" },
      { name: "Pay", type: "UseCase" },
    ],
    connectors: [
      { type: "Association", source: "Shopper", target: "Place order" },
      { type: "Include", source: "Place order", target: "Pay" },
    ],
  });
  child.stdin.end();
  await new Promise((r) => child.on("exit", r));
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

async function tour(page) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
  const cdp = await page.context().newCDPSession(page);
  const size = (width, height) =>
    cdp.send("Emulation.setDeviceMetricsOverride", {
      width,
      height,
      deviceScaleFactor: 1,
      mobile: false,
    });
  const settle = () => page.waitForTimeout(450);
  /** Saves the screen and records it when the document scrolls or overflows the window. */
  const shot = async (name) => {
    await settle();
    await page.screenshot({ path: path.join(dir, `${name}.png`) });
    const overflow = await page.evaluate(() => {
      const d = document.documentElement;
      const name = (e) => `${e.tagName.toLowerCase()}.${String(e.className).split(" ")[0]}`;
      const clipped = (e) => {
        for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
          if (getComputedStyle(a).overflow !== "visible") {
            return true;
          }
        }
        return false;
      };
      // Outside the window and not inside anything that scrolls or clips it.
      const outside = [...document.querySelectorAll("body *")]
        .filter((e) => {
          const r = e.getBoundingClientRect();
          return (
            r.width > 0 &&
            getComputedStyle(e).visibility !== "hidden" &&
            (r.right > window.innerWidth + 1 || r.bottom > window.innerHeight + 1) &&
            !clipped(e)
          );
        })
        .map(name);
      // A panel that scrolls sideways: its content does not fit its width.
      // The tab strip, code blocks and licence texts scroll sideways by design.
      const sideways = [...document.querySelectorAll("body *")]
        .filter((e) => {
          const s = getComputedStyle(e);
          return (
            (s.overflowX === "auto" || s.overflowX === "scroll") &&
            e.scrollWidth > e.clientWidth + 1 &&
            !e.matches(".tabs, pre, code, [data-diagram-view], [data-diagram-view] *")
          );
        })
        .map(name);
      return {
        scroll: d.scrollWidth > window.innerWidth || d.scrollHeight > window.innerHeight,
        wide: [...outside, ...sideways].slice(0, 6),
      };
    });
    if (overflow.scroll || overflow.wide.length > 0) {
      problems.push(`${name}: overflows the window ${JSON.stringify(overflow)}`);
    }
  };
  const theme = async (value) => {
    await page.evaluate((t) => {
      const key = "oa.preferences.v1";
      const p = JSON.parse(localStorage.getItem(key) ?? "{}");
      localStorage.setItem(key, JSON.stringify({ ...p, theme: t }));
    }, value);
    await page.reload();
    await page.waitForSelector(".shell", { timeout: 30_000 });
  };
  const dismiss = async () => {
    await page.keyboard.press("Escape");
    await page.waitForTimeout(150);
  };
  const tree = page.getByRole("tree", { name: "Project" });

  await page.waitForSelector(".shell", { timeout: 30_000 });
  await page.evaluate(() => localStorage.clear());
  await size(1280, 720);

  for (const t of ["light", "dark"]) {
    step(`${t}: start page`);
    await invoke("project_close", {}).catch(() => {});
    await theme(t);
    await page.waitForSelector(".start", { timeout: 30_000 });
    await page.waitForTimeout(800);
    await shot(`01-start-${t}`);

    step(`${t}: project with a class diagram`);
    await invoke("project_open", { path: project, readOnly: false });
    await page.reload();
    await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
    await tree.getByText("Shop", { exact: true }).first().dblclick();
    await tree.getByText("Domain model", { exact: true }).first().dblclick();
    await page.getByRole("tab", { name: "Domain model" }).waitFor();
    await page.locator("[data-diagram-view]").waitFor();
    await tree.getByText("Checkout", { exact: true }).first().dblclick();
    await page.getByRole("tab", { name: "Checkout" }).waitFor();
    await page.getByRole("tab", { name: "Domain model" }).click();
    await page.waitForTimeout(600);
    await shot(`02-diagram-${t}`);

    step(`${t}: an element selected, Inspector and Toolbox`);
    await tree.getByText("Order", { exact: true }).first().click();
    await page.getByRole("button", { name: "Toolbox", exact: true }).click();
    await page.waitForTimeout(400);
    await shot(`03-toolbox-inspector-${t}`);
    await page.getByRole("button", { name: "Browser", exact: true }).click();

    step(`${t}: menu and context menu`);
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await shot(`04-menu-${t}`);
    await dismiss();
    await dismiss();
    await tree.getByText("Shop", { exact: true }).first().click({ button: "right" });
    await shot(`05-context-menu-${t}`);
    await dismiss();

    step(`${t}: command palette`);
    await page
      .locator("[data-diagram-view]")
      .first()
      .click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("Control+Shift+P");
    await page.getByRole("dialog").first().waitFor();
    await page.keyboard.type("zoom");
    await shot(`06-command-palette-${t}`);
    await dismiss();

    step(`${t}: dialogs`);
    for (const [name, open, label] of [
      ["07-new-diagram", "New Diagram...", "New Diagram"],
      ["08-about", "About Open Architect", null],
      ["09-shortcuts", "Keyboard Shortcuts", null],
      ["10-updates", "Check for Updates...", null],
    ]) {
      try {
        if (label) {
          await tree.getByText("Shop", { exact: true }).first().click({ button: "right" });
          await page.getByRole("menuitem", { name: open }).click();
        } else {
          await page.getByRole("menuitem", { name: "Help", exact: true }).click();
          await page.getByRole("menuitem", { name: open }).click();
        }
        await page.getByRole("dialog").first().waitFor({ timeout: 5000 });
        await page.waitForTimeout(name === "10-updates" ? 1500 : 300);
        await shot(`${name}-${t}`);
      } catch (error) {
        problems.push(`${name}-${t}: ${error.message.split("\n")[0]}`);
      }
      await dismiss();
      await dismiss();
    }

    step(`${t}: find in model`);
    try {
      await page.keyboard.press("Control+Shift+F");
      await page.getByRole("dialog").first().waitFor({ timeout: 5000 });
      await page.keyboard.type("Order");
      await shot(`11-find-${t}`);
    } catch (error) {
      problems.push(`11-find-${t}: ${error.message.split("\n")[0]}`);
    }
    await dismiss();

    step(`${t}: Agents panel`);
    await page.getByRole("button", { name: "Agents", exact: true }).click();
    await page.getByText("Allow agents to connect").waitFor();
    await shot(`12-agents-${t}`);
    await page.getByRole("button", { name: "Browser", exact: true }).click();

    step(`${t}: small windows`);
    await size(1024, 640);
    await shot(`13-small-1024-${t}`);
    await size(800, 560);
    await shot(`14-small-800-${t}`);
    await size(1280, 720);
  }
  await cdp.send("Emulation.clearDeviceMetricsOverride");
  await invoke("project_close", {}).catch(() => {});
}

step("fill the project");
await fillProject();
const browser = await connect();
const page = browser.contexts()[0].pages()[0];
try {
  await tour(page);
} catch (error) {
  await page.screenshot({ path: path.join(dir, "failure.png") }).catch(() => {});
  throw error;
} finally {
  await browser.close();
}
if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
step(`screenshots in ${dir}`);
