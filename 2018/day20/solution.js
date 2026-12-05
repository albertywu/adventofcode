// Walk the regex with a stack of branch start rooms, recording the distance of each room
// (min of existing, previous room + 1). Part 1: max distance; part 2: rooms >= 1000 doors away.
const fs = require('fs');
const rx = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').trim();
const moves = { N: [0, -1], S: [0, 1], E: [1, 0], W: [-1, 0] };
const key = (x, y) => x * 100000 + y;
const dist = new Map([[key(0, 0), 0]]);
const stack = [];
let x = 0, y = 0;
for (const ch of rx.slice(1, -1)) {
  if (ch in moves) {
    const d = dist.get(key(x, y));
    x += moves[ch][0]; y += moves[ch][1];
    const k = key(x, y);
    dist.set(k, Math.min(dist.has(k) ? dist.get(k) : Infinity, d + 1));
  } else if (ch === '(') stack.push([x, y]);
  else if (ch === '|') [x, y] = stack[stack.length - 1];
  else if (ch === ')') [x, y] = stack.pop();
}
let max = 0, far = 0;
for (const d of dist.values()) { max = Math.max(max, d); if (d >= 1000) far++; }
console.log(max);
console.log(far);
