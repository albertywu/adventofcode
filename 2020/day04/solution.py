# Day 4: passports are blank-line separated key:value records; part 1 needs 7 fields, part 2 validates values.
import re, sys
recs = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")

def num(s, lo, hi):
    return re.fullmatch(r"\d+", s) is not None and lo <= int(s) <= hi

def hgt(s):
    m = re.fullmatch(r"(\d+)(cm|in)", s)
    return bool(m) and (num(m[1], 150, 193) if m[2] == "cm" else num(m[1], 59, 76))

RULES = {
    "byr": lambda s: num(s, 1920, 2002),
    "iyr": lambda s: num(s, 2010, 2020),
    "eyr": lambda s: num(s, 2020, 2030),
    "hgt": hgt,
    "hcl": lambda s: re.fullmatch(r"#[0-9a-f]{6}", s) is not None,
    "ecl": lambda s: s in "amb blu brn gry grn hzl oth".split(),
    "pid": lambda s: re.fullmatch(r"\d{9}", s) is not None,
}
p1 = p2 = 0
for r in recs:
    f = dict(x.split(":") for x in r.split())
    if all(k in f for k in RULES):
        p1 += 1
        p2 += all(RULES[k](f[k]) for k in RULES)
print(p1)
print(p2)
