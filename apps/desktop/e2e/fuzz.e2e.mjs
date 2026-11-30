// Robustness test of the desktop application, run by `cargo xtask fuzz`:
// a long, seeded random sequence of edits, undos and redos driven through
// the real window like a user (drags, resizes, the Toolbox, connectors,
// renames, duplicates, deletes, Ctrl+Z and Ctrl+Y). Afterwards the xtask
// runs the repository integrity check and compares the diagram on screen
// with its export, so any edit that leaves the model or the picture
// inconsistent fails the run with the seed to replay it.
//
// Environment:
//   OA_E2E_PORT      DevTools port of the running application
//   OA_E2E_PROJECT   path of the project file to create
//   OA_E2E_OUT       directory for screenshots and the canvas pixels
//   OA_FUZZ_STEPS    number of random actions (default 200)
//   OA_FUZZ_SEED     seed of the random sequence (default 1)

import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";

const port = process.env.OA_E2E_PORT;
const project = process.env.OA_E2E_PROJECT;
const out = process.env.OA_E2E_OUT;
const steps = Number(process.env.OA_FUZZ_STEPS ?? "200");
const seed = Number(process.env.OA_FUZZ_SEED ?? "1");
if (!port || !project || !out) {
  throw new Error("OA_E2E_PORT, OA_E2E_PROJECT and OA_E2E_OUT must be set.");
}

