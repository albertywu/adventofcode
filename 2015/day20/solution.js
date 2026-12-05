// Sieve: each elf adds presents to its multiples; find first house reaching target.
const t = parseInt(require("fs").readFileSync(process.argv[2] || "input.txt", "utf8"));
function solve(per, limit) {
  const n = Math.floor(t / per) + 1;
  const h = new Float64Array(n + 1);
  for (let e = 1; e <= n; e++) {
    const end = limit === null ? n : Math.min(n, e * limit);
    for (let k = e; k <= end; k += e) h[k] += e * per;
  }
  for (let i = 1; i <= n; i++) if (h[i] >= t) return i;
}
console.log(solve(10, null));
console.log(solve(11, 50));
