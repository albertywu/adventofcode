// Simulate the two elves on a digit scoreboard (Uint8Array).
// Part 1: ten scores after N recipes; part 2: index where the digits of N first appear.
const fs = require('fs');
const s = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').trim();
const n = parseInt(s, 10);
const target = [...s].map(Number);
const tl = target.length;
const board = new Uint8Array(100000000);
board[0] = 3; board[1] = 7;
let len = 2, a = 0, b = 1, p1 = null, p2 = null;
function matches() {
  for (let i = 0; i < tl; i++) if (board[len - tl + i] !== target[i]) return false;
  return true;
}
while (p2 === null) {
  const t = board[a] + board[b];
  const digits = t >= 10 ? [1, t - 10] : [t];
  for (const d of digits) {
    board[len++] = d;
    if (p2 === null && len >= tl && matches()) p2 = len - tl;
  }
  a = (a + 1 + board[a]) % len;
  b = (b + 1 + board[b]) % len;
  if (p1 === null && len >= n + 10) p1 = Array.from(board.slice(n, n + 10)).join('');
}
console.log(p1);
console.log(p2);
