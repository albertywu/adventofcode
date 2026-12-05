// Depth-first search over spell choices with pruning by best mana spent so far; part 2 loses 1 hp per player turn.
const [bhp, bdmg] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").match(/\d+/g).map(Number);
const COST = [53, 73, 113, 173, 229];
let best;
function effects(s) {
  s.armor = 0;
  if (s.sh) { s.armor = 7; s.sh--; }
  if (s.po) { s.bh -= 3; s.po--; }
  if (s.rc) { s.mana += 101; s.rc--; }
}
function dfs(st, spent, hard) {
  if (spent >= best) return;
  const s = { ...st };
  if (hard && --s.hp <= 0) return;
  effects(s);
  if (s.bh <= 0) { best = spent; return; }
  for (let i = 0; i < 5; i++) {
    if (COST[i] > s.mana) continue;
    if ((i === 2 && s.sh) || (i === 3 && s.po) || (i === 4 && s.rc)) continue;
    const t = { ...s };
    t.mana -= COST[i];
    if (i === 0) t.bh -= 4;
    else if (i === 1) { t.bh -= 2; t.hp += 2; }
    else if (i === 2) t.sh = 6;
    else if (i === 3) t.po = 6;
    else t.rc = 5;
    const sp = spent + COST[i];
    if (t.bh > 0) {
      effects(t);
      if (t.bh > 0) {
        t.hp -= Math.max(1, bdmg - t.armor);
        if (t.hp <= 0) continue;
      }
    }
    if (t.bh <= 0) { if (sp < best) best = sp; continue; }
    dfs(t, sp, hard);
  }
}
function solve(hard) {
  best = Infinity;
  dfs({ hp: 50, mana: 500, bh: bhp, sh: 0, po: 0, rc: 0, armor: 0 }, 0, hard);
  return best;
}
console.log(solve(false));
console.log(solve(true));
