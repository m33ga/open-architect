// The keyboard shortcut reference (FR-UI-1482), generated from the bindings
// of the active keymap.

import type { Command } from "../commands/registry";
import { Dialog } from "./Dialog";
import { CloseIcon } from "./icons";
import { Keys } from "./Keys";

interface Props<C> {
  keymapLabel: string;
  commands: readonly Command<C>[];
  keysFor: (command: string) => string[][];
  onClose: () => void;
}

export function ShortcutsDialog<C>({ keymapLabel, commands, keysFor, onClose }: Props<C>) {
  const bound = commands
    .map((command) => ({ command, keys: keysFor(command.id) }))
    .filter((entry) => entry.keys.length > 0);
  const categories = [...new Set(bound.map((entry) => entry.command.category))].sort();

  return (
    <Dialog label="Keyboard shortcuts" className="shortcuts" onClose={onClose}>
      <header className="shortcuts__header">
        <h2 className="shortcuts__title">Keyboard shortcuts</h2>
        <p className="shortcuts__subtitle">{keymapLabel} keymap</p>
        <button type="button" className="icon-button" aria-label="Close" onClick={onClose}>
          <CloseIcon />
        </button>
      </header>
      {/* biome-ignore lint/a11y/noNoninteractiveTabindex: the scrolling list must be reachable by keyboard. */}
      <div className="shortcuts__body" tabIndex={0}>
        {categories.map((category) => (
          <section key={category} className="shortcuts__group" aria-label={category}>
            <h3 className="shortcuts__category">{category}</h3>
            <dl className="shortcuts__list">
              {bound
                .filter((entry) => entry.command.category === category)
                .map(({ command, keys }) => (
                  <div key={command.id} className="shortcuts__row">
                    <dt>{command.title}</dt>
                    <dd>
                      {keys.map((chords) => (
                        <Keys key={chords.join(" ")} chords={chords} />
                      ))}
                    </dd>
                  </div>
                ))}
            </dl>
          </section>
        ))}
      </div>
      <p className="shortcuts__footer">
        Every command, with or without a shortcut, is in the command palette.
      </p>
    </Dialog>
  );
}
