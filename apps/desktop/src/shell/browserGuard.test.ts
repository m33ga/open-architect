import { describe, expect, it } from "vitest";
import { browserChord, guardBrowser, isBrowserKey } from "./browserGuard";

const key = (
  k: string,
  mods: Partial<Record<"ctrlKey" | "shiftKey" | "altKey" | "metaKey", boolean>> = {},
) => ({
  key: k,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

describe("browser guard", () => {
  it("names chords like the key map", () => {
    expect(browserChord(key("p", { ctrlKey: true }))).toBe("Ctrl+P");
    expect(browserChord(key("I", { ctrlKey: true, shiftKey: true }))).toBe("Ctrl+Shift+I");
    expect(browserChord(key("F5"))).toBe("F5");
  });

  it("knows the keys the web view acts on by itself", () => {
    for (const k of [
      key("p", { ctrlKey: true }),
      key("F5"),
      key("r", { ctrlKey: true }),
      key("f", { ctrlKey: true }),
      key("F12"),
      key("ArrowLeft", { altKey: true }),
    ]) {
      expect(isBrowserKey(k)).toBe(true);
    }
    for (const k of [
      key("z", { ctrlKey: true }),
      key("c", { ctrlKey: true }),
      key("Delete"),
      key("a"),
    ]) {
      expect(isBrowserKey(k)).toBe(false);
    }
  });

  it("cancels the browser's default action, not the application's handlers", () => {
    const remove = guardBrowser(window);
    try {
      let heard = false;
      const listener = () => {
        heard = true;
      };
      window.addEventListener("keydown", listener);
      const print = new KeyboardEvent("keydown", { key: "p", ctrlKey: true, cancelable: true });
      window.dispatchEvent(print);
      window.removeEventListener("keydown", listener);
      expect(heard).toBe(true);
      expect(print.defaultPrevented).toBe(true);
      const undo = new KeyboardEvent("keydown", { key: "z", ctrlKey: true, cancelable: true });
      window.dispatchEvent(undo);
      expect(undo.defaultPrevented).toBe(false);
      const menu = new MouseEvent("contextmenu", { cancelable: true, bubbles: true });
      document.body.dispatchEvent(menu);
      expect(menu.defaultPrevented).toBe(true);
      const field = document.createElement("input");
      document.body.append(field);
      const own = new MouseEvent("contextmenu", { cancelable: true, bubbles: true });
      field.dispatchEvent(own);
      expect(own.defaultPrevented).toBe(false);
      field.remove();
    } finally {
      remove();
    }
  });
});
