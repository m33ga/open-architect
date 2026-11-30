import { describe, expect, it } from "vitest";
import type { DisplayList } from "../bindings/diagram";
import { type CanvasDiagram, MITER_LIMIT, paintDiagram } from "./paint";
import {
  applyPatch,
  GlyphCache,
  type PathBackend,
  pathBounds,
  prepareDiagram,
  SUPPORTED_VERSION,
  UnsupportedDisplayList,
} from "./prepare";

/** A path in tests: the data it was parsed from, or the parts it combines. */
type FakePath =
  | { data: string }
  | { parts: ReadonlyArray<{ path: FakePath; scale: number; x: number; y: number }> };

function fakeBackend(): PathBackend<FakePath> & { parsed: string[] } {
  const parsed: string[] = [];
  return {
    parsed,
    parse: (data) => {
      parsed.push(data);
      return { data };
    },
    combine: (parts) => ({ parts }),
  };
}

const loadImage = (src: string) => Promise.resolve({ src });

function list(items: DisplayList["items"], glyphs: string[] = []): DisplayList {
  return {
    version: SUPPORTED_VERSION,
    width: 200,
    height: 100,
    background: "#FFFBF0",
    antialias: true,
    items,
    glyphs,
  };
}

/** Records every call and property assignment made on a 2D context. */
function recordingContext(width = 300, height = 150) {
  const calls: string[] = [];
  const record =
    (name: string) =>
    (...args: unknown[]) => {
      calls.push(`${name}(${args.map((a) => JSON.stringify(a)).join(",")})`);
      if (name === "createLinearGradient") {
        return {
          addColorStop: (offset: number, color: string) =>
            calls.push(`addColorStop(${offset},${JSON.stringify(color)})`),
        };
      }
      return undefined;
    };
  const target: Record<string, unknown> = { canvas: { width, height } };
  const ctx = new Proxy(target, {
    get: (object, key: string) => (key in object ? object[key] : record(key)),
    set: (_object, key: string, value: unknown) => {
      calls.push(`${key}=${JSON.stringify(value)}`);
      return true;
    },
  });
  return { ctx: ctx as unknown as CanvasRenderingContext2D, calls };
}

async function prepared(source: DisplayList) {
  const backend = fakeBackend();
  const diagram = await prepareDiagram(source, backend, new GlyphCache(backend), loadImage);
  return { diagram: diagram as unknown as CanvasDiagram, backend };
}

