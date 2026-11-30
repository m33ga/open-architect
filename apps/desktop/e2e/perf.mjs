// Performance measurement of the desktop application, run by
// `cargo xtask perf`. It drives the running application over the WebView2 /
// Chromium DevTools protocol like a user, on the project files written by
// `oa-app`'s `perf_model` example, and reads the latency probes of
// `src/canvas/perf.ts`:
//
//   input     pointer or wheel event to the frame that painted its effect
//   command   edit or undo sent to the frame that painted the new rendering
//   open      diagram tab opened to its first paint
//
// Frames: every animation frame interval during an interaction, so a
// long React render or paint shows up even when no probe covers it.
//
// Environment:
//   OA_PERF_PORT   DevTools port of the running application
//   OA_PERF_DIR    directory holding small.qea, large.qea and model50k.qea
//   OA_PERF_OUT    directory for the JSON result and screenshots

import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";

const port = process.env.OA_PERF_PORT;
const dir = process.env.OA_PERF_DIR;
const out = process.env.OA_PERF_OUT;
if (!port || !dir || !out) {
  throw new Error("OA_PERF_PORT, OA_PERF_DIR and OA_PERF_OUT must be set.");
}

const log = (text) => console.error(`perf: ${text}`);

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

function stats(values) {
  if (!values || values.length === 0) {
    return null;
  }
  const s = [...values].sort((a, b) => a - b);
  const at = (q) => s[Math.min(s.length - 1, Math.floor(q * s.length))];
  const r = (v) => Math.round(v * 10) / 10;
  return { n: s.length, median: r(at(0.5)), p95: r(at(0.95)), max: r(s.at(-1)) };
}

/** Starts recording animation frame intervals in the page. */
async function framesStart(page) {
  await page.evaluate(() => {
    window.__frames = [];
    let last = performance.now();
    window.__frameLoop = true;
    const tick = (now) => {
      window.__frames.push(now - last);
      last = now;
      if (window.__frameLoop) {
        requestAnimationFrame(tick);
      }
    };
    requestAnimationFrame(tick);
  });
}

async function framesStop(page) {
  return page.evaluate(() => {
    window.__frameLoop = false;
    return window.__frames;
  });
}

const take = (page) => page.evaluate(() => window.__oaPerf?.take() ?? {});

/** Waits in the page until `selector` with `text` exists; returns ms since `start`. */
async function until(page, start, selector, text) {
  return page.evaluate(
    ([sel, txt, t0]) =>
      new Promise((resolve, reject) => {
        const deadline = performance.now() + 60_000;
        const check = () => {
          const hit = [...document.querySelectorAll(sel)].some(
            (e) => txt === null || e.textContent?.trim() === txt,
          );
          if (hit) {
            resolve(performance.now() - t0);
          } else if (performance.now() > deadline) {
            reject(new Error(`${sel} ${txt} did not appear`));
          } else {
            requestAnimationFrame(check);
          }
        };
        check();
      }),
    [selector, text, start],
  );
}

/** Double clicks a Browser row by name; returns the page time of the click. */
async function openRow(page, name) {
  return page.evaluate((n) => {
    const row = [...document.querySelectorAll('[role="treeitem"]')].find(
      (r) => r.querySelector(".browser__name")?.textContent?.trim() === n,
    );
    if (!row) {
      throw new Error(`no Browser row ${n}`);
    }
    const t0 = performance.now();
    row.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    return t0;
  }, name);
}

