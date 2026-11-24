import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { getAppInfo } from "../bridge";
import { StatusBar } from "./StatusBar";

vi.mock("../bridge", () => ({ getAppInfo: vi.fn() }));

const mockedGetAppInfo = vi.mocked(getAppInfo);

afterEach(() => {
  cleanup();
});

describe("StatusBar", () => {
  it("shows the name and version reported by the Rust side", async () => {
    mockedGetAppInfo.mockResolvedValue({ name: "Open Architect", version: "1.2.3" });

    render(<StatusBar />);

    expect(await screen.findByText("Open Architect 1.2.3")).toBeTruthy();
    expect(screen.getByText("Ready")).toBeTruthy();
    expect(mockedGetAppInfo).toHaveBeenCalledTimes(1);
  });

  it("shows a loading label until the bridge answers", () => {
    mockedGetAppInfo.mockReturnValue(new Promise(() => {}));

    render(<StatusBar />);

    expect(screen.getByTestId("app-version").textContent).toBe("Loading version");
  });

  it("reports when the version cannot be read", async () => {
    mockedGetAppInfo.mockRejectedValue(new Error("no bridge"));

    render(<StatusBar />);

    expect(await screen.findByText("Version unavailable")).toBeTruthy();
  });
});
