// The Inspector (FR-UI-1415 to FR-UI-1429): the properties of the selected
// package, element, connector or diagram, edited in place. Every edit is
// one command and one undo step; the Inspector reads the model back after
// each change and holds no model state of its own.

import { type KeyboardEvent, useEffect, useState } from "react";
import type { EditOp, EditResult } from "../bindings/edit";
import type {
  AttributeInfo,
  ConnectorInfo,
  DiagramInfo,
  ElementInfo,
  EndInfo,
  Inspection,
  OperationInfo,
  PackageInfo,
} from "../bindings/inspect";
import { errorMessage, projectApi } from "../bridge";
import { DiagramIcon } from "../components/icons";
import { ModelIcon } from "../components/modelIcons";
import { CheckField, ColorField, Section, SelectField, TextField } from "./fields";
import {
  attributeChange,
  connectorChange,
  elementChange,
  endChange,
  operationChange,
  optionsChange,
  parameterChange,
} from "./patch";

const SCOPES = [
  ["Public", "Public"],
  ["Protected", "Protected"],
  ["Private", "Private"],
  ["Package", "Package"],
] as const;

const STATUSES = [
  ["Proposed", "Proposed"],
  ["Approved", "Approved"],
  ["Implemented", "Implemented"],
  ["Mandatory", "Mandatory"],
  ["Validated", "Validated"],
] as const;

const DIRECTIONS = [
  ["Unspecified", "Unspecified"],
  ["Source -> Destination", "Source to target"],
  ["Destination -> Source", "Target to source"],
  ["Bi-Directional", "Both ways"],
] as const;

const NAVIGABILITY = [
  ["Unspecified", "Unspecified"],
  ["Navigable", "Navigable"],
  ["Non-Navigable", "Non-navigable"],
] as const;

const AGGREGATION = [
  ["none", "None"],
  ["shared", "Shared"],
  ["composite", "Composite"],
] as const;

const PARAMETER_KINDS = [
  ["in", "in"],
  ["out", "out"],
  ["inout", "inout"],
  ["return", "return"],
] as const;

const WIDTHS = [
  ["0", "Default"],
  ["1", "1"],
  ["2", "2"],
  ["3", "3"],
  ["4", "4"],
  ["5", "5"],
] as const;

/** What the Inspector shows. */
export interface InspectTarget {
  /** GUID of a package, element, feature, connector or diagram. */
  item: string;
  /** The diagram the item was selected on, for its appearance there. */
  diagram: string | null;
  /**
   * Several elements selected together on the diagram: their shared
   * properties, edited for all of them at once.
   */
  elements?: string[];
}

/** The most elements whose shared properties the Inspector reads. */
const MULTIPLE_LIMIT = 100;

/** The value every item has, or `null` when they differ. */
function common<T>(values: T[]): T | null {
  const first = values[0];
  return first !== undefined && values.every((v) => v === first) ? first : null;
}

/** The shared properties of several elements (FR-UI-1415). */
function MultipleView({
  infos,
  diagram,
  readOnly,
  run,
}: {
  infos: ElementInfo[];
  diagram: string | null;
  readOnly: boolean;
  run: Props["run"];
}) {
  const elements = infos.map((i) => i.guid);
  const update = (fields: Parameters<typeof elementChange>[0]) =>
    run({ op: "updateElements", elements, fields: elementChange(fields) });
  const text = (pick: (i: ElementInfo) => string) => common(infos.map(pick));
  const mixed = "(mixed)";
  const field = (label: string, pick: (i: ElementInfo) => string, key: string) => {
    const value = text(pick);
    return (
      <TextField
        label={label}
        value={value ?? ""}
        placeholder={value === null ? mixed : ""}
        disabled={readOnly}
        onCommit={(v) => update({ [key]: v })}
      />
    );
  };
  const choice = (
    label: string,
    pick: (i: ElementInfo) => string,
    options: ReadonlyArray<readonly [string, string]>,
    key: string,
  ) => {
    const value = text(pick);
    return (
      <SelectField
        label={label}
        value={value ?? ""}
        options={value === null ? [["", mixed], ...options] : options}
        disabled={readOnly}
        onCommit={(v) => {
          if (v !== "") {
            update({ [key]: v });
          }
        }}
      />
    );
  };
  const appearance = infos.map((i) => i.appearance);
  const shown = appearance.every((a) => a !== null) && diagram !== null;
  const colour = (
    label: string,
    pick: (a: NonNullable<ElementInfo["appearance"]>) => string,
    set: "fill" | "line" | "font",
  ) =>
    shown && diagram !== null ? (
      <ColorField
        label={label}
        value={common(appearance.map((a) => (a === null ? "" : pick(a)))) ?? ""}
        disabled={readOnly}
        onCommit={(value) =>
          run({
            op: "setAppearance",
            diagram,
            elements,
            fill: set === "fill" ? value : null,
            line: set === "line" ? value : null,
            font: set === "font" ? value : null,
            lineWidth: null,
          })
        }
      />
    ) : null;
  return (
    <>
      <Section title="General">
        <div className="ifield-row">
          {choice("Scope", (i) => i.scope, SCOPES, "scope")}
          {choice("Status", (i) => i.status, STATUSES, "status")}
        </div>
        <div className="ifield-row">
          {field("Version", (i) => i.version, "version")}
          {field("Phase", (i) => i.phase, "phase")}
        </div>
        {field("Author", (i) => i.author, "author")}
        {field("Keywords", (i) => i.keywords, "keywords")}
      </Section>
      {shown ? (
        <Section title="Appearance on this diagram">
          {colour("Fill", (a) => a.fill, "fill")}
          {colour("Border", (a) => a.line, "line")}
          {colour("Font", (a) => a.font, "font")}
        </Section>
      ) : null}
      <p className="inspector__meta">Changes apply to all {infos.length} elements as one step.</p>
    </>
  );
}

