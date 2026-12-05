// Day 6: 1000x1000 grid; part 1 on/off/toggle booleans, part 2 brightness (+1, -1 floored at 0, +2).
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const on = new Uint8Array(1e6), bright = new Int32Array(1e6);
for (const line of lines) {
  const m = line.match(/(turn on|turn off|toggle) (\d+),(\d+) through (\d+),(\d+)/);
  if (!m) continue;
  const [x1, y1, x2, y2] = m.slice(2).map(Number);
  for (let x = x1; x <= x2; x++) {
    for (let y = y1; y <= y2; y++) {
      const i = x * 1000 + y;
      if (m[1] === "turn on") { on[i] = 1; bright[i] += 1; }
      else if (m[1] === "turn off") { on[i] = 0; bright[i] = Math.max(0, bright[i] - 1); }
      else { on[i] ^= 1; bright[i] += 2; }
    }
  }
}
console.log(on.reduce((a, b) => a + b, 0));
console.log(bright.reduce((a, b) => a + b, 0));
