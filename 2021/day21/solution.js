// Part 1: direct simulation with the deterministic die. Part 2: memoized count of universes per (pos, score) state.
const fs = require("fs");
const [p1, p2] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => Number(l.split(": ")[1]));

const pos = [p1, p2], score = [0, 0];
let rolls = 0, die = 0, turn = 0;
while (Math.max(...score) < 1000) {
  let move = 0;
  for (let i = 0; i < 3; i++) { die = (die % 100) + 1; move += die; }
  rolls += 3;
  pos[turn] = ((pos[turn] + move - 1) % 10) + 1;
  score[turn] += pos[turn];
  turn ^= 1;
}
console.log(Math.min(...score) * rolls);

const SUMS = [];
for (let a = 1; a <= 3; a++) for (let b = 1; b <= 3; b++) for (let c = 1; c <= 3; c++) SUMS.push(a + b + c);
const memo = new Map();
// Universes won by [player about to move, the other player].
function wins(me, other, myScore, otherScore) {
  const key = ((me * 11 + other) * 22 + myScore) * 22 + otherScore;
  if (memo.has(key)) return memo.get(key);
  const total = [0, 0];
  for (const s of SUMS) {
    const np = ((me + s - 1) % 10) + 1, ns = myScore + np;
    if (ns >= 21) total[0]++;
    else {
      const [b, a] = wins(other, np, otherScore, ns);
      total[0] += a; total[1] += b;
    }
  }
  memo.set(key, total);
  return total;
}
console.log(Math.max(...wins(p1, p2, 0, 0)));
