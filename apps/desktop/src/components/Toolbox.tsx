// The Toolbox (FR-DGM-217 to FR-DGM-230, FR-UI-1391 to FR-UI-1393): the
// tool pages of the active diagram's type from the notation registry, a
// search field, collapsible pages, and tools that are armed by a click
// (then placed by a click on the diagram) or dragged onto the diagram.

import { type PointerEvent, useEffect, useMemo, useRef, useState } from "react";
import type { Tool, ToolPage } from "../bindings/canvas";
import { canvasApi } from "../bridge";
import type { ArmedTool } from "../canvas/editor";
import { ContextMenu, type MenuEntry } from "./ContextMenu";
import { CloseIcon, SearchIcon, ToolsIcon } from "./icons";
import { ModelIcon } from "./modelIcons";

interface Props {
  /** Stored type of the active project diagram; `null` when none is open. */
  diagramType: string | null;
  editable: boolean;
  armed: ArmedTool | null;
  onArm: (armed: ArmedTool | null) => void;
  /** Drops a tool at a window position; `false` when no diagram is there. */
  onDrop: (tool: Tool, clientX: number, clientY: number) => boolean;
  /** Pages pinned in the Toolbox (FR-DGM-227), shown for every diagram type. */
  pinned: readonly string[];
  /** Pins or unpins a page. */
  onPin: (page: string, pinned: boolean) => void;
}

interface Drag {
  pointer: number;
  tool: Tool;
  start: [number, number];
  active: boolean;
  x: number;
  y: number;
}

