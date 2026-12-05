// Two LCG generators (mod 2^31-1); part 2 filters A to multiples of 4 and B to multiples of 8.
const fs = require("fs");
const [a0, b0] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").match(/\d+/g).map(Number);
const M = 2147483647;
function judge(a, b, pairs, ma, mb) {
  let count = 0;
  for (let i = 0; i < pairs; i++) {
    do { a = (a * 16807) % M; } while (a & ma);
    do { b = (b * 48271) % M; } while (b & mb);
    if ((a & 0xFFFF) === (b & 0xFFFF)) count++;
  }
  return count;
}
console.log(judge(a0, b0, 40000000, 0, 0));
console.log(judge(a0, b0, 5000000, 3, 7));
