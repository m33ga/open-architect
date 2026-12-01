// Original icons of model items for the Browser and the Toolbox (D-13,
// FR-UI-1612): a 16 pixel grid, 1.25 pixel strokes in the current text
// colour and one accent fill per family, so a type is recognised by shape
// first and colour second. Nothing here is taken from the baseline.

import type { ReactNode } from "react";

/** Accent families: structure, behaviour, deployment, annotation, link. */
type Family =
  | "structure"
  | "behavior"
  | "deploy"
  | "note"
  | "package"
  | "diagram"
  | "relation"
  | "feature";

function Glyph({ family, children }: { family: Family; children: ReactNode }) {
  return (
    <svg
      className={`model-icon model-icon--${family}`}
      viewBox="0 0 16 16"
      width={16}
      height={16}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.25"
      strokeLinejoin="round"
      strokeLinecap="round"
      aria-hidden="true"
      focusable="false"
    >
      {children}
    </svg>
  );
}

const fill = "var(--icon-fill)";

const SHAPES: Readonly<Record<string, { family: Family; draw: ReactNode }>> = {
  package: {
    family: "package",
    draw: (
      <>
        <path d="M2.5 5.5V13.5H13.5V5.5H8L7 3.5H2.5V5.5Z" fill={fill} />
        <path d="M2.5 5.5H8" />
      </>
    ),
  },
  class: {
    family: "structure",
    draw: (
      <>
        <rect x="2.5" y="2.5" width="11" height="11" rx="1" fill={fill} />
        <path d="M2.5 6.5H13.5M2.5 10H13.5" />
      </>
    ),
  },
  interface: {
    family: "structure",
    draw: (
      <>
        <circle cx="8" cy="5.5" r="3" fill={fill} />
        <path d="M8 8.5V13.5" />
      </>
    ),
  },
  enumeration: {
    family: "structure",
    draw: (
      <>
        <rect x="2.5" y="2.5" width="11" height="11" rx="1" fill={fill} />
        <path d="M2.5 6.5H13.5M5 9H11M5 11.2H9" />
      </>
    ),
  },
  data_type: {
    family: "structure",
    draw: (
      <>
        <rect x="2.5" y="3.5" width="11" height="9" rx="1" fill={fill} />
        <path d="M5.5 8H10.5" />
      </>
    ),
  },
  primitive: {
    family: "structure",
    draw: (
      <>
        <rect x="3.5" y="3.5" width="9" height="9" rx="1" fill={fill} />
        <path d="M8 6V10" />
      </>
    ),
  },
  signal: {
    family: "behavior",
    draw: <path d="M2.5 4.5H10.5L13.5 8L10.5 11.5H2.5Z" fill={fill} />,
  },
  object: {
    family: "structure",
    draw: (
      <>
        <rect x="2.5" y="3.5" width="11" height="9" rx="1" fill={fill} />
        <path d="M5 7H11" />
      </>
    ),
  },
  actor: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="4" r="1.75" fill={fill} />
        <path d="M8 5.75V10M4.5 7.5H11.5M8 10L5.5 13.5M8 10L10.5 13.5" />
      </>
    ),
  },
  use_case: {
    family: "behavior",
    draw: <ellipse cx="8" cy="8" rx="5.75" ry="3.75" fill={fill} />,
  },
  boundary: {
    family: "behavior",
    draw: <rect x="2.5" y="2.5" width="11" height="11" rx="1.5" strokeDasharray="2 1.5" />,
  },
  component: {
    family: "deploy",
    draw: (
      <>
        <rect x="4" y="2.5" width="9.5" height="11" rx="1" fill={fill} />
        <rect x="2.5" y="5" width="3" height="2" fill="var(--color-surface)" />
        <rect x="2.5" y="9" width="3" height="2" fill="var(--color-surface)" />
      </>
    ),
  },
  node: {
    family: "deploy",
    draw: (
      <>
        <path d="M2.5 5.5H10.5V13.5H2.5Z" fill={fill} />
        <path d="M2.5 5.5L5 3H13V11L10.5 13.5M10.5 5.5L13 3" />
      </>
    ),
  },
  device: {
    family: "deploy",
    draw: (
      <>
        <rect x="2.5" y="3" width="11" height="8" rx="1" fill={fill} />
        <path d="M6 13.5H10M8 11V13.5" />
      </>
    ),
  },
  execution_environment: {
    family: "deploy",
    draw: (
      <>
        <path d="M2.5 5.5H10.5V13.5H2.5Z" fill={fill} />
        <path d="M2.5 5.5L5 3H13V11L10.5 13.5M10.5 5.5L13 3M5 9.5H8" />
      </>
    ),
  },
  artifact: {
    family: "deploy",
    draw: (
      <>
        <path d="M3.5 2.5H9.5L12.5 5.5V13.5H3.5Z" fill={fill} />
        <path d="M9.5 2.5V5.5H12.5" />
      </>
    ),
  },
  requirement: {
    family: "note",
    draw: (
      <>
        <rect x="2.5" y="2.5" width="11" height="11" rx="1" fill={fill} />
        <path d="M5 6H11M5 8.5H11M5 11H8.5" />
      </>
    ),
  },
  note: {
    family: "note",
    draw: (
      <>
        <path d="M2.5 2.5H10L13.5 6V13.5H2.5Z" fill={fill} />
        <path d="M10 2.5V6H13.5" />
      </>
    ),
  },
  constraint: {
    family: "note",
    draw: (
      <path d="M6 3C4.5 3 4.5 4.5 4.5 6S3 8 3 8S4.5 8 4.5 10S4.5 13 6 13M10 3C11.5 3 11.5 4.5 11.5 6S13 8 13 8S11.5 8 11.5 10S11.5 13 10 13" />
    ),
  },
  text: {
    family: "note",
    draw: <path d="M4 4H12M8 4V13" />,
  },
  diagram: {
    family: "diagram",
    draw: (
      <>
        <rect x="2" y="2.5" width="12" height="11" rx="1.5" fill={fill} />
        <rect x="4" y="5" width="3.5" height="2.5" fill="var(--color-surface)" />
        <rect x="8.5" y="9" width="3.5" height="2.5" fill="var(--color-surface)" />
        <path d="M7.5 6.25H10.25V9" />
      </>
    ),
  },
  attribute: {
    family: "feature",
    draw: <rect x="5" y="5" width="6" height="6" rx="1" fill={fill} />,
  },
  operation: {
    family: "feature",
    draw: <path d="M4.5 8L8 4.5L11.5 8L8 11.5Z" fill={fill} />,
  },
  element: {
    family: "structure",
    draw: <rect x="3" y="3" width="10" height="10" rx="1" fill={fill} />,
  },
  // Connector tools.
  association: { family: "relation", draw: <path d="M2.5 13.5L13.5 2.5" /> },
  directed_association: {
    family: "relation",
    draw: <path d="M2.5 13.5L13.5 2.5M8.5 2.5H13.5V7.5" />,
  },
  aggregation: {
    family: "relation",
    draw: <path d="M2.5 13.5L9 7M9 7L9.5 3.5L13 3L12.5 6.5Z" />,
  },
  composition: {
    family: "relation",
    draw: <path d="M2.5 13.5L9 7M9 7L9.5 3.5L13 3L12.5 6.5Z" fill="currentColor" />,
  },
  generalization: {
    family: "relation",
    draw: <path d="M8 14V7M4 7H12L8 2Z" />,
  },
  realization: {
    family: "relation",
    draw: <path d="M8 14V7M4 7H12L8 2Z" strokeDasharray="2 1.5" />,
  },
  dependency: {
    family: "relation",
    draw: <path d="M2.5 13.5L13.5 2.5M8.5 2.5H13.5V7.5" strokeDasharray="2 1.5" />,
  },
  usage: {
    family: "relation",
    draw: <path d="M2.5 13.5L13.5 2.5M8.5 2.5H13.5V7.5M3 6.5H7" strokeDasharray="2 1.5" />,
  },
  nesting: {
    family: "relation",
    draw: (
      <>
        <path d="M2.5 13.5L9 7" />
        <circle cx="11" cy="5" r="2.75" />
        <path d="M11 2.25V7.75M8.25 5H13.75" />
      </>
    ),
  },
  trace: {
    family: "relation",
    draw: <path d="M2.5 13.5L13.5 2.5M8.5 2.5H13.5V7.5M3 4H7" strokeDasharray="2 1.5" />,
  },
  note_link: { family: "relation", draw: <path d="M2.5 13.5L13.5 2.5" strokeDasharray="1 2" /> },
};

const ALIASES: Readonly<Record<string, string>> = {
  primitivetype: "primitive",
  datatype: "data_type",
  usecase: "use_case",
  executionenvironment: "execution_environment",
  realisation: "realization",
  package_import: "dependency",
  package_merge: "dependency",
  use: "association",
  include: "dependency",
  extend: "dependency",
  information_flow: "dependency",
  abstraction: "dependency",
  substitution: "dependency",
  delegate: "directed_association",
  communication_path: "association",
  deploy: "dependency",
  manifest: "dependency",
};

/** The icon key of a stored type name or a Toolbox icon key. */
export function iconKey(name: string): string {
  const key = name.toLowerCase().replace(/\s+/g, "_");
  if (SHAPES[key] !== undefined) {
    return key;
  }
  return ALIASES[key] ?? ALIASES[key.replace(/_/g, "")] ?? "element";
}

/** The icon of a model item or tool. */
export function ModelIcon({ type }: { type: string }) {
  const shape = SHAPES[iconKey(type)] ?? SHAPES["element"];
  if (shape === undefined) {
    return null;
  }
  return <Glyph family={shape.family}>{shape.draw}</Glyph>;
}
