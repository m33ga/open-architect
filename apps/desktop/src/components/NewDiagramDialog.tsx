// The diagram creation dialog (FR-DGM-001 to FR-DGM-011): a name that
// defaults to the owner's name and the diagram type, grouped so the types
// whose elements can be drawn come first.

import { useEffect, useId, useState } from "react";
import type { DiagramTypeInfo } from "../bindings/project";
import { projectApi } from "../bridge";
import { Dialog } from "./Dialog";
import { ModelIcon } from "./modelIcons";

interface Props {
  /** The owner's name, the default diagram name (FR-DGM-006). */
  ownerName: string;
  onCreate: (name: string, diagramType: string) => void;
  onClose: () => void;
}

export function NewDiagramDialog({ ownerName, onCreate, onClose }: Props) {
  const [types, setTypes] = useState<DiagramTypeInfo[]>([]);
  const [name, setName] = useState(ownerName);
  const [type, setType] = useState("Logical");
  const nameId = useId();
  useEffect(() => {
    projectApi
      .diagramTypes()
      .then((list) =>
        setTypes(
          [...list].sort(
            (a, b) => Number(b.hasTools) - Number(a.hasTools) || a.label.localeCompare(b.label),
          ),
        ),
      );
  }, []);
  const valid = name.trim() !== "";
  const submit = () => {
    if (valid) {
      onClose();
      onCreate(name.trim(), type);
    }
  };
  return (
    <Dialog label="New Diagram" className="dialog--form" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <h2 className="dialog__title">New Diagram</h2>
        <div className="ifield">
          <label className="ifield__label" htmlFor={nameId}>
            Name
          </label>
          <input
            id={nameId}
            className="input"
            value={name}
            spellCheck={false}
            onChange={(event) => setName(event.target.value)}
          />
        </div>
        <fieldset className="type-grid">
          <legend className="ifield__label">Type</legend>
          {types.map((t) => (
            <label key={t.name} className={`type-grid__item${t.hasTools ? "" : " is-limited"}`}>
              <input
                type="radio"
                name="diagram-type"
                value={t.name}
                checked={type === t.name}
                onChange={() => setType(t.name)}
              />
              <ModelIcon type="diagram" />
              <span>{t.label}</span>
            </label>
          ))}
        </fieldset>
        {types.find((t) => t.name === type)?.hasTools === false ? (
          <p className="dialog__hint">
            The Toolbox has no own pages for this type yet; its common tools are available.
          </p>
        ) : null}
        <div className="dialog__buttons">
          <button type="button" className="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="button button--primary" disabled={!valid}>
            Create Diagram
          </button>
        </div>
      </form>
    </Dialog>
  );
}
