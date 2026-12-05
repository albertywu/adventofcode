// Direct simulation of the combat. Movement uses a BFS from the unit to find the nearest
// in-range square (ties by reading order), then BFS from that target to pick the first step.
// Part 2: raise elf attack power until the elves win without losing anyone.
const fs = require('fs');
const lines = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').filter(l => l);
const H = lines.length, W = lines[0].length;
const DIRS = [-W, -1, 1, W]; // reading order
const wall = lines.join('').split('').map(ch => ch === '#');

function bfs(occ, src) {
  const dist = new Int32Array(W * H).fill(-1);
  dist[src] = 0;
  const q = [src];
  for (let i = 0; i < q.length; i++) {
    const p = q[i];
    for (const d of DIRS) {
      const n = p + d;
      if (dist[n] < 0 && !wall[n] && !occ[n]) { dist[n] = dist[p] + 1; q.push(n); }
    }
  }
  return dist;
}

function fight(elfPower, abort) {
  let units = [];
  lines.join('').split('').forEach((ch, i) => { if (ch === 'G' || ch === 'E') units.push({ p: i, t: ch, hp: 200 }); });
  let rounds = 0;
  for (;;) {
    units.sort((a, b) => a.p - b.p);
    for (const u of units) {
      if (u.hp <= 0) continue;
      const enemies = units.filter(e => e.hp > 0 && e.t !== u.t);
      if (!enemies.length) return [rounds * units.filter(x => x.hp > 0).reduce((s, x) => s + x.hp, 0), true];
      const occ = new Uint8Array(W * H);
      for (const x of units) if (x.hp > 0) occ[x.p] = 1;
      const inRange = new Uint8Array(W * H);
      for (const e of enemies) for (const d of DIRS) inRange[e.p + d] = 1;
      if (!inRange[u.p]) {
        const dist = bfs(occ, u.p);
        let goal = -1;
        for (let i = 0; i < W * H; i++)
          if (inRange[i] && dist[i] > 0 && (goal < 0 || dist[i] < dist[goal])) goal = i;
        if (goal >= 0) {
          const back = bfs(occ, goal);
          let step = -1;
          for (const d of DIRS) {
            const n = u.p + d;
            if (back[n] >= 0 && (step < 0 || back[n] < back[step])) step = n;
          }
          u.p = step;
        }
      }
      let target = null;
      for (const e of enemies)
        if (DIRS.includes(e.p - u.p) && (!target || e.hp < target.hp || (e.hp === target.hp && e.p < target.p))) target = e;
      if (target) {
        target.hp -= u.t === 'E' ? elfPower : 3;
        if (target.hp <= 0 && target.t === 'E' && abort) return [null, false];
      }
    }
    units = units.filter(u => u.hp > 0);
    rounds++;
  }
}

console.log(fight(3, false)[0]);
for (let power = 4; ; power++) {
  const [out] = fight(power, true);
  if (out !== null) { console.log(out); break; }
}
