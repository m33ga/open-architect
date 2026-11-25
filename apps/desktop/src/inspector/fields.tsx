// Inspector fields that commit on Enter or when they lose focus, each
// commit one undoable step (FR-UI-1420), with inline validation messages
// (FR-UI-1427).

import { type ReactNode, useEffect, useId, useRef, useState } from "react";

interface TextProps {
  label: string;
  value: string;
  disabled?: boolean;
  multiline?: boolean;
  placeholder?: string;
  /** Returns a message when the value cannot be committed. */
  validate?: (value: string) => string | null;
  onCommit: (value: string) => void;
}

/** A labelled text field. */
export function TextField({
  label,
  value,
  disabled = false,
  multiline = false,
  placeholder,
  validate,
  onCommit,
}: TextProps) {
  const id = useId();
  const [draft, setDraft] = useState(value);
  const [error, setError] = useState<string | null>(null);
  const editing = useRef(false);
  useEffect(() => {
    if (!editing.current) {
      setDraft(value);
      setError(null);
    }
  }, [value]);
  const commit = (text: string) => {
    editing.current = false;
    if (text === value) {
      setError(null);
      return;
    }
    const problem = validate?.(text) ?? null;
    setError(problem);
    if (problem === null) {
      onCommit(text);
    }
  };
  const common = {
    id,
    className: multiline ? "input input--area" : "input",
    value: draft,
    disabled,
    placeholder,
    spellCheck: multiline,
    "aria-invalid": error !== null,
    "aria-describedby": error === null ? undefined : `${id}-error`,
    onFocus: () => {
      editing.current = true;
    },
    onBlur: () => commit(draft),
  };
  return (
    <div className="ifield">
      <label className="ifield__label" htmlFor={id}>
        {label}
      </label>
      {multiline ? (
        <textarea
          {...common}
          rows={4}
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              setDraft(value);
              editing.current = false;
              event.currentTarget.blur();
            } else if (event.key === "Enter" && event.ctrlKey) {
              event.preventDefault();
              commit(draft);
            }
          }}
        />
      ) : (
        <input
          {...common}
          type="text"
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              commit(draft);
            } else if (event.key === "Escape") {
              event.preventDefault();
              setDraft(value);
              setError(null);
            }
          }}
        />
      )}
      {error !== null ? (
        <p id={`${id}-error`} className="ifield__error" role="alert">
          {error}
        </p>
      ) : null}
    </div>
  );
}

/** A labelled choice. */
export function SelectField({
  label,
  value,
  options,
  disabled = false,
  onCommit,
}: {
  label: string;
  value: string;
  options: ReadonlyArray<readonly [string, string]>;
  disabled?: boolean;
  onCommit: (value: string) => void;
}) {
  const id = useId();
  const known = options.some(([v]) => v === value);
  return (
    <div className="ifield">
      <label className="ifield__label" htmlFor={id}>
        {label}
      </label>
      <select
        id={id}
        className="select"
        value={value}
        disabled={disabled}
        onChange={(event) => onCommit(event.target.value)}
      >
        {known ? null : <option value={value}>{value || "(none)"}</option>}
        {options.map(([v, text]) => (
          <option key={v} value={v}>
            {text}
          </option>
        ))}
      </select>
    </div>
  );
}

/** A checkbox. */
export function CheckField({
  label,
  checked,
  disabled = false,
  onCommit,
}: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onCommit: (checked: boolean) => void;
}) {
  return (
    <label className="icheck">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onCommit(event.target.checked)}
      />
      <span>{label}</span>
    </label>
  );
}

/** A colour with a "default" state (empty value). */
export function ColorField({
  label,
  value,
  disabled = false,
  onCommit,
}: {
  label: string;
  value: string;
  disabled?: boolean;
  onCommit: (value: string) => void;
}) {
  const id = useId();
  return (
    <div className="ifield ifield--color">
      <label className="ifield__label" htmlFor={id}>
        {label}
      </label>
      <div className="color">
        <input
          id={id}
          type="color"
          className="color__swatch"
          value={value === "" ? "#ffffff" : value.toLowerCase()}
          disabled={disabled}
          data-default={value === ""}
          onChange={(event) => onCommit(event.target.value.toUpperCase())}
        />
        <span className="color__value">{value === "" ? "Default" : value.toUpperCase()}</span>
        {value !== "" ? (
          <button
            type="button"
            className="link-button"
            disabled={disabled}
            onClick={() => onCommit("")}
          >
            Reset
          </button>
        ) : null}
      </div>
    </div>
  );
}

/** A collapsible Inspector section (FR-UI-1416 to FR-UI-1419). */
export function Section({
  title,
  children,
  actions,
}: {
  title: string;
  children: ReactNode;
  actions?: ReactNode;
}) {
  const [open, setOpen] = useState(true);
  const id = useId();
  return (
    <section className="inspector__section" aria-labelledby={id}>
      <div className="inspector__header">
        <button
          type="button"
          id={id}
          className="inspector__toggle"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" data-open={open}>
            <path d="M3.5 2L6.5 5L3.5 8" fill="none" stroke="currentColor" strokeWidth="1.3" />
          </svg>
          {title}
        </button>
        {actions}
      </div>
      {open ? <div className="inspector__content">{children}</div> : null}
    </section>
  );
}
