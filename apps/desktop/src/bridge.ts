// Typed access to the Rust commands of the desktop shell. Every payload type
// is generated from Rust (see src/bindings), so a change on one side that the
// other does not follow fails the type check.

import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";

export type { AppInfo };

/** Returns the product name and version reported by the Rust side. */
export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}
