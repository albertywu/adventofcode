"""Every instruction is a linear equation (per axis) between location coordinates:
  X is at a,b          ->  X = a
  Y is +dx,+dy from X  ->  Y - X = dx
  Z is between X and Y ->  2Z - X - Y = 0
Names can be described more than once, so the system has to be solved jointly.
Sparse Gauss-Jordan elimination modulo a prime; a location is known when its
pivot row has no free variables left. Answers are small integers, mapped back
from the field as signed values."""
import re
import sys

P = 2147483647  # 2^31 - 1


def parse(path):
    eqs = []
    for line in open(path).read().splitlines():
        if not line.strip():
            continue
        m = re.fullmatch(r"(\w+) is at (-?\d+),(-?\d+)", line)
        if m:
            eqs.append(({m[1]: 1}, (int(m[2]), int(m[3]))))
            continue
        m = re.fullmatch(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)", line)
        if m:
            eqs.append(({m[1]: 1, m[4]: -1}, (int(m[2]), int(m[3]))))
            continue
        m = re.fullmatch(r"(\w+) is between (\w+) and (\w+)", line)
        if not m:
            raise ValueError("bad line: " + line)
        row = {m[1]: 2}
        for n in (m[2], m[3]):
            row[n] = row.get(n, 0) - 1
        eqs.append(({k: v for k, v in row.items() if v}, (0, 0)))
    return eqs


def solve(eqs, axis):
    """Known coordinates on one axis: name -> value."""
    piv = {}  # pivot var -> (row without pivot: var -> coef, rhs); pivot coef is 1
    for coefs, rhs in eqs:
        row = {k: v % P for k, v in coefs.items()}
        r = rhs[axis] % P
        for v in [v for v in row if v in piv]:
            c = row.pop(v)
            prow, prhs = piv[v]
            for k, b in prow.items():
                nv = (row.get(k, 0) - c * b) % P
                if nv:
                    row[k] = nv
                else:
                    row.pop(k, None)
            r = (r - c * prhs) % P
        if not row:
            continue  # redundant (consistent) equation
        p = min(row)
        inv = pow(row.pop(p), P - 2, P)
        row = {k: v * inv % P for k, v in row.items()}
        r = r * inv % P
        for v, (prow, prhs) in piv.items():
            c = prow.pop(p, 0)
            if c:
                for k, b in row.items():
                    nv = (prow.get(k, 0) - c * b) % P
                    if nv:
                        prow[k] = nv
                    else:
                        prow.pop(k, None)
                piv[v] = (prow, (prhs - c * r) % P)
        piv[p] = (row, r)
    return {v: (r - P if r > P // 2 else r) for v, (row, r) in piv.items() if not row}


def where(known, name):
    xs, ys = known
    return "%d,%d" % (xs[name], ys[name]) if name in xs and name in ys else "unknown"


def main():
    eqs = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    known = (solve(eqs, 0), solve(eqs, 1))
    print(where(known, "SHOVEL"))
    print(where(known, "X"))


main()
