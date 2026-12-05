// Day 22: every shuffle is a linear map x -> a*x + b (mod n) on card positions, and maps compose.
// Part 2 raises the map to the k-th power in closed form and inverts it (n is prime).
const fs = require("fs");

const mod = (x, n) => ((x % n) + n) % n;
function powmod(b, e, n) {
  let r = 1n; b = mod(b, n);
  for (; e > 0n; e >>= 1n) { if (e & 1n) r = (r * b) % n; b = (b * b) % n; }
  return r;
}
const inv = (x, n) => powmod(x, n - 2n, n); // n is prime

function shuffle(lines, n) {
  let a = 1n, b = 0n;
  for (const line of lines) {
    let ma, mb;
    const arg = line.startsWith("deal into") ? 0n : BigInt(line.split(" ").pop());
    if (line.startsWith("deal into")) { ma = -1n; mb = -1n; }
    else if (line.startsWith("cut")) { ma = 1n; mb = -arg; }
    else { ma = arg; mb = 0n; }
    a = mod(ma * a, n); b = mod(ma * b + mb, n); // apply the new map after the existing one
  }
  return [a, b];
}

const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
let [a, b] = shuffle(lines, 10007n);
console.log(String(mod(a * 2019n + b, 10007n)));

const M = 119315717514047n, K = 101741582076661n;
[a, b] = shuffle(lines, M);
const ak = powmod(a, K, M);
const bk = mod(b * (ak - 1n) * inv(a - 1n, M), M); // b * (a^k - 1) / (a - 1)
console.log(String(mod((2020n - bk) * inv(ak, M), M))); // card c with a^k*c + bk == 2020
