// Day 19: part 1 runs each part through the workflows; part 2 pushes (x,m,a,s) value ranges through, splitting at each rule.
const fs = require("fs");
const [wfText, partsText] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const flows = {};
for (const line of wfText.split("\n")) {
  const [name, rest] = line.slice(0, -1).split("{");
  flows[name] = rest.split(",").map(r => {
    if (!r.includes(":")) return { cat: null, dest: r };
    const [cond, dest] = r.split(":");
    return { cat: cond[0], op: cond[1], val: Number(cond.slice(2)), dest };
  });
}
function accepted(part) {
  let cur = "in";
  while (cur !== "A" && cur !== "R") {
    for (const r of flows[cur]) {
      if (r.cat === null || (r.op === "<" ? part[r.cat] < r.val : part[r.cat] > r.val)) { cur = r.dest; break; }
    }
  }
  return cur === "A";
}
let total = 0;
for (const line of partsText.split("\n")) {
  const part = {};
  for (const kv of line.replace(/[{}]/g, "").split(",")) { const [k, v] = kv.split("="); part[k] = Number(v); }
  if (accepted(part)) total += Object.values(part).reduce((a, b) => a + b, 0);
}
console.log(total);
function count(cur, ranges) {
  if (cur === "R") return 0n;
  if (cur === "A") return Object.values(ranges).reduce((p, [lo, hi]) => p * BigInt(hi - lo + 1), 1n);
  let n = 0n;
  for (const r of flows[cur]) {
    if (r.cat === null) return n + count(r.dest, ranges);
    const [lo, hi] = ranges[r.cat];
    let yes, no;
    if (r.op === "<") { yes = [lo, Math.min(hi, r.val - 1)]; no = [Math.max(lo, r.val), hi]; }
    else { yes = [Math.max(lo, r.val + 1), hi]; no = [lo, Math.min(hi, r.val)]; }
    if (yes[0] <= yes[1]) n += count(r.dest, { ...ranges, [r.cat]: yes });
    if (no[0] > no[1]) return n;
    ranges = { ...ranges, [r.cat]: no };
  }
  return n;
}
console.log(String(count("in", { x: [1, 4000], m: [1, 4000], a: [1, 4000], s: [1, 4000] })));
