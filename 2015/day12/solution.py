# Day 12: part 1 sums every integer via regex; part 2 walks the parsed JSON, skipping objects with a "red" value.
import json, re, sys

text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()

def total(x):
    if isinstance(x, int):
        return x
    if isinstance(x, list):
        return sum(total(v) for v in x)
    if isinstance(x, dict):
        return 0 if "red" in x.values() else sum(total(v) for v in x.values())
    return 0

print(sum(int(n) for n in re.findall(r"-?\d+", text)))
print(total(json.loads(text)))
