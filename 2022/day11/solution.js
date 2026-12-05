// Monkey business: simulate item throwing. p1: 20 rounds with worry // 3; p2: 10000 rounds, worry kept mod the product of all divisors.
const fs = require("fs");
const monkeys = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n").map((block) => {
  const lines = block.split("\n");
  const [, op, arg] = lines[2].split("=")[1].trim().split(" ");
  const num = (l) => Number(l.match(/\d+/)[0]);
  return { items: lines[1].match(/\d+/g).map(Number), op, arg, div: num(lines[3]), t: num(lines[4]), f: num(lines[5]) };
});
const MOD = monkeys.reduce((a, m) => a * m.div, 1);
function run(rounds, relief) {
  const items = monkeys.map((m) => m.items.slice());
  const count = new Array(monkeys.length).fill(0);
  for (let r = 0; r < rounds; r++)
    monkeys.forEach((m, i) => {
      for (let w of items[i]) {
        const v = m.arg === "old" ? w : Number(m.arg);
        w = m.op === "*" ? w * v : w + v;
        w = relief ? Math.floor(w / 3) : w % MOD;
        items[w % m.div === 0 ? m.t : m.f].push(w);
      }
      count[i] += items[i].length;
      items[i] = [];
    });
  count.sort((a, b) => b - a);
  return count[0] * count[1];
}
console.log(run(20, true));
console.log(run(10000, false));
