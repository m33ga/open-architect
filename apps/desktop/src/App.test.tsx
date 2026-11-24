import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

vi.mock("./bridge", () => ({
  getAppInfo: vi.fn().mockResolvedValue({ name: "Open Architect", version: "0.1.0" }),
}));

afterEach(() => {
  cleanup();
});

describe("App", () => {
  it("renders every region of the shell", async () => {
    render(<App />);

    expect(screen.getByRole("navigation", { name: "Views" })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Model browser" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Welcome to Open Architect" })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Properties" })).toBeTruthy();
    expect(await screen.findByText("Open Architect 0.1.0")).toBeTruthy();
  });

  it("switches the side panel from the activity bar", async () => {
    render(<App />);

    fireEvent.click(screen.getByRole("button", { name: "Toolbox" }));

    expect(screen.getByRole("button", { name: "Toolbox" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("complementary", { name: "Toolbox" })).toBeTruthy();
    expect(await screen.findByText("Open Architect 0.1.0")).toBeTruthy();
  });
});
