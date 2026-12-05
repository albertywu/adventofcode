// Seating: brute-force all circular permutations (first person fixed); part 2 adds a neutral "me".
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const h = new Map();
const names = [];
for (const line of lines) {
  const m = line.match(/(\w+) would (gain|lose) (\d+) happiness units by sitting next to (\w+)\./);
  if (!m) continue;
  h.set(m[1] + "," + m[4], (m[2] === "gain" ? 1 : -1) * parseInt(m[3]));
  if (!names.includes(m[1])) names.push(m[1]);
}
const val = (a, b) => (h.get(a + "," + b) || 0) + (h.get(b + "," + a) || 0);

function best(people) {
  const n = people.length;
  const used = new Array(n).fill(false);
  used[0] = true;
  let top = -Infinity;
  function rec(last, count, sum) {
    if (count === n) {
      top = Math.max(top, sum + val(people[last], people[0]));
      return;
    }
    for (let i = 1; i < n; i++) {
      if (used[i]) continue;
      used[i] = true;
      rec(i, count + 1, sum + val(people[last], people[i]));
      used[i] = false;
    }
  }
  rec(0, 1, 0);
  return top;
}
console.log(best(names));
console.log(best([...names, "me"]));
