// Cell (r,c) is the n-th code along diagonals; code = 20151125 * 252533^(n-1) mod 33554393.
const fs = require("fs");
const [r, c] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").match(/\d+/g).map(Number);
const M = 33554393n;
const d = r + c - 1;
let e = BigInt(d * (d - 1) / 2 + c - 1), b = 252533n, p = 1n;
while (e > 0n) { if (e & 1n) p = p * b % M; b = b * b % M; e >>= 1n; }
console.log((20151125n * p % M).toString());
console.log("*");