describe("prepareDiagram", () => {
  it("D-05: keeps every drawing item in order and drops group markers", async () => {
    const { diagram } = await prepared(
      list([
        { op: "beginGroup", id: "a" },
        { op: "fill", path: "M0 0 L1 0 L1 1 Z", paint: { kind: "solid", color: "#112233" } },
        { op: "pushClip", path: "M0 0 L5 0 L5 5 Z" },
        {
          op: "stroke",
          path: "M0 0 L9 9",
          color: "#000000",
          width: 1,
          dash: [],
          cap: "butt",
          join: "miter",
        },
        { op: "popClip" },
        { op: "endGroup" },
      ]),
    );
    expect(diagram.ops.map((op) => op.kind)).toEqual(["fill", "pushClip", "stroke", "popClip"]);
  });

  it("D-05: places glyph outlines from the em table at the positions Rust chose", async () => {
    const { diagram, backend } = await prepared(
      list(
        [
          {
            op: "glyphs",
            x: 10,
            y: 20,
            size: 12,
            color: "#000000",
            text: "AA",
            glyphs: [
              { glyph: 0, x: 0, y: 0 },
              { glyph: 0, x: 7, y: -0.5 },
            ],
          },
        ],
        ["M0 -700 L500 0 Z"],
      ),
    );
    const op = diagram.ops[0];
    expect(op?.kind).toBe("glyphs");
    expect(op && "path" in op ? op.path : undefined).toEqual({
      parts: [
        { path: { data: "M0 -700 L500 0 Z" }, scale: 0.012, x: 10, y: 20 },
        { path: { data: "M0 -700 L500 0 Z" }, scale: 0.012, x: 17, y: 19.5 },
      ],
    });
    // The repeated glyph was parsed once.
    expect(backend.parsed).toEqual(["M0 -700 L500 0 Z"]);
  });

  it("rejects a display list format it does not know, saying what to do", async () => {
    const backend = fakeBackend();
    const future = { ...list([]), version: SUPPORTED_VERSION + 1 };
    await expect(
      prepareDiagram(future, backend, new GlyphCache(backend), loadImage),
    ).rejects.toThrow(UnsupportedDisplayList);
    await expect(
      prepareDiagram(future, backend, new GlyphCache(backend), loadImage),
    ).rejects.toThrow(/Update the application/);
  });

  it("rejects a glyph run that refers to a missing outline", async () => {
    const backend = fakeBackend();
    const broken = list([
      {
        op: "glyphs",
        x: 0,
        y: 0,
        size: 12,
        color: "#000000",
        text: "A",
        glyphs: [{ glyph: 3, x: 0, y: 0 }],
      },
    ]);
    await expect(
      prepareDiagram(broken, backend, new GlyphCache(backend), loadImage),
    ).rejects.toThrow(UnsupportedDisplayList);
  });

  it("decodes images before painting", async () => {
    const { diagram } = await prepared(
      list([{ op: "image", x: 1, y: 2, width: 3, height: 4, src: "data:image/png;base64,AA" }]),
    );
    expect(diagram.ops[0]).toEqual({
      kind: "image",
      image: { src: "data:image/png;base64,AA" },
      x: 1,
      y: 2,
      width: 3,
      height: 4,
      bounds: { x0: 1, y0: 2, x1: 4, y1: 6 },
    });
  });

  it("gives every drawing operation conservative bounds", async () => {
    const { diagram } = await prepared(
      list(
        [
          {
            op: "fill",
            path: "M10 20 L30 20 L30 40 Z",
            paint: { kind: "solid", color: "#000000" },
          },
          {
            op: "stroke",
            path: "M0 0 C5 -5 10 5 15 0",
            color: "#000000",
            width: 2,
            dash: [],
            cap: "butt",
            join: "miter",
          },
          {
            op: "glyphs",
            x: 100,
            y: 50,
            size: 10,
            color: "#000000",
            text: "AA",
            glyphs: [
              { glyph: 0, x: 0, y: 0 },
              { glyph: 0, x: 6, y: 0 },
            ],
          },
        ],
        ["M0 -700 L500 0 Z"],
      ),
    );
    expect(diagram.ops.map((op) => ("bounds" in op ? op.bounds : null))).toEqual([
      { x0: 10, y0: 20, x1: 30, y1: 40 },
      // Control points count, and the stroke grows by its miter reach.
      { x0: -4, y0: -9, x1: 19, y1: 9 },
      { x0: 100, y0: 43, x1: 111, y1: 50 },
    ]);
    expect(pathBounds("Z")).toBeNull();
    expect(pathBounds("M-1.5 2e1 L.5 -3")).toEqual({ x0: -1.5, y0: -3, x1: 0.5, y1: 20 });
  });
});

describe("GlyphCache", () => {
  it("parses each outline once and drops the least recently used beyond capacity", () => {
    const backend = fakeBackend();
    const cache = new GlyphCache(backend, 2);
    cache.get("a");
    cache.get("b");
    cache.get("a");
    cache.get("c");
    expect(cache.size).toBe(2);
    cache.get("a");
    expect(backend.parsed).toEqual(["a", "b", "c"]);
    cache.get("b");
    expect(backend.parsed).toEqual(["a", "b", "c", "b"]);
  });
});

