# Union-find over points with Manhattan distance <= 3; answer is the number of components. Part 2: free star.
import sys

def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    pts = [tuple(map(int, l.split(","))) for l in open(path) if l.strip()]
    parent = list(range(len(pts)))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    for i, p in enumerate(pts):
        for j in range(i):
            if sum(abs(a - b) for a, b in zip(p, pts[j])) <= 3:
                parent[find(i)] = find(j)
    print(sum(find(i) == i for i in range(len(pts))))
    print("*")

main()