interface Props {
  target: InspectTarget | null;
  /** Model revision; the Inspector reads again when it changes. */
  revision: number;
  readOnly: boolean;
  run: (op: EditOp) => Promise<EditResult | null>;
}

const nameRule = (value: string) =>
  value.trim() === "" ? "Enter a name; a name cannot be empty." : null;

function ElementView({
  info,
  diagram,
  readOnly,
  run,
}: {
  info: ElementInfo;
  diagram: string | null;
  readOnly: boolean;
  run: Props["run"];
}) {
  const update = (fields: Parameters<typeof elementChange>[0]) =>
    run({ op: "updateElement", element: info.guid, fields: elementChange(fields) });
  return (
    <>
      <Section title="General">
        <TextField
          label="Name"
          value={info.name}
          disabled={readOnly}
          validate={nameRule}
          onCommit={(name) => update({ name })}
        />
        <TextField
          label="Alias"
          value={info.alias}
          disabled={readOnly}
          onCommit={(alias) => update({ alias })}
        />
        <TextField
          label="Stereotypes"
          value={info.stereotypes.join(", ")}
          placeholder="Comma separated"
          disabled={readOnly}
          onCommit={(text) =>
            run({
              op: "setStereotypes",
              item: info.guid,
              end: null,
              stereotypes: text
                .split(",")
                .map((s) => s.trim())
                .filter((s) => s !== ""),
            })
          }
        />
        <div className="ifield-row">
          <SelectField
            label="Scope"
            value={info.scope}
            options={SCOPES}
            disabled={readOnly}
            onCommit={(scope) => update({ scope })}
          />
          <SelectField
            label="Status"
            value={info.status}
            options={STATUSES}
            disabled={readOnly}
            onCommit={(status) => update({ status })}
          />
        </div>
        <div className="icheck-row">
          <CheckField
            label="Abstract"
            checked={info.isAbstract}
            disabled={readOnly}
            onCommit={(isAbstract) => update({ isAbstract })}
          />
          <CheckField
            label="Leaf"
            checked={info.isLeaf}
            disabled={readOnly}
            onCommit={(isLeaf) => update({ isLeaf })}
          />
          <CheckField
            label="Root"
            checked={info.isRoot}
            disabled={readOnly}
            onCommit={(isRoot) => update({ isRoot })}
          />
        </div>
        <div className="ifield-row">
          <TextField
            label="Version"
            value={info.version}
            disabled={readOnly}
            onCommit={(version) => update({ version })}
          />
          <TextField
            label="Phase"
            value={info.phase}
            disabled={readOnly}
            onCommit={(phase) => update({ phase })}
          />
        </div>
        <TextField
          label="Author"
          value={info.author}
          disabled={readOnly}
          onCommit={(author) => update({ author })}
        />
        <TextField
          label="Keywords"
          value={info.keywords}
          disabled={readOnly}
          onCommit={(keywords) => update({ keywords })}
        />
      </Section>
      <Section title="Notes">
        <TextField
          label="Notes"
          value={info.notes}
          multiline
          disabled={readOnly}
          onCommit={(notes) => update({ notes })}
        />
      </Section>
      <Attributes info={info} readOnly={readOnly} run={run} />
      <Operations info={info} readOnly={readOnly} run={run} />
      <Tags owner={info.guid} tags={info.tags} readOnly={readOnly} run={run} />
      {info.appearance !== null && diagram !== null ? (
        <Section title="Appearance on this diagram">
          <ColorField
            label="Fill"
            value={info.appearance.fill}
            disabled={readOnly}
            onCommit={(fill) =>
              run({
                op: "setAppearance",
                diagram,
                elements: [info.guid],
                fill,
                line: null,
                font: null,
                lineWidth: null,
              })
            }
          />
          <ColorField
            label="Border"
            value={info.appearance.line}
            disabled={readOnly}
            onCommit={(line) =>
              run({
                op: "setAppearance",
                diagram,
                elements: [info.guid],
                fill: null,
                line,
                font: null,
                lineWidth: null,
              })
            }
          />
          <ColorField
            label="Font"
            value={info.appearance.font}
            disabled={readOnly}
            onCommit={(font) =>
              run({
                op: "setAppearance",
                diagram,
                elements: [info.guid],
                fill: null,
                line: null,
                font,
                lineWidth: null,
              })
            }
          />
          <SelectField
            label="Border width"
            value={String(info.appearance.lineWidth)}
            options={WIDTHS}
            disabled={readOnly}
            onCommit={(w) =>
              run({
                op: "setAppearance",
                diagram,
                elements: [info.guid],
                fill: null,
                line: null,
                font: null,
                lineWidth: Number(w),
              })
            }
          />
        </Section>
      ) : null}
      <p className="inspector__meta">
        {info.path}
        <br />
        Created {info.created || "unknown"}, modified {info.modified || "unknown"}
      </p>
    </>
  );
}

