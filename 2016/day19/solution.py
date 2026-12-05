# Part 1: circular linked list, each elf unlinks its neighbour. Part 2: two deques (left half / right half) keep
# the "across the circle" victim at the front of the right half; each step removes it and rotates one elf.
import sys
from collections import deque

def part1(n):
    nxt = [(i + 1) % n for i in range(n)]
    cur = 0
    while nxt[cur] != cur:
        nxt[cur] = nxt[nxt[cur]]
        cur = nxt[cur]
    return cur + 1

def part2(n):
    left = deque(range(1, n // 2 + 1))
    right = deque(range(n // 2 + 1, n + 1))
    while len(left) + len(right) > 1:
        if len(left) > len(right):
            left.pop()
        else:
            right.popleft()
        right.append(left.popleft())
        left.append(right.popleft())
    return (left or right)[0]

if __name__ == "__main__":
    n = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())
    print(part1(n))
    print(part2(n))
