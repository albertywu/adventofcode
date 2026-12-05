// Brute-force simulation over all plausible initial velocities (bounded by the target box).
const fs = require("fs");
const [x0, x1, y0, y1] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").match(/-?\d+/g).map(Number);
let best = null, count = 0;
for (let vx0 = 0; vx0 <= x1; vx0++) {
  for (let vy0 = y0; vy0 <= -y0; vy0++) {
    let x = 0, y = 0, top = 0, vx = vx0, vy = vy0;
    while (x <= x1 && y >= y0) {
      x += vx; y += vy; top = Math.max(top, y);
      if (vx > 0) vx--;
      vy--;
      if (x >= x0 && x <= x1 && y >= y0 && y <= y1) {
        count++;
        best = best === null ? top : Math.max(best, top);
        break;
      }
    }
  }
}
console.log(best);
console.log(count);