/** Moves list items with Ctrl+Up and Ctrl+Down, removes with Delete (FR-UI-1429). */
function listKeys(
  event: KeyboardEvent<HTMLElement>,
  index: number,
  count: number,
  move: (to: number) => void,
  remove: () => void,
) {
  if (event.target !== event.currentTarget) {
    return;
  }
  if (event.ctrlKey && event.key === "ArrowUp" && index > 0) {
    event.preventDefault();
    move(index - 1);
  } else if (event.ctrlKey && event.key === "ArrowDown" && index < count - 1) {
    event.preventDefault();
    move(index + 1);
  } else if (event.key === "Delete") {
    event.preventDefault();
    remove();
  }
}

function RowTools({
  index,
  count,
  readOnly,
  label,
  move,
  remove,
}: {
  index: number;
  count: number;
  readOnly: boolean;
  label: string;
  move: (to: number) => void;
  remove: () => void;
}) {
  return (
    <span className="ilist__tools">
      <button
        type="button"
        className="icon-button"
        aria-label={`Move ${label} up`}
        title="Move up (Ctrl+Up)"
        disabled={readOnly || index === 0}
        onClick={() => move(index - 1)}
      >
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
          <path d="M3 7.5L6 4.5L9 7.5" fill="none" stroke="currentColor" strokeWidth="1.3" />
        </svg>
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label={`Move ${label} down`}
        title="Move down (Ctrl+Down)"
        disabled={readOnly || index === count - 1}
        onClick={() => move(index + 1)}
      >
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
          <path d="M3 4.5L6 7.5L9 4.5" fill="none" stroke="currentColor" strokeWidth="1.3" />
        </svg>
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label={`Delete ${label}`}
        title="Delete (Delete)"
        disabled={readOnly}
        onClick={remove}
      >
        <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
          <path d="M3 3L9 9M9 3L3 9" fill="none" stroke="currentColor" strokeWidth="1.3" />
        </svg>
      </button>
    </span>
  );
}

function Attributes({
  info,
  readOnly,
  run,
}: {
  info: ElementInfo;
  readOnly: boolean;
  run: Props["run"];
}) {
  const list = info.attributes;
  const add = () =>
    run({
      op: "addAttribute",
      owner: info.guid,
      name: `attribute${list.length + 1}`,
      typeName: "",
    });
  return (
    <Section
      title={`Attributes (${list.length})`}
      actions={
        <button
          type="button"
          className="link-button"
          aria-label="Add attribute"
          disabled={readOnly}
          onClick={add}
        >
          Add
        </button>
      }
    >
      {list.length === 0 ? <p className="inspector__empty">No attributes.</p> : null}
      <ul className="ilist">
        {list.map((a, i) => (
          <AttributeRow
            key={a.guid}
            a={a}
            index={i}
            count={list.length}
            focused={info.focus === a.guid}
            readOnly={readOnly}
            run={run}
          />
        ))}
      </ul>
    </Section>
  );
}

