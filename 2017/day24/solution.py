# DFS over all bridges; part 1 = max strength, part 2 = max (length, strength).
import sys

def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    comps = [tuple(map(int, l.strip().split("/"))) for l in open(path) if l.strip()]
    used = [False] * len(comps)
    best = [0, (0, 0)]

    def dfs(port, strength, length):
        if strength > best[0]:
            best[0] = strength
        if (length, strength) > best[1]:
            best[1] = (length, strength)
        for i, (a, b) in enumerate(comps):
            if not used[i] and (a == port or b == port):
                used[i] = True
                dfs(b if a == port else a, strength + a + b, length + 1)
                used[i] = False

    dfs(0, 0, 0)
    print(best[0])
    print(best[1][1])

main()
