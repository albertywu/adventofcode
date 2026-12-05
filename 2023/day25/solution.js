// Day 25: find the 3-edge cut with unit-capacity max-flow (BFS augmenting paths) from a fixed source to every other node.
// A sink on the far side has max flow exactly 3; the residual-reachable set from the source is then one component. Part 2 is the free star.
const fs = require("fs");
const ids = new Map(), edges = [];
const nid = name => { if (!ids.has(name)) ids.set(name, ids.size); return ids.get(name); };
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n")) {
  const [a, rest] = line.split(": ");
  for (const b of rest.split(" ")) edges.push([nid(a), nid(b)]);
}
const n = ids.size;
const adj = Array.from({ length: n }, () => []);
const to = [], cap = [];
for (const [a, b] of edges) for (const [u, v] of [[a, b], [b, a]]) { adj[u].push(to.length); to.push(v); cap.push(1); }

function maxFlow(s, t, limit) {
  const res = cap.slice();
  let flow = 0;
  while (flow < limit) {
    const prev = new Int32Array(n).fill(-2);
    prev[s] = -1;
    const q = [s];
    for (let h = 0; h < q.length && prev[t] === -2; h++) {
      const u = q[h];
      for (const e of adj[u]) if (res[e] > 0 && prev[to[e]] === -2) { prev[to[e]] = e; q.push(to[e]); }
    }
    if (prev[t] === -2) { let size = 0; for (let i = 0; i < n; i++) if (prev[i] !== -2) size++; return [flow, size]; }
    for (let v = t; v !== s; v = to[prev[v] ^ 1]) { res[prev[v]]--; res[prev[v] ^ 1]++; }
    flow++;
  }
  return [flow, 0];
}
for (let t = 1; t < n; t++) {
  const [flow, size] = maxFlow(0, t, 4);
  if (flow === 3) { console.log(size * (n - size)); break; }
}
console.log("*");
