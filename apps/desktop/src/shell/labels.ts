// Display names of diagram kinds and visual profiles.

import type { VisualProfile } from "../bindings/diagram";

const KINDS: Readonly<Record<string, string>> = {
  class: "Class diagram",
  pkg: "Package diagram",
  cmp: "Component diagram",
  uc: "Use case diagram",
  deploy: "Deployment diagram",
  obj: "Object diagram",
  act: "Activity diagram",
  sd: "Sequence diagram",
  stm: "State machine diagram",
};

/** The name of a diagram kind abbreviation such as `class`. */
export function kindLabel(kind: string | null): string {
  if (kind === null || kind === "") {
    return "Diagram";
  }
  return KINDS[kind] ?? `${kind} diagram`;
}

/** The visual profiles with their names, in code order. */
export const PROFILES: ReadonlyArray<{ id: VisualProfile; name: string }> = [
  { id: "EA", name: "Enterprise Architect" },
  { id: "VP-A", name: "Classic" },
  { id: "VP-B", name: "Group style" },
  { id: "VP-C", name: "Grey line" },
  { id: "VP-D", name: "Flat" },
];

/** "Classic (VP-A)", or "Enterprise Architect" for its own look. */
export function profileLabel(profile: VisualProfile): string {
  const name = PROFILES.find((p) => p.id === profile)?.name ?? profile;
  return profile === "EA" ? name : `${name} (${profile})`;
}
