// Keep a histogram of fish by timer (0..8); each day timer-0 fish reset to 6 and spawn an equal number of 8s.
const t = Array(9).fill(0);
for (const x of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",")) t[Number(x)]++;

function after(days) {
  const c = t.slice();
  for (let d = 0; d < days; d++) {
    const z = c.shift();
    c[6] += z;
    c.push(z);
  }
  return c.reduce((a, b) => a + b, 0);
}
console.log(after(80));
console.log(after(256));
