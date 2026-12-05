// Day 19: DFS over "which robot to build next" (skipping idle minutes), capping robot counts at the max useful
// per resource and pruning with an optimistic geode bound.
const fs = require("fs");
const cdiv = (a, b) => Math.ceil(a / b);

function solve(bp, minutes) {
  const [, oreO, clayO, obsO, obsC, geoO, geoB] = bp;
  const maxOre = Math.max(oreO, clayO, obsO, geoO);
  let best = 0;
  const dfs = (t, ore, clay, obs, rOre, rClay, rObs, geodes) => {
    if (geodes > best) best = geodes;
    if (geodes + (t * (t - 1)) / 2 <= best) return;
    if (rObs) {
      const w = Math.max(0, cdiv(geoO - ore, rOre), cdiv(geoB - obs, rObs)) + 1;
      if (w < t) dfs(t - w, ore + rOre * w - geoO, clay + rClay * w, obs + rObs * w - geoB, rOre, rClay, rObs, geodes + t - w);
    }
    if (rClay && rObs < obsC) {
      const w = Math.max(0, cdiv(obsO - ore, rOre), cdiv(obsC - clay, rClay)) + 1;
      if (w < t - 1) dfs(t - w, ore + rOre * w - obsO, clay + rClay * w - obsC, obs + rObs * w, rOre, rClay, rObs + 1, geodes);
    }
    if (rClay < obsC) {
      const w = Math.max(0, cdiv(clayO - ore, rOre)) + 1;
      if (w < t - 2) dfs(t - w, ore + rOre * w - clayO, clay + rClay * w, obs + rObs * w, rOre, rClay + 1, rObs, geodes);
    }
    if (rOre < maxOre) {
      const w = Math.max(0, cdiv(oreO - ore, rOre)) + 1;
      if (w < t - 1) dfs(t - w, ore + rOre * w - oreO, clay + rClay * w, obs + rObs * w, rOre + 1, rClay, rObs, geodes);
    }
  };
  dfs(minutes, 0, 0, 0, 1, 0, 0, 0);
  return best;
}

const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const bps = text.split("Blueprint").slice(1).map(c => c.match(/\d+/g).map(Number));
console.log(bps.reduce((s, bp) => s + bp[0] * solve(bp, 24), 0));
console.log(bps.slice(0, 3).reduce((p, bp) => p * solve(bp, 32), 1));