describe("paintDiagram", () => {
  it("covers the whole canvas with the paper colour before drawing", async () => {
    const { diagram } = await prepared(list([]));
    const { ctx, calls } = recordingContext(640, 480);
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    expect(calls.slice(0, 4)).toEqual([
      "save()",
      "setTransform(1,0,0,1,0,0)",
      'fillStyle="#FFFBF0"',
      "fillRect(0,0,640,480)",
    ]);
    expect(calls.at(-1)).toBe("restore()");
  });

  it("FR-VIS-046: applies zoom and pan as one transform for all primitives", async () => {
    const { diagram } = await prepared(list([]));
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 2.5, x: -40, y: 12 });
    expect(calls).toContain("setTransform(2.5,0,0,2.5,-40,12)");
    expect(calls).toContain(`miterLimit=${MITER_LIMIT}`);
  });

  it("strokes with the dash, cap, join and width of the display list", async () => {
    const { diagram } = await prepared(
      list([
        {
          op: "stroke",
          path: "M0 0 L9 9",
          color: "#80808080",
          width: 2,
          dash: [4, 2],
          cap: "round",
          join: "bevel",
        },
      ]),
    );
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    const from = calls.indexOf('strokeStyle="#80808080"');
    expect(calls.slice(from, from + 6)).toEqual([
      'strokeStyle="#80808080"',
      "lineWidth=2",
      'lineCap="round"',
      'lineJoin="bevel"',
      "setLineDash([4,2])",
      'stroke({"data":"M0 0 L9 9"})',
    ]);
  });

  it("fills linear gradients with their axis and stops", async () => {
    const { diagram } = await prepared(
      list([
        {
          op: "fill",
          path: "M0 0 L1 0 L1 1 Z",
          paint: {
            kind: "linearGradient",
            x0: 0,
            y0: 0,
            x1: 0,
            y1: 40,
            stops: [
              { offset: 0, color: "#FFFFFF" },
              { offset: 1, color: "#000000" },
            ],
          },
        },
      ]),
    );
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    expect(calls).toContain("createLinearGradient(0,0,0,40)");
    expect(calls).toContain('addColorStop(0,"#FFFFFF")');
    expect(calls).toContain('addColorStop(1,"#000000")');
    expect(calls).toContain('fill({"data":"M0 0 L1 0 L1 1 Z"},"nonzero")');
  });

  it("nests clips with save and restore and closes clips left open", async () => {
    const { diagram } = await prepared(
      list([
        { op: "pushClip", path: "M0 0 L5 0 L5 5 Z" },
        { op: "pushClip", path: "M1 1 L4 1 L4 4 Z" },
        { op: "popClip" },
      ]),
    );
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    const relevant = calls.filter((c) => /^(save|restore|clip)/.test(c));
    expect(relevant).toEqual([
      "save()",
      "save()",
      'clip({"data":"M0 0 L5 0 L5 5 Z"},"nonzero")',
      "save()",
      'clip({"data":"M1 1 L4 1 L4 4 Z"},"nonzero")',
      "restore()",
      "restore()",
      "restore()",
    ]);
  });

  it("skips primitives outside the visible area and keeps clips balanced", async () => {
    const { diagram } = await prepared(
      list([
        { op: "pushClip", path: "M0 0 L500 0 L500 500 Z" },
        { op: "fill", path: "M0 0 L10 0 L10 10 Z", paint: { kind: "solid", color: "#111111" } },
        {
          op: "fill",
          path: "M300 300 L310 300 L310 310 Z",
          paint: { kind: "solid", color: "#222222" },
        },
        { op: "popClip" },
      ]),
    );
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 }, { x0: 0, y0: 0, x1: 100, y1: 100 });
    expect(calls).toContain('fillStyle="#111111"');
    expect(calls).not.toContain('fillStyle="#222222"');
    expect(calls.filter((c) => c === "save()")).toHaveLength(2);
    expect(calls.filter((c) => c === "restore()")).toHaveLength(2);
  });

  it("ignores a pop without a matching push", async () => {
    const { diagram } = await prepared(list([{ op: "popClip" }]));
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    expect(calls.filter((c) => c === "restore()")).toHaveLength(1);
  });

  it("NFR-042: never measures or lays out text in the web view", async () => {
    const { diagram } = await prepared(
      list(
        [
          {
            op: "glyphs",
            x: 0,
            y: 10,
            size: 12,
            color: "#000000",
            text: "Order",
            glyphs: [{ glyph: 0, x: 0, y: 0 }],
          },
        ],
        ["M0 0 L1 0 Z"],
      ),
    );
    const { ctx, calls } = recordingContext();
    paintDiagram(ctx, diagram, { scale: 1, x: 0, y: 0 });
    expect(calls.some((c) => /^(fillText|strokeText|measureText|font=)/.test(c))).toBe(false);
    expect(calls).toContain('fillStyle="#000000"');
  });
});

