// The dialog of a Browser element dropped on a diagram with Ctrl held
// (FR-DGM-273 to FR-DGM-275, FR-DGM-280): place the element itself (Link),
// a new instance classified by it, or a new specialization of it, with a
// name for the new element.

import { useId, useState } from "react";
import { Dialog } from "./Dialog";

/** How a dropped element is placed. */
export type DropKind = "link" | "instance" | "child";

interface Props {
  /** Name of the dropped element. */
  name: string;
  /** Its stored type. */
  typeName: string;
  /** The diagram is a sequence diagram: an instance is a Lifeline. */
  sequence: boolean;
  onDrop: (kind: DropKind, name: string) => void;
  onClose: () => void;
}

/** Element types that can have instances and specializations. */
const CLASSIFIERS = new Set([
  "Class",
  "Interface",
  "Component",
  "Actor",
  "Node",
  "Signal",
  "DataType",
  "Enumeration",
  "UseCase",
  "Artifact",
]);

export function DropAsDialog({ name, typeName, sequence, onDrop, onClose }: Props) {
  const classifier = CLASSIFIERS.has(typeName);
  const [kind, setKind] = useState<DropKind>("link");
  const [newName, setNewName] = useState("");
  const id = useId();
  const options: [DropKind, string, boolean][] = [
    ["link", "Link: show the element itself", true],
    [
      "instance",
      sequence ? "Lifeline classified by it" : "Instance (Object) classified by it",
      classifier,
    ],
    ["child", "Child: a new specialization of it", classifier],
  ];
  const submit = () => {
    onClose();
    onDrop(kind, newName.trim());
  };
  return (
    <Dialog label="Paste Element" className="dialog--form" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <h2 className="dialog__title">Drop {name}</h2>
        <fieldset className="type-grid">
          <legend className="ifield__label">Drop as</legend>
          {options.map(([value, label, valid]) =>
            valid ? (
              <label key={value} className="check">
                <input
                  type="radio"
                  name={`${id}-kind`}
                  value={value}
                  checked={kind === value}
                  onChange={() => setKind(value)}
                />
                {label}
              </label>
            ) : null,
          )}
        </fieldset>
        {kind === "link" ? null : (
          <div className="ifield">
            <label className="ifield__label" htmlFor={`${id}-name`}>
              Name
            </label>
            <input
              id={`${id}-name`}
              className="input"
              value={newName}
              placeholder={kind === "child" ? `Special${name}` : `a${name}`}
              spellCheck={false}
              onChange={(event) => setNewName(event.target.value)}
            />
          </div>
        )}
        <p className="dialog__hint">
          Hold Ctrl while dropping to see this dialog; a plain drop shows the element itself.
        </p>
        <div className="dialog__buttons">
          <button type="button" className="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="button button--primary">
            OK
          </button>
        </div>
      </form>
    </Dialog>
  );
}
