// Day 4: passports are blank-line separated key:value records; part 1 needs 7 fields, part 2 validates values.
const fs = require("fs");
const recs = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const num = (s, lo, hi) => /^\d+$/.test(s) && +s >= lo && +s <= hi;
const hgt = (s) => {
  const m = /^(\d+)(cm|in)$/.exec(s);
  return !!m && (m[2] === "cm" ? num(m[1], 150, 193) : num(m[1], 59, 76));
};
const RULES = {
  byr: (s) => num(s, 1920, 2002),
  iyr: (s) => num(s, 2010, 2020),
  eyr: (s) => num(s, 2020, 2030),
  hgt,
  hcl: (s) => /^#[0-9a-f]{6}$/.test(s),
  ecl: (s) => "amb blu brn gry grn hzl oth".split(" ").includes(s),
  pid: (s) => /^\d{9}$/.test(s),
};
let p1 = 0, p2 = 0;
for (const r of recs) {
  const f = {};
  for (const x of r.split(/\s+/)) {
    const [k, v] = x.split(":");
    f[k] = v;
  }
  if (Object.keys(RULES).every((k) => k in f)) {
    p1++;
    if (Object.keys(RULES).every((k) => RULES[k](f[k]))) p2++;
  }
}
console.log(p1);
console.log(p2);