function AttributeRow({
  a,
  index,
  count,
  focused,
  readOnly,
  run,
}: {
  a: AttributeInfo;
  index: number;
  count: number;
  focused: boolean;
  readOnly: boolean;
  run: Props["run"];
}) {
  const [open, setOpen] = useState(focused);
  const update = (fields: Parameters<typeof attributeChange>[0]) =>
    run({ op: "updateAttribute", attribute: a.guid, fields: attributeChange(fields) });
  const move = (to: number) => run({ op: "reorderFeature", feature: a.guid, position: to });
  const remove = () => run({ op: "deleteFromModel", items: [a.guid] });
  return (
    <li
      className={`ilist__item${focused ? " is-focused" : ""}`}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: list items take focus for the reorder and delete keys.
      tabIndex={0}
      onKeyDown={(event) => !readOnly && listKeys(event, index, count, move, remove)}
    >
      <div className="ilist__line">
        <button
          type="button"
          className="ilist__expand"
          aria-expanded={open}
          aria-label={`Details of ${a.name}`}
          onClick={() => setOpen(!open)}
        >
          <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" data-open={open}>
            <path d="M3.5 2L6.5 5L3.5 8" fill="none" stroke="currentColor" strokeWidth="1.3" />
          </svg>
        </button>
        <ModelIcon type="attribute" />
        <span className="ilist__text">
          {a.name}
          {a.typeName !== "" ? <span className="ilist__type">: {a.typeName}</span> : null}
        </span>
        <RowTools
          index={index}
          count={count}
          readOnly={readOnly}
          label={a.name}
          move={move}
          remove={remove}
        />
      </div>
      {open ? (
        <div className="ilist__details">
          <div className="ifield-row">
            <TextField
              label="Name"
              value={a.name}
              disabled={readOnly}
              validate={nameRule}
              onCommit={(name) => update({ name })}
            />
            <TextField
              label="Type"
              value={a.typeName}
              disabled={readOnly}
              onCommit={(typeName) => update({ typeName })}
            />
          </div>
          <div className="ifield-row">
            <SelectField
              label="Scope"
              value={a.scope}
              options={SCOPES}
              disabled={readOnly}
              onCommit={(scope) => update({ scope })}
            />
            <TextField
              label="Multiplicity"
              value={a.multiplicity}
              disabled={readOnly}
              onCommit={(multiplicity) => update({ multiplicity })}
            />
          </div>
          <TextField
            label="Initial value"
            value={a.default}
            disabled={readOnly}
            onCommit={(value) => update({ default: value })}
          />
          <CheckField
            label="Static"
            checked={a.isStatic}
            disabled={readOnly}
            onCommit={(isStatic) => update({ isStatic })}
          />
          <TextField
            label="Notes"
            value={a.notes}
            multiline
            disabled={readOnly}
            onCommit={(notes) => update({ notes })}
          />
        </div>
      ) : null}
    </li>
  );
}

function Operations({
  info,
  readOnly,
  run,
}: {
  info: ElementInfo;
  readOnly: boolean;
  run: Props["run"];
}) {
  const list = info.operations;
  const add = () =>
    run({
      op: "addOperation",
      owner: info.guid,
      name: `operation${list.length + 1}`,
      returnType: "",
    });
  return (
    <Section
      title={`Operations (${list.length})`}
      actions={
        <button
          type="button"
          className="link-button"
          aria-label="Add operation"
          disabled={readOnly}
          onClick={add}
        >
          Add
        </button>
      }
    >
      {list.length === 0 ? <p className="inspector__empty">No operations.</p> : null}
      <ul className="ilist">
        {list.map((o, i) => (
          <OperationRow
            key={o.guid}
            o={o}
            index={i}
            count={list.length}
            focused={info.focus === o.guid}
            readOnly={readOnly}
            run={run}
          />
        ))}
      </ul>
    </Section>
  );
}

