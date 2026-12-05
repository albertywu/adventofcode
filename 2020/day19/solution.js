// Matcher returning the set of reachable end positions per rule (handles the recursive part-2 rules 8 and 11).
const [top, bottom] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const msgs = bottom.split("\n");
const rules = new Map();
for (const l of top.split("\n")) {
  const [k, v] = l.split(": ");
  rules.set(Number(k), v.startsWith('"') ? v[1] : v.split(" | ").map((a) => a.split(" ").map(Number)));
}
function matches(s) {
  const ends = (r, pos) => {
    const rule = rules.get(r);
    if (typeof rule === "string") return s.startsWith(rule, pos) ? new Set([pos + 1]) : new Set();
    const out = new Set();
    for (const alt of rule) {
      let cur = new Set([pos]);
      for (const sub of alt) {
        const next = new Set();
        for (const p of cur) for (const e of ends(sub, p)) next.add(e);
        cur = next;
        if (!cur.size) break;
      }
      for (const e of cur) out.add(e);
    }
    return out;
  };
  return ends(0, 0).has(s.length);
}
console.log(String(msgs.filter(matches).length));
rules.set(8, [[42], [42, 8]]);
rules.set(11, [[42, 31], [42, 11, 31]]);
console.log(String(msgs.filter(matches).length));
