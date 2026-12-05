// For each tree look in 4 directions: visible if all trees on one side are shorter (p1); scenic score = product of view distances (p2).
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l).map((l) => [...l].map(Number));
const R = g.length, C = g[0].length;
let p1 = 0, p2 = 0;
for (let r = 0; r < R; r++)
  for (let c = 0; c < C; c++) {
    const h = g[r][c];
    let visible = false, score = 1;
    for (const [dr, dc] of [[0, 1], [0, -1], [1, 0], [-1, 0]]) {
      let rr = r + dr, cc = c + dc, dist = 0, blocked = false;
      while (rr >= 0 && rr < R && cc >= 0 && cc < C) {
        dist++;
        if (g[rr][cc] >= h) { blocked = true; break; }
        rr += dr; cc += dc;
      }
      if (!blocked) visible = true;
      score *= dist;
    }
    if (visible) p1++;
    p2 = Math.max(p2, score);
  }
console.log(p1);
console.log(p2);
