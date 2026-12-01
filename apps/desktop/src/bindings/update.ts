// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type UpdateCheck = { "state": "unavailable",
/**
 * What the user should do instead.
 */
reason: string, } | { "state": "upToDate",
/**
 * The running version.
 */
current: string, } | { "state": "available",
/**
 * The running version.
 */
current: string,
/**
 * The new version.
 */
version: string,
/**
 * Release notes, Markdown.
 */
notes: string,
/**
 * Publication date, RFC 3339, when the release states one.
 */
date: string | null, };

export type UpdateProgress = {
/**
 * Bytes downloaded so far.
 */
downloaded: number,
/**
 * Size of the download, when the server states it.
 */
total: number | null, };
