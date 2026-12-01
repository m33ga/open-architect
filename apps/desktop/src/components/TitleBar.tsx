// The title and menu area (FR-UI-1345, FR-UI-1355): the mark, the menu bar,
// what is open, and the way into the command palette.

import type { ReactNode } from "react";
import { SearchIcon } from "./icons";
import { Keys } from "./Keys";
import { LogoMark } from "./LogoMark";

interface Props {
  menu: ReactNode;
  /** Where the open document lives, for example "Samples". */
  location: string | null;
  /** The active editor's title. */
  title: string | null;
  paletteKeys: string[] | undefined;
  onOpenPalette: () => void;
}

export function TitleBar({ menu, location, title, paletteKeys, onOpenPalette }: Props) {
  return (
    <header className="titlebar" data-region="titlebar" tabIndex={-1}>
      <div className="titlebar__brand">
        <LogoMark size={16} />
        <span className="titlebar__name">Open Architect</span>
      </div>
      {menu}
      <p className="titlebar__document">
        {title === null ? (
          <span className="titlebar__muted">No project open</span>
        ) : (
          <>
            {location === null ? null : <span className="titlebar__muted">{location} /</span>}
            <span className="titlebar__title">{title}</span>
          </>
        )}
      </p>
      <button type="button" className="titlebar__search" onClick={onOpenPalette}>
        <SearchIcon />
        <span className="titlebar__search-label">Search commands</span>
        {paletteKeys ? <Keys chords={paletteKeys} /> : null}
      </button>
    </header>
  );
}
