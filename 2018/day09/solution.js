// Marble game on a circular doubly linked list stored in typed arrays; part 2 is 100x more marbles.
const fs = require("fs");
const [players, last] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").match(/\d+/g).map(Number);

function play(last) {
  const next = new Int32Array(last + 1), prev = new Int32Array(last + 1);
  const scores = new Array(players).fill(0);
  let cur = 0;
  for (let m = 1; m <= last; m++) {
    if (m % 23 === 0) {
      for (let k = 0; k < 7; k++) cur = prev[cur];
      scores[m % players] += m + cur;
      const p = prev[cur], n = next[cur];
      next[p] = n;
      prev[n] = p;
      cur = n;
    } else {
      const a = next[cur], b = next[a];
      next[a] = m; prev[m] = a;
      next[m] = b; prev[b] = m;
      cur = m;
    }
  }
  return Math.max(...scores);
}
console.log(play(last));
console.log(play(last * 100));
