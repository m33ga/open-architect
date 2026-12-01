// The Agents panel (FR-MCP-014, FR-MCP-100, FR-MCP-103, FR-MCP-104): is
// the agent connection on, which clients use it, how to connect one, what
// agents did, and undoing it. It is built on the shell's panel, field and
// button styles; its own layout is in agents.css.

import { useCallback, useEffect, useId, useMemo, useState } from "react";
import type { ActivityEntry, AgentAccess, AgentsStatus, ConnectInfo } from "../bindings/agents";
import { errorMessage } from "../bridge";
import { agentsApi, onActivity, onStatusChange, subscribe } from "./api";
import {
  ACCESS_LEVELS,
  type ActivityFilter,
  argumentsLabel,
  CLIENTS,
  type ClientEntry,
  changedCount,
  changeSummary,
  connectionState,
  EXAMPLE_PROMPTS,
  filterActivity,
  formatDuration,
  formatTime,
  mergeActivity,
  NO_FILTER,
  stateLabel,
  toolLabel,
} from "./model";
import "./agents.css";

interface Props {
  /** Selects items of an activity entry on the canvas. */
  onShowItems: (entry: ActivityEntry) => void;
  /** Reports a result or failure in the status bar. */
  say: (text: string, error?: boolean) => void;
}

function copy(text: string, say: Props["say"], what: string) {
  navigator.clipboard.writeText(text).then(
    () => say(`${what} copied.`),
    () => say(`${what} could not be copied.`, true),
  );
}

function StatusCard({
  status,
  now,
  onToggle,
  onPort,
}: {
  status: AgentsStatus;
  now: number;
  onToggle: (enabled: boolean) => Promise<unknown>;
  onPort: (port: number) => void;
}) {
  const state = connectionState(status, now);
  const toggleId = useId();
  // The switch moves at once; the status confirms it (or puts it back).
  const [wanted, setWanted] = useState<boolean | null>(null);
  const [port, setPort] = useState(String(status.port));
  useEffect(() => setPort(String(status.port)), [status.port]);
  const portValue = Number(port);
  const portValid = Number.isInteger(portValue) && portValue >= 1024 && portValue <= 65535;
  return (
    <section className="panel__section agents-card" aria-label="Connection">
      <div className="agents-card__state" data-state={state.kind}>
        <span className="agents-dot" aria-hidden="true" />
        <span className="agents-card__label" role="status">
          {stateLabel(state)}
        </span>
      </div>
      {state.kind === "error" ? (
        <p className="panel__note panel__note--error" role="alert">
          {state.message}
        </p>
      ) : null}
      <label className="agents-switch" htmlFor={toggleId}>
        <input
          id={toggleId}
          type="checkbox"
          checked={wanted ?? status.enabled}
          onChange={(event) => {
            const next = event.currentTarget.checked;
            setWanted(next);
            onToggle(next).finally(() => setWanted(null));
          }}
        />
        <span>Allow agents to connect</span>
      </label>
      <p className="panel__note">
        {status.enabled
          ? "Agents on this computer can work on the project open in this window. Every change is an undo step."
          : "Off: no agent can reach Open Architect. Agents started by a client still work on project files that are not open here."}
      </p>
      <div className="agents-row">
        <label className="agents-row__label" htmlFor={`${toggleId}-port`}>
          Port
        </label>
        <input
          id={`${toggleId}-port`}
          className="input agents-port"
          inputMode="numeric"
          value={port}
          aria-invalid={!portValid}
          onChange={(event) => setPort(event.currentTarget.value)}
          onBlur={() => {
            if (portValid && portValue !== status.port) {
              onPort(portValue);
            } else {
              setPort(String(status.port));
            }
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.currentTarget.blur();
            }
          }}
        />
        <code className="agents-url" title="Streamable HTTP endpoint (needs the token)">
          {status.url}
        </code>
      </div>
    </section>
  );
}