export function Toolbox({ diagramType, editable, armed, onArm, onDrop, pinned, onPin }: Props) {
  const [own, setOwn] = useState<ToolPage[]>([]);
  /** Pinned pages of other diagram types, shown collapsed beneath. */
  const [extra, setExtra] = useState<ToolPage[]>([]);
  /** The common pages, always pinned (FR-DGM-228). */
  const [common, setCommon] = useState<ReadonlySet<string>>(new Set());
  const [opened, setOpened] = useState<Set<string>>(new Set());
  const [menu, setMenu] = useState<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
  const [query, setQuery] = useState("");
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set());
  const [drag, setDrag] = useState<Drag | null>(null);
  const search = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (diagramType === null) {
      setOwn([]);
      return;
    }
    let live = true;
    canvasApi.toolbox(diagramType).then((p) => live && setOwn(p));
    return () => {
      live = false;
    };
  }, [diagramType]);

  useEffect(() => {
    canvasApi
      .toolbox("")
      .then((p) => setCommon(new Set(p.map((page) => page.id))))
      .catch(() => {});
  }, []);

  useEffect(() => {
    const missing = pinned.filter((id) => !own.some((p) => p.id === id));
    if (missing.length === 0) {
      setExtra([]);
      return;
    }
    let live = true;
    canvasApi
      .toolboxPages(missing)
      .then((p) => live && setExtra(p))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [pinned, own]);

  const pages = useMemo(() => [...own, ...extra], [own, extra]);
  const extraIds = useMemo(() => new Set(extra.map((p) => p.id)), [extra]);

  // FR-DGM-220: the search keeps the tools whose names contain the text.
  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (q === "") {
      return pages;
    }
    return pages
      .map((p) => ({ ...p, tools: p.tools.filter((t) => t.label.toLowerCase().includes(q)) }))
      .filter((p) => p.tools.length > 0);
  }, [pages, query]);

  if (diagramType === null || !editable) {
    return (
      <div className="empty-state">
        <span className="empty-state__icon">
          <ToolsIcon />
        </span>
        <p className="empty-state__title">No tools for this view</p>
        <p className="empty-state__text">
          {diagramType === null
            ? "Element and connector tools appear here for a diagram of an open project. Sample diagrams are read only."
            : "The project is open read only, so its diagrams cannot be changed."}
        </p>
      </div>
    );
  }

  const onPointerDown = (event: PointerEvent<HTMLButtonElement>, tool: Tool) => {
    if (event.button !== 0) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    setDrag({
      pointer: event.pointerId,
      tool,
      start: [event.clientX, event.clientY],
      active: false,
      x: event.clientX,
      y: event.clientY,
    });
  };

  const onPointerMove = (event: PointerEvent<HTMLButtonElement>) => {
    if (drag === null || drag.pointer !== event.pointerId || drag.tool.kind !== "element") {
      return;
    }
    const far = Math.hypot(event.clientX - drag.start[0], event.clientY - drag.start[1]) >= 5;
    if (far || drag.active) {
      setDrag({ ...drag, active: true, x: event.clientX, y: event.clientY });
    }
  };

  const onPointerUp = (event: PointerEvent<HTMLButtonElement>, tool: Tool) => {
    const d = drag;
    setDrag(null);
    if (d === null || d.pointer !== event.pointerId) {
      return;
    }
    if (d.active) {
      // FR-DGM-249: dragging an element tool onto the diagram creates it there.
      onDrop(tool, event.clientX, event.clientY);
      return;
    }
    // FR-DGM-248, FR-UI-1393: a click arms the tool; Shift keeps it armed.
    const same = armed?.tool.id === tool.id;
    onArm(same && !event.shiftKey ? null : { tool, sticky: event.shiftKey });
  };

  return (
    <div className="toolbox">
      <div className="browser__filter">
        <SearchIcon />
        <input
          ref={search}
          type="search"
          className="browser__filter-input"
          placeholder="Search tools"
          aria-label="Search the Toolbox"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape" && query !== "") {
              event.preventDefault();
              event.stopPropagation();
              setQuery("");
            }
          }}
        />
        {query !== "" ? (
          <button
            type="button"
            className="icon-button"
            aria-label="Clear the search"
            onClick={() => {
              setQuery("");
              search.current?.focus();
            }}
          >
            <CloseIcon />
          </button>
        ) : null}
      </div>
      {armed !== null ? (
        <p className="toolbox__armed" role="status">
          {armed.tool.kind === "element"
            ? `Click on the diagram to place a ${armed.tool.label}.`
            : `Drag from one element to another to draw ${armed.tool.label}.`}{" "}
          {armed.sticky ? "The tool stays selected; press Escape to stop." : "Escape cancels."}
        </p>
      ) : null}
      <div className="toolbox__pages">
        {shown.map((page) => {
          const open =
            query !== "" || (extraIds.has(page.id) ? opened.has(page.id) : !collapsed.has(page.id));
          const toggle = (set: Set<string>) => {
            const next = new Set(set);
            if (next.has(page.id)) {
              next.delete(page.id);
            } else {
              next.add(page.id);
            }
            return next;
          };
          return (
            <section key={page.id} className="toolbox__page" aria-label={page.name}>
              <button
                type="button"
                className="toolbox__header"
                aria-expanded={open}
                onClick={() => (extraIds.has(page.id) ? setOpened(toggle) : setCollapsed(toggle))}
                onContextMenu={(event) => {
                  event.preventDefault();
                  const always = common.has(page.id);
                  const isPinned = always || pinned.includes(page.id);
                  setMenu({
                    x: event.clientX,
                    y: event.clientY,
                    entries: [
                      {
                        kind: "item",
                        label: isPinned ? "Unpin from Toolbox" : "Pin in Toolbox",
                        keys: [],
                        enabled: always ? "Common pages are always shown." : true,
                        run: () => onPin(page.id, !isPinned),
                      },
                    ],
                  });
                }}
              >
                <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" data-open={open}>
                  <path
                    d="M3.5 2L6.5 5L3.5 8"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.3"
                  />
                </svg>
                {page.name}
                {pinned.includes(page.id) ? (
                  <span className="toolbox__pinned" title="Pinned in the Toolbox">
                    pinned
                  </span>
                ) : null}
              </button>
              {open ? (
                <ul className="toolbox__tools">
                  {page.tools.map((tool) => (
                    <li key={`${page.id}-${tool.id}`}>
                      <button
                        type="button"
                        className="toolbox__tool"
                        aria-pressed={armed?.tool.id === tool.id}
                        title={
                          tool.kind === "element"
                            ? `${tool.label}: click, then click on the diagram, or drag onto it`
                            : `${tool.label}: click, then drag from one element to another`
                        }
                        onPointerDown={(event) => onPointerDown(event, tool)}
                        onPointerMove={onPointerMove}
                        onPointerUp={(event) => onPointerUp(event, tool)}
                        onPointerCancel={() => setDrag(null)}
                        onKeyDown={(event) => {
                          if (event.key === "Enter" || event.key === " ") {
                            event.preventDefault();
                            onArm({ tool, sticky: event.shiftKey });
                          }
                        }}
                      >
                        <ModelIcon type={tool.icon} />
                        <span>{tool.label}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              ) : null}
            </section>
          );
        })}
        {shown.length === 0 ? (
          <p className="panel__note">No tool is named like "{query}".</p>
        ) : null}
      </div>
      {menu !== null ? (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          entries={menu.entries}
          label="Toolbox page"
          onClose={() => setMenu(null)}
        />
      ) : null}
      {drag?.active ? (
        <div className="drag-ghost" style={{ left: drag.x + 12, top: drag.y + 8 }}>
          <ModelIcon type={drag.tool.icon} />
          {drag.tool.label}
        </div>
      ) : null}
    </div>
  );
}