function OperationRow({
  o,
  index,
  count,
  focused,
  readOnly,
  run,
}: {
  o: OperationInfo;
  index: number;
  count: number;
  focused: boolean;
  readOnly: boolean;
  run: Props["run"];
}) {
  const [open, setOpen] = useState(focused);
  const update = (fields: Parameters<typeof operationChange>[0]) =>
    run({ op: "updateOperation", operation: o.guid, fields: operationChange(fields) });
  const move = (to: number) => run({ op: "reorderFeature", feature: o.guid, position: to });
  const remove = () => run({ op: "deleteFromModel", items: [o.guid] });
  const params = o.parameters
    .map((p) => (p.typeName === "" ? p.name : `${p.name}: ${p.typeName}`))
    .join(", ");
  return (
    <li
      className={`ilist__item${focused ? " is-focused" : ""}`}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: list items take focus for the reorder and delete keys.
      tabIndex={0}
      onKeyDown={(event) => !readOnly && listKeys(event, index, count, move, remove)}
    >
      <div className="ilist__line">
        <button
          type="button"
          className="ilist__expand"
          aria-expanded={open}
          aria-label={`Details of ${o.name}`}
          onClick={() => setOpen(!open)}
        >
          <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" data-open={open}>
            <path d="M3.5 2L6.5 5L3.5 8" fill="none" stroke="currentColor" strokeWidth="1.3" />
          </svg>
        </button>
        <ModelIcon type="operation" />
        <span className="ilist__text">
          {o.name}({params})
          {o.returnType !== "" ? <span className="ilist__type">: {o.returnType}</span> : null}
        </span>
        <RowTools
          index={index}
          count={count}
          readOnly={readOnly}
          label={o.name}
          move={move}
          remove={remove}
        />
      </div>
      {open ? (
        <div className="ilist__details">
          <div className="ifield-row">
            <TextField
              label="Name"
              value={o.name}
              disabled={readOnly}
              validate={nameRule}
              onCommit={(name) => update({ name })}
            />
            <TextField
              label="Return type"
              value={o.returnType}
              disabled={readOnly}
              onCommit={(returnType) => update({ returnType })}
            />
          </div>
          <SelectField
            label="Scope"
            value={o.scope}
            options={SCOPES}
            disabled={readOnly}
            onCommit={(scope) => update({ scope })}
          />
          <div className="icheck-row">
            <CheckField
              label="Static"
              checked={o.isStatic}
              disabled={readOnly}
              onCommit={(isStatic) => update({ isStatic })}
            />
            <CheckField
              label="Abstract"
              checked={o.isAbstract}
              disabled={readOnly}
              onCommit={(isAbstract) => update({ isAbstract })}
            />
          </div>
          <div className="iparams">
            <div className="iparams__head">
              <span>Parameters</span>
              <button
                type="button"
                className="link-button"
                disabled={readOnly}
                onClick={() =>
                  run({
                    op: "addParameter",
                    operation: o.guid,
                    name: `p${o.parameters.length + 1}`,
                    typeName: "",
                  })
                }
              >
                Add parameter
              </button>
            </div>
            {o.parameters.map((p, i) => (
              <div key={p.guid} className="iparams__row">
                <TextField
                  label="Name"
                  value={p.name}
                  disabled={readOnly}
                  validate={nameRule}
                  onCommit={(name) =>
                    run({
                      op: "updateParameter",
                      parameter: p.guid,
                      fields: parameterChange({ name }),
                    })
                  }
                />
                <TextField
                  label="Type"
                  value={p.typeName}
                  disabled={readOnly}
                  onCommit={(typeName) =>
                    run({
                      op: "updateParameter",
                      parameter: p.guid,
                      fields: parameterChange({ typeName }),
                    })
                  }
                />
                <SelectField
                  label="Kind"
                  value={p.kind}
                  options={PARAMETER_KINDS}
                  disabled={readOnly}
                  onCommit={(kind) =>
                    run({
                      op: "updateParameter",
                      parameter: p.guid,
                      fields: parameterChange({ kind }),
                    })
                  }
                />
                <RowTools
                  index={i}
                  count={o.parameters.length}
                  readOnly={readOnly}
                  label={p.name}
                  move={(to) => run({ op: "reorderFeature", feature: p.guid, position: to })}
                  remove={() => run({ op: "deleteFromModel", items: [p.guid] })}
                />
              </div>
            ))}
          </div>
          <TextField
            label="Notes"
            value={o.notes}
            multiline
            disabled={readOnly}
            onCommit={(notes) => update({ notes })}
          />
        </div>
      ) : null}
    </li>
  );
}