async function scenario(page, fixture) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
  const result = { fixture: fixture.file };

  log(`${fixture.file}: open the project`);
  const file = path.join(dir, fixture.file);
  result.projectOpenRust = await page.evaluate(async (f) => {
    const t0 = performance.now();
    await window.__TAURI_INTERNALS__.invoke("project_close", {});
    await window.__TAURI_INTERNALS__.invoke("project_open", { path: f, readOnly: false });
    return performance.now() - t0;
  }, file);
  await page.evaluate(() => localStorage.clear());
  const t0 = Date.now();
  await page.reload();
  await page.locator('[role="treeitem"]', { hasText: fixture.pkg }).first().waitFor();
  result.projectOpenWindow = Date.now() - t0;

  log("expand the package");
  let start = await openRow(page, fixture.pkg);
  result.treeExpand = await until(page, start, ".browser__name", "Class0");

  log("open the diagram");
  await take(page);
  await framesStart(page);
  start = await openRow(page, fixture.diagram);
  await page.locator("[data-diagram-view]").waitFor();
  await page.waitForTimeout(1500);
  result.diagramOpen = stats((await take(page)).open);
  result.diagramOpenFrames = stats(await framesStop(page));

  const canvas = page.locator("[data-diagram-view]");
  const box = await canvas.boundingBox();
  log(`canvas box , viewport `);
  await canvas.focus();
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");
  await page.waitForTimeout(400);
  const diagramId = await page.evaluate(
    () => JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs[0].diagram.id,
  );
  const viewPoint = async (x, y) => {
    await page.waitForTimeout(300);
    const v = await page.evaluate(
      () =>
        JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs[0].view ?? { zoom: 1, x: 0, y: 0 },
    );
    return [box.x + v.x + x * v.zoom, box.y + v.y + y * v.zoom];
  };
  const items = await invoke("items_within", { diagram: diagramId, rect: null });
  // The element in the second row and column of the grid, near the view's
  // top left corner whatever the diagram's size.
  const all = (
    await invoke("selection_geometry", {
      diagram: diagramId,
      selected: items.elements,
      zoom: 1,
    })
  ).elements;
  const pick = all
    .filter((e) => e.rect.x > 200 && e.rect.y > 150)
    .sort((a, b) => a.rect.x + a.rect.y - (b.rect.x + b.rect.y))[0].element;
  const geometry = async (guid) =>
    (await invoke("selection_geometry", { diagram: diagramId, selected: [guid], zoom: 1 }))
      .elements[0];

  const interaction = async (name, act) => {
    log(name);
    await take(page);
    await framesStart(page);
    await act();
    await page.waitForTimeout(1200);
    const frames = await framesStop(page);
    const probes = await take(page);
    result[name] = {
      input: stats(probes.input),
      command: stats(probes.command),
      frames: stats(frames),
      probes: Object.fromEntries(Object.entries(probes).map(([k, v]) => [k, stats(v)])),
    };
  };

  const rect = (await geometry(pick)).rect;
  const grab = await viewPoint(rect.x + 30, rect.y + 8);
  await page.mouse.click(...grab);
  await page.waitForTimeout(400);

  await interaction("drag", async () => {
    await page.mouse.move(...grab);
    await page.mouse.down();
    await page.mouse.move(grab[0] + 150, grab[1] + 90, { steps: 40 });
    await page.mouse.up();
  });
  await page.screenshot({ path: path.join(out, `${fixture.name}-after-drag.png`) });

  await interaction("undoRedo", async () => {
    await canvas.focus();
    await page.keyboard.press("Control+z");
    await page.waitForTimeout(800);
    await page.keyboard.press("Control+y");
  });

  await interaction("resize", async () => {
    const g = (
      await invoke("selection_geometry", { diagram: diagramId, selected: [pick], zoom: 1 })
    ).elements[0];
    const corner = await viewPoint(g.rect.x + g.rect.w + 3, g.rect.y + g.rect.h + 3);
    await page.mouse.move(...corner);
    await page.mouse.down();
    await page.mouse.move(corner[0] + 60, corner[1] + 40, { steps: 30 });
    await page.mouse.up();
  });

  await interaction("rubberBand", async () => {
    const from = await viewPoint(rect.x - 30, rect.y - 30);
    await page.mouse.move(...from);
    await page.mouse.down();
    await page.mouse.move(from[0] + 500, from[1] + 350, { steps: 30 });
    await page.mouse.up();
  });

  await interaction("zoom", async () => {
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.keyboard.down("Control");
    for (let i = 0; i < 8; i += 1) {
      await page.mouse.wheel(0, 100);
      await page.waitForTimeout(30);
    }
    for (let i = 0; i < 8; i += 1) {
      await page.mouse.wheel(0, -100);
      await page.waitForTimeout(30);
    }
    await page.keyboard.up("Control");
  });

  await interaction("pan", async () => {
    for (let i = 0; i < 30; i += 1) {
      await page.mouse.wheel(i < 15 ? 40 : -40, i < 15 ? 30 : -30);
      await page.waitForTimeout(16);
    }
  });

  await interaction("inspectorTyping", async () => {
    await page
      .locator('[role="treeitem"] .browser__name', { hasText: /^Class0$/ })
      .first()
      .click();
    await page.waitForTimeout(500);
    const field = page
      .getByRole("complementary", { name: "Inspector" })
      .getByLabel("Alias", { exact: true });
    await field.click();
    await page.keyboard.type("typed alias", { delay: 40 });
    await page.keyboard.press("Enter");
  });
  await page.screenshot({ path: path.join(out, `${fixture.name}-end.png`) });

  if (fixture.bulk) {
    log("expand the 50,000 element package");
    start = await openRow(page, fixture.bulk);
    result.bulkExpand = await until(page, start, ".browser__name", "Item00000");
    log("filter the Browser");
    const filter = page.getByLabel("Filter the Browser by name");
    await filter.fill("");
    start = await page.evaluate(() => performance.now());
    await filter.fill("Item4999");
    result.bulkFilter = await until(page, start, ".browser__name", "Item49990");
    await filter.fill("");
  }
  return result;
}

const fixtures = [
  { name: "small", file: "small.qea", pkg: "Small", diagram: "Small diagram", pick: 5 },
  { name: "large", file: "large.qea", pkg: "Large", diagram: "Large diagram", pick: 21 },
  {
    name: "model50k",
    file: "model50k.qea",
    pkg: "Overview",
    diagram: "Overview diagram",
    pick: 7,
    bulk: "Bulk",
  },
];

const browser = await connect();
const context = browser.contexts()[0];
let page = context.pages()[0];
for (let i = 0; i < 100 && page === undefined; i += 1) {
  await new Promise((r) => setTimeout(r, 100));
  page = context.pages()[0];
}
await page.waitForSelector(".shell", { timeout: 30_000 });
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
const only = process.env.OA_PERF_ONLY;
const results = [];
try {
  for (const fixture of fixtures) {
    if (!only || only.split(",").includes(fixture.name)) {
      results.push(await scenario(page, fixture));
    }
  }
  if (errors.length > 0) {
    throw new Error(`the page reported errors: ${errors.join("; ")}`);
  }
  fs.writeFileSync(path.join(out, "perf.json"), JSON.stringify(results, null, 2));
  console.log(JSON.stringify(results));
} catch (error) {
  await page.screenshot({ path: path.join(out, "perf-failure.png") }).catch(() => {});
  throw error;
} finally {
  await browser.close();
}
