# Part 1: BFS after the first 1024 bytes fall. Part 2: binary search for the first byte that cuts off the exit.
import sys
from collections import deque

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
bytes_ = [tuple(map(int, l.split(","))) for l in open(path) if l.strip()]
N, K = (7, 12) if len(bytes_) < 100 else (71, 1024)  # example uses a 7x7 grid and 12 bytes

def steps(k):
    blocked = set(bytes_[:k])
    q, seen = deque([(0, 0, 0)]), {(0, 0)}
    while q:
        x, y, d = q.popleft()
        if (x, y) == (N - 1, N - 1):
            return d
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if 0 <= nx < N and 0 <= ny < N and (nx, ny) not in blocked and (nx, ny) not in seen:
                seen.add((nx, ny))
                q.append((nx, ny, d + 1))
    return None

print(steps(K))
lo, hi = 0, len(bytes_)  # steps(lo) reachable, steps(hi) unreachable
while hi - lo > 1:
    mid = (lo + hi) // 2
    if steps(mid) is None:
        hi = mid
    else:
        lo = mid
print("%d,%d" % bytes_[hi - 1])
