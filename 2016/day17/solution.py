# BFS over (room, path) states; doors open per MD5(passcode+path). Part 1 = first path to the vault,
# part 2 = length of the longest path that reaches it (paths stop at the vault).
import sys
from hashlib import md5

pw = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
DIRS = [("U", 0, -1), ("D", 0, 1), ("L", -1, 0), ("R", 1, 0)]

def solve(pw):
    shortest, longest = None, 0
    level = [(0, 0, "")]
    while level:
        nxt = []
        for x, y, path in level:
            if (x, y) == (3, 3):
                if shortest is None:
                    shortest = path
                longest = len(path)
                continue
            h = md5((pw + path).encode()).hexdigest()[:4]
            for ch, (d, dx, dy) in zip(h, DIRS):
                nx, ny = x + dx, y + dy
                if ch in "bcdef" and 0 <= nx < 4 and 0 <= ny < 4:
                    nxt.append((nx, ny, path + d))
        level = nxt
    return shortest, longest

if __name__ == "__main__":
    s, l = solve(pw)
    print(s)
    print(l)
