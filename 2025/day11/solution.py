# Count paths in a DAG with memoization; part 2 multiplies segment counts through fft and dac (either order).
import sys
from functools import lru_cache
g = {}
for l in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt'):
    if l.strip():
        a, b = l.split(':')
        g[a.strip()] = b.split()
@lru_cache(None)
def paths(a, b):
    if a == b: return 1
    return sum(paths(c, b) for c in g.get(a, ()))
print(paths('you', 'out'))
def via(a, b, c, d):
    return paths(a, b) * paths(b, c) * paths(c, d)
print(via('svr', 'fft', 'dac', 'out') + via('svr', 'dac', 'fft', 'out'))
