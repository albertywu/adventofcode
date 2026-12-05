// Flood-fill regions; perimeter = plot edges facing a different plant, sides = number of region corners.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const R = g.length, C = g[0].length;
const at = (r, c) => (r >= 0 && r < R && c >= 0 && c < C ? g[r][c] : null);
const seen = Array.from({ length: R }, () => new Array(C).fill(false));
const ORTH = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const DIAG = [[1, 1], [1, -1], [-1, 1], [-1, -1]];
let p1 = 0, p2 = 0;
for (let sr = 0; sr < R; sr++) {
  for (let sc = 0; sc < C; sc++) {
    if (seen[sr][sc]) continue;
    const ch = g[sr][sc];
    seen[sr][sc] = true;
    const stack = [[sr, sc]];
    const cells = [];
    while (stack.length) {
      const [r, c] = stack.pop();
      cells.push([r, c]);
      for (const [dr, dc] of ORTH) {
        const nr = r + dr, nc = c + dc;
        if (at(nr, nc) === ch && !seen[nr][nc]) {
          seen[nr][nc] = true;
          stack.push([nr, nc]);
        }
      }
    }
    let perim = 0, corners = 0;
    for (const [r, c] of cells) {
      for (const [dr, dc] of ORTH) if (at(r + dr, c + dc) !== ch) perim++;
      // corners: for each diagonal direction, check the two orthogonal neighbours and the diagonal
      for (const [dr, dc] of DIAG) {
        const a = at(r + dr, c) === ch, b = at(r, c + dc) === ch, d = at(r + dr, c + dc) === ch;
        if ((!a && !b) || (a && b && !d)) corners++;
      }
    }
    p1 += cells.length * perim;
    p2 += cells.length * corners;
  }
}
console.log(p1);
console.log(p2);
