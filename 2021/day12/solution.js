// DFS over the cave graph counting paths start->end; big caves repeat, small caves once.
// Part 2 allows a single small cave (not start/end) to be visited twice.
const adj = new Map();
for (const l of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)) {
  const [a, b] = l.split("-");
  if (!adj.has(a)) adj.set(a, []);
  if (!adj.has(b)) adj.set(b, []);
  adj.get(a).push(b);
  adj.get(b).push(a);
}

function count(node, seen, twice) {
  if (node === "end") return 1;
  let total = 0;
  for (const nxt of adj.get(node)) {
    if (nxt === "start") continue;
    const small = nxt === nxt.toLowerCase();
    if (small && seen.has(nxt)) {
      if (twice) total += count(nxt, seen, false);
    } else if (small) {
      seen.add(nxt);
      total += count(nxt, seen, twice);
      seen.delete(nxt);
    } else {
      total += count(nxt, seen, twice);
    }
  }
  return total;
}

console.log(count("start", new Set(["start"]), false));
console.log(count("start", new Set(["start"]), true));
