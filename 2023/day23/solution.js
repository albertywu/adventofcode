// Day 23: compress the maze into a graph of junctions (edge = corridor length), then DFS for the longest simple path. Part 1 obeys slopes, part 2 ignores them.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const H = grid.length, W = grid[0].length;
const start = [0, grid[0].indexOf(".")], end = [H - 1, grid[H - 1].indexOf(".")];
const SLOPE = { ">": [0, 1], "<": [0, -1], "^": [-1, 0], v: [1, 0] };
const key = (r, c) => r * W + c;

function neighbors(r, c, slopes) {
  const ch = grid[r][c];
  const moves = slopes && ch in SLOPE ? [SLOPE[ch]] : [[0, 1], [0, -1], [1, 0], [-1, 0]];
  const out = [];
  for (const [dr, dc] of moves) {
    const nr = r + dr, nc = c + dc;
    if (nr >= 0 && nr < H && nc >= 0 && nc < W && grid[nr][nc] !== "#") out.push([nr, nc]);
  }
  return out;
}
function longest(slopes) {
  const ids = new Map();
  const add = (r, c) => { if (!ids.has(key(r, c))) ids.set(key(r, c), ids.size); };
  add(...start); add(...end);
  for (let r = 0; r < H; r++) for (let c = 0; c < W; c++)
    if (grid[r][c] !== "#" && neighbors(r, c, false).length > 2) add(r, c);
  const edges = Array.from({ length: ids.size }, () => []);
  for (const [k, id] of ids) {
    const node = [Math.floor(k / W), k % W];
    for (const first of neighbors(...node, slopes)) {
      let prev = node, cur = first, length = 1;
      while (!ids.has(key(...cur))) {
        const nxt = neighbors(...cur, slopes).filter(n => n[0] !== prev[0] || n[1] !== prev[1]);
        if (!nxt.length) break;
        prev = cur; cur = nxt[0]; length++;
      }
      if (ids.has(key(...cur))) edges[id].push([ids.get(key(...cur)), length]);
    }
  }
  const goal = ids.get(key(...end));
  const seen = new Uint8Array(ids.size);
  let best = -1;
  function dfs(u, dist) {
    if (u === goal) { best = Math.max(best, dist); return; }
    for (const [v, w] of edges[u]) if (!seen[v]) { seen[v] = 1; dfs(v, dist + w); seen[v] = 0; }
  }
  const s = ids.get(key(...start));
  seen[s] = 1;
  dfs(s, 0);
  return best;
}
console.log(longest(true));
console.log(longest(false));
