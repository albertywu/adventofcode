// Day 20: mix a circular list by moving each original element by its value (mod n-1) in original order.
const fs = require("fs");
const nums = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(Number);
const n = nums.length;

function grove(key, rounds) {
  const vals = nums.map(v => BigInt(v) * BigInt(key));
  const order = vals.map((_, i) => i);
  const m = BigInt(n - 1);
  for (let r = 0; r < rounds; r++)
    for (let i = 0; i < n; i++) {
      const p = order.indexOf(i);
      order.splice(p, 1);
      const np = Number((((BigInt(p) + vals[i]) % m) + m) % m);
      order.splice(np, 0, i);
    }
  const z = order.indexOf(nums.indexOf(0));
  let sum = 0n;
  for (const k of [1000, 2000, 3000]) sum += vals[order[(z + k) % n]];
  return sum.toString();
}
console.log(grove(1, 1));
console.log(grove(811589153, 10));
