// Simulate a rope of N knots; each knot follows the one before it by sign-clamped steps. Count distinct tail cells (N=2, N=10).
const fs = require("fs");
const moves = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l).map((l) => l.split(" "));
const D = { R: [1, 0], L: [-1, 0], U: [0, 1], D: [0, -1] };
function simulate(n) {
  const xs = new Array(n).fill(0), ys = new Array(n).fill(0);
  const seen = new Set(["0,0"]);
  for (const [d, k] of moves) {
    for (let s = 0; s < Number(k); s++) {
      xs[0] += D[d][0];
      ys[0] += D[d][1];
      for (let i = 1; i < n; i++) {
        const ddx = xs[i - 1] - xs[i], ddy = ys[i - 1] - ys[i];
        if (Math.abs(ddx) > 1 || Math.abs(ddy) > 1) {
          xs[i] += Math.sign(ddx);
          ys[i] += Math.sign(ddy);
        }
      }
      seen.add(xs[n - 1] + "," + ys[n - 1]);
    }
  }
  return seen.size;
}
console.log(simulate(2));
console.log(simulate(10));
