// A vertical splitter between a side region and the editor area
// (FR-UI-1358 to FR-UI-1362): drag to resize, drag far to collapse, double
// click to reset, arrow keys move it by 10 pixels and Shift+arrow by 50.

import { type KeyboardEvent, type PointerEvent, useRef } from "react";
import { PANEL_MAX, PANEL_MIN } from "../shell/layout";

interface Props {
  /** Accessible name, for example "Resize Browser". */
  label: string;
  /** Width of the region the splitter sizes. */
  width: number;
  /** The region lies to the left (`start`) or right (`end`) of the splitter. */
  side: "start" | "end";
  onResize: (width: number) => void;
  onReset: () => void;
}

export function Splitter({ label, width, side, onResize, onReset }: Props) {
  const start = useRef<{ pointer: number; x: number; width: number } | null>(null);
  // Moving the pointer right widens a region on the left and narrows one on the right.
  const sign = side === "start" ? 1 : -1;

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) {
      return;
    }
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    start.current = { pointer: event.pointerId, x: event.clientX, width };
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const from = start.current;
    if (from === null || from.pointer !== event.pointerId) {
      return;
    }
    onResize(from.width + sign * (event.clientX - from.x));
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    if (start.current?.pointer === event.pointerId) {
      start.current = null;
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? 50 : 10;
    const direction = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (direction !== undefined) {
      event.preventDefault();
      onResize(Math.max(PANEL_MIN, width + sign * direction * step));
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      onResize(event.key === "Home" ? PANEL_MIN : PANEL_MAX);
    } else if (event.key === "Enter") {
      event.preventDefault();
      onReset();
    }
  };

  return (
    // biome-ignore lint/a11y/useSemanticElements: an <hr> cannot take focus or pointer drags; a focusable separator is the ARIA splitter pattern.
    <div
      className={`splitter splitter--${side}`}
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      aria-valuenow={width}
      aria-valuemin={PANEL_MIN}
      aria-valuemax={PANEL_MAX}
      tabIndex={0}
      title={`${label}: drag, or double click for the default width`}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      onDoubleClick={onReset}
      onKeyDown={onKeyDown}
    />
  );
}
