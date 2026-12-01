// End to end test of project editing in the built desktop application
// (D-12), run by `cargo xtask e2e`. It drives the real window over the
// WebView2 / Chromium DevTools protocol the way a user would: menus, the
// Browser, the Toolbox, pointer drags on the diagram, the keyboard and the
// Inspector. Only creating and reopening the project file call the
// application's own commands directly, because the system file dialog is
// outside the web view.
//
// Environment:
//   OA_E2E_PORT      DevTools port of the running application
//   OA_E2E_PROJECT   path of the project file to create
//   OA_E2E_OUT       directory for screenshots and the canvas pixels
//
// The script prints one JSON line with what the xtask verifies afterwards
// against the stored model (`open-architect show --json`) and an export of
// the diagram.

import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";

const port = process.env.OA_E2E_PORT;
const project = process.env.OA_E2E_PROJECT;
const out = process.env.OA_E2E_OUT;
if (!port || !project || !out) {
  throw new Error("OA_E2E_PORT, OA_E2E_PROJECT and OA_E2E_OUT must be set.");
}

const step = (text) => console.error(`e2e: ${text}`);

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

/** The editing scenario; returns what the xtask checks afterwards. */
async function scenario(page, shot) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
  const expectText = (locator, text) =>
    locator.getByText(text, { exact: true }).first().waitFor({ timeout: 10_000 });

  // The first start after a fresh debug build can take more than half a
  // minute (a cold web view, the new executable scanned on first run).
  await page.waitForSelector(".shell", { timeout: 120_000 });
  await page.evaluate(() => localStorage.clear());

  step("create the project");
  fs.rmSync(project, { force: true });
  await invoke("project_new", { path: project });
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  const tree = page.getByRole("tree", { name: "Project" });
  await expectText(tree, "Model");

  step("add a package");
  await tree.getByText("Model", { exact: true }).click({ button: "right" });
  await page.getByRole("menuitem", { name: "New Package" }).click();
  await page.locator(".browser__rename").waitFor();
  await page.keyboard.press("Control+a");
  await page.keyboard.type("Shop");
  await page.keyboard.press("Enter");
  await expectText(tree, "Shop");

  step("add a class diagram");
  await tree.getByText("Shop", { exact: true }).click({ button: "right" });
  await page.getByRole("menuitem", { name: "New Diagram..." }).click();
  const dialog = page.getByRole("dialog", { name: "New Diagram" });
  await dialog.getByLabel("Name", { exact: true }).fill("Orders");
  await dialog.getByText("Class", { exact: true }).click();
  await dialog.getByRole("button", { name: "Create Diagram" }).click();
  await page.getByRole("tab", { name: "Orders" }).waitFor();
  const canvas = page.locator("[data-diagram-view]");
  await canvas.waitFor();
  const diagramId = await page.evaluate(
    () =>
      JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs.find((t) => t.title === "Orders")
        .diagram.id,
  );

  const box = await canvas.boundingBox();
  const at = (x, y) => [box.x + x, box.y + y];
  const tool = (label) =>
    page.locator(".toolbox__tool", { hasText: new RegExp(`^${label}$`) }).first();
  /** The window position of a diagram point, from the saved view. */
  const viewPoint = async (x, y) => {
    await page.waitForTimeout(300);
    const view = await page.evaluate(
      (id) =>
        JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs.find((t) => t.diagram.id === id)
          ?.view,
      diagramId,
    );
    const v = view ?? { zoom: 1, x: 0, y: 0 };
    return at(v.x + x * v.zoom, v.y + y * v.zoom);
  };
  const geometry = async (guid) =>
    (await invoke("selection_geometry", { diagram: diagramId, selected: [guid], zoom: 1 }))
      .elements[0];
  let steps = (await invoke("history", {})).undo.length;
  const recorded = async () => {
    for (let i = 0; i < 100; i += 1) {
      const h = await invoke("history", {});
      if (h.undo.length !== steps) {
        steps = h.undo.length;
        await page.waitForTimeout(500);
        return;
      }
      await page.waitForTimeout(100);
    }
    throw new Error("the edit was not recorded");
  };
  const center = async (guid) => {
    const r = (await geometry(guid)).rect;
    return viewPoint(r.x + r.w / 2, r.y + r.h / 2);
  };

  step("drop two classes from the Toolbox");
  await tool("Class").click();
  await page.mouse.click(...at(80, 80));
  await recorded();
  await tool("Class").click();
  await page.mouse.click(...at(360, 80));
  await recorded();
  const root = (await invoke("browser_children", { parent: null }))[0];
  const shop = (await invoke("browser_children", { parent: root.guid })).find(
    (n) => n.name === "Shop",
  );
  const classes = (await invoke("browser_children", { parent: shop.guid })).filter(
    (n) => n.typeName === "Class",
  );
  if (classes.length !== 2) {
    throw new Error(`expected two classes, found ${classes.length}`);
  }
  const [first, second] = classes;

  step("connect them with an association");
  await tool("Associate").click();
  await page.mouse.move(...(await center(first.guid)));
  await page.mouse.down();
  const target = await center(second.guid);
  await page.mouse.move(target[0] - 30, target[1], { steps: 10 });
  await page.mouse.move(...target, { steps: 5 });
  await page.waitForTimeout(500);
  await page.mouse.up();
  await recorded();

  step("rename the first class in place");
  await page.mouse.click(...(await center(first.guid)));
  await page.waitForTimeout(300);
  await canvas.focus();
  await page.keyboard.press("F2");
  await page.locator(".inline-name").waitFor();
  await page.keyboard.press("Control+a");
  await page.keyboard.type("Customer");
  await page.keyboard.press("Enter");
  await recorded();

  step("add an attribute in the Inspector");
  const inspector = page.getByRole("complementary", { name: "Inspector" });
  await inspector.locator(".inspector__name", { hasText: /^Customer$/ }).waitFor();
  await inspector.getByRole("button", { name: "Add attribute" }).click();
  await recorded();
  await inspector.getByRole("button", { name: "Details of attribute1" }).click();
  const details = inspector.locator(".ilist__details").first();
  await details.getByLabel("Name", { exact: true }).fill("id");
  await details.getByLabel("Name", { exact: true }).press("Enter");
  await recorded();
  await details.getByLabel("Type", { exact: true }).fill("String");
  await details.getByLabel("Type", { exact: true }).press("Enter");
  await recorded();

  step("move the second class");
  const before = (await geometry(second.guid)).rect;
  await page.mouse.click(...(await viewPoint(before.x + 20, before.y + 10)));
  await page.waitForTimeout(300);
  const grab = await viewPoint(before.x + 20, before.y + 10);
  await page.mouse.move(...grab);
  await page.mouse.down();
  await page.mouse.move(grab[0] + 50, grab[1] + 120, { steps: 12 });
  await page.mouse.up();
  await recorded();
  const moved = (await geometry(second.guid)).rect;
  if (moved.x !== before.x + 50 || moved.y !== before.y + 120) {
    throw new Error(`the move did not land on the grid as expected: ${JSON.stringify(moved)}`);
  }

  step("undo and redo the move");
  await canvas.focus();
  await page.keyboard.press("Control+z");
  await recorded();
  const undone = (await geometry(second.guid)).rect;
  if (undone.x !== before.x || undone.y !== before.y) {
    throw new Error("undo did not restore the position");
  }
  await page.keyboard.press("Control+y");
  await recorded();
  await page.mouse.click(...at(600, 500));
  await page.waitForTimeout(500);
  await shot("edited");

  step("close and reopen the project");
  await page.getByRole("menuitem", { name: "File" }).click();
  await page.getByRole("menuitem", { name: "Close Project" }).click();
  await page.locator(".titlebar__document", { hasText: "No project open" }).waitFor();
  await invoke("project_open", { path: project, readOnly: false });
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  const reopened = page.getByRole("tree", { name: "Project" });
  await reopened.getByText("Shop", { exact: true }).dblclick();
  await reopened.getByText("Orders", { exact: true }).dblclick();
  await page.getByRole("tab", { name: "Orders" }).waitFor();
  await page.waitForTimeout(1500);

  step("capture the diagram at 100 percent");
  await canvas.click({ position: { x: 5, y: 5 } });
  await canvas.focus();
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");
  await page.waitForTimeout(800);
  const rendered = await invoke("render_diagram", {
    diagram: { source: "project", id: diagramId },
    options: { profile: null },
  });
  // At 100 percent the canvas has one diagram pixel per CSS pixel, so its
  // device pixels match an export at the display's scale.
  const ratio = await page.evaluate(() => window.devicePixelRatio);
  const width = Math.floor(rendered.list.width * ratio);
  const height = Math.floor(rendered.list.height * ratio);
  const surface = await page.locator(".diagram-canvas__surface").boundingBox();
  await shot("diagram-region", {
    x: surface.x,
    y: surface.y,
    width: rendered.list.width,
    height: rendered.list.height,
  });
  const pixels = await page.evaluate(
    ([w, h]) => {
      const c = document.querySelector(".diagram-canvas__surface");
      const data = c.getContext("2d").getImageData(0, 0, w, h).data;
      let s = "";
      for (let i = 0; i < data.length; i += 1) {
        s += String.fromCharCode(data[i]);
      }
      return btoa(s);
    },
    [width, height],
  );
  fs.writeFileSync(path.join(out, "canvas.rgba"), Buffer.from(pixels, "base64"));
  return { diagram: diagramId, width, height, ratio, second: second.name, moved };
}

const browser = await connect();
const context = browser.contexts()[0];
let page = context.pages()[0];
for (let i = 0; i < 100 && page === undefined; i += 1) {
  await new Promise((r) => setTimeout(r, 100));
  page = context.pages()[0];
}
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
const shot = (name, clip) => page.screenshot({ path: path.join(out, `${name}.png`), clip });
try {
  const result = await scenario(page, shot);
  if (errors.length > 0) {
    throw new Error(`the page reported errors: ${errors.join("; ")}`);
  }
  console.log(JSON.stringify(result));
} catch (error) {
  await shot("failure").catch(() => {});
  throw error;
} finally {
  await browser.close();
}
