// Step N appends the N letters starting at the Nth letter, reversed, so after step N the
// string has L0 + N(N+1)/2 letters. A letter at any index can be traced back to the earlier
// letter it was copied from without building the string. (All values stay below 2^53.)
const fs = require("fs");

const SHIFT = 100000000000000; // part 2 offset to the password start

function parse(path) {
  const text = fs.readFileSync(path, "utf8");
  return [text.match(/Seed: (\w+)/)[1], +text.match(/Password start: (\d+)/)[1], +text.match(/Password length: (\d+)/)[1]];
}

// The letter at 0-based index i of the fully extended string.
function letter(seed, i) {
  const l0 = seed.length;
  while (i >= l0) {
    const t = i - l0;
    let n = Math.floor((Math.sqrt(8 * t + 1) - 1) / 2); // smallest step n with n(n+1)/2 > t
    while ((n * (n + 1)) / 2 <= t) n++;
    while (n > 0 && ((n - 1) * n) / 2 > t) n--;
    const k = t - ((n - 1) * n) / 2; // offset within the n letters appended at step n
    i = n - 1 + (n - 1 - k); // they are letters n-1 .. 2n-2, reversed
  }
  return seed[i];
}

const password = (seed, start, length) =>
  Array.from({ length }, (_, j) => letter(seed, start - 1 + j)).join("");

const [seed, start, length] = parse(process.argv[2] || "input.txt");
console.log(password(seed, start, length));
console.log(password(seed, start + SHIFT, length));