describe("display list patches", () => {
  const fill = (path: string) =>
    ({ op: "fill", path, paint: { kind: "solid", color: "#000000" } }) as const;
  const group = (id: string, path: string): DisplayList["items"] => [
    { op: "beginGroup", id },
    fill(path),
    { op: "endGroup" },
  ];

  it("keeps the prepared operations of unchanged groups and prepares the rest", async () => {
    const backend = fakeBackend();
    const glyphs = new GlyphCache(backend);
    const before = await prepareDiagram(
      list([fill("M0 0L1 1"), ...group("a", "M1 1L2 2"), ...group("b", "M3 3L4 4")]),
      backend,
      glyphs,
      loadImage,
    );
    expect(before.segments.map((s) => s.key)).toEqual(["", "a#1", "b#1"]);
    expect(before.groups.get("b")).toEqual({ start: 2, end: 3 });
    backend.parsed.length = 0;
    const after = await applyPatch(
      before,
      list([]),
      {
        base: 1,
        segments: [
          { kind: "kept", key: "" },
          { kind: "drawn", key: "b#1", items: group("b", "M5 5L6 6") },
          { kind: "kept", key: "a#1" },
        ],
      },
      backend,
      glyphs,
      loadImage,
    );
    expect(backend.parsed).toEqual(["M5 5L6 6"]);
    expect(after.ops[0]).toBe(before.ops[0]);
    expect(after.ops[2]).toBe(before.ops[1]);
    expect(after.groups.get("b")).toEqual({ start: 1, end: 2 });
    expect(after.groups.get("a")).toEqual({ start: 2, end: 3 });
  });

  it("refuses a patch that keeps a segment the canvas does not have", async () => {
    const backend = fakeBackend();
    const before = await prepareDiagram(
      list(group("a", "M0 0")),
      backend,
      new GlyphCache(backend),
      loadImage,
    );
    await expect(
      applyPatch(
        before,
        list([]),
        { base: 1, segments: [{ kind: "kept", key: "z#1" }] },
        backend,
        new GlyphCache(backend),
        loadImage,
      ),
    ).rejects.toBeInstanceOf(UnsupportedDisplayList);
  });
});

describe("thin lines when zoomed out (FR-VIS-046)", () => {
  it("keeps 1 pixel lines 1 pixel wide on screen below 100 percent", async () => {
    const { diagram } = await prepared(
      list([
        {
          op: "stroke",
          path: "M0 0L10 0",
          color: "#000000",
          width: 1,
          dash: [],
          cap: "butt",
          join: "miter",
        },
        {
          op: "stroke",
          path: "M0 5L10 5",
          color: "#000000",
          width: 3,
          dash: [],
          cap: "butt",
          join: "miter",
        },
      ]),
    );
    const at = (zoom: number) => {
      const { ctx, calls } = recordingContext();
      paintDiagram(ctx, diagram, { scale: zoom, x: 0, y: 0, zoom });
      return calls.filter((c) => c.startsWith("lineWidth="));
    };
    expect(at(0.5)).toEqual(["lineWidth=2", "lineWidth=3"]);
    expect(at(1)).toEqual(["lineWidth=1", "lineWidth=3"]);
    expect(at(2)).toEqual(["lineWidth=1", "lineWidth=3"]);
  });
});