/** A small seeded generator (mulberry32), so a failing run can be replayed. */
function random(state) {
  let s = state >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const log = (text) => console.error(`fuzz: ${text}`);

async function scenario(page, shot) {
  const rand = random(seed);
  const pick = (list) => list[Math.floor(rand() * list.length)];
  const between = (a, b) => Math.round(a + rand() * (b - a));
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);

  await page.waitForSelector(".shell", { timeout: 30_000 });
  await page.evaluate(() => localStorage.clear());
  fs.rmSync(project, { force: true });
  await invoke("project_new", { path: project });
  const root = (await invoke("browser_children", { parent: null }))[0];
  await invoke("edit_model", { op: { op: "createPackage", parent: root.guid, name: "Fuzz" } });
  const pkg = (await invoke("browser_children", { parent: root.guid })).find(
    (n) => n.name === "Fuzz",
  );
  const made = await invoke("edit_model", {
    op: { op: "createDiagram", owner: pkg.guid, diagramType: "Logical", name: "Random" },
  });
  const diagram = made.created.find((c) => c.kind === "diagram").guid;
  for (let i = 0; i < 6; i += 1) {
    await invoke("edit_model", {
      op: {
        op: "createElement",
        owner: pkg.guid,
        elementType: "Class",
        stereotype: null,
        name: null,
        place: {
          diagram,
          x: 40 + (i % 3) * 220,
          y: 40 + Math.floor(i / 3) * 200,
          width: null,
          height: null,
        },
      },
    });
  }
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  const tree = page.getByRole("tree", { name: "Project" });
  await tree.getByText("Fuzz", { exact: true }).dblclick();
  await tree.getByText("Random", { exact: true }).dblclick();
  await page.getByRole("tab", { name: "Random" }).waitFor();
  const canvas = page.locator("[data-diagram-view]");
  await canvas.waitFor();
  await canvas.focus();
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");
  await page.keyboard.press("Control+Alt+t");
  await page.waitForTimeout(500);
  const box = await canvas.boundingBox();

  const view = async () =>
    (await page.evaluate(
      (id) =>
        JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs.find((t) => t.diagram.id === id)
          ?.view,
      diagram,
    )) ?? { zoom: 1, x: 0, y: 0 };
  const screen = async (x, y) => {
    const v = await view();
    return [box.x + v.x + x * v.zoom, box.y + v.y + y * v.zoom];
  };
  const items = () => invoke("items_within", { diagram, rect: null });
  const geometry = async (guid) =>
    (await invoke("selection_geometry", { diagram, selected: [guid], zoom: 1 })).elements[0];
  const inside = ([x, y]) =>
    x > box.x + 4 && y > box.y + 4 && x < box.x + box.width - 16 && y < box.y + box.height - 16;
  const settle = () => page.waitForTimeout(between(60, 250));

  const actions = {
    async drag() {
      const element = pick((await items()).elements);
      const g = element && (await geometry(element));
      if (!g) {
        return;
      }
      const from = await screen(g.rect.x + g.rect.w / 2, g.rect.y + 8);
      const to = [from[0] + between(-150, 150), from[1] + between(-120, 120)];
      if (!inside(from) || !inside(to)) {
        return;
      }
      await page.mouse.move(...from);
      await page.mouse.down();
      await page.mouse.move(...to, { steps: between(3, 15) });
      await page.mouse.up();
    },
    async resize() {
      const element = pick((await items()).elements);
      const g = element && (await geometry(element));
      if (!g) {
        return;
      }
      await page.mouse.click(...(await screen(g.rect.x + g.rect.w / 2, g.rect.y + 8)));
      await page.waitForTimeout(150);
      const corner = await screen(g.rect.x + g.rect.w + 4, g.rect.y + g.rect.h + 4);
      if (!inside(corner)) {
        return;
      }
      await page.mouse.move(...corner);
      await page.mouse.down();
      await page.mouse.move(corner[0] + between(-40, 80), corner[1] + between(-30, 60), {
        steps: 6,
      });
      await page.mouse.up();
    },
    async create() {
      const at = [box.x + between(30, box.width - 200), box.y + between(30, box.height - 150)];
      await page
        .locator(".toolbox__tool", { hasText: /^Class$/ })
        .first()
        .click();
      await page.mouse.click(...at);
    },
    async connect() {
      const list = (await items()).elements;
      if (list.length < 2) {
        return;
      }
      const a = await geometry(pick(list));
      const b = await geometry(pick(list));
      if (!a || !b || a.element === b.element) {
        return;
      }
      const from = await screen(a.rect.x + a.rect.w / 2, a.rect.y + a.rect.h / 2);
      const to = await screen(b.rect.x + b.rect.w / 2, b.rect.y + b.rect.h / 2);
      if (!inside(from) || !inside(to)) {
        return;
      }
      await page
        .locator(".toolbox__tool", { hasText: /^Associate$/ })
        .first()
        .click();
      await page.mouse.move(...from);
      await page.mouse.down();
      await page.mouse.move(...to, { steps: 8 });
      await page.waitForTimeout(250);
      await page.mouse.up();
    },
    async rename() {
      const element = pick((await items()).elements);
      const g = element && (await geometry(element));
      if (!g) {
        return;
      }
      const at = await screen(g.rect.x + g.rect.w / 2, g.rect.y + 8);
      if (!inside(at)) {
        return;
      }
      await page.mouse.click(...at);
      await page.waitForTimeout(150);
      await canvas.focus();
      await page.keyboard.press("F2");
      if (
        await page
          .locator(".inline-name")
          .isVisible()
          .catch(() => false)
      ) {
        await page.keyboard.press("Control+a");
        await page.keyboard.type(`N${between(1, 9999)}`);
        await page.keyboard.press(rand() < 0.8 ? "Enter" : "Escape");
      }
    },
    async duplicate() {
      const element = pick((await items()).elements);
      const g = element && (await geometry(element));
      if (!g) {
        return;
      }
      const at = await screen(g.rect.x + g.rect.w / 2, g.rect.y + 8);
      if (!inside(at)) {
        return;
      }
      await page.mouse.click(...at);
      await page.waitForTimeout(150);
      await canvas.focus();
      await page.keyboard.press("Control+d");
    },
    async remove() {
      const element = pick((await items()).elements);
      const g = element && (await geometry(element));
      if (!g) {
        return;
      }
      const at = await screen(g.rect.x + g.rect.w / 2, g.rect.y + 8);
      if (!inside(at)) {
        return;
      }
      await page.mouse.click(...at);
      await page.waitForTimeout(150);
      await canvas.focus();
      await page.keyboard.press("Delete");
    },
    async undo() {
      await canvas.focus();
      await page.keyboard.press("Control+z");
    },
    async redo() {
      await canvas.focus();
      await page.keyboard.press("Control+y");
    },
  };
  const weights = [
    ["drag", 5],
    ["resize", 2],
    ["create", 2],
    ["connect", 2],
    ["rename", 1],
    ["duplicate", 1],
    ["remove", 1],
    ["undo", 4],
    ["redo", 3],
  ];
  const total = weights.reduce((n, [, w]) => n + w, 0);
  const counts = {};
  for (let i = 0; i < steps; i += 1) {
    let r = rand() * total;
    const [name] =
      weights.find(([, w]) => {
        r -= w;
        return r < 0;
      }) ?? weights[0];
    counts[name] = (counts[name] ?? 0) + 1;
    try {
      await actions[name]();
    } catch (error) {
      throw new Error(`step ${i} (${name}) of seed ${seed} failed: ${error.message}`);
    }
    // Escape any menu, editor or armed tool the action left open.
    if (rand() < 0.3) {
      await page.keyboard.press("Escape");
    }
    await settle();
    if (i % 25 === 0) {
      log(`${i} of ${steps} steps: ${JSON.stringify(counts)}`);
    }
  }
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await page.mouse.click(box.x + box.width - 30, box.y + box.height - 30);
  await page.waitForTimeout(1500);
  await shot("fuzz-end");

  log("capture the diagram at 100 percent");
  await canvas.focus();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");
  await page.waitForTimeout(1000);
  const rendered = await invoke("render_diagram", {
    diagram: { source: "project", id: diagram },
    options: { profile: null },
    since: null,
  });
  const ratio = await page.evaluate(() => window.devicePixelRatio);
  const width = Math.min(
    Math.floor(rendered.list.width * ratio),
    Math.floor(box.width * ratio) - 16,
  );
  const height = Math.min(
    Math.floor(rendered.list.height * ratio),
    Math.floor(box.height * ratio) - 16,
  );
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
  return { diagram, width, height, ratio, steps, seed, counts, diagramPath: "Model/Fuzz/Random" };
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
let page = context.pages()[0];
for (let i = 0; i < 100 && page === undefined; i += 1) {
  await new Promise((r) => setTimeout(r, 100));
  page = context.pages()[0];
}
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
  await shot("fuzz-failure").catch(() => {});
  throw error;
} finally {
  await browser.close();
}
