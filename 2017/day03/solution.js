// Walk the spiral square by square. Part 1: Manhattan distance of square n. Part 2: neighbour-sum values until > n.
const n = parseInt(require("fs").readFileSync(process.argv[2] || "input.txt", "utf8"));
const seen = new Set(["0,0"]);
const vals = new Map([["0,0", 1]]);
let x = 0, y = 0, dx = 1, dy = 0;
let p1 = n === 1 ? 0 : null, p2 = n < 1 ? 1 : null;
for (let i = 2; p1 === null || p2 === null; i++) {
  x += dx; y += dy;
  seen.add(`${x},${y}`);
  let v = 0;
  for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) v += vals.get(`${x + a},${y + b}`) || 0;
  vals.set(`${x},${y}`, v);
  if (i === n) p1 = Math.abs(x) + Math.abs(y);
  if (p2 === null && v > n) p2 = v;
  const ldx = -dy, ldy = dx; // turn left if that square is free
  if (!seen.has(`${x + ldx},${y + ldy}`)) { dx = ldx; dy = ldy; }
}
console.log(p1);
console.log(p2);
