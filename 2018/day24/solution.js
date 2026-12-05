// Simulate the fight (target selection by power/initiative, attacks by initiative).
// Part 2: scan boosts upward (outcome is non-monotonic); stalemates count as losses.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").map(l => l.trim());
const groups = [];
let side = 0;
for (const line of lines) {
  if (line.startsWith("Immune")) side = 0;
  else if (line.startsWith("Infection")) side = 1;
  else if (line) {
    const m = line.match(/(\d+) units each with (\d+) hit points (?:\((.*?)\) )?with an attack that does (\d+) (\w+) damage at initiative (\d+)/);
    let weak = [], imm = [];
    for (const part of (m[3] || "").split("; ")) {
      if (part.startsWith("weak to ")) weak = part.slice(8).split(", ");
      else if (part.startsWith("immune to ")) imm = part.slice(10).split(", ");
    }
    groups.push({ side, n: +m[1], hp: +m[2], weak, imm, dmg: +m[4], typ: m[5], ini: +m[6] });
  }
}

function damage(a, d) {
  if (d.imm.includes(a.typ)) return 0;
  const p = a.n * a.dmg;
  return d.weak.includes(a.typ) ? p * 2 : p;
}

function fight(boost) {
  let gs = groups.map(g => ({ ...g }));
  for (const g of gs) if (g.side === 0) g.dmg += boost;
  for (;;) {
    gs = gs.filter(g => g.n > 0);
    if (new Set(gs.map(g => g.side)).size < 2) break;
    const taken = new Set();
    const targets = new Map();
    const order = [...gs].sort((a, b) => b.n * b.dmg - a.n * a.dmg || b.ini - a.ini);
    for (const a of order) {
      let best = null, bestKey = null;
      gs.forEach((d, i) => {
        if (d.side === a.side || taken.has(i)) return;
        const dm = damage(a, d);
        if (dm === 0) return;
        const key = [dm, d.n * d.dmg, d.ini];
        if (!bestKey || key[0] > bestKey[0] || (key[0] === bestKey[0] && (key[1] > bestKey[1] || (key[1] === bestKey[1] && key[2] > bestKey[2])))) {
          bestKey = key; best = i;
        }
      });
      if (best !== null) { taken.add(best); targets.set(a, gs[best]); }
    }
    let killed = 0;
    for (const a of [...gs].sort((x, y) => y.ini - x.ini)) {
      if (a.n <= 0 || !targets.has(a)) continue;
      const d = targets.get(a);
      const k = Math.min(d.n, Math.floor(damage(a, d) / d.hp));
      d.n -= k;
      killed += k;
    }
    if (killed === 0) return [-1, 0];
  }
  return [gs[0].side, gs.reduce((s, g) => s + g.n, 0)];
}

console.log(fight(0)[1]);
for (let boost = 1; ; boost++) {
  const [w, u] = fight(boost);
  if (w === 0) { console.log(u); break; }
}
