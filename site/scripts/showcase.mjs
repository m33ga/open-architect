// Builds the showcase model of the website through Open Architect's own MCP
// server, the way an agent would, and exports its diagrams with the
// command line. The SVGs land in src/assets/diagrams/ and are committed;
// rerun this script after a renderer change:
//
//   cargo build -p oa-cli
//   node scripts/showcase.mjs
//
// OA_CLI overrides the executable (default: target/debug/open-architect of
// the workspace). The model is written to target/site/showcase.qea, which
// scripts/screenshots.mjs opens in the desktop application.
//
// `node scripts/showcase.mjs --model <file>` only builds the model, into
// that file, and exports nothing; the Enterprise Architect reference
// harness (`cargo xtask ea corpus`) uses it.

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { connect } from "./mcp-client.mjs";
import { LIFECYCLE_SCRIPT } from "./showcase-script.mjs";

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const root = path.resolve(site, "..");
const exe =
  process.env.OA_CLI ??
  path.join(root, "target", "debug", process.platform === "win32" ? "open-architect.exe" : "open-architect");
const work = path.join(root, "target", "site");
const modelArg = process.argv.indexOf("--model");
const modelOnly = modelArg >= 0;
if (modelOnly && !process.argv[modelArg + 1]) {
  console.error("usage: node scripts/showcase.mjs [--model <file>]");
  process.exit(2);
}
const project = modelOnly ? path.resolve(process.argv[modelArg + 1]) : path.join(work, "showcase.qea");
const out = path.join(site, "src", "assets", "diagrams");

fs.mkdirSync(path.dirname(project), { recursive: true });
fs.rmSync(project, { force: true });

const oa = await connect(exe, [project, "--create", "--access", "read-write", "--fonts", "bundled"]);
await oa.call("package_create", { parent: "Model", name: "Shop" });

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Domain model",
  image: "none",
  elements: [
    { name: "Customer", attributes: [{ name: "name", type: "String" }, { name: "email", type: "String" }] },
    {
      name: "Order",
      attributes: [
        { name: "placedAt", type: "DateTime" },
        { name: "status", type: "String" },
      ],
      operations: [{ name: "total", return_type: "Money" }, { name: "cancel" }],
    },
    { name: "OrderLine", attributes: [{ name: "quantity", type: "int" }] },
    { name: "Product", attributes: [{ name: "sku", type: "String" }, { name: "price", type: "Money" }] },
    { name: "Payment", is_abstract: true, attributes: [{ name: "amount", type: "Money" }] },
    { name: "CardPayment", attributes: [{ name: "last4", type: "String" }] },
    { name: "InvoicePayment", attributes: [{ name: "dueDate", type: "Date" }] },
    { name: "Shippable", type: "Interface", operations: [{ name: "weight", return_type: "Mass" }] },
  ],
  connectors: [
    {
      type: "Association",
      source: "Customer",
      target: "Order",
      source_end: { multiplicity: "1" },
      target_end: { multiplicity: "0..*", role: "orders" },
    },
    { type: "Composition", source: "OrderLine", target: "Order", source_end: { multiplicity: "1..*" } },
    { type: "Association", source: "OrderLine", target: "Product", target_end: { multiplicity: "1" } },
    { type: "Association", source: "Order", target: "Payment", target_end: { multiplicity: "0..1" } },
    { type: "Generalization", source: "CardPayment", target: "Payment" },
    { type: "Generalization", source: "InvoicePayment", target: "Payment" },
    { type: "Realization", source: "Order", target: "Shippable" },
  ],
  notes: [{ text: "Orders are never deleted; they are cancelled.", attach_to: ["Order"] }],
});

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Shopping",
  type: "Use Case",
  image: "none",
  elements: [
    { name: "Shopper", type: "Actor" },
    { name: "Payment provider", type: "Actor" },
    { name: "Browse catalogue", type: "UseCase" },
    { name: "Place order", type: "UseCase" },
    { name: "Pay", type: "UseCase" },
    { name: "Track delivery", type: "UseCase" },
  ],
  connectors: [
    { type: "Association", source: "Shopper", target: "Browse catalogue" },
    { type: "Association", source: "Shopper", target: "Place order" },
    { type: "Association", source: "Shopper", target: "Track delivery" },
    { type: "Include", source: "Place order", target: "Pay" },
    { type: "Association", source: "Pay", target: "Payment provider" },
  ],
});

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Services",
  type: "Component",
  image: "none",
  elements: [
    { name: "Web Shop", type: "Component" },
    { name: "Orders", type: "Component" },
    { name: "Payments", type: "Component" },
    { name: "Catalogue", type: "Component" },
    { name: "IOrders", type: "Interface" },
    { name: "IPayments", type: "Interface" },
  ],
  connectors: [
    { type: "Realization", source: "Orders", target: "IOrders" },
    { type: "Realization", source: "Payments", target: "IPayments" },
    { type: "Usage", source: "Web Shop", target: "IOrders" },
    { type: "Usage", source: "Orders", target: "IPayments" },
    { type: "Usage", source: "Web Shop", target: "Catalogue" },
  ],
});

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Production",
  type: "Deployment",
  image: "none",
  elements: [
    { name: "Browser", type: "Device" },
    { name: "App server", type: "Node" },
    { name: "Database server", type: "Node" },
    { name: "shop.war", type: "Artifact" },
    { name: "orders-db", type: "Artifact" },
  ],
  connectors: [
    { type: "CommunicationPath", source: "Browser", target: "App server", name: "HTTPS" },
    { type: "CommunicationPath", source: "App server", target: "Database server", name: "TCP" },
    { type: "Deployment", source: "shop.war", target: "App server" },
    { type: "Deployment", source: "orders-db", target: "Database server" },
  ],
});

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Fulfil order",
  type: "Activity",
  image: "none",
  elements: [
    { name: "Receive order", type: "Action" },
    { name: "In stock?", type: "Decision" },
    { name: "Pick items", type: "Action" },
    { name: "Back-order", type: "Action" },
    { name: "Merge", type: "MergeNode" },
    { name: "Ship", type: "Action" },
  ],
  connectors: [
    { type: "ControlFlow", source: "Receive order", target: "In stock?" },
    { type: "ControlFlow", source: "In stock?", target: "Pick items", guard: "yes" },
    { type: "ControlFlow", source: "In stock?", target: "Back-order", guard: "no" },
    { type: "ControlFlow", source: "Pick items", target: "Merge" },
    { type: "ControlFlow", source: "Back-order", target: "Merge" },
    { type: "ControlFlow", source: "Merge", target: "Ship" },
  ],
});

