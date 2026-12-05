# Count lock/key pairs whose column heights sum to at most 5 in every column. Part 2 is the free star.
import sys

def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    locks, keys = [], []
    for block in open(path).read().strip().split("\n\n"):
        rows = block.splitlines()
        h = [sum(r[c] == "#" for r in rows) - 1 for c in range(len(rows[0]))]
        (locks if rows[0][0] == "#" else keys).append(h)
    print(sum(all(a + b <= 5 for a, b in zip(l, k)) for l in locks for k in keys))
    print("*")

main()