function AccessSection({
  status,
  onAccess,
}: {
  status: AgentsStatus;
  onAccess: (access: AgentAccess) => void;
}) {
  const id = useId();
  if (status.project === null) {
    return (
      <section className="panel__section" aria-labelledby={id}>
        <h3 id={id} className="panel__heading">
          This project
        </h3>
        <p className="panel__note">Open a project to let agents work on it.</p>
      </section>
    );
  }
  const current = ACCESS_LEVELS.find((a) => a.value === status.access);
  return (
    <section className="panel__section" aria-labelledby={id}>
      <h3 id={id} className="panel__heading">
        This project
      </h3>
      <label className="agents-row agents-row--stack" htmlFor={`${id}-access`}>
        <span className="agents-row__label">What agents may do</span>
        <select
          id={`${id}-access`}
          className="select"
          value={status.access}
          onChange={(event) => onAccess(event.currentTarget.value as AgentAccess)}
        >
          {ACCESS_LEVELS.map((a) => (
            <option key={a.value} value={a.value}>
              {a.label}
            </option>
          ))}
        </select>
      </label>
      {current ? <p className="panel__note">{current.detail}</p> : null}
    </section>
  );
}

function ConnectDetails({
  client,
  say,
  onDone,
}: {
  client: ClientEntry;
  say: Props["say"];
  onDone: () => void;
}) {
  const [scope, setScope] = useState<"user" | "project">("user");
  const [info, setInfo] = useState<ConnectInfo | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [showFile, setShowFile] = useState(false);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<string | null>(null);
  const load = useCallback(() => {
    agentsApi.connectInfo(client.id, scope).then(
      (next) => {
        setInfo(next);
        setProblem(null);
      },
      (error: unknown) => setProblem(errorMessage(error)),
    );
  }, [client.id, scope]);
  useEffect(() => {
    setResult(null);
    load();
  }, [load]);
  const install = () => {
    setBusy(true);
    agentsApi.connect(client.id, scope).then(
      (done) => {
        setBusy(false);
        setResult(done.backup === null ? done.message : `${done.message} Backup: ${done.backup}`);
        say(`${client.label} connected.`);
        load();
      },
      (error: unknown) => {
        setBusy(false);
        setResult(null);
        setProblem(errorMessage(error));
      },
    );
  };
  return (
    <div className="agents-connect">
      <fieldset className="agents-segments">
        <legend className="visually-hidden">Where</legend>
        <button
          type="button"
          aria-pressed={scope === "user"}
          className="agents-segment"
          onClick={() => setScope("user")}
        >
          Everywhere
        </button>
        <button
          type="button"
          aria-pressed={scope === "project"}
          className="agents-segment"
          disabled={client.project === null}
          title={client.project === null ? `${client.label} has no project settings` : undefined}
          onClick={() => setScope("project")}
        >
          This project
        </button>
      </fieldset>
      <p className="panel__note">
        {scope === "user"
          ? `${client.user}. The agent works on the project open in Open Architect.`
          : `${client.project ?? ""}. The agent works on this project, also while Open Architect is closed.`}
      </p>
      {problem !== null ? (
        <p className="panel__note panel__note--error" role="alert">
          {problem}
        </p>
      ) : null}
      {info === null ? (
        problem === null ? (
          <p className="panel__note">Reading the client's settings.</p>
        ) : null
      ) : (
        <>
          {info.command !== null ? (
            <div className="agents-copy">
              <span className="agents-row__label">Command</span>
              <code className="agents-code">{info.command}</code>
              <button
                type="button"
                className="button"
                onClick={() => copy(info.command ?? "", say, "The command")}
              >
                Copy
              </button>
            </div>
          ) : null}
          {info.file !== null ? (
            <div className="agents-copy">
              <span className="agents-row__label">
                {info.exists ? "Changes" : "Creates"} {info.file}
              </span>
              <pre className="agents-code agents-code--block">
                {showFile ? (info.after ?? "") : (info.snippet ?? "")}
              </pre>
              <div className="agents-buttons">
                <button
                  type="button"
                  className="link-button"
                  onClick={() => setShowFile(!showFile)}
                >
                  {showFile ? "Show only the entry" : "Show the whole file after the change"}
                </button>
                <button
                  type="button"
                  className="button"
                  onClick={() => copy(info.snippet ?? "", say, "The entry")}
                >
                  Copy
                </button>
              </div>
              {info.exists ? (
                <p className="panel__note">
                  Other entries and settings are kept; the previous file is saved next to it as a
                  backup.
                </p>
              ) : null}
            </div>
          ) : null}
          <div className="agents-buttons">
            {info.installed ? (
              <span className="agents-done">Already connected</span>
            ) : (
              <button
                type="button"
                className="button button--primary"
                disabled={!info.canInstall || busy}
                onClick={install}
              >
                {info.file === null ? `Add to ${info.label}` : "Write the change"}
              </button>
            )}
            <button type="button" className="button" onClick={onDone}>
              Close
            </button>
          </div>
          {result !== null ? (
            <p className="panel__note" role="status">
              {result}
            </p>
          ) : (
            <p className="panel__note">{info.hint}</p>
          )}
        </>
      )}
    </div>
  );
}

