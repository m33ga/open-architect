// A confirmation for a destructive action (FR-UI-1526, FR-UI-1530): the
// button names the action ("Delete 3 Items"), Escape and Cancel keep
// everything, and the default focus is Cancel.

import { Dialog } from "./Dialog";

interface Props {
  title: string;
  message: string;
  /** Items the action affects, listed when there are a few. */
  items?: readonly string[];
  action: string;
  onConfirm: () => void;
  onClose: () => void;
}

export function ConfirmDialog({ title, message, items = [], action, onConfirm, onClose }: Props) {
  return (
    <Dialog label={title} className="dialog--confirm" onClose={onClose}>
      <h2 className="dialog__title">{title}</h2>
      <p className="dialog__text">{message}</p>
      {items.length > 0 ? (
        <ul className="dialog__items">
          {items.slice(0, 8).map((item) => (
            <li key={item}>{item}</li>
          ))}
          {items.length > 8 ? <li>and {items.length - 8} more</li> : null}
        </ul>
      ) : null}
      <div className="dialog__buttons">
        <button type="button" className="button" onClick={onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button button--danger"
          onClick={() => {
            onClose();
            onConfirm();
          }}
        >
          {action}
        </button>
      </div>
    </Dialog>
  );
}
