# Simulate bingo: draw numbers, mark boards, record each board's win in order. Score = sum of unmarked * last draw.
import sys
blocks = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
draws = [int(x) for x in blocks[0].split(",")]
boards = [[[int(x) for x in l.split()] for l in b.splitlines()] for b in blocks[1:]]
marked = [[[False] * 5 for _ in range(5)] for _ in boards]
won = [False] * len(boards)
scores = []
for d in draws:
    for k, b in enumerate(boards):
        if won[k]:
            continue
        for r in range(5):
            for c in range(5):
                if b[r][c] == d:
                    marked[k][r][c] = True
        m = marked[k]
        if any(all(m[r]) for r in range(5)) or any(all(m[r][c] for r in range(5)) for c in range(5)):
            won[k] = True
            scores.append(d * sum(b[r][c] for r in range(5) for c in range(5) if not m[r][c]))
print(scores[0])
print(scores[-1])
