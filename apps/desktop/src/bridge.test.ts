import { invoke } from "@tauri-apps/api/core";
import { describe, expect, it, vi } from "vitest";
import { getAppInfo } from "./bridge";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("getAppInfo", () => {
  it("invokes the app_info command", async () => {
    vi.mocked(invoke).mockResolvedValue({ name: "Open Architect", version: "0.1.0" });

    await expect(getAppInfo()).resolves.toEqual({ name: "Open Architect", version: "0.1.0" });
    expect(invoke).toHaveBeenCalledWith("app_info");
  });
});
