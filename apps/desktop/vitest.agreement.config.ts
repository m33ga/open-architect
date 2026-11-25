// Vitest configuration of the canvas agreement test (D-05). Runs the test in
// a real Chromium engine through Playwright. `cargo xtask agreement` writes
// the fixtures and sets OA_AGREEMENT_DIR; OA_AGREEMENT_CHANNEL picks the
// installed browser: Microsoft Edge on Windows, whose engine is the engine of
// the Windows web view, and Google Chrome elsewhere (`chromium` uses a
// browser downloaded with `npx playwright install chromium`).

import { env, platform } from "node:process";
import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

const dir = env["OA_AGREEMENT_DIR"];
if (dir === undefined || dir === "") {
  throw new Error(
    "OA_AGREEMENT_DIR is not set; run the agreement test with `cargo xtask agreement`.",
  );
}
const agreementDir = dir.replaceAll("\\", "/");
const channel = env["OA_AGREEMENT_CHANNEL"] ?? (platform === "win32" ? "msedge" : "chrome");

export default defineConfig({
  server: {
    fs: { allow: [".", agreementDir] },
  },
  test: {
    include: ["src/canvas/agreement.browser.ts"],
    provide: { agreementDir },
    attachmentsDir: `${agreementDir}/attachments`,
    browser: {
      enabled: true,
      headless: true,
      provider: playwright({
        launchOptions: channel === "chromium" ? {} : { channel },
      }),
      instances: [{ browser: "chromium", viewport: { width: 800, height: 600 } }],
    },
  },
});
