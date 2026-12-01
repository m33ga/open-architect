// A minimal MCP client over stdio for the site's build scripts: starts
// `open-architect mcp ...`, initializes, and calls tools one at a time.

import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

export async function connect(exe, args, options = {}) {
  const child = spawn(exe, ["mcp", ...args], {
    stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env, ...options.env },
  });
  const pending = new Map();
  let next = 1;
  let stderr = "";
  child.stderr.on("data", (d) => {
    stderr += d;
  });
  createInterface({ input: child.stdout }).on("line", (line) => {
    const msg = JSON.parse(line);
    const waiter = pending.get(msg.id);
    if (waiter) {
      pending.delete(msg.id);
      waiter(msg);
    }
  });
  const request = (method, params) =>
    new Promise((resolve, reject) => {
      const id = next++;
      pending.set(id, (msg) => (msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result)));
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    });
  await request("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: options.client ?? "site-build", version: "1" },
  });
  child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
  return {
    async call(name, args) {
      const result = await request("tools/call", { name, arguments: args });
      if (result.isError) {
        throw new Error(`${name}: ${result.content?.map((c) => c.text).join(" ")}`);
      }
      return result.structuredContent ?? result;
    },
    close() {
      child.stdin.end();
      return new Promise((resolve) => child.on("close", () => resolve(stderr)));
    },
  };
}
