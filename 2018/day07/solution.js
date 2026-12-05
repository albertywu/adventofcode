// Topological order picking the alphabetically first ready step; part 2 simulates workers with an event clock.
const fs = require("fs");
const deps = {};
for (const l of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const w = l.split(" ");
  if (w.length > 7) {
    (deps[w[7]] ||= new Set()).add(w[1]);
    deps[w[1]] ||= new Set();
  }
}
const steps = Object.keys(deps).sort();
const ready = (done, started) => steps.filter((x) => !started.has(x) && [...deps[x]].every((d) => done.has(d)));

let done = new Set(), order = "";
while (order.length < steps.length) {
  const s = ready(done, done)[0];
  done.add(s);
  order += s;
}
console.log(order);

const [workers, base] = steps.length > 6 ? [5, 60] : [2, 0]; // the example uses 2 workers, no base time
done = new Set();
const started = new Set();
let running = [], t = 0; // running: [finish time, step]
while (done.size < steps.length) {
  const rd = ready(done, started);
  while (rd.length && running.length < workers) {
    const s = rd.shift();
    started.add(s);
    running.push([t + base + s.charCodeAt(0) - 64, s]);
  }
  running.sort((a, b) => a[0] - b[0] || (a[1] < b[1] ? -1 : 1));
  const [ft, s] = running.shift();
  t = ft;
  done.add(s);
}
console.log(t);
