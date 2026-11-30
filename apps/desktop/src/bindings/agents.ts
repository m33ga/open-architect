// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type AgentAccess = "off" | "read-only" | "read-write" | "confirm-destructive";

export type RecentClient = {
/**
 * The name the client gave.
 */
name: string,
/**
 * Its last call, milliseconds since the Unix epoch.
 */
lastSeen: number,
/**
 * Calls in the log.
 */
calls: number, };

export type AgentsStatus = {
/**
 * The user switched agent connections on.
 */
enabled: boolean,
/**
 * The server listens.
 */
running: boolean,
/**
 * The port it listens on, or will.
 */
port: number,
/**
 * `http://127.0.0.1:<port>/mcp`.
 */
url: string,
/**
 * Why it does not run, when it should.
 */
error: string | null,
/**
 * Calls running now.
 */
busy: number,
/**
 * The window's project, when one is open.
 */
project: string | null,
/**
 * What agents may do with it.
 */
access: AgentAccess,
/**
 * Clients that called in the last 30 minutes, latest first.
 */
clients: Array<RecentClient>,
/**
 * Consecutive agent steps at the top of the window's undo history.
 */
revertible: number, };

export type ActivityEntry = {
/**
 * Sequence number.
 */
seq: number,
/**
 * Start, milliseconds since the Unix epoch.
 */
time: number,
/**
 * Client name.
 */
client: string,
/**
 * Tool.
 */
tool: string,
/**
 * Arguments, shortened.
 */
arguments: string,
/**
 * The call succeeded.
 */
ok: boolean,
/**
 * Why it failed.
 */
error: string | null,
/**
 * Duration in milliseconds.
 */
millis: number,
/**
 * Elements created or changed (GUIDs).
 */
elements: Array<string>,
/**
 * Connectors created or changed (GUIDs).
 */
connectors: Array<string>,
/**
 * Diagrams created or changed (GUIDs).
 */
diagrams: Array<string>, };

export type ConfirmRequest = {
/**
 * Identifies the question in [`agents_confirm`].
 */
id: number,
/**
 * The client asking.
 */
client: string,
/**
 * What the agent wants to do.
 */
message: string, };

export type OpenDiagram = {
/**
 * The diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs to select.
 */
elements: Array<string>,
/**
 * Connector GUIDs to select.
 */
connectors: Array<string>, };

export type Reverted = {
/**
 * Agent steps undone.
 */
steps: number,
/**
 * Agent steps left below a step of the user's (they are not undone).
 */
left: number, };

export type ConnectInfo = {
/**
 * `claude-code`, `claude-desktop`, `cursor`, `vscode`, `codex` or
 * `gemini`.
 */
client: string,
/**
 * The product name.
 */
label: string,
/**
 * `user` or `project`.
 */
scope: string,
/**
 * The configuration file that would change.
 */
file: string | null,
/**
 * That file exists now.
 */
exists: boolean,
/**
 * The file's content before.
 */
before: string | null,
/**
 * The file's content after the change, every other entry kept.
 */
after: string | null,
/**
 * The client's own command, for copying.
 */
command: string | null,
/**
 * The entry alone, for copying into the file by hand.
 */
snippet: string | null,
/**
 * The file already has this exact entry.
 */
installed: boolean,
/**
 * Open Architect can make the change itself.
 */
canInstall: boolean,
/**
 * How to load the change.
 */
hint: string,
/**
 * Why the file cannot be changed, when it cannot.
 */
problem: string | null, };

export type Connected = {
/**
 * What happened, for the user.
 */
message: string,
/**
 * The backup of the previous file.
 */
backup: string | null, };
