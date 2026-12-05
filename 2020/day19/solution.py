# Matcher returning the set of reachable end positions per rule (handles the recursive part-2 rules 8 and 11).
import sys
top, bottom = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
msgs = bottom.split("\n")

def parse(top):
    rules = {}
    for l in top.split("\n"):
        k, v = l.split(": ")
        rules[int(k)] = v[1] if v.startswith('"') else [[int(x) for x in alt.split()] for alt in v.split(" | ")]
    return rules

def matches(rules, s):
    def ends(r, pos):
        rule = rules[r]
        if isinstance(rule, str):
            return {pos + 1} if s.startswith(rule, pos) else set()
        out = set()
        for alt in rule:
            cur = {pos}
            for sub in alt:
                cur = {e for p in cur for e in ends(sub, p)}
                if not cur:
                    break
            out |= cur
        return out
    return len(s) in ends(0, 0)

rules = parse(top)
print(sum(matches(rules, m) for m in msgs))
rules[8] = [[42], [42, 8]]
rules[11] = [[42, 31], [42, 11, 31]]
print(sum(matches(rules, m) for m in msgs))
