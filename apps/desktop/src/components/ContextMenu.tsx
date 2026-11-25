// A context menu at the pointer (FR-UI-1386, FR-DGM-500, section UI.54):
// items with shortcuts, disabled items that say why, one level of submenus,
// operable with the arrow keys, Enter and Escape.

import { type KeyboardEvent, useEffect, useLayoutEffect, useRef, useState } from "react";
import { CheckIcon } from "./icons";
import { Keys } from "./Keys";

/** One entry of a context menu. */
export type MenuEntry =
  | {
      kind: "item";
      label: string;
      /** Key chords shown beside the label. */
      keys?: string[][] | undefined;
      /** `true`, or why the item cannot run. */
      enabled?: true | string;
      checked?: boolean;
      run: () => void;
    }
  | { kind: "submenu"; label: string; entries: MenuEntry[] }
  | { kind: "divider" };

interface Props {
  /** Pointer position in the window, CSS pixels. */
  x: number;
  y: number;
  entries: MenuEntry[];
  label: string;
  onClose: () => void;
}

function items(root: HTMLElement | null): HTMLElement[] {
  return root === null
    ? []
    : [...root.querySelectorAll<HTMLElement>(":scope > .menu__entry > [role^='menuitem']")];
}

function MenuList({
  entries,
  label,
  onDone,
  onLeave,
}: {
  entries: MenuEntry[];
  label: string;
  onDone: () => void;
  /** Left arrow in a submenu returns to its parent. */
  onLeave?: () => void;
}) {
  const list = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState<number | null>(null);
  useEffect(() => {
    items(list.current)[0]?.focus();
  }, []);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onDone();
      return;
    }
    const all = items(list.current);
    const at = all.indexOf(document.activeElement as HTMLElement);
    if (at < 0) {
      return;
    }
    const move = (to: number) => {
      event.preventDefault();
      event.stopPropagation();
      all[(to + all.length) % all.length]?.focus();
    };
    switch (event.key) {
      case "ArrowDown":
        move(at + 1);
        break;
      case "ArrowUp":
        move(at - 1);
        break;
      case "Home":
        move(0);
        break;
      case "End":
        move(all.length - 1);
        break;
      case "ArrowLeft":
        if (onLeave !== undefined) {
          event.preventDefault();
          event.stopPropagation();
          onLeave();
        }
        break;
      default:
        break;
    }
  };

  let index = -1;
  return (
    <div
      ref={list}
      className="menu context-menu__list"
      role="menu"
      aria-label={label}
      onKeyDown={onKeyDown}
      onContextMenu={(event) => event.preventDefault()}
    >
      {entries.map((entry, position) => {
        if (entry.kind === "divider") {
          // biome-ignore lint/suspicious/noArrayIndexKey: dividers have no identity of their own.
          return <hr key={`divider-${position}`} className="menu__divider" />;
        }
        index += 1;
        const mine = index;
        if (entry.kind === "submenu") {
          const expanded = open === mine;
          return (
            <div key={entry.label} className="menu__entry context-menu__parent">
              <button
                type="button"
                role="menuitem"
                className="menu__item"
                aria-haspopup="menu"
                aria-expanded={expanded}
                onPointerEnter={() => setOpen(mine)}
                onClick={() => setOpen(mine)}
                onKeyDown={(event) => {
                  if (event.key === "ArrowRight" || event.key === "Enter" || event.key === " ") {
                    event.preventDefault();
                    event.stopPropagation();
                    setOpen(mine);
                  }
                }}
              >
                <span className="menu__check" />
                <span className="menu__title">{entry.label}</span>
                <svg
                  className="context-menu__arrow"
                  viewBox="0 0 10 10"
                  width="10"
                  height="10"
                  aria-hidden="true"
                >
                  <path
                    d="M3.5 2L6.5 5L3.5 8"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.3"
                  />
                </svg>
              </button>
              {expanded ? (
                <div className="context-menu__sub">
                  <MenuList
                    entries={entry.entries}
                    label={entry.label}
                    onDone={onDone}
                    onLeave={() => {
                      setOpen(null);
                      items(list.current)[mine]?.focus();
                    }}
                  />
                </div>
              ) : null}
            </div>
          );
        }
        const enabled = entry.enabled ?? true;
        return (
          <div key={entry.label} className="menu__entry">
            <button
              type="button"
              {...(entry.checked === undefined
                ? { role: "menuitem" }
                : { role: "menuitemcheckbox", "aria-checked": entry.checked })}
              aria-disabled={enabled !== true}
              className="menu__item"
              title={enabled === true ? undefined : enabled}
              onPointerEnter={() => setOpen(null)}
              onClick={() => {
                if (enabled === true) {
                  onDone();
                  entry.run();
                }
              }}
            >
              <span className="menu__check">{entry.checked ? <CheckIcon /> : null}</span>
              <span className="menu__title">{entry.label}</span>
              {entry.keys && entry.keys.length > 0 ? <Keys chords={entry.keys[0] ?? []} /> : null}
            </button>
          </div>
        );
      })}
    </div>
  );
}

export function ContextMenu({ x, y, entries, label, onClose }: Props) {
  const root = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState({ left: x, top: y });

  // Keep the menu inside the window.
  useLayoutEffect(() => {
    const box = root.current?.firstElementChild?.getBoundingClientRect();
    if (box === undefined) {
      return;
    }
    setPosition({
      left: Math.max(4, Math.min(x, window.innerWidth - box.width - 4)),
      top: Math.max(4, Math.min(y, window.innerHeight - box.height - 4)),
    });
  }, [x, y]);

  useEffect(() => {
    const origin = document.activeElement;
    const close = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) {
        onClose();
      }
    };
    const blur = () => onClose();
    document.addEventListener("pointerdown", close, { capture: true });
    window.addEventListener("blur", blur);
    return () => {
      document.removeEventListener("pointerdown", close, { capture: true });
      window.removeEventListener("blur", blur);
      if (origin instanceof HTMLElement && origin.isConnected) {
        origin.focus();
      }
    };
  }, [onClose]);

  return (
    <div ref={root} className="context-menu" style={{ left: position.left, top: position.top }}>
      <MenuList entries={entries} label={label} onDone={onClose} />
    </div>
  );
}
