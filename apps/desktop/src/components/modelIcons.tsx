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
  // Composite structure.
  part: {
    family: "structure",
    draw: (
      <>
        <rect x="2.5" y="2.5" width="11" height="11" rx="1" />
        <rect x="5" y="5.5" width="6" height="5" fill={fill} />
      </>
    ),
  },
  port: {
    family: "structure",
    draw: (
      <>
        <path d="M5.5 2.5H13.5V13.5H5.5" />
        <rect x="3" y="6.5" width="5" height="3" fill={fill} />
      </>
    ),
  },
  collaboration: {
    family: "structure",
    draw: <ellipse cx="8" cy="8" rx="5.75" ry="4.25" strokeDasharray="2 1.5" fill={fill} />,
  },
  collaboration_use: {
    family: "structure",
    draw: (
      <>
        <ellipse cx="8" cy="8" rx="5.75" ry="4.25" strokeDasharray="2 1.5" />
        <path d="M5.5 8H10.5" />
      </>
    ),
  },
  // Activities.
  activity: {
    family: "behavior",
    draw: (
      <>
        <rect x="2" y="3" width="12" height="10" rx="3" fill={fill} />
        <path d="M5 8H11" />
      </>
    ),
  },
  action: {
    family: "behavior",
    draw: <rect x="2" y="4" width="12" height="8" rx="3" fill={fill} />,
  },
  partition: {
    family: "behavior",
    draw: (
      <>
        <rect x="2.5" y="2.5" width="11" height="11" />
        <path d="M2.5 5.5H13.5M8 5.5V13.5" />
      </>
    ),
  },
  object_node: {
    family: "behavior",
    draw: (
      <>
        <rect x="2.5" y="4" width="11" height="8" fill={fill} />
        <path d="M5 8H11" />
      </>
    ),
  },
  central_buffer: {
    family: "behavior",
    draw: (
      <>
        <rect x="2.5" y="4" width="11" height="8" fill={fill} />
        <path d="M5 6.5H11M5 9.5H11" />
      </>
    ),
  },
  datastore: {
    family: "behavior",
    draw: (
      <>
        <path d="M3 4.5V11.5C3 12.6 5.2 13.5 8 13.5S13 12.6 13 11.5V4.5" fill={fill} />
        <ellipse cx="8" cy="4.5" rx="5" ry="2" />
      </>
    ),
  },
  decision: {
    family: "behavior",
    draw: <path d="M8 2.5L13.5 8L8 13.5L2.5 8Z" fill={fill} />,
  },
  merge: {
    family: "behavior",
    draw: (
      <>
        <path d="M8 2.5L13.5 8L8 13.5L2.5 8Z" />
        <path d="M5.5 8H10.5" />
      </>
    ),
  },
  send: {
    family: "behavior",
    draw: <path d="M2.5 4.5H10L13.5 8L10 11.5H2.5Z" fill={fill} />,
  },
  receive: {
    family: "behavior",
    draw: <path d="M2.5 4.5H13.5V11.5H2.5L6 8Z" fill={fill} />,
  },
  initial: {
    family: "behavior",
    draw: <circle cx="8" cy="8" r="4.5" fill="currentColor" />,
  },
  final: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="8" r="5.5" />
        <circle cx="8" cy="8" r="3" fill="currentColor" />
      </>
    ),
  },
  flow_final: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="8" r="5.5" />
        <path d="M4.1 4.1L11.9 11.9M11.9 4.1L4.1 11.9" />
      </>
    ),
  },
  region: {
    family: "behavior",
    draw: <rect x="2.5" y="3" width="11" height="10" rx="2.5" strokeDasharray="2 1.5" />,
  },
  fork_join: {
    family: "behavior",
    draw: <rect x="2.5" y="6.75" width="11" height="2.5" fill="currentColor" />,
  },
  // State machines.
  state: {
    family: "behavior",
    draw: (
      <>
        <rect x="2.5" y="3" width="11" height="10" rx="3" fill={fill} />
        <path d="M2.5 6.5H13.5" />
      </>
    ),
  },
  state_machine: {
    family: "behavior",
    draw: (
      <>
        <rect x="2" y="2.5" width="12" height="11" rx="3" fill={fill} />
        <circle cx="5.5" cy="9" r="1.25" fill="currentColor" />
        <rect x="8" y="7.25" width="4" height="3.5" rx="1" />
      </>
    ),
  },
  history: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="8" r="5.5" fill={fill} />
        <path d="M6 5V11M10 5V11M6 8H10" />
      </>
    ),
  },
  synch: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="8" r="5.5" />
        <path d="M6 5.5L6.6 10.5M8 5.5L8 10.5" />
      </>
    ),
  },
  choice: {
    family: "behavior",
    draw: <path d="M8 3L13 8L8 13L3 8Z" />,
  },
  junction: {
    family: "behavior",
    draw: <circle cx="8" cy="8" r="3.25" fill="currentColor" />,
  },
  entry: {
    family: "behavior",
    draw: <circle cx="8" cy="8" r="4.25" fill={fill} />,
  },
  exit: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="8" r="4.25" fill={fill} />
        <path d="M5.5 5.5L10.5 10.5M10.5 5.5L5.5 10.5" />
      </>
    ),
  },
  terminate: {
    family: "behavior",
    draw: <path d="M3.5 3.5L12.5 12.5M12.5 3.5L3.5 12.5" />,
  },
  // Interactions.
  lifeline: {
    family: "behavior",
    draw: (
      <>
        <rect x="3.5" y="2" width="9" height="4.5" rx="0.5" fill={fill} />
        <path d="M8 6.5V14" strokeDasharray="1.5 1.5" />
      </>
    ),
  },
  lifeline_boundary: {
    family: "behavior",
    draw: (
      <>
        <circle cx="9.5" cy="4.5" r="2.5" fill={fill} />
        <path d="M3 2V7M3 4.5H7M9.5 7V14" />
      </>
    ),
  },
  lifeline_control: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="5" r="3" fill={fill} />
        <path d="M8.5 1.25L7 2L8.5 2.9M8 8V14" />
      </>
    ),
  },
  lifeline_entity: {
    family: "behavior",
    draw: (
      <>
        <circle cx="8" cy="4.5" r="2.75" fill={fill} />
        <path d="M5 7.75H11M8 7.75V14" />
      </>
    ),
  },
  fragment: {
    family: "behavior",
    draw: (
      <>
        <rect x="2" y="2.5" width="12" height="11" />
        <path d="M2 6H6.5L7.5 5V2.5M2 9.5H14" />
      </>
    ),
  },
  interaction_use: {
    family: "behavior",
    draw: (
      <>
        <rect x="2" y="4" width="12" height="8" fill={fill} />
        <path d="M2 7H5.5L6.5 6V4" />
      </>
    ),
  },
  interaction: {
    family: "behavior",
    draw: (
      <>
        <rect x="2" y="2.5" width="12" height="11" fill={fill} />
        <path d="M2 6H6.5L7.5 5V2.5M5 9H11M9 7.5L11 9L9 10.5" />
      </>
    ),
  },
  endpoint: {
    family: "behavior",
    draw: <circle cx="8" cy="8" r="3.75" fill="currentColor" />,
  },
  continuation: {
    family: "behavior",
    draw: <rect x="2" y="5" width="12" height="6" rx="3" fill={fill} />,
  },
  state_lifeline: {
    family: "behavior",
    draw: (
      <>
        <rect x="1.5" y="2.5" width="13" height="11" />
        <path d="M4 10.5H7V5.5H10.5V10.5H12.5" />
      </>
    ),
  },
  value_lifeline: {
    family: "behavior",
    draw: (
      <>
        <rect x="1.5" y="2.5" width="13" height="11" />
        <path d="M3.5 6.5H6.5L8.5 9.5H12.5M3.5 9.5H6.5L8.5 6.5H12.5" />
      </>
    ),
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
  control_flow: {
    family: "relation",
    draw: <path d="M2.5 13.5C6 13.5 8 11 8 8S10 2.5 13.5 2.5M10 1.5L13.5 2.5L11 5" />,
  },
  object_flow: {
    family: "relation",
    draw: (
      <path
        d="M2.5 13.5C6 13.5 8 11 8 8S10 2.5 13.5 2.5M10 1.5L13.5 2.5L11 5"
        strokeDasharray="2 1.5"
      />
    ),
  },
  interrupt_flow: {
    family: "relation",
    draw: <path d="M2.5 13.5L7 9.5L8.5 11L13.5 2.5M10 3L13.5 2.5L13.5 6" />,
  },
  transition: {
    family: "relation",
    draw: <path d="M2.5 12C4 6 9 3.5 13.5 3.5M10.5 1.5L13.5 3.5L10.5 5.5" />,
  },
  message: {
    family: "relation",
    draw: <path d="M2.5 8H13.5M10 5L13.5 8L10 11" />,
  },
  communication_message: {
    family: "relation",
    draw: <path d="M2.5 11.5H13.5M6.5 7H11.5M9.5 5L11.5 7L9.5 9" />,
  },
  connector: { family: "relation", draw: <path d="M2.5 8H13.5" /> },
  assembly: {
    family: "relation",
    draw: (
      <>
        <path d="M2.5 8H6.25M10.5 8H13.5" />
        <circle cx="8.5" cy="8" r="1.75" />
        <path d="M7.25 4.75A3.25 3.25 0 0 0 7.25 11.25" />
      </>
    ),
  },
  role_binding: {
    family: "relation",
    draw: <path d="M2.5 13.5L13.5 2.5M3 7H7" strokeDasharray="2 1.5" />,
  },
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
  represents: "dependency",
  occurrence: "dependency",
  activity_initial: "initial",
  activity_final: "final",
  object_boundary: "lifeline_boundary",
  object_control: "lifeline_control",
  object_entity: "lifeline_entity",
  // Stored type names, for the Browser.
  activitypartition: "partition",
  objectnode: "object_node",
  centralbuffernode: "central_buffer",
  mergenode: "merge",
  synchronization: "fork_join",
  interruptibleactivityregion: "region",
  statemachine: "state_machine",
  statenode: "initial",
  entrypoint: "entry",
  exitpoint: "exit",
  sequence: "lifeline",
  interactionfragment: "fragment",
  interactionoccurrence: "interaction_use",
  interactionstate: "continuation",
  messageendpoint: "endpoint",
  timeline: "state_lifeline",
  collaborationoccurrence: "collaboration_use",
  controlflow: "control_flow",
  objectflow: "object_flow",
  interruptflow: "interrupt_flow",
  stateflow: "transition",
  rolebinding: "role_binding",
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
