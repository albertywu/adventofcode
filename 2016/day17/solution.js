// BFS over (room, path) states; doors open per MD5(passcode+path). Part 1 = first path to the vault,
// part 2 = length of the longest path that reaches it (paths stop at the vault).
const fs = require("fs");
const crypto = require("crypto");
const pw = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const DIRS = [["U", 0, -1], ["D", 0, 1], ["L", -1, 0], ["R", 1, 0]];

let shortest = null, longest = 0;
let level = [[0, 0, ""]];
while (level.length) {
  const next = [];
  for (const [x, y, path] of level) {
    if (x === 3 && y === 3) {
      if (shortest === null) shortest = path;
      longest = path.length;
      continue;
    }
    const h = crypto.createHash("md5").update(pw + path).digest("hex").slice(0, 4);
    DIRS.forEach(([d, dx, dy], i) => {
      const nx = x + dx, ny = y + dy;
      if ("bcdef".includes(h[i]) && nx >= 0 && nx < 4 && ny >= 0 && ny < 4) next.push([nx, ny, path + d]);
    });
  }
  level = next;
}
console.log(shortest);
console.log(longest);
