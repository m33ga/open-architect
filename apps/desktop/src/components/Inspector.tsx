// The inspector (FR-UI-1415, FR-UI-1418): properties of the selection in a
// project, edited in place, and the view settings of a sample diagram.
// Edits apply at once, without an OK button.

import { type ReactNode, useId } from "react";
import type { DiagramSummary, VisualProfile } from "../bindings/diagram";
import type { EditOp, EditResult } from "../bindings/edit";
import { useLoadedDiagram } from "../canvas/useLoadedDiagram";
import { type InspectTarget, ProjectInspector } from "../inspector/Inspector";
import { kindLabel, PROFILES, profileLabel } from "../shell/labels";
import type { EditorTab } from "../shell/workspace";
import { DiagramIcon } from "./icons";

interface Props {
  tab: EditorTab | null;
  /** The sample diagram's catalogue entry, for counts and its own profile. */
  summary: DiagramSummary | null;
  onProfile: (profile: VisualProfile | null) => void;
  /** A project is open. */
  project: boolean;
  target: InspectTarget | null;
  revision: number;
  readOnly: boolean;
  run: (op: EditOp) => Promise<EditResult | null>;
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="field">
      <dt className="field__label">{label}</dt>
      <dd className="field__value">{children}</dd>
    </div>
  );
}

/** How the active tab draws its diagram: the visual profile override. */
function ViewSection({
  tab,
  summary,
  onProfile,
}: Pick<Props, "summary" | "onProfile"> & { tab: EditorTab }) {
  const { result } = useLoadedDiagram(tab);
  const profileId = useId();
  const own = summary?.profile ?? null;
  const size =
    result.state === "ready"
      ? `${result.diagram.view.list.width} x ${result.diagram.view.list.height} px`
      : "Not drawn yet";
  return (
    <section className="inspector__section" aria-labelledby={`${profileId}-heading`}>
      <h3 id={`${profileId}-heading`} className="inspector__heading">
        {tab.diagram.source === "sample" ? "Diagram" : "View"}
      </h3>
      {tab.diagram.source === "sample" ? (
        <dl className="fields">
          <Field label="Name">{tab.title}</Field>
          <Field label="Type">{kindLabel(tab.kind)}</Field>
          {summary ? (
            <>
              <Field label="Elements">{summary.elements}</Field>
              <Field label="Connectors">{summary.connectors}</Field>
            </>
          ) : null}
          <Field label="Size">{size}</Field>
        </dl>
      ) : null}
      <div className="field field--control">
        <label className="field__label" htmlFor={profileId}>
          Visual profile
        </label>
        <select
          id={profileId}
          className="select"
          value={tab.profile ?? "own"}
          onChange={(event) => {
            const value = event.target.value;
            onProfile(PROFILES.find((p) => p.id === value)?.id ?? null);
          }}
        >
          <option value="own">
            {own ? `Diagram default: ${profileLabel(own)}` : "Diagram default"}
          </option>
          {PROFILES.map((p) => (
            <option key={p.id} value={p.id}>
              {profileLabel(p.id)}
            </option>
          ))}
        </select>
        <p className="field__hint">
          Changes how this view draws the diagram. The diagram itself is not changed.
        </p>
      </div>
    </section>
  );
}

export function Inspector(props: Props) {
  const { tab, project } = props;
  const sample = tab?.diagram.source === "sample";
  return (
    <aside className="panel inspector" aria-label="Inspector" data-region="inspector" tabIndex={-1}>
      <h2 className="panel__title">Inspector</h2>
      <div className="panel__body">
        {project && !sample ? (
          <>
            <ProjectInspector
              target={props.target}
              revision={props.revision}
              readOnly={props.readOnly}
              run={props.run}
            />
            {tab !== null ? (
              <ViewSection tab={tab} summary={null} onProfile={props.onProfile} />
            ) : null}
          </>
        ) : tab === null ? (
          <div className="empty-state">
            <span className="empty-state__icon">
              <DiagramIcon />
            </span>
            <p className="empty-state__title">Nothing to inspect</p>
            <p className="empty-state__text">
              Open a project or a diagram to see its properties here.
            </p>
          </div>
        ) : (
          <ViewSection tab={tab} summary={props.summary} onProfile={props.onProfile} />
        )}
      </div>
    </aside>
  );
}
