// Day 9: shortest and longest Hamiltonian path over all permutations of the (few) locations.
const dist = {};
const places = new Set();
for (const line of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [a, , b, , d] = line.split(" ");
  dist[a + "|" + b] = dist[b + "|" + a] = Number(d);
  places.add(a);
  places.add(b);
}
const names = [...places];
let best = Infinity, worst = 0;

function walk(last, left, total) {
  if (left.length === 0) {
    best = Math.min(best, total);
    worst = Math.max(worst, total);
    return;
  }
  for (let i = 0; i < left.length; i++) {
    const rest = left.filter((_, j) => j !== i);
    walk(left[i], rest, last === null ? 0 : total + dist[last + "|" + left[i]]);
  }
}
walk(null, names, 0);
console.log(best);
console.log(worst);
