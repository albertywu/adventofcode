// Part 1: per-column majority bit gives gamma, its complement epsilon. Part 2: repeatedly filter rows by the
// majority (ties -> 1) / minority (ties -> 0) bit of each column until one row remains.
const rows = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const n = rows[0].length;

function common(rs, i) {
  let ones = 0;
  for (const r of rs) if (r[i] === "1") ones++;
  return 2 * ones >= rs.length ? "1" : "0";
}

let g = "";
for (let i = 0; i < n; i++) g += common(rows, i);
const gamma = parseInt(g, 2);
console.log(gamma * (~gamma & ((1 << n) - 1)));

function rating(keepCommon) {
  let rs = rows;
  for (let i = 0; i < n && rs.length > 1; i++) {
    const c = common(rs, i);
    rs = rs.filter((r) => (r[i] === c) === keepCommon);
  }
  return parseInt(rs[0], 2);
}
console.log(rating(true) * rating(false));
