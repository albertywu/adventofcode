// Part 1: simulate 2017 insertions in an array. Part 2: 0 stays at index 0, so only track insertions landing at index 1.
const fs = require("fs");
const step = parseInt(fs.readFileSync(process.argv[2] || "input.txt", "utf8"));
const buf = [0];
let pos = 0;
for (let v = 1; v <= 2017; v++) {
  pos = ((pos + step) % buf.length) + 1;
  buf.splice(pos, 0, v);
}
console.log(buf[(buf.indexOf(2017) + 1) % buf.length]);
pos = 0;
let after0 = 0;
for (let v = 1; v <= 50000000; v++) {
  pos = ((pos + step) % v) + 1;
  if (pos === 1) after0 = v;
}
console.log(after0);
