import { describe, expect, it } from "vitest";
import type { TreeItem } from "../bindings/project";
import {
  dropDestination,
  dropPlace,
  flatten,
  keyTarget,
  levelsShowing,
  ROOT,
  range,
  typeAhead,
} from "./tree";

const item = (guid: string, kind: string, childCount = 0, name = guid): TreeItem => ({
  kind,
  guid,
  name,
  typeName: kind === "package" ? "Package" : "Class",
  stereotype: "",
  scope: "",
  childCount,
});

const model = new Map<string, TreeItem[]>([
  [ROOT, [item("m", "package", 2, "Model")]],
  ["m", [item("p", "package", 2, "Shop"), item("q", "package", 0, "Other")]],
  ["p", [item("d", "diagram", 0, "Orders"), item("a", "element", 1, "Account")]],
  ["a", [item("x", "attribute", 0, "id")]],
]);

describe("browser tree", () => {
  it("FR-UI-1377: shows expanded levels only, in Browser order", () => {
    expect(flatten(model, new Set()).map((r) => r.item.guid)).toEqual(["m"]);
    const rows = flatten(model, new Set(["m", "p"]));
    expect(rows.map((r) => [r.item.guid, r.depth])).toEqual([
      ["m", 0],
      ["p", 1],
      ["d", 2],
      ["a", 2],
      ["q", 1],
    ]);
    // An expanded node whose children are not loaded yet shows as loading.
    const loading = flatten(new Map([[ROOT, [item("z", "package", 3)]]]), new Set(["z"]));
    expect(loading[0]).toMatchObject({ expanded: true, loading: true });
  });

  it("FR-UI-1382: a filter keeps the ancestors of matches visible", () => {
    const rows = flatten(model, new Set(), new Set(["m", "p", "a", "x"]));
    expect(rows.map((r) => r.item.guid)).toEqual(["m", "p", "a", "x"]);
    expect(rows.every((r, i) => i === rows.length - 1 || r.expanded)).toBe(true);
  });

  it("FR-UI-1379: arrow keys move, Left goes to the parent, Right to the first child", () => {
    const rows = flatten(model, new Set(["m", "p"]));
    expect(keyTarget(rows, 0, "ArrowDown", 10)).toBe(1);
    expect(keyTarget(rows, 0, "ArrowUp", 10)).toBe(0);
    expect(keyTarget(rows, 3, "ArrowLeft", 10)).toBe(1);
    expect(keyTarget(rows, 1, "ArrowLeft", 10)).toBeNull();
    expect(keyTarget(rows, 1, "ArrowRight", 10)).toBe(2);
    expect(keyTarget(rows, 3, "ArrowRight", 10)).toBeNull();
    expect(keyTarget(rows, 0, "End", 10)).toBe(4);
    expect(typeAhead(rows, 0, "ac")).toBe(3);
    expect(typeAhead(rows, 3, "s")).toBe(1);
    expect(range(rows, "a", "p")).toEqual(["p", "d", "a"]);
  });

  it("FR-UI-1387: drops move into containers or between siblings", () => {
    const rows = flatten(model, new Set(["m", "p"]));
    const shop = rows[1];
    const other = rows[4];
    const account = rows[3];
    if (shop === undefined || other === undefined || account === undefined) {
      throw new Error("fixture");
    }
    expect(dropPlace(shop.item, 0.5)).toBe("into");
    expect(dropPlace(shop.item, 0.1)).toBe("before");
    expect(dropPlace(rows[2]?.item ?? shop.item, 0.6)).toBe("after");
    // A package dropped before another reorders the packages.
    expect(dropDestination(rows, other.item, shop, "before", ["m"])).toEqual({
      parent: "m",
      position: 0,
    });
    // Into a package: no position.
    expect(dropDestination(rows, account.item, other, "into", ["m"])).toEqual({
      parent: "q",
      position: null,
    });
    // Never into itself or a descendant.
    expect(dropDestination(rows, shop.item, account, "into", ["m", "p"])).toBeNull();
    expect(dropDestination(rows, shop.item, shop, "into", ["m"])).toBeNull();
  });
});

describe("levelsShowing", () => {
  it("reads only the levels a change touches", () => {
    // A new attribute of Account: Account's level, and Shop's for the count.
    expect(levelsShowing(model, [{ item: "y", parent: "a" }]).sort()).toEqual(["a", "p"]);
    // Account moved to Other, which is not loaded: Shop, which listed it,
    // and Model, which lists Other.
    expect(levelsShowing(model, [{ item: "a", parent: "q" }]).sort()).toEqual(["m", "p"]);
    // A renamed root.
    expect(levelsShowing(model, [{ item: "m", parent: ROOT }])).toEqual([ROOT]);
  });
});
