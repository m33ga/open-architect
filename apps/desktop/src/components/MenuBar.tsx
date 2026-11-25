// The menu bar (FR-UI-1438, FR-UI-1442, FR-UI-1443): menus built from the
// command registry, with the active keymap's shortcuts beside each item and
// disabled items explaining why. Fully keyboard operable.

import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { type Command, MENUS, type MenuName } from "../commands/registry";
import { CheckIcon } from "./icons";
import { Keys } from "./Keys";

interface Props<C> {
  commands: readonly Command<C>[];
  context: C;
  keysFor: (command: string) => string[][];
  onRun: (command: string) => void;
}

interface MenuItem<C> {
  command: Command<C>;
  /** A divider goes above this item. */
  divided: boolean;
}

/** The items of each menu, grouped, in registration order within a group. */
function menuItems<C>(commands: readonly Command<C>[]): Map<MenuName, MenuItem<C>[]> {
  const menus = new Map<MenuName, MenuItem<C>[]>();
  for (const menu of MENUS) {
    const placed = commands
      .filter((c) => c.menu?.menu === menu)
      .map((command, order) => ({ command, order }))
      .sort(
        (a, b) => (a.command.menu?.group ?? 0) - (b.command.menu?.group ?? 0) || a.order - b.order,
      );
    const items = placed.map(({ command }, i) => ({
      command,
      divided: i > 0 && placed[i - 1]?.command.menu?.group !== command.menu?.group,
    }));
    if (items.length > 0) {
      menus.set(menu, items);
    }
  }
  return menus;
}

export function MenuBar<C>({ commands, context, keysFor, onRun }: Props<C>) {
  const menus = menuItems(commands);
  const names = [...menus.keys()];
  const [open, setOpen] = useState<MenuName | null>(null);
  const [focusTop, setFocusTop] = useState(0);
  const bar = useRef<HTMLDivElement>(null);
  const topButtons = useRef(new Map<MenuName, HTMLButtonElement>());

  useEffect(() => {
    if (open === null) {
      return;
    }
    const close = (event: PointerEvent) => {
      if (!bar.current?.contains(event.target as Node)) {
        setOpen(null);
      }
    };
    document.addEventListener("pointerdown", close);
    return () => document.removeEventListener("pointerdown", close);
  }, [open]);

  // Moving into an open menu focuses its first enabled item.
  useEffect(() => {
    if (open !== null) {
      bar.current?.querySelector<HTMLElement>('[role^="menuitem"][data-item]')?.focus();
    }
  }, [open]);

  const topIndex = (name: MenuName) => names.indexOf(name);
  const focusMenu = (index: number, openIt: boolean) => {
    const name = names[(index + names.length) % names.length];
    if (name === undefined) {
      return;
    }
    setFocusTop(topIndex(name));
    setOpen(openIt ? name : null);
    if (!openIt) {
      topButtons.current.get(name)?.focus();
    }
  };

  const onTopKey = (event: KeyboardEvent<HTMLButtonElement>, name: MenuName) => {
    const i = topIndex(name);
    switch (event.key) {
      case "ArrowRight":
        focusMenu(i + 1, open !== null);
        break;
      case "ArrowLeft":
        focusMenu(i - 1, open !== null);
        break;
      case "ArrowDown":
      case "Enter":
      case " ":
        focusMenu(i, true);
        break;
      case "Home":
        focusMenu(0, false);
        break;
      case "End":
        focusMenu(names.length - 1, false);
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  const onItemKey = (event: KeyboardEvent<HTMLDivElement>, name: MenuName) => {
    const items = [...(event.currentTarget.querySelectorAll<HTMLElement>("[data-item]") ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const focusItem = (to: number) => items[(to + items.length) % items.length]?.focus();
    const i = topIndex(name);
    switch (event.key) {
      case "ArrowDown":
        focusItem(at + 1);
        break;
      case "ArrowUp":
        focusItem(at - 1);
        break;
      case "Home":
        focusItem(0);
        break;
      case "End":
        focusItem(items.length - 1);
        break;
      case "ArrowRight":
        focusMenu(i + 1, true);
        break;
      case "ArrowLeft":
        focusMenu(i - 1, true);
        break;
      case "Escape":
        focusMenu(i, false);
        break;
      case "Tab":
        // Tab leaves the menu and moves focus on as usual.
        setOpen(null);
        return;
      default:
        return;
    }
    event.preventDefault();
    event.stopPropagation();
  };

  const activate = (command: Command<C>) => {
    setOpen(null);
    onRun(command.id);
  };

  return (
    <div ref={bar} className="menubar" role="menubar" aria-label="Main menu">
      {names.map((name, index) => {
        const items = menus.get(name) ?? [];
        const isOpen = open === name;
        return (
          <div key={name} className="menubar__menu">
            <button
              ref={(element) => {
                if (element) {
                  topButtons.current.set(name, element);
                } else {
                  topButtons.current.delete(name);
                }
              }}
              type="button"
              role="menuitem"
              className="menubar__top"
              aria-haspopup="menu"
              aria-expanded={isOpen}
              tabIndex={index === focusTop ? 0 : -1}
              onClick={() => setOpen(isOpen ? null : name)}
              onPointerEnter={() => {
                if (open !== null && !isOpen) {
                  setOpen(name);
                }
              }}
              onKeyDown={(event) => onTopKey(event, name)}
            >
              {name}
            </button>
            {isOpen ? (
              <div
                className="menu"
                role="menu"
                aria-label={name}
                onKeyDown={(event) => onItemKey(event, name)}
              >
                {items.map(({ command, divided }) => {
                  const availability = command.enabled?.(context) ?? true;
                  const disabled = availability !== true;
                  const checked = command.checked?.(context);
                  const keys = keysFor(command.id)[0];
                  return (
                    <div key={command.id} className="menu__entry">
                      {divided ? <hr className="menu__divider" /> : null}
                      <button
                        type="button"
                        {...(checked === undefined
                          ? { role: "menuitem" }
                          : { role: "menuitemcheckbox", "aria-checked": checked })}
                        aria-disabled={disabled}
                        title={disabled ? availability : undefined}
                        data-item=""
                        tabIndex={-1}
                        className="menu__item"
                        onClick={() => {
                          if (!disabled) {
                            activate(command);
                          }
                        }}
                      >
                        <span className="menu__check">{checked ? <CheckIcon /> : null}</span>
                        <span className="menu__title">
                          {command.menuTitle?.(context) ?? command.title}
                        </span>
                        {keys ? <Keys chords={keys} /> : null}
                      </button>
                    </div>
                  );
                })}
              </div>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}