function ConnectSection({ say }: { say: Props["say"] }) {
  const id = useId();
  const [open, setOpen] = useState<string | null>(null);
  return (
    <section className="panel__section" aria-labelledby={id}>
      <h3 id={id} className="panel__heading">
        Connect an agent
      </h3>
      <ul className="agents-clients">
        {CLIENTS.map((client) => (
          <li key={client.id} className="agents-client">
            <div className="agents-client__head">
              <span className="agents-client__name">{client.label}</span>
              <button
                type="button"
                className="button"
                aria-expanded={open === client.id}
                onClick={() => setOpen(open === client.id ? null : client.id)}
              >
                {open === client.id ? "Hide" : "Connect"}
              </button>
            </div>
            {open === client.id ? (
              <ConnectDetails client={client} say={say} onDone={() => setOpen(null)} />
            ) : null}
          </li>
        ))}
      </ul>
    </section>
  );
}

function ActivityItem({
  entry,
  onShow,
}: {
  entry: ActivityEntry;
  onShow: (entry: ActivityEntry) => void;
}) {
  const changed = changedCount(entry);
  const summary = changeSummary(entry);
  const detail = entry.ok ? summary || argumentsLabel(entry.arguments) : entry.error;
  return (
    <li className="agents-activity__item" data-ok={entry.ok}>
      <button
        type="button"
        className="agents-activity__button"
        disabled={changed === 0}
        title={changed > 0 ? "Select what this call changed" : entry.arguments}
        onClick={() => onShow(entry)}
      >
        <span className="agents-activity__line">
          <span className="agents-dot" data-ok={entry.ok} aria-hidden="true" />
          <span className="agents-activity__tool">{toolLabel(entry.tool)}</span>
          <span className="agents-activity__meta">
            {formatTime(entry.time)}, {formatDuration(entry.millis)}
          </span>
        </span>
        <span className="agents-activity__detail">{detail}</span>
        {entry.client !== "" ? (
          <span className="agents-activity__client">{entry.client}</span>
        ) : null}
      </button>
    </li>
  );
}

function ActivitySection({
  entries,
  onShow,
  onClear,
}: {
  entries: readonly ActivityEntry[];
  onShow: (entry: ActivityEntry) => void;
  onClear: () => void;
}) {
  const id = useId();
  const [filter, setFilter] = useState<ActivityFilter>(NO_FILTER);
  const shown = useMemo(() => filterActivity(entries, filter).reverse(), [entries, filter]);
  return (
    <section className="panel__section agents-activity" aria-labelledby={id}>
      <div className="agents-section-head">
        <h3 id={id} className="panel__heading">
          Activity
        </h3>
        <button
          type="button"
          className="link-button"
          disabled={entries.length === 0}
          onClick={onClear}
        >
          Clear
        </button>
      </div>
      <input
        className="input"
        type="search"
        placeholder="Filter by tool, client or text"
        aria-label="Filter the activity"
        value={filter.text}
        onChange={(event) => setFilter({ ...filter, text: event.currentTarget.value })}
      />
      <div className="agents-filters">
        <label className="check">
          <input
            type="checkbox"
            checked={filter.changesOnly}
            onChange={(event) => setFilter({ ...filter, changesOnly: event.currentTarget.checked })}
          />
          Changes only
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={filter.errorsOnly}
            onChange={(event) => setFilter({ ...filter, errorsOnly: event.currentTarget.checked })}
          />
          Errors only
        </label>
      </div>
      {entries.length === 0 ? (
        <p className="panel__note">The calls agents make appear here, newest first.</p>
      ) : shown.length === 0 ? (
        <p className="panel__note">No call matches the filter.</p>
      ) : (
        <ul className="agents-activity__list" aria-label="Agent calls">
          {shown.map((entry) => (
            <ActivityItem key={entry.seq} entry={entry} onShow={onShow} />
          ))}
        </ul>
      )}
    </section>
  );
}

