# Aunt Sue: filter by the known readings; part 2 uses ">" for cats/trees and "<" for pomeranians/goldfish.
import sys, re
TICKER = dict(children=3, cats=7, samoyeds=2, pomeranians=3, akitas=0, vizslas=0, goldfish=5, trees=3, cars=2, perfumes=1)

def ok(k, v, part2):
    if part2 and k in ("cats", "trees"): return v > TICKER[k]
    if part2 and k in ("pomeranians", "goldfish"): return v < TICKER[k]
    return v == TICKER[k]

sues = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    m = re.match(r"Sue (\d+): (.*)", line)
    if m: sues.append((int(m[1]), [(k, int(v)) for k, v in re.findall(r"(\w+): (\d+)", m[2])]))
for part2 in (False, True):
    print(next(n for n, props in sues if all(ok(k, v, part2) for k, v in props)))
