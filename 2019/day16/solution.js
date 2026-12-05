// Day 16: part 1 simulates FFT directly (prefix sums per phase); part 2's offset is in the second half, where each
// output digit is just the suffix sum of the digits after it, so only the tail from the offset is computed.
const fs = require("fs");
const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const digits = [...text].map(Number);

function fft(d) {
  const n = d.length, pre = [0];
  for (const x of d) pre.push(pre[pre.length - 1] + x);
  const out = [];
  for (let i = 0; i < n; i++) {
    let s = 0, sign = 1;
    for (let k = i; k < n; k += 2 * (i + 1)) {
      s += sign * (pre[Math.min(k + i + 1, n)] - pre[k]);
      sign = -sign;
    }
    out.push(Math.abs(s) % 10);
  }
  return out;
}

let d = digits;
for (let p = 0; p < 100; p++) d = fft(d);
console.log(d.slice(0, 8).join(""));

const offset = Number(text.slice(0, 7)), total = digits.length * 10000;
if (offset < total / 2) throw new Error("offset not in second half");
const tail = new Int32Array(total - offset);
for (let i = 0; i < tail.length; i++) tail[i] = digits[(offset + i) % digits.length];
for (let p = 0; p < 100; p++) {
  let s = 0;
  for (let i = tail.length - 1; i >= 0; i--) { s = (s + tail[i]) % 10; tail[i] = s; }
}
console.log(Array.from(tail.slice(0, 8)).join(""));