function Tags({
  owner,
  tags,
  readOnly,
  run,
}: {
  owner: string;
  tags: ReadonlyArray<{ name: string; value: string }>;
  readOnly: boolean;
  run: Props["run"];
}) {
  const [name, setName] = useState("");
  return (
    <Section title={`Tagged values (${tags.length})`}>
      <ul className="ilist">
        {tags.map((t) => (
          <li key={t.name} className="itag">
            <TextField
              label={t.name}
              value={t.value}
              disabled={readOnly}
              onCommit={(value) => run({ op: "setTag", owner, end: null, name: t.name, value })}
            />
            <button
              type="button"
              className="icon-button"
              aria-label={`Delete tagged value ${t.name}`}
              disabled={readOnly}
              onClick={() => run({ op: "removeTag", owner, end: null, name: t.name })}
            >
              <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
                <path d="M3 3L9 9M9 3L3 9" fill="none" stroke="currentColor" strokeWidth="1.3" />
              </svg>
            </button>
          </li>
        ))}
      </ul>
      <form
        className="itag-add"
        onSubmit={(event) => {
          event.preventDefault();
          if (name.trim() !== "") {
            run({ op: "setTag", owner, end: null, name: name.trim(), value: "" });
            setName("");
          }
        }}
      >
        <input
          className="input"
          placeholder="New tag name"
          aria-label="New tagged value name"
          value={name}
          disabled={readOnly}
          onChange={(event) => setName(event.target.value)}
        />
        <button type="submit" className="button" disabled={readOnly || name.trim() === ""}>
          Add
        </button>
      </form>
    </Section>
  );
}

function EndView({
  title,
  end,
  connector,
  readOnly,
  run,
  which,
}: {
  title: string;
  end: EndInfo;
  connector: string;
  readOnly: boolean;
  run: Props["run"];
  which: "source" | "target";
}) {
  const set = (fields: Parameters<typeof endChange>[0]) =>
    run({
      op: "updateConnector",
      connector,
      fields: connectorChange(
        which === "source" ? { source: endChange(fields) } : { target: endChange(fields) },
      ),
    });
  return (
    <Section title={`${title}: ${end.element}`}>
      <div className="ifield-row">
        <TextField
          label="Role"
          value={end.role}
          disabled={readOnly}
          onCommit={(role) => set({ role })}
        />
        <TextField
          label="Multiplicity"
          value={end.multiplicity}
          disabled={readOnly}
          onCommit={(multiplicity) => set({ multiplicity })}
        />
      </div>
      <div className="ifield-row">
        <SelectField
          label="Navigability"
          value={end.navigability}
          options={NAVIGABILITY}
          disabled={readOnly}
          onCommit={(navigability) => set({ navigability })}
        />
        <SelectField
          label="Aggregation"
          value={end.aggregation}
          options={AGGREGATION}
          disabled={readOnly}
          onCommit={(aggregation) => set({ aggregation })}
        />
      </div>
    </Section>
  );
}

function ConnectorView({
  info,
  diagram,
  readOnly,
  run,
}: {
  info: ConnectorInfo;
  diagram: string | null;
  readOnly: boolean;
  run: Props["run"];
}) {
  const update = (fields: Parameters<typeof connectorChange>[0]) =>
    run({ op: "updateConnector", connector: info.guid, fields: connectorChange(fields) });
  return (
    <>
      <Section title="General">
        <TextField
          label="Name"
          value={info.name}
          disabled={readOnly}
          onCommit={(name) => update({ name })}
        />
        <div className="ifield">
          <span className="ifield__label">Type</span>
          <span className="ifield__static">{info.typeName}</span>
        </div>
        <SelectField
          label="Direction"
          value={info.direction}
          options={DIRECTIONS}
          disabled={readOnly}
          onCommit={(direction) => update({ direction })}
        />
        <TextField
          label="Stereotypes"
          value={info.stereotypes.join(", ")}
          placeholder="Comma separated"
          disabled={readOnly}
          onCommit={(text) =>
            run({
              op: "setStereotypes",
              item: info.guid,
              end: null,
              stereotypes: text
                .split(",")
                .map((s) => s.trim())
                .filter((s) => s !== ""),
            })
          }
        />
        <TextField
          label="Guard"
          value={info.guard}
          disabled={readOnly}
          onCommit={(guard) => update({ guard })}
        />
      </Section>
      <EndView
        title="Source"
        end={info.source}
        connector={info.guid}
        readOnly={readOnly}
        run={run}
        which="source"
      />
      <EndView
        title="Target"
        end={info.target}
        connector={info.guid}
        readOnly={readOnly}
        run={run}
        which="target"
      />
      <Section title="Notes">
        <TextField
          label="Notes"
          value={info.notes}
          multiline
          disabled={readOnly}
          onCommit={(notes) => update({ notes })}
        />
      </Section>
      <Tags owner={info.guid} tags={info.tags} readOnly={readOnly} run={run} />
      {diagram !== null ? (
        <Section title="Appearance on this diagram">
          <ColorField
            label="Line"
            value={info.lineColor}
            disabled={readOnly}
            onCommit={(color) =>
              run({
                op: "setLinkAppearance",
                diagram,
                connectors: [info.guid],
                color,
                width: info.lineWidth,
              })
            }
          />
          <SelectField
            label="Line width"
            value={String(info.lineWidth)}
            options={WIDTHS}
            disabled={readOnly}
            onCommit={(w) =>
              run({
                op: "setLinkAppearance",
                diagram,
                connectors: [info.guid],
                color: info.lineColor,
                width: Number(w),
              })
            }
          />
        </Section>
      ) : null}
    </>
  );
}

