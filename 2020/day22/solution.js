// Crab Combat with arrays; part 2 is Recursive Combat with per-game seen-state set (repeat => player 1 wins).
const [a, b] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const d1 = a.split("\n").slice(1).map(Number);
const d2 = b.split("\n").slice(1).map(Number);
const score = (d) => d.reduce((s, c, i) => s + c * (d.length - i), 0);
function play(p1, p2, recursive) {
  p1 = [...p1]; p2 = [...p2];
  const seen = new Set();
  while (p1.length && p2.length) {
    if (recursive) {
      const key = p1.join(",") + "|" + p2.join(",");
      if (seen.has(key)) return [1, p1];
      seen.add(key);
    }
    const x = p1.shift(), y = p2.shift();
    const p1wins = recursive && p1.length >= x && p2.length >= y ? play(p1.slice(0, x), p2.slice(0, y), true)[0] === 1 : x > y;
    if (p1wins) p1.push(x, y); else p2.push(y, x);
  }
  return p1.length ? [1, p1] : [2, p2];
}
console.log(String(score(play(d1, d2, false)[1])));
console.log(String(score(play(d1, d2, true)[1])));
