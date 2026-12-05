// Expand with the dragon curve, then checksum: the final checksum bit of each block of 2^k chars (2^k = largest
// power of two dividing the length) is 1 iff the block has an even number of ones.
const fs = require("fs");

function solve(init, length) {
  let a = Uint8Array.from(init, (c) => c.charCodeAt(0) - 48);
  let n = a.length;
  while (n < length) {
    const b = new Uint8Array(2 * n + 1);
    b.set(a.subarray(0, n));
    for (let i = 0; i < n; i++) b[n + 1 + i] = 1 - a[n - 1 - i];
    a = b;
    n = b.length;
  }
  const block = length & -length;
  let out = "";
  for (let i = 0; i < length; i += block) {
    let ones = 0;
    for (let j = i; j < i + block; j++) ones += a[j];
    out += ones % 2 === 0 ? "1" : "0";
  }
  return out;
}

const init = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
console.log(solve(init, 272));
console.log(solve(init, 35651584));
