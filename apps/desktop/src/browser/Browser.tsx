// The Browser (FR-UI-1377 to FR-UI-1390, UI.29): the project tree with lazy
// loading and a virtualised list that stays smooth with tens of thousands
// of nodes, keyboard navigation and type-ahead, a name filter, rename in
// place, context menus, creation and deletion, and drag and drop to move
// nodes or place elements on the open diagram.

import {
  type KeyboardEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { EditOp, EditResult } from "../bindings/edit";
import type { BrowserChange, TreeItem } from "../bindings/project";
import { errorMessage, projectApi } from "../bridge";
import { ContextMenu, type MenuEntry } from "../components/ContextMenu";
import { SearchIcon } from "../components/icons";
import { ModelIcon } from "../components/modelIcons";
import {
  type DropPlace,
  dropDestination,
  dropPlace,
  flatten,
  hasChildren,
  keyTarget,
  levelsShowing,
  ROOT,
  type Row,
  range,
  typeAhead,
} from "./tree";

/** Row height in CSS pixels. */
const ROW = 22;
/** Rows rendered beyond the visible ones. */
const OVERSCAN = 8;
/** Filter debounce (FR-UI-1382). */
const FILTER_DELAY = 150;

/** Element types offered by "Add Element" in the Browser. */
const NEW_ELEMENTS: ReadonlyArray<[string, string]> = [
  ["Class", "Class"],
  ["Interface", "Interface"],
  ["Enumeration", "Enumeration"],
  ["DataType", "Data Type"],
  ["Component", "Component"],
  ["Actor", "Actor"],
  ["UseCase", "Use Case"],
  ["Node", "Node"],
  ["Artifact", "Artifact"],
  ["Requirement", "Requirement"],
  ["Note", "Note"],
];

/**
 * The expanded nodes of each project's tree, by project path, so the tree
 * looks the same after the Browser was hidden and shown again.
 */
const remembered = new Map<string, Set<string>>();

interface Props {
  /** The open project's path, under which the expanded nodes are kept. */
  project: string;
  /** Increases whenever the model's structure changed. */
  structure: number;
  /** What the last structural change touched; `null` reads every level. */
  changed: BrowserChange[] | null;
  readOnly: boolean;
  /** Tab key of the active diagram, to mark it. */
  activeDiagram: string | null;
  /** A request to reveal and select an item. */
  reveal: { item: string; seq: number } | null;
  onOpenDiagram: (item: TreeItem) => void;
  onSelect: (item: TreeItem | null) => void;
  onDelete: (items: TreeItem[]) => void;
  onNewDiagram: (owner: string) => void;
  /**
   * Drops nodes on the diagram view at a window position, asking how to
   * place them when `ask` (Ctrl held); `false` when no diagram is there.
   */
  onDropOnDiagram: (items: TreeItem[], clientX: number, clientY: number, ask: boolean) => boolean;
  run: (op: EditOp) => Promise<EditResult | null>;
  say: (message: string) => void;
}

interface Drag {
  pointer: number;
  items: TreeItem[];
  start: [number, number];
  active: boolean;
  x: number;
  y: number;
  /** Row under the pointer and where the drop goes. */
  over: { guid: string; place: DropPlace } | null;
}

export function Browser(props: Props) {
  const { structure, readOnly, reveal, onSelect } = props;
  const [children, setChildren] = useState<Map<string, TreeItem[]>>(new Map());
  const [expanded, setExpanded] = useState<Set<string>>(
    () => new Set(remembered.get(props.project) ?? []),
  );
  useEffect(() => {
    remembered.set(props.project, expanded);
  }, [props.project, expanded]);
  const [selected, setSelected] = useState<string[]>([]);
  const [focus, setFocus] = useState<string | null>(null);
  const [anchor, setAnchor] = useState<string | null>(null);
  const [filter, setFilter] = useState("");
  const [matches, setMatches] = useState<Set<string> | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [scroll, setScroll] = useState({ top: 0, height: 400 });
  const [error, setError] = useState<string | null>(null);
  const list = useRef<HTMLDivElement>(null);
  const typed = useRef({ text: "", time: 0 });
  const loading = useRef(new Set<string>());

  const load = useCallback((parent: string): Promise<TreeItem[]> => {
    loading.current.add(parent);
    return projectApi.children(parent === ROOT ? null : parent).then(
      (items) => {
        loading.current.delete(parent);
        setChildren((map) => new Map(map).set(parent, items));
        setError(null);
        return items;
      },
      (e: unknown) => {
        loading.current.delete(parent);
        setError(errorMessage(e));
        return [];
      },
    );
  }, []);

  // The roots, and after a structural change the loaded levels that show
  // a changed item now or showed it before; every loaded level when items
  // were deleted.
  const loaded = useRef(children);
  loaded.current = children;
  const changed = useRef(props.changed);
  changed.current = props.changed;
  // biome-ignore lint/correctness/useExhaustiveDependencies: structure is the refresh signal.
  useEffect(() => {
    const levels = loaded.current;
    const parents =
      levels.size === 0
        ? [ROOT]
        : changed.current === null
          ? [...levels.keys()]
          : levelsShowing(levels, changed.current);
    for (const parent of parents) {
      load(parent);
    }
  }, [structure, load]);

  // Expanded levels whose children are not loaded yet (after the Browser
  // was shown again) load now.
  useEffect(() => {
    for (const guid of expanded) {
      if (!children.has(guid) && !loading.current.has(guid)) {
        load(guid);
      }
    }
  }, [expanded, children, load]);

  // The first root opens by itself, as the baseline shows the model.
  const roots = children.get(ROOT);
  useEffect(() => {
    const first = roots?.[0];
    if (first !== undefined && expanded.size === 0 && !children.has(first.guid)) {
      setExpanded(new Set([first.guid]));
      load(first.guid);
    }
  }, [roots, expanded.size, children, load]);

  const expand = useCallback(
    (guid: string, open: boolean) => {
      setExpanded((set) => {
        const next = new Set(set);
        if (open) {
          next.add(guid);
        } else {
          next.delete(guid);
        }
        return next;
      });
      if (open && !loaded.current.has(guid) && !loading.current.has(guid)) {
        load(guid);
      }
    },
    [load],
  );

  // Filter (FR-UI-1382): matches and their ancestors.
  useEffect(() => {
    const text = filter.trim();
    if (text === "") {
      setMatches(null);
      return;
    }
    let live = true;
    const timer = window.setTimeout(async () => {
      try {
        const hits = await projectApi.filter(text);
        const keep = new Set<string>();
        const parents = new Set<string>([ROOT]);
        for (const hit of hits) {
          keep.add(hit.item.guid);
          for (const a of hit.ancestors) {
            keep.add(a);
            parents.add(a);
          }
        }
        await Promise.all([...parents].filter((p) => !loaded.current.has(p)).map((p) => load(p)));
        if (live) {
          setMatches(keep);
          if (hits.length === 0) {
            props.say(`Nothing in the model is named like "${text}".`);
          }
        }
      } catch (e) {
        if (live) {
          setError(errorMessage(e));
        }
      }
    }, FILTER_DELAY);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [filter, load, props.say]);

  const rows = useMemo(() => flatten(children, expanded, matches), [children, expanded, matches]);
  const index = useMemo(() => new Map(rows.map((r, i) => [r.item.guid, i])), [rows]);

  const selectedItems = useCallback(
    (ids: string[]) =>
      ids
        .map((id) => rows[index.get(id) ?? -1]?.item)
        .filter((i): i is TreeItem => i !== undefined),
    [rows, index],
  );

  const scrollTo = useCallback((i: number) => {
    const el = list.current;
    if (el === null) {
      return;
    }
    const top = i * ROW;
    if (top < el.scrollTop) {
      el.scrollTop = top;
    } else if (top + ROW > el.scrollTop + el.clientHeight) {
      el.scrollTop = top + ROW - el.clientHeight;
    }
  }, []);

  const choose = useCallback((ids: string[], focused: string | null) => {
    setSelected(ids);
    setFocus(focused);
  }, []);

  // The Inspector shows a single selected node (FR-UI-1389), also one that
  // was created and selected before its row was loaded.
  const single = selected.length === 1 ? selected[0] : undefined;
  const singleItem = single === undefined ? undefined : rows[index.get(single) ?? -1]?.item;
  const reported = useRef<TreeItem | null>(null);
  useEffect(() => {
    const item = singleItem ?? null;
    if (item?.guid !== reported.current?.guid || item?.name !== reported.current?.name) {
      reported.current = item;
      if (item !== null) {
        onSelect(item);
      }
    }
  }, [singleItem, onSelect]);

  // Reveal an item (FR-UI-1383): load and expand its ancestors, select it.
  useEffect(() => {
    if (reveal === null) {
      return;
    }
    let live = true;
    (async () => {
      try {
        setFilter("");
        const ancestors = await projectApi.ancestors(reveal.item);
        for (const a of [ROOT, ...ancestors]) {
          if (!loaded.current.has(a)) {
            await load(a);
          }
        }
        if (!live) {
          return;
        }
        setExpanded((set) => new Set([...set, ...ancestors]));
        setSelected([reveal.item]);
        setFocus(reveal.item);
        setAnchor(reveal.item);
        list.current?.focus();
      } catch (e) {
        props.say(errorMessage(e));
      }
    })();
    return () => {
      live = false;
    };
  }, [reveal, load, props.say]);

  // Keep the focused row in view after a reveal or a keyboard move.
  useLayoutEffect(() => {
    if (focus !== null) {
      const i = index.get(focus);
      if (i !== undefined) {
        scrollTo(i);
      }
    }
  }, [focus, index, scrollTo]);

  useLayoutEffect(() => {
    const el = list.current;
    if (el === null) {
      return;
    }
    const update = () => setScroll({ top: el.scrollTop, height: el.clientHeight });
    update();
    if (typeof ResizeObserver === "undefined") {
      return;
    }
    const observer = new ResizeObserver(update);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const activate = (row: Row) => {
    if (row.item.kind === "diagram") {
      props.onOpenDiagram(row.item);
    } else if (hasChildren(row.item)) {
      expand(row.item.guid, !row.expanded);
    }
  };

  // ---- Editing -----------------------------------------------------------

  const create = async (op: EditOp) => {
    const result = await props.run(op);
    const created = result?.created[0];
    if (created === undefined) {
      return;
    }
    const parent = "parent" in op ? op.parent : "owner" in op ? op.owner : null;
    if (parent !== null) {
      setExpanded((set) => new Set(set).add(parent));
      await load(parent);
    }
    setSelected([created.guid]);
    setFocus(created.guid);
    setRenaming(created.guid);
  };

  const commitRename = (item: TreeItem, value: string | null) => {
    setRenaming(null);
    list.current?.focus();
    if (value === null || value.trim() === item.name) {
      return;
    }
    if (value.trim() === "") {
      props.say("A name cannot be empty. The name was not changed.");
      return;
    }
    props.run({ op: "rename", item: item.guid, name: value.trim() });
  };

  const menuFor = (row: Row): MenuEntry[] => {
    const item = row.item;
    const writable: true | string = readOnly ? "The project is open read only." : true;
    const container = item.kind === "package" || item.kind === "element";
    const entries: MenuEntry[] = [];
    if (item.kind === "diagram") {
      entries.push({ kind: "item", label: "Open", run: () => props.onOpenDiagram(item) });
      entries.push({ kind: "divider" });
    }
    if (item.kind === "package") {
      entries.push({
        kind: "item",
        label: "New Package",
        enabled: writable,
        run: () => create({ op: "createPackage", parent: item.guid, name: "New Package" }),
      });
    }
    if (container) {
      entries.push({
        kind: "item",
        label: "New Diagram...",
        enabled: writable,
        run: () => props.onNewDiagram(item.guid),
      });
      entries.push({
        kind: "submenu",
        label: "Add Element",
        entries: NEW_ELEMENTS.map(([type, label]) => ({
          kind: "item",
          label,
          enabled: writable,
          run: () =>
            create({
              op: "createElement",
              owner: item.guid,
              elementType: type,
              subtype: null,
              stereotype: null,
              name: null,
              place: null,
            }),
        })),
      });
    }
    if (item.kind === "element") {
      entries.push({
        kind: "item",
        label: "Add Attribute",
        enabled: writable,
        run: () =>
          create({ op: "addAttribute", owner: item.guid, name: "attribute", typeName: "" }),
      });
      entries.push({
        kind: "item",
        label: "Add Operation",
        enabled: writable,
        run: () =>
          create({ op: "addOperation", owner: item.guid, name: "operation", returnType: "" }),
      });
    }
    if (entries.length > 0) {
      entries.push({ kind: "divider" });
    }
    const root = row.parent === ROOT;
    entries.push({
      kind: "item",
      label: "Rename",
      keys: [["F2"]],
      enabled: writable,
      run: () => setRenaming(item.guid),
    });
    entries.push({
      kind: "item",
      label: `Delete "${item.name}"`,
      keys: [["Delete"]],
      enabled: readOnly ? writable : root ? "A model root cannot be deleted here." : true,
      run: () =>
        props.onDelete(selectedItems(selected.includes(item.guid) ? selected : [item.guid])),
    });
    return entries;
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.target !== event.currentTarget || renaming !== null) {
      return;
    }
    const at = focus === null ? -1 : (index.get(focus) ?? -1);
    const row = rows[at];
    if (event.key === "Enter" && row) {
      event.preventDefault();
      activate(row);
      return;
    }
    if (event.key === "F2" && row && !readOnly) {
      event.preventDefault();
      setRenaming(row.item.guid);
      return;
    }
    if (event.key === "Delete" && selected.length > 0 && !readOnly) {
      event.preventDefault();
      props.onDelete(selectedItems(selected));
      return;
    }
    if ((event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) && row) {
      event.preventDefault();
      const i = index.get(row.item.guid) ?? 0;
      const box = list.current?.getBoundingClientRect();
      setMenu({
        x: (box?.left ?? 0) + 40,
        y: (box?.top ?? 0) + (i + 1) * ROW - (list.current?.scrollTop ?? 0),
        entries: menuFor(row),
      });
      return;
    }
    if (event.key === "ArrowLeft" && row?.expanded) {
      event.preventDefault();
      expand(row.item.guid, false);
      return;
    }
    if (event.key === "ArrowRight" && row && !row.expanded && hasChildren(row.item)) {
      event.preventDefault();
      expand(row.item.guid, true);
      return;
    }
    if (event.key === "*" && row) {
      // Expand everything already loaded below the node.
      event.preventDefault();
      expand(row.item.guid, true);
      return;
    }
    const page = Math.max(1, Math.floor((list.current?.clientHeight ?? 200) / ROW) - 1);
    const to = keyTarget(rows, Math.max(0, at), event.key, page);
    if (to !== null) {
      event.preventDefault();
      const target = rows[to]?.item.guid;
      if (target === undefined) {
        return;
      }
      if (event.shiftKey && anchor !== null) {
        choose(range(rows, anchor, target), target);
      } else {
        choose([target], target);
        setAnchor(target);
      }
      return;
    }
    if (event.key.length === 1 && !event.ctrlKey && !event.altKey && !event.metaKey) {
      // Type-ahead (FR-UI-1379).
      const now = event.timeStamp;
      typed.current =
        now - typed.current.time < 700
          ? { text: typed.current.text + event.key, time: now }
          : { text: event.key, time: now };
      const hit = typeAhead(rows, Math.max(0, at), typed.current.text);
      const target = hit === null ? undefined : rows[hit]?.item.guid;
      if (target !== undefined) {
        event.preventDefault();
        choose([target], target);
        setAnchor(target);
      }
    }
  };

  // ---- Pointer: selection and drag and drop (FR-UI-1387, FR-UI-1388) -----

  const onRowPointerDown = (event: PointerEvent<HTMLDivElement>, row: Row) => {
    if (event.button !== 0 || renaming !== null) {
      return;
    }
    list.current?.focus();
    const guid = row.item.guid;
    if (event.ctrlKey || event.metaKey) {
      choose(
        selected.includes(guid) ? selected.filter((s) => s !== guid) : [...selected, guid],
        guid,
      );
      setAnchor(guid);
      return;
    }
    if (event.shiftKey && anchor !== null) {
      choose(range(rows, anchor, guid), guid);
      return;
    }
    const ids = selected.includes(guid) ? selected : [guid];
    if (!selected.includes(guid)) {
      choose([guid], guid);
      setAnchor(guid);
    } else {
      setFocus(guid);
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    setDrag({
      pointer: event.pointerId,
      items: selectedItems(ids).length > 0 ? selectedItems(ids) : [row.item],
      start: [event.clientX, event.clientY],
      active: false,
      x: event.clientX,
      y: event.clientY,
      over: null,
    });
  };

  const rowAt = (clientY: number): { row: Row; fraction: number } | null => {
    const el = list.current;
    if (el === null) {
      return null;
    }
    const box = el.getBoundingClientRect();
    if (clientY < box.top || clientY > box.bottom) {
      return null;
    }
    const y = clientY - box.top + el.scrollTop;
    const row = rows[Math.floor(y / ROW)];
    return row ? { row, fraction: (y % ROW) / ROW } : null;
  };

  const onRowPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (drag === null || drag.pointer !== event.pointerId) {
      return;
    }
    const moved = Math.hypot(event.clientX - drag.start[0], event.clientY - drag.start[1]);
    if (!drag.active && moved < 5) {
      return;
    }
    const inList = list.current?.getBoundingClientRect();
    let over: Drag["over"] = null;
    if (inList && event.clientX >= inList.left && event.clientX <= inList.right && !readOnly) {
      const target = rowAt(event.clientY);
      if (target) {
        over = { guid: target.row.item.guid, place: dropPlace(target.row.item, target.fraction) };
      }
      // Auto-scroll near the edges (FR-UI-1390).
      const el = list.current;
      if (el && event.clientY < inList.top + ROW) {
        el.scrollTop -= ROW / 2;
      } else if (el && event.clientY > inList.bottom - ROW) {
        el.scrollTop += ROW / 2;
      }
    }
    setDrag({ ...drag, active: true, x: event.clientX, y: event.clientY, over });
  };

  const onRowPointerUp = async (event: PointerEvent<HTMLDivElement>, row: Row) => {
    const d = drag;
    setDrag(null);
    if (d === null || d.pointer !== event.pointerId) {
      return;
    }
    if (!d.active) {
      // A click on a selected row in a multiple selection keeps only it.
      if (!event.ctrlKey && !event.shiftKey && selected.length > 1) {
        choose([row.item.guid], row.item.guid);
        setAnchor(row.item.guid);
      }
      return;
    }
    if (d.over === null) {
      const placeable = d.items.filter((i) => i.kind === "element" || i.kind === "package");
      if (
        placeable.length > 0 &&
        props.onDropOnDiagram(placeable, event.clientX, event.clientY, event.ctrlKey)
      ) {
        return;
      }
      return;
    }
    const target = rows[index.get(d.over.guid) ?? -1];
    if (target === undefined) {
      return;
    }
    const ancestors = await projectApi.ancestors(target.item.guid).catch(() => []);
    for (const item of d.items) {
      if (item.kind === "attribute" || item.kind === "operation") {
        if (d.over.place !== "into" || target.item.kind !== "element") {
          props.say("Drop attributes and operations onto an element to move them there.");
          continue;
        }
      }
      const destination = dropDestination(rows, item, target, d.over.place, ancestors);
      if (destination === null) {
        props.say(`"${item.name}" cannot be ${event.ctrlKey ? "copied" : "moved"} there.`);
        continue;
      }
      if (event.ctrlKey && item.kind === "element") {
        // Ctrl while dropping copies the element with its features.
        await props.run({ op: "copyInBrowser", item: item.guid, parent: destination.parent });
        continue;
      }
      await props.run({
        op: "moveInBrowser",
        item: item.guid,
        parent: destination.parent,
        position: destination.position,
      });
    }
  };

  // ---- Rendering ---------------------------------------------------------

  const first = Math.max(0, Math.floor(scroll.top / ROW) - OVERSCAN);
  const last = Math.min(rows.length, Math.ceil((scroll.top + scroll.height) / ROW) + OVERSCAN);
  const visible = rows.slice(first, last);
  const focusId = focus !== null && index.has(focus) ? `browser-${focus}` : undefined;

  return (
    <div className="browser">
      <div className="browser__filter">
        <SearchIcon />
        <input
          type="search"
          className="browser__filter-input"
          placeholder="Filter by name"
          aria-label="Filter the Browser by name"
          value={filter}
          onChange={(event) => setFilter(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape" && filter !== "") {
              event.preventDefault();
              event.stopPropagation();
              setFilter("");
            } else if (event.key === "ArrowDown") {
              event.preventDefault();
              list.current?.focus();
            }
          }}
        />
      </div>
      {error !== null ? (
        <p className="panel__note panel__note--error" role="alert">
          {error}
        </p>
      ) : null}
      <div
        ref={list}
        className={`browser__list${drag?.active ? " is-dragging" : ""}`}
        role="tree"
        aria-label="Project"
        aria-multiselectable="true"
        aria-activedescendant={focusId}
        tabIndex={0}
        onKeyDown={onKeyDown}
        onFocus={() => {
          if (focus === null && rows[0]) {
            setFocus(rows[0].item.guid);
          }
        }}
        onScroll={(event) =>
          setScroll({
            top: event.currentTarget.scrollTop,
            height: event.currentTarget.clientHeight,
          })
        }
      >
        <div className="browser__spacer" style={{ height: rows.length * ROW }}>
          {visible.map((row, i) => {
            const item = row.item;
            const isSelected = selected.includes(item.guid);
            const dropping = drag?.active && drag.over?.guid === item.guid ? drag.over.place : null;
            return (
              <div
                key={item.guid}
                id={`browser-${item.guid}`}
                role="treeitem"
                tabIndex={-1}
                aria-level={row.depth + 1}
                aria-selected={isSelected}
                aria-expanded={hasChildren(item) ? row.expanded : undefined}
                className={[
                  "browser__row",
                  isSelected ? "is-selected" : "",
                  focus === item.guid ? "is-focused" : "",
                  props.activeDiagram === `project:${item.guid}` ? "is-active" : "",
                  dropping ? `is-drop-${dropping}` : "",
                  matches?.has(item.guid) &&
                  filter.trim() !== "" &&
                  item.name.toLowerCase().includes(filter.trim().toLowerCase())
                    ? "is-match"
                    : "",
                ].join(" ")}
                style={{ top: (first + i) * ROW, paddingLeft: 6 + row.depth * 14 }}
                onPointerDown={(event) => onRowPointerDown(event, row)}
                onPointerMove={onRowPointerMove}
                onPointerUp={(event) => onRowPointerUp(event, row)}
                onPointerCancel={() => setDrag(null)}
                onDoubleClick={() => activate(row)}
                onContextMenu={(event) => {
                  event.preventDefault();
                  if (!selected.includes(item.guid)) {
                    choose([item.guid], item.guid);
                    setAnchor(item.guid);
                  }
                  setMenu({ x: event.clientX, y: event.clientY, entries: menuFor(row) });
                }}
              >
                <button
                  type="button"
                  className="browser__twisty"
                  tabIndex={-1}
                  aria-hidden="true"
                  data-open={row.expanded}
                  style={{ visibility: hasChildren(item) ? "visible" : "hidden" }}
                  onPointerDown={(event) => {
                    event.stopPropagation();
                    expand(item.guid, !row.expanded);
                  }}
                >
                  <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true">
                    <path
                      d="M3.5 2L6.5 5L3.5 8"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.3"
                    />
                  </svg>
                </button>
                <ModelIcon
                  type={
                    item.kind === "attribute" ||
                    item.kind === "operation" ||
                    item.kind === "diagram"
                      ? item.kind
                      : item.typeName
                  }
                />
                {renaming === item.guid ? (
                  <RenameField item={item} onDone={(value) => commitRename(item, value)} />
                ) : (
                  <span className="browser__name">
                    {item.stereotype !== "" && item.kind !== "diagram" ? (
                      <span className="browser__stereo">«{item.stereotype}» </span>
                    ) : null}
                    {item.name || <span className="browser__unnamed">(unnamed)</span>}
                    {item.kind === "attribute" && item.typeName !== "" ? (
                      <span className="browser__type">: {item.typeName}</span>
                    ) : null}
                    {item.kind === "operation" ? (
                      <span className="browser__type">
                        (){item.typeName !== "" ? `: ${item.typeName}` : ""}
                      </span>
                    ) : null}
                  </span>
                )}
                {row.loading ? <span className="browser__loading" aria-hidden="true" /> : null}
              </div>
            );
          })}
        </div>
        {rows.length === 0 && matches !== null ? (
          <p className="panel__note">No names contain "{filter.trim()}".</p>
        ) : null}
      </div>
      {drag?.active ? (
        <div className="drag-ghost" style={{ left: drag.x + 12, top: drag.y + 8 }}>
          <ModelIcon type={drag.items[0]?.typeName ?? "element"} />
          {drag.items.length === 1 ? drag.items[0]?.name : `${drag.items.length} items`}
        </div>
      ) : null}
      {menu !== null ? (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          entries={menu.entries}
          label="Browser"
          onClose={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}

function RenameField({ item, onDone }: { item: TreeItem; onDone: (value: string | null) => void }) {
  const input = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, []);
  const finish = (value: string | null) => {
    if (!done.current) {
      done.current = true;
      onDone(value);
    }
  };
  return (
    <input
      ref={input}
      className="browser__rename"
      aria-label={`Rename ${item.name}`}
      defaultValue={item.name}
      spellCheck={false}
      onPointerDown={(event) => event.stopPropagation()}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === "Enter") {
          event.preventDefault();
          finish(event.currentTarget.value);
        } else if (event.key === "Escape") {
          event.preventDefault();
          finish(null);
        }
      }}
      onBlur={(event) => finish(event.currentTarget.value)}
    />
  );
}
