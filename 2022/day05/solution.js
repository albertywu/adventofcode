// Parse stacks from the drawing (crate letters at column 1+4i), then apply moves one-by-one (p1) or in bulk (p2).
const fs = require("fs");
const [top, moves] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trimEnd().split("\n\n");
const rows = top.split("\n").slice(0, -1);
const n = Math.floor((rows[rows.length - 1].length + 1) / 4);
const stacks = Array.from({ length: n }, () => []);
for (const row of rows.slice().reverse())
  for (let i = 0; i < n; i++) {
    const c = row[1 + 4 * i];
    if (c !== undefined && c !== " ") stacks[i].push(c);
  }
function run(bulk) {
  const st = stacks.map((s) => s.slice());
  for (const m of moves.split("\n")) {
    const [k, a, b] = m.match(/\d+/g).map(Number);
    const chunk = st[a - 1].splice(st[a - 1].length - k, k);
    st[b - 1].push(...(bulk ? chunk : chunk.reverse()));
  }
  return st.map((s) => s[s.length - 1] || "").join("");
}
console.log(run(false));
console.log(run(true));
