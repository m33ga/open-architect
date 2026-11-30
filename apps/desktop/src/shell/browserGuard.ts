// Keeps the web view's own browser behaviour out of the application: the
// print dialog (Ctrl+P), reload (F5, Ctrl+R), the find bar (Ctrl+F, F3),
// developer tools (F12, Ctrl+Shift+I), caret browsing (F7), page zoom
// (Ctrl+wheel, Ctrl+plus and minus, pinch), the page's context menu and
// text selection of the shell chrome. A desktop application has none of
// these; a key the application binds still reaches its own handler, which
// runs first and marks the event handled.

/** Keys the web view acts on by itself, as `Ctrl+Shift+Alt+Key` chords. */
const BROWSER_KEYS = new Set([
  "F3",
  "F5",
  "F7",
  "F12",
  "Ctrl+F5",
  "Shift+F5",
  "Ctrl+P",
  "Ctrl+Shift+P",
  "Ctrl+R",
  "Ctrl+Shift+R",
  "Ctrl+F",
  "Ctrl+G",
  "Ctrl+Shift+G",
  "Ctrl+H",
  "Ctrl+J",
  "Ctrl+U",
  "Ctrl+S",
  "Ctrl+Shift+I",
  "Ctrl+Shift+J",
  "Ctrl+Shift+C",
  "Ctrl+Shift+Delete",
  "Ctrl+=",
  "Ctrl++",
  "Ctrl+-",
  "Ctrl+0",
  "Alt+ArrowLeft",
  "Alt+ArrowRight",
  "BrowserBack",
  "BrowserForward",
  "BrowserRefresh",
]);

/** The chord of a key event in the form of `BROWSER_KEYS`. */
export function browserChord(event: {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}): string {
  const key = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [
    event.ctrlKey || event.metaKey ? "Ctrl" : "",
    event.shiftKey ? "Shift" : "",
    event.altKey ? "Alt" : "",
    key,
  ]
    .filter((part) => part !== "")
    .join("+");
}

/** Whether the web view would act on this key by itself. */
export function isBrowserKey(event: Parameters<typeof browserChord>[0]): boolean {
  return BROWSER_KEYS.has(browserChord(event));
}

/** Whether an element takes typed text (its own context menu and selection stay). */
function editable(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable ||
      target instanceof HTMLTextAreaElement ||
      (target instanceof HTMLInputElement &&
        !["button", "checkbox", "radio", "range", "submit", "color"].includes(target.type)))
  );
}

/**
 * Installs the guard on a window. Listeners run in the bubbling phase on
 * the window, after the application's own handlers, and only cancel the
 * browser's default action. Returns a function that removes them.
 */
export function guardBrowser(target: Window): () => void {
  const onKeyDown = (event: KeyboardEvent) => {
    if (isBrowserKey(event)) {
      event.preventDefault();
    }
  };
  const onContextMenu = (event: MouseEvent) => {
    if (!editable(event.target)) {
      event.preventDefault();
    }
  };
  // Ctrl+wheel and pinch (a wheel event with ctrlKey) zoom the page.
  const onWheel = (event: WheelEvent) => {
    if (event.ctrlKey) {
      event.preventDefault();
    }
  };
  target.addEventListener("keydown", onKeyDown);
  target.addEventListener("contextmenu", onContextMenu);
  target.addEventListener("wheel", onWheel, { passive: false });
  return () => {
    target.removeEventListener("keydown", onKeyDown);
    target.removeEventListener("contextmenu", onContextMenu);
    target.removeEventListener("wheel", onWheel);
  };
}
