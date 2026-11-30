// Latency probes of the diagram view, read by the performance measurement
// (`e2e/perf.mjs`, docs/research/desktop-performance.md). Recording is a
// few number writes per frame, so the probes stay in release builds and
// measure what users get.
//
// - `input`: a pointer or wheel event's time stamp to the end of the
//   animation frame that painted its effect (direct manipulation).
// - `command`: an edit sent to the session to the frame that painted the
//   new rendering (command round trip).
// - `open`: a diagram tab asked for its rendering to its first paint.

/** Samples kept per probe; older ones are dropped. */
const CAPACITY = 2000;

const samples = new Map<string, number[]>();
let inputSince: number | null = null;
let commandSince: { name: string; at: number } | null = null;
let openSince: number | null = null;

function record(probe: string, ms: number): void {
  let list = samples.get(probe);
  if (list === undefined) {
    list = [];
    samples.set(probe, list);
  }
  list.push(ms);
  if (list.length > CAPACITY) {
    list.shift();
  }
}

/** An input event that will change the picture; `at` is its time stamp. */
export function inputEvent(at: number): void {
  inputSince ??= at;
}

/** An edit was sent to the session. */
export function commandSent(name: string): void {
  commandSince = { name, at: performance.now() };
}

/** The session reported a change; `stage` names the step of a round trip. */
export function commandStage(stage: string): void {
  if (commandSince !== null) {
    record(`stage:${stage}`, performance.now() - commandSince.at);
  }
}

/** A diagram view asked for a diagram it has not shown yet. */
export function openRequested(): void {
  openSince = performance.now();
}

/** A frame was painted; `rendering` when it showed a new rendering. */
export function framePainted(rendering: boolean): void {
  const now = performance.now();
  if (inputSince !== null) {
    record("input", now - inputSince);
    inputSince = null;
  }
  if (!rendering) {
    return;
  }
  if (openSince !== null) {
    record("open", now - openSince);
    openSince = null;
  }
  if (commandSince !== null) {
    record(`command:${commandSince.name}`, now - commandSince.at);
    record("command", now - commandSince.at);
    commandSince = null;
  }
}

/** Records a measured duration under a probe name. */
export function measured(probe: string, ms: number): void {
  record(probe, ms);
}

/** Every probe's samples, and a way to clear them, for the measurement. */
declare global {
  interface Window {
    __oaPerf?: { take: () => Record<string, number[]> };
  }
}

if (typeof window !== "undefined") {
  window.__oaPerf = {
    take: () => {
      const out = Object.fromEntries(samples);
      samples.clear();
      return out;
    },
  };
}
