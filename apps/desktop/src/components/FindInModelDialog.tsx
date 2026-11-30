// Find in Model: searches the names of the open project's packages,
// elements, features and diagrams, and opens a diagram or shows an item in
// the Browser. The search runs in the repository (the Browser filter's
// query), so it covers the whole model whatever is loaded in the Browser.

import { useEffect, useId, useRef, useState } from "react";
import type { TreeMatch } from "../bindings/project";
import { errorMessage, projectApi } from "../bridge";
import { Dialog } from "./Dialog";
import { ModelIcon } from "./modelIcons";

interface Props {
  /** Shows a diagram. */
  onOpenDiagram: (match: TreeMatch) => void;
  /** Shows any other item in the Browser. */
  onLocate: (match: TreeMatch) => void;
  onClose: () => void;
}

/** Waits this long after typing before searching. */
const DELAY = 150;

export function FindInModelDialog({ onOpenDiagram, onLocate, onClose }: Props) {
  const [text, setText] = useState("");
  const [results, setResults] = useState<TreeMatch[]>([]);
  const [active, setActive] = useState(0);
  const [state, setState] = useState<"idle" | "searching" | "done" | string>("idle");
  const id = useId();
  const list = useRef<HTMLUListElement>(null);

  useEffect(() => {
    const query = text.trim();
    if (query === "") {
      setResults([]);
      setState("idle");
      return;
    }
    let live = true;
    setState("searching");
    const timer = window.setTimeout(() => {
      projectApi
        .filter(query)
        .then((found) => {
          if (live) {
            setResults(found);
            setActive(0);
            setState("done");
          }
        })
        .catch((e: unknown) => live && setState(errorMessage(e)));
    }, DELAY);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [text]);

  useEffect(() => {
    list.current?.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: "nearest" });
  }, [active]);

  const choose = (match: TreeMatch | undefined) => {
    if (match === undefined) {
      return;
    }
    onClose();
    if (match.item.kind === "diagram") {
      onOpenDiagram(match);
    } else {
      onLocate(match);
    }
  };

  return (
    <Dialog label="Find in Model" className="dialog--form dialog--find" onClose={onClose}>
      <h2 className="dialog__title">Find in Model</h2>
      <input
        id={id}
        className="input"
        aria-label="Name contains"
        placeholder="Name contains"
        value={text}
        spellCheck={false}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "ArrowDown") {
            event.preventDefault();
            setActive((a) => Math.min(results.length - 1, a + 1));
          } else if (event.key === "ArrowUp") {
            event.preventDefault();
            setActive((a) => Math.max(0, a - 1));
          } else if (event.key === "Enter") {
            event.preventDefault();
            choose(results[active]);
          }
        }}
      />
      <p className="dialog__hint" role="status">
        {state === "idle"
          ? "Type part of a name. Enter opens a diagram or shows the item in the Browser."
          : state === "searching"
            ? "Searching..."
            : state === "done"
              ? results.length === 0
                ? `No names contain "${text.trim()}".`
                : `${results.length} ${results.length === 1 ? "match" : "matches"}${results.length >= 500 ? " (the first 500)" : ""}.`
              : state}
      </p>
      {results.length > 0 ? (
        <ul ref={list} className="find-results" aria-label="Matches">
          {results.map((match, i) => (
            <li key={match.item.guid} data-index={i}>
              <button
                type="button"
                tabIndex={-1}
                aria-current={i === active ? "true" : undefined}
                className={`find-results__item${i === active ? " is-active" : ""}`}
                onClick={() => setActive(i)}
                onDoubleClick={() => choose(match)}
              >
                <ModelIcon
                  type={
                    ["attribute", "operation", "diagram"].includes(match.item.kind)
                      ? match.item.kind
                      : match.item.typeName
                  }
                />
                <span className="find-results__name">{match.item.name || "(unnamed)"}</span>
                <span className="find-results__type">{match.item.typeName}</span>
              </button>
            </li>
          ))}
        </ul>
      ) : null}
    </Dialog>
  );
}