function GuideSection({ say }: { say: Props["say"] }) {
  const id = useId();
  return (
    <section className="panel__section" aria-labelledby={id}>
      <h3 id={id} className="panel__heading">
        Working with an agent
      </h3>
      <ol className="agents-guide">
        <li>Open the project here and switch agents on.</li>
        <li>Connect your agent above, then restart it.</li>
        <li>
          Ask in plain words. The agent builds whole diagrams in one step and checks its work from
          an image; "the selected class" means your selection here.
        </li>
        <li>Every change is an undo step; undo agent changes below at any time.</li>
      </ol>
      <p className="panel__note">Try one of these:</p>
      <ul className="agents-prompts">
        {EXAMPLE_PROMPTS.map((prompt) => (
          <li key={prompt}>
            <button
              type="button"
              className="agents-prompt"
              title="Copy"
              onClick={() => copy(prompt, say, "The prompt")}
            >
              {prompt}
            </button>
          </li>
        ))}
      </ul>
      <p className="panel__note">
        The guide "Connect your agent" and the tool and code mode reference are in the documentation
        folder of Open Architect (docs/agents.md and docs/mcp.md).
      </p>
    </section>
  );
}

export function AgentsPanel({ onShowItems, say }: Props) {
  const [status, setStatus] = useState<AgentsStatus | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [entries, setEntries] = useState<ActivityEntry[]>([]);
  const [now, setNow] = useState(() => Date.now());

  const refresh = useCallback(() => {
    agentsApi.status().then(
      (next) => {
        setStatus(next);
        setFailure(null);
      },
      (error: unknown) => setFailure(errorMessage(error)),
    );
  }, []);

  useEffect(() => {
    refresh();
    agentsApi.activity().then(
      (all) => setEntries((current) => mergeActivity(current, all)),
      () => {},
    );
    const stop = subscribe([
      onStatusChange(refresh),
      onActivity((entry) => {
        setEntries((current) => mergeActivity(current, [entry]));
        refresh();
      }),
    ]);
    const timer = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => {
      window.clearInterval(timer);
      stop();
    };
  }, [refresh]);

  const run = (promise: Promise<AgentsStatus>) =>
    promise.then(setStatus, (error: unknown) => say(errorMessage(error), true));

  if (status === null) {
    return (
      <div className="panel__body">
        <p className={`panel__note${failure ? " panel__note--error" : ""}`}>
          {failure ?? "Reading the agent connection."}
        </p>
      </div>
    );
  }
  const revert = () => {
    agentsApi.revert().then(
      (done) => {
        say(
          done.left > 0
            ? `Undid ${done.steps} agent changes; ${done.left} older ones are below your own edits.`
            : `Undid ${done.steps} agent changes. Redo brings them back.`,
        );
        refresh();
      },
      (error: unknown) => say(errorMessage(error), true),
    );
  };
  return (
    <div className="panel__body agents">
      <StatusCard
        status={status}
        now={now}
        onToggle={(enabled) => run(agentsApi.setEnabled(enabled, status.port))}
        onPort={(port) => run(agentsApi.setEnabled(status.enabled, port))}
      />
      <AccessSection status={status} onAccess={(access) => run(agentsApi.setAccess(access))} />
      {status.revertible > 0 ? (
        <section className="panel__section" aria-label="Undo agent changes">
          <button type="button" className="button agents-wide" onClick={revert}>
            Undo agent changes ({status.revertible} step{status.revertible === 1 ? "" : "s"})
          </button>
          <p className="panel__note">
            Undoes what agents did since your last own edit. Redo brings it back.
          </p>
        </section>
      ) : null}
      <ConnectSection say={say} />
      <ActivitySection
        entries={entries}
        onShow={onShowItems}
        onClear={() => {
          agentsApi.clearActivity().then(
            () => setEntries([]),
            (error: unknown) => say(errorMessage(error), true),
          );
        }}
      />
      <GuideSection say={say} />
    </div>
  );
}
