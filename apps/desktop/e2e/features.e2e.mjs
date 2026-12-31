// End to end test of the direct manipulation added in decision 0008, run
// by `cargo xtask e2e` after `editing.e2e.mjs` on the same application:
// the live drag preview, the Quick Linker, copy and paste, connector label
// dragging, autosize, arrow key selection, and undo of all of it. Like the
// editing test it drives the real window over the DevTools protocol; it
// reads results back through the application's own queries.
//
// Environment:
//   OA_E2E_PORT      DevTools port of the running application
//   OA_E2E_PROJECT   path of the project file to create
//   OA_E2E_OUT       directory for screenshots

import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";

const port = process.env.OA_E2E_PORT;
const project = process.env.OA_E2E_PROJECT;
const out = process.env.OA_E2E_OUT;
if (!port || !project || !out) {
  throw new Error("OA_E2E_PORT, OA_E2E_PROJECT and OA_E2E_OUT must be set.");
}

const step = (text) => console.error(`e2e features: ${text}`);

function check(condition, message) {
  if (!condition) {
    throw new Error(message);
  }
}

async function scenario(page, shot) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);

  await page.waitForSelector(".shell", { timeout: 30_000 });
  await page.evaluate(() => localStorage.clear());

  step("create the project and a class diagram");
  fs.rmSync(project, { force: true });
  await invoke("project_new", { path: project });
  const root = (await invoke("browser_children", { parent: null }))[0];
  await invoke("edit_model", {
    op: { op: "createPackage", parent: root.guid, name: "Shop" },
  });
  const shop = (await invoke("browser_children", { parent: root.guid })).find(
    (n) => n.name === "Shop",
  );
  const created = await invoke("edit_model", {
    op: { op: "createDiagram", owner: shop.guid, diagramType: "Logical", name: "Sales" },
  });
  const diagram = created.created.find((c) => c.kind === "diagram").guid;
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  const tree = page.getByRole("tree", { name: "Project" });
  await tree.getByText("Shop", { exact: true }).dblclick();
  await tree.getByText("Sales", { exact: true }).dblclick();
  await page.getByRole("tab", { name: "Sales" }).waitFor();
  const canvas = page.locator("[data-diagram-view]");
  await canvas.waitFor();
  await canvas.focus();
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");

  const box = await canvas.boundingBox();
  let steps = (await invoke("history", {})).undo.length;
  const recorded = async () => {
    for (let i = 0; i < 100; i += 1) {
      const h = await invoke("history", {});
      if (h.undo.length !== steps) {
        steps = h.undo.length;
        await page.waitForTimeout(400);
        return h.undo[0];
      }
      await page.waitForTimeout(100);
    }
    throw new Error("the edit was not recorded");
  };
  const view = async () => {
    await page.waitForTimeout(300);
    return (
      (await page.evaluate(
        (id) =>
          JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs.find((t) => t.diagram.id === id)
            ?.view,
        diagram,
      )) ?? { zoom: 1, x: 0, y: 0 }
    );
  };
  const screen = async (x, y) => {
    const v = await view();
    return [box.x + v.x + x * v.zoom, box.y + v.y + y * v.zoom];
  };
  const geometry = async (guids) =>
    invoke("selection_geometry", { diagram, selected: guids, zoom: 1 });
  const items = () => invoke("items_within", { diagram, rect: null });

  const base = steps;
  step("place a class from the Toolbox");
  await canvas.focus();
  await page.keyboard.press("Control+Alt+t");
  await page
    .locator(".toolbox__tool", { hasText: /^Class$/ })
    .first()
    .click();
  await page.mouse.click(box.x + 60, box.y + 60);
  await recorded();
  const [first] = (await items()).elements;
  check(first !== undefined, "the class was not placed");

  step("Quick Linker: drag the arrow to empty space, choose Class and Associate");
  const g1 = (await geometry([first])).elements[0];
  await page.mouse.click(...(await screen(g1.rect.x + 20, g1.rect.y + 10)));
  await page.waitForTimeout(400);
  const linker = (await geometry([first])).elements[0].linker;
  const arrow = await screen(linker.x + linker.w / 2, linker.y + linker.h / 2);
  step(
    `linker ${JSON.stringify(linker)} at ${arrow}; hit ${JSON.stringify(
      await invoke("hit_test", {
        diagram,
        x: linker.x + linker.w / 2,
        y: linker.y + linker.h / 2,
        zoom: 1,
        selected: [first],
      }),
    )}; view ${JSON.stringify(await view())}; links ${JSON.stringify(
      (
        await invoke("quick_links", { diagramType: "Logical", source: "Class", target: null })
      ).elements.map((t) => t.label),
    )}`,
  );
  await page.mouse.move(...arrow);
  await page.mouse.down();
  await page.mouse.move(arrow[0] + 200, arrow[1] + 120, { steps: 12 });
  await page.mouse.up();
  await page.waitForTimeout(500);
  step(
    `menu: ${await page.evaluate(() =>
      [...document.querySelectorAll('[role="menuitem"]')].map((m) => m.textContent).join(" | "),
    )}; status: ${await page.evaluate(() => document.querySelector(".statusbar")?.textContent ?? "")}`,
  );
  await page.getByRole("menuitem", { name: "Class", exact: true }).click();
  await page.getByRole("menuitem", { name: "Associate", exact: true }).click();
  await recorded();
  const two = await items();
  check(
    two.elements.length === 2 && two.connectors.length === 1,
    `the Quick Linker should give two classes and a connector: ${JSON.stringify(two)}`,
  );
  const second = two.elements.find((e) => e !== first);
  await shot("features-quick-linker");

  step("drag the first class: the connector follows while dragging");
  const before = (await geometry([first])).elements[0].rect;
  await page.mouse.click(...(await screen(before.x + 20, before.y + 10)));
  await page.waitForTimeout(300);
  const grab = await screen(before.x + 20, before.y + 10);
  await page.mouse.move(...grab);
  await page.mouse.down();
  await page.mouse.move(grab[0] + 40, grab[1] + 200, { steps: 15 });
  await page.waitForTimeout(400);
  const live = await page.evaluate(() => {
    const overlay = document.querySelector(".diagram-canvas__overlay");
    const ctx = overlay.getContext("2d", { willReadFrequently: true });
    const data = ctx.getImageData(0, 0, overlay.width, overlay.height).data;
    let drawn = 0;
    for (let i = 3; i < data.length; i += 4) {
      if (data[i] !== 0) {
        drawn += 1;
      }
    }
    return drawn;
  });
  await shot("features-live-drag");
  await page.mouse.up();
  await recorded();
  check(live > 2000, `the drag preview should draw the class and its connector: ${live} pixels`);
  const after = (await geometry([first])).elements[0].rect;
  check(
    after.x === before.x + 40 && after.y === before.y + 200,
    `the move should land 40, 200 further: ${JSON.stringify(after)}`,
  );

  step("name the connector and drag its label");
  const line = (await geometry([two.connectors[0]])).connectors[0];
  const mid = line.points[Math.floor(line.points.length / 2)] ?? line.points[0];
  const a = line.points[0];
  const b = line.points.at(-1);
  await page.mouse.click(...(await screen((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)));
  await page.waitForTimeout(300);
  await canvas.focus();
  await page.keyboard.press("F2");
  await page.locator(".inline-name").waitFor();
  await page.keyboard.type("orders");
  await page.keyboard.press("Enter");
  await recorded();
  check(mid !== undefined, "the connector has points");
  const named = (await geometry([two.connectors[0]])).connectors[0];
  const label = named.labels[0];
  check(label !== undefined, "the connector name should be drawn as a label");
  const at = await screen(label.x + label.w / 2, label.y + label.h / 2);
  await page.mouse.move(...at);
  await page.mouse.down();
  await page.mouse.move(at[0] + 30, at[1] - 20, { steps: 8 });
  await page.mouse.up();
  check((await recorded()) === "Move label", "the label drag should be one step");
  const moved = (await geometry([two.connectors[0]])).connectors[0].labels[0];
  check(
    Math.abs(moved.x - label.x - 30) <= 1 && Math.abs(moved.y - label.y + 20) <= 1,
    `the label should move by 30, -20: ${JSON.stringify(label)} -> ${JSON.stringify(moved)}`,
  );

  step("arrow keys select the neighbour");
  await page.mouse.click(...(await screen(after.x + 20, after.y + 10)));
  await page.waitForTimeout(300);
  await canvas.focus();
  await page.keyboard.press("ArrowUp");
  await page.waitForTimeout(400);
  const selected = await page.evaluate(
    () => document.querySelector(".inspector__name")?.textContent ?? "",
  );
  const secondName = (await invoke("inspect_item", { item: second, diagram })).name;
  check(selected === secondName, `ArrowUp should select ${secondName}, selected ${selected}`);

  step("copy both classes and paste them on the same diagram");
  await canvas.focus();
  await page.keyboard.press("Control+a");
  await page.waitForTimeout(300);
  await page.keyboard.press("Control+c");
  await page.mouse.move(box.x + 520, box.y + 80);
  await page.keyboard.press("Control+v");
  await recorded();
  const four = await items();
  check(
    four.elements.length === 4 && four.connectors.length === 2,
    `the paste should copy both classes and their connector: ${JSON.stringify(four)}`,
  );
  await shot("features-pasted");

  step("autosize a class with Alt+Z");
  // The leftmost copy lands at the paste point; the other one lies to its
  // right and can be outside a narrow canvas, under the Inspector.
  let copy;
  let sized;
  for (const candidate of four.elements.filter((e) => e !== first && e !== second)) {
    const rect = (await geometry([candidate])).elements[0].rect;
    if (sized === undefined || rect.x < sized.x) {
      copy = candidate;
      sized = rect;
    }
  }
  const target = await screen(sized.x + 20, sized.y + 10);
  check(
    target[0] < box.x + box.width && target[1] < box.y + box.height,
    `the pasted class should be visible on the canvas, it is at ${target}`,
  );
  await page.mouse.click(...target);
  await page.waitForTimeout(300);
  await canvas.focus();
  await page.keyboard.press("Control+ArrowRight");
  await recorded();
  await page.keyboard.press("Alt+z");
  await recorded();
  const fitted = (await geometry([copy])).elements[0].rect;
  check(fitted.w === sized.w, `Alt+Z should return the width ${sized.w}, got ${fitted.w}`);

  step("undo everything done on the diagram");
  const total = (await invoke("history", {})).undo.length - base;
  await canvas.focus();
  for (let i = 0; i < total; i += 1) {
    await page.keyboard.press("Control+z");
    await page.waitForTimeout(120);
  }
  for (let i = 0; i < 50 && (await invoke("history", {})).undo.length > base; i += 1) {
    await page.waitForTimeout(100);
  }
  await page.waitForTimeout(600);
  const empty = await items().catch(() => ({ elements: [], connectors: [] }));
  check(empty.elements.length === 0, `undo should remove every class: ${JSON.stringify(empty)}`);
  return { diagram, steps: total };
}