await oa.call("diagram_build", {
  package: "Model/Shop",
  name: "Checkout",
  type: "Sequence",
  image: "none",
  elements: [
    { name: "Shopper", type: "Actor" },
    { name: "web", type: "Lifeline", classifier: "Web Shop" },
    { name: "Orders", type: "Lifeline" },
    { name: "Payments", type: "Lifeline" },
    { name: "paid", type: "CombinedFragment", operator: "alt", operands: ["card accepted", "else"] },
    { name: "Authenticate", type: "InteractionUse", after: 1, covers: ["Shopper", "web"] },
    { name: "Receipt", type: "Lifeline" },
  ],
  connectors: [
    { type: "Message", source: "Shopper", target: "web", name: "checkout", arguments: "cart" },
    { type: "Message", source: "web", target: "Orders", name: "place", arguments: "cart" },
    { type: "Message", source: "Orders", target: "Payments", name: "charge", arguments: "total", fragment: "paid" },
    { type: "Message", source: "Payments", target: "Orders", name: "ok", kind: "reply", fragment: "paid" },
    { type: "Message", source: "Orders", target: "Receipt", name: "new", kind: "create", fragment: "paid" },
    { type: "Message", source: "Orders", target: "Orders", name: "cancel", fragment: "paid", operand: 1 },
    { type: "Message", source: "Orders", target: "web", name: "order", kind: "reply" },
    { type: "Message", source: "web", target: "Shopper", name: "confirmation", kind: "reply" },
  ],
});

// Horizontal layouts read better on a web page than the default top-down one.
for (const diagram of ["Shopping", "Services", "Production"]) {
  await oa.call("diagram_layout", { diagram: `Model/Shop/${diagram}`, direction: "left" });
}

// The code mode example shown on the website, run exactly as printed there.
const run = await oa.call("code_run", { name: "Order lifecycle", code: LIFECYCLE_SCRIPT });
fs.mkdirSync(work, { recursive: true });
fs.writeFileSync(path.join(work, "code-run-result.json"), `${JSON.stringify(run, null, 2)}
`);

console.error(await oa.close());
if (modelOnly) {
  console.error(`model written to ${project}`);
  process.exit(0);
}
fs.mkdirSync(out, { recursive: true });

const diagrams = {
  "Model/Shop/Domain model": "class",
  "Model/Shop/Shopping": "use-case",
  "Model/Shop/Services": "component",
  "Model/Shop/Production": "deployment",
  "Model/Shop/Fulfil order": "activity",
  "Model/Shop/Order lifecycle": "state-machine",
  "Model/Shop/Checkout": "sequence",
};
for (const [diagram, name] of Object.entries(diagrams)) {
  execFileSync(exe, [
    "export",
    project,
    "--diagram",
    diagram,
    "--format",
    "svg",
    "--fonts",
    "bundled",
    "--svg-text",
    "outlines",
    "-o",
    path.join(out, `${name}.svg`),
  ]);
  console.error(`exported ${diagram} -> src/assets/diagrams/${name}.svg`);
}
