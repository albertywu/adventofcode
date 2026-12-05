// Sort records, build per-guard minute histograms of sleep, then pick by total sleep (1) and by peak minute (2).
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).sort();
const hist = new Map();
let guard = 0, start = 0;
for (const l of lines) {
  const minute = parseInt(l.slice(15, 17), 10);
  if (l.includes("#")) {
    guard = parseInt(l.split("#")[1], 10);
    if (!hist.has(guard)) hist.set(guard, new Array(60).fill(0));
  } else if (l.includes("falls")) {
    start = minute;
  } else {
    for (let m = start; m < minute; m++) hist.get(guard)[m]++;
  }
}
function best(score) {
  let bg = -1, bs = -1;
  for (const [g, h] of hist) {
    const s = score(h);
    if (s > bs) { bs = s; bg = g; }
  }
  const h = hist.get(bg);
  return bg * h.indexOf(Math.max(...h));
}
console.log(best((h) => h.reduce((a, b) => a + b, 0)));
console.log(best((h) => Math.max(...h)));
