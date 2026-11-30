import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { guardBrowser } from "./shell/browserGuard";
import { effectiveTheme, loadPreferences } from "./shell/preferences";
import { browserStore } from "./shell/storage";
import "./styles.css";
import "./editing.css";

const container = document.getElementById("root");
if (container === null) {
  throw new Error("The #root element is missing from index.html");
}

// Apply the theme before the first paint, so the window never flashes the
// other theme.
const systemDark = window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false;
document.documentElement.dataset["theme"] = effectiveTheme(
  loadPreferences(browserStore()).theme,
  systemDark,
);

// The web view's own print, reload, find, zoom and context menu stay out
// of the application. Development builds keep them for debugging.
if (import.meta.env.PROD) {
  guardBrowser(window);
}

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
