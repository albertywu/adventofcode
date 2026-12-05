// Part 1: forward/down/up move position directly. Part 2: down/up change aim, forward also changes depth by aim*x.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
let h = 0, d = 0, h2 = 0, d2 = 0, aim = 0;
for (const l of lines) {
  const [c, s] = l.split(" ");
  const x = Number(s);
  if (c === "forward") { h += x; h2 += x; d2 += aim * x; }
  else if (c === "down") { d += x; aim += x; }
  else { d -= x; aim -= x; }
}
console.log(h * d);
console.log(h2 * d2);
