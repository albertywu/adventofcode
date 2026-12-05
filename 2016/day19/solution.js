// Part 1: circular linked list, each elf unlinks its neighbour. Part 2: the victim is "across"; keep a pointer
// to the node before it, which advances one step only when the circle size is odd.
const fs = require("fs");

function part1(n) {
  const nxt = Int32Array.from({ length: n }, (_, i) => (i + 1) % n);
  let cur = 0;
  while (nxt[cur] !== cur) {
    nxt[cur] = nxt[nxt[cur]];
    cur = nxt[cur];
  }
  return cur + 1;
}

function part2(n) {
  const nxt = Int32Array.from({ length: n }, (_, i) => (i + 1) % n);
  let cur = 0, pre = (n >> 1) - 1;
  if (n === 1) return 1;
  for (let size = n; size > 1; size--) {
    nxt[pre] = nxt[nxt[pre]];
    if (size % 2 === 1) pre = nxt[pre];
    cur = nxt[cur];
  }
  return cur + 1;
}

const n = parseInt(fs.readFileSync(process.argv[2] || "input.txt", "utf8"));
console.log(part1(n));
console.log(part2(n));
