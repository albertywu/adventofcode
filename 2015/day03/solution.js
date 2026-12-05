// Day 3: walk and record visited coordinates; part 2 alternates moves between Santa and Robo-Santa.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const D = { "^": [0, 1], v: [0, -1], ">": [1, 0], "<": [-1, 0] };

function houses(n) {
  const pos = Array.from({ length: n }, () => [0, 0]);
  const seen = new Set(["0,0"]);
  for (let i = 0; i < s.length; i++) {
    const p = pos[i % n];
    p[0] += D[s[i]][0];
    p[1] += D[s[i]][1];
    seen.add(p[0] + "," + p[1]);
  }
  return seen.size;
}

console.log(houses(1));
console.log(houses(2));
