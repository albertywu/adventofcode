# Keep the plant pattern as (offset, trimmed string); once the pattern stops changing shape it just drifts, so extrapolate.
import sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines()
init = lines[0].split(": ")[1].strip()
rules = {l[:5] for l in lines[2:] if l.strip() and l.strip().endswith("#")}

def trim(off, s):
    lead = len(s) - len(s.lstrip("."))
    return off + lead, s.strip(".")

def total(off, s):
    return sum(off + i for i, c in enumerate(s) if c == "#")

def after(gens):
    off, s = trim(0, init)
    for g in range(gens):
        p = "...." + s + "...."
        new = "".join("#" if p[i:i + 5] in rules else "." for i in range(len(p) - 4))
        noff, ns = trim(off - 2, new)
        if ns == s:  # same shape: it only slides by (noff - off) each generation
            return total(noff + (noff - off) * (gens - g - 1), ns)
        off, s = noff, ns
    return total(off, s)

print(after(20))
print(after(50000000000))
