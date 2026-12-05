// Aunt Sue: filter by the known readings; part 2 uses ">" for cats/trees and "<" for pomeranians/goldfish.
const fs = require("fs");
const T = { children: 3, cats: 7, samoyeds: 2, pomeranians: 3, akitas: 0, vizslas: 0, goldfish: 5, trees: 3, cars: 2, perfumes: 1 };
const ok = (k, v, part2) => {
  if (part2 && (k === "cats" || k === "trees")) return v > T[k];
  if (part2 && (k === "pomeranians" || k === "goldfish")) return v < T[k];
  return v === T[k];
};
const sues = [];
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const m = line.match(/^Sue (\d+): (.*)/);
  if (!m) continue;
  const props = [...m[2].matchAll(/(\w+): (\d+)/g)].map(x => [x[1], Number(x[2])]);
  sues.push([Number(m[1]), props]);
}
for (const part2 of [false, true]) {
  console.log(sues.find(([, props]) => props.every(([k, v]) => ok(k, v, part2)))[0]);
}
