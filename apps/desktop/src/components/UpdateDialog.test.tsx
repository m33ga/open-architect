import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { checkForUpdate, installUpdate, onUpdateProgress } from "../bridge";
import { AboutDialog } from "./AboutDialog";
import { progressText, UpdateDialog } from "./UpdateDialog";

vi.mock("../bridge", () => ({
  checkForUpdate: vi.fn(),
  installUpdate: vi.fn(),
  onUpdateProgress: vi.fn(),
  errorMessage: (error: unknown) => String(error),
  getAppInfo: vi.fn(() => Promise.resolve({ name: "Open Architect", version: "1.2.3" })),
  getLicenceTexts: vi.fn(() =>
    Promise.resolve({ licence: "Apache License", thirdParty: "react 19 (MIT)" }),
  ),
}));

const check = vi.mocked(checkForUpdate);
const install = vi.mocked(installUpdate);
const progress = vi.mocked(onUpdateProgress);

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("Check for Updates (NFR-125)", () => {
  it("says when the running version is the newest", async () => {
    check.mockResolvedValue({ state: "upToDate", current: "1.2.3" });
    render(<UpdateDialog onClose={vi.fn()} />);
    expect(screen.getByText("Looking for a new version...")).toBeTruthy();
    expect(await screen.findByText("Open Architect 1.2.3 is the newest version.")).toBeTruthy();
  });

  it("explains a build that cannot update itself", async () => {
    check.mockResolvedValue({ state: "unavailable", reason: "No update key." });
    render(<UpdateDialog onClose={vi.fn()} />);
    expect(await screen.findByText("No update key.")).toBeTruthy();
    expect(screen.queryByText("Install and Restart")).toBeNull();
  });

  it("shows a failed check as an error", async () => {
    check.mockRejectedValue("offline");
    render(<UpdateDialog onClose={vi.fn()} />);
    expect((await screen.findByRole("alert")).textContent).toBe("offline");
  });

  it("shows a found version with its notes and installs it on request", async () => {
    progress.mockResolvedValue(() => undefined);
    install.mockReturnValue(new Promise(() => {}));
    const onClose = vi.fn();
    render(
      <UpdateDialog
        found={{
          state: "available",
          current: "1.2.3",
          version: "1.3.0",
          notes: "### Features\n- Faster",
          date: null,
        }}
        onClose={onClose}
      />,
    );
    expect(check).not.toHaveBeenCalled();
    expect(screen.getByLabelText("Release notes").textContent).toContain("Faster");
    fireEvent.click(screen.getByText("Install and Restart"));
    expect(install).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("status").textContent).toContain("Installing Open Architect 1.3.0");
    // The dialog cannot be closed while the update installs.
    expect((screen.getByText("Close") as HTMLButtonElement).disabled).toBe(true);
  });

  it("reports download progress", () => {
    expect(progressText(null)).toBe("Starting the download...");
    expect(progressText({ downloaded: 1_048_576, total: 4_194_304 })).toBe(
      "Downloaded 1.0 of 4.0 MB",
    );
    expect(progressText({ downloaded: 524_288, total: null })).toBe("Downloaded 0.5 MB");
  });
});

describe("About Open Architect", () => {
  it("shows the version and the installed licence texts", async () => {
    render(<AboutDialog onClose={vi.fn()} />);
    expect(await screen.findByText(/Version 1\.2\.3\./)).toBeTruthy();
    fireEvent.click(screen.getByText("Third Party Notices"));
    expect(await screen.findByText("react 19 (MIT)")).toBeTruthy();
    fireEvent.click(screen.getByText("Licence"));
    expect(screen.getByText("Apache License")).toBeTruthy();
  });
});
