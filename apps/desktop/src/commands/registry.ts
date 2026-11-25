// The command registry (FR-UI-1455) and the fuzzy matching of the command
// palette (FR-UI-1457 to FR-UI-1459). Every user-invocable function is a
// command with a stable identifier; menus, key bindings and the palette all
// refer to commands by identifier.

/** A top-level menu of the menu bar, in display order (subset of FR-UI-1438). */
export const MENUS = ["File", "Edit", "View", "Diagram", "Settings", "Help"] as const;
export type MenuName = (typeof MENUS)[number];

/** Where a command appears in the menu bar. */
export interface MenuPlacement {
  menu: MenuName;
  /** Items with different groups are separated by a divider. */
  group: number;
}

/** A command. `C` is the context the shell passes when running it. */
export interface Command<C> {
  /** Stable identifier, for example `diagram.zoomIn`. */
  id: string;
  /** Title in sentence case, without the category. */
  title: string;
  /** Category shown as a prefix in the palette, for example `Diagram`. */
  category: string;
  /** Further words the palette matches, such as the baseline's names. */
  keywords?: readonly string[];
  menu?: MenuPlacement;
  /** `true` when the command can run, otherwise the reason it cannot. */
  enabled?: (context: C) => true | string;
  /** For a choice among options: whether this option is the current one. */
  checked?: (context: C) => boolean;
  /** A menu title that depends on the state, such as "Undo Move element". */
  menuTitle?: (context: C) => string;
  run: (context: C) => void;
}

/** Raised when two commands claim one identifier. */
export class DuplicateCommand extends Error {
  override name = "DuplicateCommand";
}

/** All registered commands. */
export class CommandRegistry<C> {
  private readonly commands = new Map<string, Command<C>>();

  register(command: Command<C>): void {
    if (this.commands.has(command.id)) {
      throw new DuplicateCommand(`The command identifier "${command.id}" is registered twice.`);
    }
    this.commands.set(command.id, command);
  }

  /** Removes a command; used for commands that follow data, like open sample diagrams. */
  unregister(id: string): void {
    this.commands.delete(id);
  }

  get(id: string): Command<C> | undefined {
    return this.commands.get(id);
  }

  all(): Command<C>[] {
    return [...this.commands.values()];
  }

  /** `true` when the command exists and is enabled, otherwise the reason it cannot run. */
  availability(id: string, context: C): true | string {
    const command = this.commands.get(id);
    if (command === undefined) {
      return `There is no command "${id}".`;
    }
    return command.enabled?.(context) ?? true;
  }

  /** Runs a command if it is enabled; returns whether it ran. */
  execute(id: string, context: C): boolean {
    const command = this.commands.get(id);
    if (command === undefined || this.availability(id, context) !== true) {
      return false;
    }
    command.run(context);
    return true;
  }
}

/** The label of a command in the palette: "Category: Title". */
export function commandLabel(command: Pick<Command<unknown>, "category" | "title">): string {
  return `${command.category}: ${command.title}`;
}

/** A fuzzy match of a query against a text. */
export interface Match {
  score: number;
  /** Indices of the matched characters in the text. */
  positions: number[];
}

/**
 * Matches the characters of `query` in order within `text`, ignoring case.
 * Exact prefixes rank first, then matches at word starts and in runs.
 */
export function fuzzyMatch(query: string, text: string): Match | null {
  const q = query.trim().toLowerCase();
  if (q === "") {
    return { score: 0, positions: [] };
  }
  const t = text.toLowerCase();
  const positions: number[] = [];
  let score = 0;
  let from = 0;
  for (const ch of q) {
    if (ch === " ") {
      continue;
    }
    const at = t.indexOf(ch, from);
    if (at < 0) {
      return null;
    }
    const previous = positions.at(-1);
    const wordStart = at === 0 || /[\s:.\-_]/.test(t[at - 1] ?? "");
    score += 1 + (wordStart ? 8 : 0) + (previous !== undefined && previous === at - 1 ? 5 : 0);
    positions.push(at);
    from = at + 1;
  }
  if (t.startsWith(q)) {
    score += 100;
  } else if (t.includes(q)) {
    score += 40;
  }
  // Prefer shorter texts among equal matches.
  return { score: score - text.length / 100, positions };
}

/** A palette entry. */
export interface PaletteEntry<C> {
  command: Command<C>;
  label: string;
  /** Matched character positions in `label`. */
  positions: number[];
}

/**
 * The commands to list for a query: every enabled command that matches its
 * label, identifier or keywords, best first. With an empty query, the
 * recently used commands (up to 10) come first, then the rest by label.
 */
export function searchCommands<C>(
  commands: readonly Command<C>[],
  query: string,
  context: C,
  recent: readonly string[] = [],
): PaletteEntry<C>[] {
  const enabled = commands.filter((c) => (c.enabled?.(context) ?? true) === true);
  if (query.trim() === "") {
    const rank = (c: Command<C>) => {
      const i = recent.slice(0, 10).indexOf(c.id);
      return i < 0 ? Number.POSITIVE_INFINITY : i;
    };
    return enabled
      .map((command) => ({ command, label: commandLabel(command), positions: [] }))
      .sort(
        (a, b) =>
          rank(a.command) - rank(b.command) ||
          a.label.localeCompare(b.label, undefined, { numeric: true }),
      );
  }
  const scored: Array<PaletteEntry<C> & { score: number }> = [];
  for (const command of enabled) {
    const label = commandLabel(command);
    const onLabel = fuzzyMatch(query, label);
    const onTitle = fuzzyMatch(query, command.title);
    const other = [command.id, ...(command.keywords ?? [])]
      .map((text) => fuzzyMatch(query, text))
      .reduce<Match | null>(
        (best, m) => (m !== null && (best === null || m.score > best.score) ? m : best),
        null,
      );
    const titleScore = onTitle === null ? null : onTitle.score + 10;
    const best = Math.max(onLabel?.score ?? -1, titleScore ?? -1, (other?.score ?? 0) - 20);
    if (onLabel === null && onTitle === null && other === null) {
      continue;
    }
    const prefix = command.category.length + 2;
    const positions =
      titleScore !== null && onTitle !== null && titleScore >= (onLabel?.score ?? -1)
        ? onTitle.positions.map((p) => p + prefix)
        : (onLabel?.positions ?? []);
    scored.push({ command, label, positions, score: best });
  }
  return scored
    .sort(
      (a, b) => b.score - a.score || a.label.localeCompare(b.label, undefined, { numeric: true }),
    )
    .map(({ command, label, positions }) => ({ command, label, positions }));
}
