// Day 4: brute-force the smallest number so md5(key + number) starts with 5 (then 6) hex zeros.
const crypto = require("crypto");
const key = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();

function mine(prefix, start) {
  let n = start;
  while (!crypto.createHash("md5").update(key + n).digest("hex").startsWith(prefix)) n++;
  return n;
}

const p1 = mine("00000", 1);
console.log(p1);
console.log(mine("000000", p1));
