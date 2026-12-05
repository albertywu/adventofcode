# Count valid triangles (two shorter sides sum > longest): by rows, then by vertical triples of columns.
import sys
rows = [list(map(int, l.split())) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
def ok(t):
    a, b, c = sorted(t)
    return a + b > c
print(sum(ok(r) for r in rows))
print(sum(ok([rows[i + k][c] for k in range(3)]) for i in range(0, len(rows) - 2, 3) for c in range(3)))