/**
 * Editing a sequence diagram as in Enterprise Architect (FR-UML-195): a
 * dragged Message takes the ones below it along, a Message drawn between
 * two others pushes the later ones down, and a deleted one pulls them up.
 */
async function sequenceScenario(page, shot) {
  const invoke = (command, args) =>
    page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
  step("sequence diagram: create two lifelines and three messages");
  const root = (await invoke("browser_children", { parent: null }))[0];
  const shop = (await invoke("browser_children", { parent: root.guid })).find(
    (n) => n.name === "Shop",
  );
  const made = await invoke("edit_model", {
    op: { op: "createDiagram", owner: shop.guid, diagramType: "Sequence", name: "Flow" },
  });
  const diagram = made.created.find((c) => c.kind === "diagram").guid;
  const lifeline = async (name, x) =>
    (
      await invoke("edit_model", {
        op: {
          op: "createElement",
          owner: shop.guid,
          elementType: "Sequence",
          subtype: null,
          stereotype: null,
          name,
          place: { diagram, x, y: 50, width: null, height: null },
        },
      })
    ).created.find((c) => c.kind === "element").guid;
  const a = await lifeline("a", 60);
  const b = await lifeline("b", 300);
  const send = async (name) => {
    const r = await invoke("edit_model", {
      op: {
        op: "createConnector",
        connectorType: "Sequence",
        stereotype: null,
        aggregation: null,
        directed: true,
        source: a,
        target: b,
        diagram,
        waypoints: [],
        atY: null,
      },
    });
    const guid = r.created.find((c) => c.kind === "connector").guid;
    await invoke("edit_model", { op: { op: "rename", item: guid, name } });
    return guid;
  };
  const m0 = await send("m0");
  const m1 = await send("m1");
  const m2 = await send("m2");
  const tree = page.getByRole("tree", { name: "Project" });
  await page.reload();
  await page.waitForSelector('[role="tree"]', { timeout: 30_000 });
  await tree.getByText("Shop", { exact: true }).dblclick();
  await tree.getByText("Flow", { exact: true }).dblclick();
  await page.getByRole("tab", { name: "Flow" }).waitFor();
  const canvas = page.locator("[data-diagram-view]");
  await canvas.waitFor();
  await canvas.focus();
  await page.keyboard.press("Control+0");
  await page.keyboard.press("Home");
  await page.waitForTimeout(500);
  const box = await canvas.boundingBox();
  const view = async () => {
    await page.waitForTimeout(300);
    return (
      (await page.evaluate(
        (id) =>
          JSON.parse(localStorage.getItem("oa.workspace.v1")).tabs.find((t) => t.diagram.id === id)
            ?.view,
        diagram,
      )) ?? { zoom: 1, x: 0, y: 0 }
    );
  };
  const screen = async (x, y) => {
    const v = await view();
    return [box.x + v.x + x * v.zoom, box.y + v.y + y * v.zoom];
  };
  let steps = (await invoke("history", {})).undo.length;
  const recorded = async () => {
    for (let i = 0; i < 100; i += 1) {
      const h = await invoke("history", {});
      if (h.undo.length !== steps) {
        steps = h.undo.length;
        await page.waitForTimeout(400);
        return h.undo[0];
      }
      await page.waitForTimeout(100);
    }
    throw new Error("the edit was not recorded");
  };
  const lines = async (guids) =>
    (await invoke("selection_geometry", { diagram, selected: guids, zoom: 1 })).connectors;
  const heights = async () => {
    const all = await lines([m0, m1, m2]);
    return Object.fromEntries(all.map((l) => [l.connector, l.points[0][1]]));
  };
  const before = await heights();
  check(
    before[m0] < before[m1] && before[m1] < before[m2],
    `the messages should be drawn top down: ${JSON.stringify(before)}`,
  );
  await shot("features-sequence-before");

  step("sequence diagram: select a message and drag it down");
  const [line] = await lines([m1]);
  const midX = (line.points[0][0] + line.points.at(-1)[0]) / 2;
  await page.mouse.click(...(await screen(midX, line.points[0][1])));
  await page.waitForTimeout(400);
  const grab = await screen(midX, line.points[0][1]);
  await page.mouse.move(...grab);
  await page.mouse.down();
  await page.mouse.move(grab[0] + 3, grab[1] + 20, { steps: 8 });
  await page.waitForTimeout(300);
  await shot("features-sequence-drag");
  await page.mouse.up();
  check((await recorded()) === "Move message", "the drag should be one Move message step");
  const dragged = await heights();
  check(
    dragged[m0] === before[m0] &&
      dragged[m1] === before[m1] + 20 &&
      dragged[m2] === before[m2] + 20,
    `the message and the one below it should move 20 down: ${JSON.stringify(dragged)}`,
  );

  step("sequence diagram: draw a message between the first two");
  const heads = (await invoke("selection_geometry", { diagram, selected: [a, b], zoom: 1 }))
    .elements;
  const stem = (guid) => {
    const r = heads.find((h) => h.element === guid).rect;
    return r.x + r.w / 2;
  };
  const at = Math.round((dragged[m0] + dragged[m1]) / 2);
  await canvas.focus();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Alt+t");
  await page
    .locator(".toolbox__tool", { hasText: /^Message$/ })
    .first()
    .click();
  const from = await screen(stem(a), at);
  const to = await screen(stem(b), at);
  await page.mouse.move(...from);
  await page.mouse.down();
  await page.mouse.move(...to, { steps: 12 });
  await page.waitForTimeout(300);
  await shot("features-sequence-draw");
  await page.mouse.up();
  const insert = await recorded();
  const status = await page.evaluate(() => document.querySelector(".statusbar")?.textContent ?? "");
  const drawn = await invoke("items_within", { diagram, rect: null });
  const added = drawn.connectors.find((c) => ![m0, m1, m2].includes(c));
  check(
    added !== undefined,
    `a message should be added (${insert}; ${status}): ${JSON.stringify(drawn)}`,
  );
  const all = Object.fromEntries(
    (await lines([m0, m1, m2, added])).map((l) => [l.connector, l.points[0][1]]),
  );
  const push = all[added] - dragged[m0];
  check(
    Math.abs(all[added] - at) <= 1 &&
      all[m1] === dragged[m1] + push &&
      all[m2] === dragged[m2] + push,
    `the new message should go in at ${at} and push the later ones down by ${push}: ${JSON.stringify(all)}`,
  );
  await shot("features-sequence-inserted");

  step("sequence diagram: delete the first message");
  await page.keyboard.press("Escape");
  const [first] = await lines([m0]);
  await page.mouse.click(
    ...(await screen((first.points[0][0] + first.points.at(-1)[0]) / 2, first.points[0][1])),
  );
  await page.waitForTimeout(400);
  await canvas.focus();
  await page.keyboard.press("Delete");
  check((await recorded()) === "Delete message", "Delete should delete the message");
  const left = Object.fromEntries(
    (await lines([m1, m2, added])).map((l) => [l.connector, l.points[0][1]]),
  );
  check(
    left[added] < all[added] &&
      left[m1] - all[m1] === left[added] - all[added] &&
      left[m2] - all[m2] === left[added] - all[added],
    `the later messages should move up into its room: ${JSON.stringify(left)}`,
  );
  await shot("features-sequence-deleted");
  return { sequenceDiagram: diagram };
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
  const result = { ...(await scenario(page, shot)), ...(await sequenceScenario(page, shot)) };
  if (errors.length > 0) {
    throw new Error(`the page reported errors: ${errors.join("; ")}`);
  }
  console.log(JSON.stringify(result));
} catch (error) {
  await shot("features-failure").catch(() => {});
  throw error;
} finally {
  await browser.close();
}
