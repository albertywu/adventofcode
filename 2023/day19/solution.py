# Day 19: part 1 runs each part through the workflows; part 2 pushes (x,m,a,s) value ranges through, splitting at each rule.
import sys

wf_text, parts_text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
flows = {}
for line in wf_text.split("\n"):
    name, rest = line[:-1].split("{")
    rules = []
    for r in rest.split(","):
        if ":" in r:
            cond, dest = r.split(":")
            rules.append((cond[0], cond[1], int(cond[2:]), dest))
        else:
            rules.append((None, None, None, r))
    flows[name] = rules

def accepted(part):
    cur = "in"
    while cur not in ("A", "R"):
        for cat, op, val, dest in flows[cur]:
            if cat is None or (part[cat] < val if op == "<" else part[cat] > val):
                cur = dest
                break
    return cur == "A"

total = 0
for line in parts_text.split("\n"):
    part = {kv.split("=")[0]: int(kv.split("=")[1]) for kv in line.strip("{}").split(",")}
    if accepted(part): total += sum(part.values())
print(total)

def count(cur, ranges):
    if cur == "R": return 0
    if cur == "A":
        n = 1
        for lo, hi in ranges.values(): n *= hi - lo + 1
        return n
    n = 0
    for cat, op, val, dest in flows[cur]:
        if cat is None:
            return n + count(dest, ranges)
        lo, hi = ranges[cat]
        if op == "<": yes, no = (lo, min(hi, val - 1)), (max(lo, val), hi)
        else: yes, no = (max(lo, val + 1), hi), (lo, min(hi, val))
        if yes[0] <= yes[1]: n += count(dest, {**ranges, cat: yes})
        if no[0] > no[1]: return n
        ranges = {**ranges, cat: no}
    return n

print(count("in", {c: (1, 4000) for c in "xmas"}))
