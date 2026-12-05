# Simulate the two elves on a digit scoreboard (bytearray).
# Part 1: ten scores after N recipes; part 2: index where the digits of N first appear.
import sys

s = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().strip()
n = int(s)
target = bytes(int(ch) for ch in s)
tl = len(target)
board = bytearray([3, 7])
a, b = 0, 1
p1 = None
p2 = None
while p2 is None:
    t = board[a] + board[b]
    new = [1, t - 10] if t >= 10 else [t]
    for d in new:
        board.append(d)
        if len(board) >= tl and p2 is None and board[-tl:] == target:
            p2 = len(board) - tl
    a = (a + 1 + board[a]) % len(board)
    b = (b + 1 + board[b]) % len(board)
    if p1 is None and len(board) >= n + 10:
        p1 = ''.join(map(str, board[n:n + 10]))
print(p1)
print(p2)
