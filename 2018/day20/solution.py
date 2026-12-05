# Walk the regex with a stack of branch start rooms, recording the distance of each room
# (min of existing, previous room + 1). Part 1: max distance; part 2: rooms >= 1000 doors away.
import sys


def main():
    rx = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().strip()
    moves = {'N': (0, -1), 'S': (0, 1), 'E': (1, 0), 'W': (-1, 0)}
    dist = {(0, 0): 0}
    stack = []
    pos = (0, 0)
    for ch in rx[1:-1]:
        if ch in moves:
            dx, dy = moves[ch]
            n = (pos[0] + dx, pos[1] + dy)
            dist[n] = min(dist.get(n, 1 << 30), dist[pos] + 1)
            pos = n
        elif ch == '(':
            stack.append(pos)
        elif ch == '|':
            pos = stack[-1]
        elif ch == ')':
            pos = stack.pop()
    print(max(dist.values()))
    print(sum(1 for d in dist.values() if d >= 1000))


main()
