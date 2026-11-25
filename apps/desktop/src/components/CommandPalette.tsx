// The command palette (FR-UI-1456 to FR-UI-1459): every enabled command by
// name, with its shortcut, fuzzy filtered as you type.

import { type KeyboardEvent, useId, useMemo, useState } from "react";
import { type Command, searchCommands } from "../commands/registry";
import { Dialog } from "./Dialog";
import { SearchIcon } from "./icons";
import { Keys } from "./Keys";

interface Props<C> {
  commands: readonly Command<C>[];
  context: C;
  /** Recently run command identifiers, most recent first. */
  recent: readonly string[];
  /** The key bindings of a command in the active keymap. */
  keysFor: (command: string) => string[][];
  initialQuery?: string;
  onRun: (command: string) => void;
  onClose: () => void;
}

/** The label with its matched characters marked. */
function Highlighted({ label, positions }: { label: string; positions: readonly number[] }) {
  const marked = new Set(positions);
  const parts: Array<{ text: string; hit: boolean }> = [];
  for (const [i, ch] of [...label].entries()) {
    const hit = marked.has(i);
    const last = parts.at(-1);
    if (last !== undefined && last.hit === hit) {
      last.text += ch;
    } else {
      parts.push({ text: ch, hit });
    }
  }
  return (
    <span className="palette__label">
      {parts.map((part, i) =>
        part.hit ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: the parts of one label are positional.
          <mark key={i}>{part.text}</mark>
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: the parts of one label are positional.
          <span key={i}>{part.text}</span>
        ),
      )}
    </span>
  );
}

export function CommandPalette<C>({
  commands,
  context,
  recent,
  keysFor,
  initialQuery = "",
  onRun,
  onClose,
}: Props<C>) {
  const [query, setQuery] = useState(initialQuery);
  const [selected, setSelected] = useState(0);
  const listId = useId();
  const entries = useMemo(
    () => searchCommands(commands, query, context, recent),
    [commands, query, context, recent],
  );
  const recentSet = new Set(recent.slice(0, 10));
  const current = Math.min(selected, Math.max(0, entries.length - 1));
  const optionId = (index: number) => `${listId}-${index}`;

  const run = (index: number) => {
    const entry = entries[index];
    if (entry !== undefined) {
      onClose();
      onRun(entry.command.id);
    }
  };

  const move = (to: number) => {
    const next = Math.max(0, Math.min(entries.length - 1, to));
    setSelected(next);
    document.getElementById(optionId(next))?.scrollIntoView({ block: "nearest" });
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    const page = 8;
    if (event.key === "Enter") {
      event.preventDefault();
      run(current);
      return;
    }
    const target = { ArrowDown: 1, ArrowUp: -1, PageDown: page, PageUp: -page }[event.key];
    if (target !== undefined) {
      event.preventDefault();
      move(current + target);
    }
  };

  return (
    <Dialog label="Command palette" className="palette" onClose={onClose}>
      <div className="palette__field">
        <SearchIcon />
        <input
          className="palette__input"
          type="text"
          role="combobox"
          aria-label="Command name"
          aria-expanded="true"
          aria-controls={listId}
          aria-activedescendant={entries.length > 0 ? optionId(current) : undefined}
          aria-autocomplete="list"
          placeholder="Type the name of a command"
          spellCheck={false}
          autoComplete="off"
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setSelected(0);
          }}
          onKeyDown={onKeyDown}
        />
      </div>
      <div id={listId} className="palette__list" role="listbox" aria-label="Commands">
        {entries.map((entry, index) => {
          const keys = keysFor(entry.command.id)[0];
          return (
            <div
              key={entry.command.id}
              id={optionId(index)}
              role="option"
              aria-selected={index === current}
              tabIndex={-1}
              className="palette__item"
              onPointerMove={() => setSelected(index)}
              onClick={() => run(index)}
              onKeyDown={() => undefined}
            >
              <Highlighted label={entry.label} positions={entry.positions} />
              {query.trim() === "" && recentSet.has(entry.command.id) ? (
                <span className="palette__note">recently used</span>
              ) : null}
              {keys ? <Keys chords={keys} /> : null}
            </div>
          );
        })}
        {entries.length === 0 ? (
          <p className="palette__empty">No command matches "{query.trim()}".</p>
        ) : null}
      </div>
    </Dialog>
  );
}
