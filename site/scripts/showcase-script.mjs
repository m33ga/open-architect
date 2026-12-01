// The code mode script shown on the website's home page. scripts/showcase.mjs
// runs this exact text through `code_run`, so the example on the page is the
// one that drew the state machine shown next to it.

export const LIFECYCLE_SCRIPT = `const shop = "Model/Shop";
const d = oa.diagram_create({owner: shop, type: "State Machine",
                             name: "Order lifecycle"}).id;

const states = {};
for (const name of ["Placed", "Paid", "Shipped", "Delivered", "Cancelled"]) {
  states[name] = oa.element_create({owner: shop, type: "State", name,
                                    diagram: d}).id;
}

const transitions = [
  ["Placed", "Paid", "payment received"],
  ["Paid", "Shipped", "dispatched"],
  ["Shipped", "Delivered", "signed for"],
  ["Placed", "Cancelled", "cancel"],
  ["Paid", "Cancelled", "refund"],
];
for (const [from, to, name] of transitions) {
  oa.connector_create({type: "StateFlow", name,
                       source: states[from], target: states[to]});
}

oa.diagram_layout({diagram: d, direction: "left", layer_spacing: 160});
const count = Object.keys(states).length;
return \`\${count} states, \${transitions.length} transitions\`;`;
