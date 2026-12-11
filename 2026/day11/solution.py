"""Every instruction maps acc -> sign*acc + offset, optionally only when acc < Y or acc > Y.
Part 1: run the program on 2026.
Part 2: count every start value that ends at 2026. Work backwards from the set {2026},
kept as sorted, merged integer intervals: the values an instruction sends into S are the
condition-true values whose image lands in S, plus the condition-false values already in
S. Each step is a bijection or an intersection, so the intervals stay finite."""
import re
import sys

LINE = re.compile(r"acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc ([<>]) (-?\d+))?$")
ITEM = 2026


def parse(path):
    prog = []
    for line in open(path).read().splitlines():
        if not line.strip():
            continue
        m = LINE.match(line)
        if not m:
            raise ValueError("bad line: " + line)
        add, sub, op, y = m.groups()
        sign, off = (1, int(add)) if add is not None else (-1, int(sub))
        prog.append((sign, off, op, int(y) if y else None))
    return prog


def applies(op, y, acc):
    return op is None or (op == "<" and acc < y) or (op == ">" and acc > y)


def run(prog, acc):
    for sign, off, op, y in prog:
        if applies(op, y, acc):
            acc = sign * acc + off
    return acc


def clip(lo, hi, op, y, want):
    """[lo, hi] intersected with the values where the condition is `want`."""
    if op is None:
        return (lo, hi) if want else None
    if (op == "<") == want:  # acc < y, or not acc > y (acc <= y)
        hi = min(hi, y - 1 if op == "<" else y)
    else:  # acc > y, or not acc < y (acc >= y)
        lo = max(lo, y + 1 if op == ">" else y)
    return (lo, hi) if lo <= hi else None


def merge(ivs):
    ivs.sort()
    out = []
    for lo, hi in ivs:
        if out and lo <= out[-1][1] + 1:
            out[-1][1] = max(out[-1][1], hi)
        else:
            out.append([lo, hi])
    return out


def preimages(prog, target):
    s = [[target, target]]
    for sign, off, op, y in reversed(prog):
        nxt = []
        for lo, hi in s:
            a, b = sorted(((lo - off) * sign, (hi - off) * sign))  # values the instruction maps into [lo, hi]
            for part in (clip(a, b, op, y, True), clip(lo, hi, op, y, False)):
                if part:
                    nxt.append(part)
        s = merge(nxt)
    return s


def main():
    prog = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    print(run(prog, ITEM))
    print(sum(hi - lo + 1 for lo, hi in preimages(prog, ITEM)))


main()