function DiagramView({
  info,
  readOnly,
  run,
}: {
  info: DiagramInfo;
  readOnly: boolean;
  run: Props["run"];
}) {
  const o = info.options;
  const set = (options: Parameters<typeof optionsChange>[0]) =>
    run({ op: "setDiagramOptions", diagram: info.guid, options: optionsChange(options) });
  type Flag = { [K in keyof typeof o]: (typeof o)[K] extends boolean ? K : never }[keyof typeof o];
  const check = (label: string, key: Flag) => (
    <CheckField
      label={label}
      checked={o[key]}
      disabled={readOnly}
      onCommit={(v) => set({ [key]: v })}
    />
  );
  return (
    <>
      <Section title="General">
        <TextField
          label="Name"
          value={info.name}
          disabled={readOnly}
          validate={nameRule}
          onCommit={(name) =>
            run({ op: "updateDiagram", diagram: info.guid, name, notes: null, version: null })
          }
        />
        <div className="ifield">
          <span className="ifield__label">Type</span>
          <span className="ifield__static">{info.typeLabel}</span>
        </div>
        <div className="ifield">
          <span className="ifield__label">Contents</span>
          <span className="ifield__static">
            {info.elements} {info.elements === 1 ? "element" : "elements"}, {info.connectors}{" "}
            {info.connectors === 1 ? "connector" : "connectors"}
          </span>
        </div>
      </Section>
      <Section title="Notes">
        <TextField
          label="Notes"
          value={info.notes}
          multiline
          disabled={readOnly}
          onCommit={(notes) =>
            run({ op: "updateDiagram", diagram: info.guid, name: null, notes, version: null })
          }
        />
      </Section>
      <Section title="Elements">
        <div className="icheck-grid">
          {check("Element stereotypes", "showElementStereotypes")}
          {check("Attributes", "showAttributes")}
          {check("Operations", "showOperations")}
          {check("Notes", "showNotes")}
          {check("Tags", "showTags")}
          {check("Constraints", "showConstraints")}
          {check("Package contents", "showPackageContents")}
          {check("Use alias if available", "useAlias")}
          {check("Show (from Package)", "showForeign")}
        </div>
      </Section>
      <Section title="Features">
        <div className="icheck-grid">
          {check("Qualifiers and visibility", "showQualifiers")}
          {check("Feature stereotypes", "showFeatureStereotypes")}
          {check("Operation return type", "showReturnType")}
          {check("Property string", "showPropertyString")}
          {check("Suppress empty brackets", "suppressBrackets")}
        </div>
        <p className="inspector__subhead">Visible members</p>
        <div className="icheck-grid">
          {check("Public", "showPublic")}
          {check("Protected", "showProtected")}
          {check("Private", "showPrivate")}
          {check("Package", "showPackage")}
        </div>
        <div className="ifield-row">
          <SelectField
            label="Attribute detail"
            value={o.attributeTypes ? "type" : "name"}
            options={[
              ["type", "Name and type"],
              ["name", "Name only"],
            ]}
            disabled={readOnly}
            onCommit={(v) => set({ attributeTypes: v === "type" })}
          />
          <SelectField
            label="Parameter detail"
            value={o.parameters}
            options={[
              ["none", "None"],
              ["typeOnly", "Type only"],
              ["fullDetails", "Full details"],
              ["nameOnly", "Name only"],
            ]}
            disabled={readOnly}
            onCommit={(parameters) => set({ parameters })}
          />
        </div>
      </Section>
      <Section title="Connectors">
        {check("Suppress all connector labels", "suppressConnectorLabels")}
      </Section>
    </>
  );
}

