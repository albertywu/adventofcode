// Day 11: cellular automaton on seats. Part 1 counts 8 neighbours (leave at 4); part 2 looks along each ray to the first seat (leave at 5).
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const H = grid.length, W = grid[0].length;
const DIRS = [];
for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (dy || dx) DIRS.push([dy, dx]);
const inside = (y, x) => y >= 0 && y < H && x >= 0 && x < W;

function settle(sight, limit) {
  const seats = [], idx = new Map();
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) if (grid[y][x] !== ".") { idx.set(y * W + x, seats.length); seats.push([y, x]); }
  const nb = seats.map(([y, x]) => {
    const l = [];
    for (const [dy, dx] of DIRS) {
      let ny = y + dy, nx = x + dx;
      while (sight && inside(ny, nx) && grid[ny][nx] === ".") { ny += dy; nx += dx; }
      if (inside(ny, nx) && grid[ny][nx] !== ".") l.push(idx.get(ny * W + nx));
    }
    return l;
  });
  let occ = new Array(seats.length).fill(false);
  for (;;) {
    const next = occ.map((o, i) => {
      const n = nb[i].filter((j) => occ[j]).length;
      return o ? n < limit : n === 0;
    });
    if (next.every((v, i) => v === occ[i])) return occ.filter(Boolean).length;
    occ = next;
  }
}
console.log(settle(false, 4));
console.log(settle(true, 5));
