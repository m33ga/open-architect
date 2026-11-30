// The "Paste Element(s) as New" dialog (FR-DGM-391): every copied element
// with an include checkbox and an editable new name, whether connectors
// between the copies are copied too, and "Don't show this again"
// (FR-DGM-392).

import { useId, useState } from "react";
import { Dialog } from "./Dialog";

/** A copied element as the dialog lists it. */
export interface PasteCandidate {
  element: string;
  name: string;
  typeName: string;
}

/** What the user chose. */
export interface PasteChoice {
  /** The included elements with their new names. */
  elements: { element: string; name: string }[];
  includeConnectors: boolean;
  /** Paste as new without this dialog from now on. */
  hideDialog: boolean;
}

interface Props {
  candidates: PasteCandidate[];
  onPaste: (choice: PasteChoice) => void;
  onClose: () => void;
}

export function PasteAsNewDialog({ candidates, onPaste, onClose }: Props) {
  const [rows, setRows] = useState(() =>
    candidates.map((c) => ({ ...c, include: true, newName: c.name })),
  );
  const [includeConnectors, setIncludeConnectors] = useState(true);
  const [hideDialog, setHideDialog] = useState(false);
  const id = useId();
  const chosen = rows.filter((r) => r.include);
  const valid = chosen.length > 0 && chosen.every((r) => r.newName.trim() !== "");
  const submit = () => {
    if (!valid) {
      return;
    }
    onClose();
    onPaste({
      elements: chosen.map((r) => ({ element: r.element, name: r.newName.trim() })),
      includeConnectors,
      hideDialog,
    });
  };
  return (
    <Dialog label="Paste Element(s) as New" className="dialog--form" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <h2 className="dialog__title">Paste Element(s) as New</h2>
        <table className="paste-table">
          <thead>
            <tr>
              <th scope="col">Include</th>
              <th scope="col">New name</th>
              <th scope="col">Type</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row, i) => (
              <tr key={row.element}>
                <td>
                  <input
                    type="checkbox"
                    aria-label={`Include ${row.name}`}
                    checked={row.include}
                    onChange={(event) => {
                      const include = event.target.checked;
                      setRows((all) => all.map((r, j) => (j === i ? { ...r, include } : r)));
                    }}
                  />
                </td>
                <td>
                  <input
                    className="input"
                    aria-label={`New name of ${row.name}`}
                    value={row.newName}
                    disabled={!row.include}
                    spellCheck={false}
                    onChange={(event) => {
                      const newName = event.target.value;
                      setRows((all) => all.map((r, j) => (j === i ? { ...r, newName } : r)));
                    }}
                  />
                </td>
                <td className="paste-table__type">{row.typeName}</td>
              </tr>
            ))}
          </tbody>
        </table>
        <label className="check" htmlFor={`${id}-connectors`}>
          <input
            id={`${id}-connectors`}
            type="checkbox"
            checked={includeConnectors}
            onChange={(event) => setIncludeConnectors(event.target.checked)}
          />
          Include Connectors
        </label>
        <label className="check" htmlFor={`${id}-hide`}>
          <input
            id={`${id}-hide`}
            type="checkbox"
            checked={hideDialog}
            onChange={(event) => setHideDialog(event.target.checked)}
          />
          Don't show this again
        </label>
        <div className="dialog__buttons">
          <button type="button" className="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="button button--primary" disabled={!valid}>
            Paste
          </button>
        </div>
      </form>
    </Dialog>
  );
}