function PackageView({
  info,
  readOnly,
  run,
}: {
  info: PackageInfo;
  readOnly: boolean;
  run: Props["run"];
}) {
  const update = (change: { name?: string; notes?: string; version?: string }) =>
    run({
      op: "updatePackage",
      package: info.guid,
      name: change.name ?? null,
      notes: change.notes ?? null,
      version: change.version ?? null,
    });
  return (
    <>
      <Section title="General">
        <TextField
          label="Name"
          value={info.name}
          disabled={readOnly}
          validate={nameRule}
          onCommit={(name) => update({ name })}
        />
        <TextField
          label="Version"
          value={info.version}
          disabled={readOnly}
          onCommit={(version) => update({ version })}
        />
        <div className="ifield">
          <span className="ifield__label">Contents</span>
          <span className="ifield__static">
            {info.children} {info.children === 1 ? "item" : "items"}
            {info.isRoot ? ", model root" : ""}
          </span>
        </div>
      </Section>
      <Section title="Notes">
        <TextField
          label="Notes"
          value={info.notes}
          multiline
          disabled={readOnly}
          onCommit={(notes) => update({ notes })}
        />
      </Section>
    </>
  );
}

/** The project part of the Inspector: properties of the selected item. */
export function ProjectInspector({ target, revision, readOnly, run }: Props) {
  const [state, setState] = useState<
    { kind: "none" } | { kind: "ready"; info: Inspection } | { kind: "failed"; message: string }
  >({ kind: "none" });
  const item = target?.item ?? null;
  const diagram = target?.diagram ?? null;
  const several = (target?.elements ?? []).slice(0, MULTIPLE_LIMIT).join(",");
  const [multiple, setMultiple] = useState<ElementInfo[] | null>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: revision re-reads the items after every change.
  useEffect(() => {
    if (several === "") {
      setMultiple(null);
      return;
    }
    let live = true;
    Promise.all(several.split(",").map((guid) => projectApi.inspect(guid, diagram)))
      .then((all) => {
        if (live) {
          setMultiple(
            all.flatMap((i) =>
              i.kind === "element" ? [i as ElementInfo & { kind: "element" }] : [],
            ),
          );
        }
      })
      .catch(() => live && setMultiple(null));
    return () => {
      live = false;
    };
  }, [several, diagram, revision]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: revision re-reads the item after every change.
  useEffect(() => {
    if (item === null) {
      setState({ kind: "none" });
      return;
    }
    let live = true;
    projectApi.inspect(item, diagram).then(
      (info) => live && setState({ kind: "ready", info }),
      (e: unknown) => live && setState({ kind: "failed", message: errorMessage(e) }),
    );
    return () => {
      live = false;
    };
  }, [item, diagram, revision]);

  if (state.kind === "none") {
    return (
      <div className="empty-state">
        <span className="empty-state__icon">
          <DiagramIcon />
        </span>
        <p className="empty-state__title">Nothing selected</p>
        <p className="empty-state__text">
          Select an item in the Browser or on a diagram to see and edit its properties.
        </p>
      </div>
    );
  }
  if (state.kind === "failed") {
    return (
      <p className="panel__note panel__note--error" role="alert">
        {state.message}
      </p>
    );
  }
  if (multiple !== null && multiple.length > 1) {
    return (
      <div className="inspector__body">
        <div className="inspector__title">
          <span className="inspector__name">{multiple.length} elements</span>
        </div>
        <MultipleView infos={multiple} diagram={diagram} readOnly={readOnly} run={run} />
      </div>
    );
  }
  const info = state.info;
  const kind =
    info.kind === "element"
      ? info.typeName
      : info.kind === "connector"
        ? info.typeName
        : info.kind === "diagram"
          ? "diagram"
          : "package";
  return (
    <div className="inspector__body">
      <div className="inspector__title">
        <ModelIcon type={kind} />
        <div>
          <p className="inspector__name">{info.name || "(unnamed)"}</p>
          <p className="inspector__kind">
            {info.kind === "diagram"
              ? `${info.typeLabel} diagram`
              : info.kind === "package"
                ? "Package"
                : info.typeName}
            {readOnly ? ", read only" : ""}
          </p>
        </div>
      </div>
      {info.kind === "element" ? (
        <ElementView info={info} diagram={diagram} readOnly={readOnly} run={run} />
      ) : null}
      {info.kind === "connector" ? (
        <ConnectorView info={info} diagram={diagram} readOnly={readOnly} run={run} />
      ) : null}
      {info.kind === "diagram" ? <DiagramView info={info} readOnly={readOnly} run={run} /> : null}
      {info.kind === "package" ? <PackageView info={info} readOnly={readOnly} run={run} /> : null}
    </div>
  );
}
