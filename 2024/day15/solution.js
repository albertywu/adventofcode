// Simulate pushes on the grid. Part 2 widens the map; a push collects every cell that must move (BFS).
const fs = require("fs");
const [top, mv] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const moves = mv.replace(/\n/g, "");
const D = { "^": [-1, 0], v: [1, 0], "<": [0, -1], ">": [0, 1] };

function run(rows, boxch) {
  const g = rows.map(r => r.split(""));
  let r = 0, c = 0;
  g.forEach((row, i) => { if (row.includes("@")) { r = i; c = row.indexOf("@"); } });
  for (const m of moves) {
    const [dr, dc] = D[m];
    const todo = [[r, c]], seen = new Set([r * 1000 + c]);
    let ok = true;
    for (let i = 0; i < todo.length && ok; i++) {
      const [y, x] = todo[i], ny = y + dr, nx = x + dc, ch = g[ny][nx];
      if (ch === "#") { ok = false; break; }
      let nxt = [];
      if (ch === "O") nxt = [[ny, nx]];
      else if (ch === "[") nxt = dc === 0 ? [[ny, nx], [ny, nx + 1]] : [[ny, nx]];
      else if (ch === "]") nxt = dc === 0 ? [[ny, nx], [ny, nx - 1]] : [[ny, nx]];
      for (const [py, px] of nxt) {
        if (!seen.has(py * 1000 + px)) { seen.add(py * 1000 + px); todo.push([py, px]); }
      }
    }
    if (!ok) continue;
    const vals = todo.map(([y, x]) => g[y][x]);
    todo.forEach(([y, x]) => { g[y][x] = "."; });
    todo.forEach(([y, x], i) => { g[y + dr][x + dc] = vals[i]; });
    r += dr; c += dc;
  }
  let sum = 0;
  g.forEach((row, y) => row.forEach((ch, x) => { if (ch === boxch) sum += 100 * y + x; }));
  return sum;
}

const rows = top.split("\n");
const W = { "#": "##", O: "[]", ".": "..", "@": "@." };
const wide = rows.map(row => row.split("").map(ch => W[ch]).join(""));
console.log(run(rows, "O"));
console.log(run(wide, "["));
