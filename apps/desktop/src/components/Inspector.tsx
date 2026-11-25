// The inspector (FR-UI-1415, FR-UI-1418): properties of the active diagram
// and of the selection. Edits apply at once, without an OK button.

import { type ReactNode, useId } from "react";
import type { DiagramSummary, VisualProfile } from "../bindings/diagram";
import { useLoadedDiagram } from "../canvas/useLoadedDiagram";
import { kindLabel, PROFILES, profileLabel } from "../shell/labels";
import type { EditorTab } from "../shell/workspace";
import { DiagramIcon, SelectionIcon } from "./icons";

interface Props {
  tab: EditorTab | null;
  /** The diagram's catalogue entry, for counts and its own profile. */
  summary: DiagramSummary | null;
  onProfile: (profile: VisualProfile | null) => void;
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="field">
      <dt className="field__label">{label}</dt>
      <dd className="field__value">{children}</dd>
    </div>
  );
}

function DiagramSection({ tab, summary, onProfile }: Props & { tab: EditorTab }) {
  const { result } = useLoadedDiagram(tab);
  const profileId = useId();
  const own = summary?.profile ?? null;
  const size =
    result.state === "ready"
      ? `${result.diagram.list.width} x ${result.diagram.list.height} px`
      : "Not drawn yet";
  return (
    <section className="inspector__section" aria-labelledby={`${profileId}-heading`}>
      <h3 id={`${profileId}-heading`} className="inspector__heading">
        Diagram
      </h3>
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
  const { tab } = props;
  return (
    <aside className="panel inspector" aria-label="Inspector" data-region="inspector" tabIndex={-1}>
      <h2 className="panel__title">Inspector</h2>
      <div className="panel__body">
        {tab === null ? (
          <div className="empty-state">
            <span className="empty-state__icon">
              <DiagramIcon />
            </span>
            <p className="empty-state__title">Nothing to inspect</p>
            <p className="empty-state__text">Open a diagram to see its properties here.</p>
          </div>
        ) : (
          <>
            <DiagramSection {...props} tab={tab} />
            <section className="inspector__section" aria-label="Selection">
              <h3 className="inspector__heading">Selection</h3>
              <div className="empty-state empty-state--inline">
                <span className="empty-state__icon">
                  <SelectionIcon />
                </span>
                <p className="empty-state__text">
                  Nothing selected. Element and connector properties appear here when you select
                  them in an editable diagram.
                </p>
              </div>
            </section>
          </>
        )}
      </div>
    </aside>
  );
}
