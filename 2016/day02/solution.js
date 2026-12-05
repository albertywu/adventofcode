// Simulate moves on two keypad layouts; a move onto a blank cell is ignored.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const PAD1 = ["123", "456", "789"];
const PAD2 = ["  1  ", " 234 ", "56789", " ABC ", "  D  "];
const D = { U: [-1, 0], D: [1, 0], L: [0, -1], R: [0, 1] };
function code(pad) {
  let r = 0, c = 0;
  pad.forEach((row, i) => { if (row.includes("5")) { r = i; c = row.indexOf("5"); } });
  let out = "";
  for (const ln of lines) {
    for (const ch of ln) {
      const nr = r + D[ch][0], nc = c + D[ch][1];
      if (nr >= 0 && nr < pad.length && nc >= 0 && nc < pad[nr].length && pad[nr][nc] !== " ") { r = nr; c = nc; }
    }
    out += pad[r][c];
  }
  return out;
}
console.log(code(PAD1));
console.log(code(PAD2));
