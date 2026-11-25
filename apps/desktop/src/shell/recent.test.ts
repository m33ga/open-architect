import { describe, expect, it } from "vitest";
import { fileName, folderOf, parseRecent, RECENT_LIMIT, recentReducer } from "./recent";

const opened = (path: string, at: string) =>
  ({ type: "opened", path, name: fileName(path), at }) as const;

describe("recent projects", () => {
  it("FR-UI-011: keeps the 10 most recently opened projects, newest first", () => {
    let list = recentReducer([], opened("C:/a.qea", "2026-01-01T00:00:00Z"));
    list = recentReducer(list, opened("C:/b.qea", "2026-01-02T00:00:00Z"));
    list = recentReducer(list, opened("c:/A.qea", "2026-01-03T00:00:00Z"));
    expect(list.map((p) => p.path)).toEqual(["c:/A.qea", "C:/b.qea"]);
    for (let i = 0; i < 15; i += 1) {
      list = recentReducer(
        list,
        opened(`C:/m${i}.qea`, `2026-02-${String(i + 1).padStart(2, "0")}T00:00:00Z`),
      );
    }
    expect(list).toHaveLength(RECENT_LIMIT);
    expect(list[0]?.path).toBe("C:/m14.qea");
  });

  it("FR-UI-012: pinned projects stay at the top and are never dropped", () => {
    let list = recentReducer([], opened("C:/keep.qea", "2025-01-01T00:00:00Z"));
    list = recentReducer(list, { type: "pin", path: "C:/keep.qea", pinned: true });
    for (let i = 0; i < 12; i += 1) {
      list = recentReducer(
        list,
        opened(`C:/m${i}.qea`, `2026-03-${String(i + 1).padStart(2, "0")}T00:00:00Z`),
      );
    }
    expect(list[0]).toMatchObject({ path: "C:/keep.qea", pinned: true });
    expect(list).toHaveLength(RECENT_LIMIT + 1);
    list = recentReducer(list, { type: "remove", path: "C:/keep.qea" });
    expect(list.some((p) => p.path === "C:/keep.qea")).toBe(false);
  });

  it("repairs persisted lists", () => {
    expect(parseRecent("nope")).toBeNull();
    expect(
      parseRecent([
        { path: "C:/x.qea", name: "x", opened: "2026-01-01" },
        { path: "C:/X.qea", name: "dup", opened: "2026-01-02" },
        { path: 3 },
      ]),
    ).toEqual([{ path: "C:/x.qea", name: "x", opened: "2026-01-01", pinned: false }]);
    expect(folderOf("D:/models/shop.qea")).toBe("D:/models");
  });
});
