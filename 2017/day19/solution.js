// Walk the path: go straight, at '+' turn to the perpendicular side that has track; collect letters and count steps.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
while (grid.length && !grid[grid.length - 1].trim()) grid.pop();
const at = (r, c) => (r >= 0 && r < grid.length && c >= 0 && c < grid[r].length ? grid[r][c] : " ");

let r = 0, c = grid[0].indexOf("|");
let dr = 1, dc = 0;
let letters = "", steps = 0;
while (at(r, c) !== " ") {
  const ch = at(r, c);
  if (/[A-Za-z]/.test(ch)) letters += ch;
  else if (ch === "+") {
    for (const [ndr, ndc] of [[dc, dr], [-dc, -dr]]) {
      if (at(r + ndr, c + ndc) !== " ") { dr = ndr; dc = ndc; break; }
    }
  }
  steps++;
  r += dr; c += dc;
}
console.log(letters);
console.log(steps);
