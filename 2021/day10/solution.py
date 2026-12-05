# Stack-match brackets. A mismatched closer scores for part 1; lines that just run out leave a stack whose
# completion string is scored base-5 for part 2 (answer = median).
import sys
PAIRS = {"(": ")", "[": "]", "{": "}", "<": ">"}
ERR = {")": 3, "]": 57, "}": 1197, ">": 25137}
FIX = {")": 1, "]": 2, "}": 3, ">": 4}
p1, scores = 0, []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    stack = []
    for ch in line:
        if ch in PAIRS:
            stack.append(PAIRS[ch])
        elif stack.pop() != ch:
            p1 += ERR[ch]
            break
    else:
        s = 0
        for ch in reversed(stack):
            s = s * 5 + FIX[ch]
        scores.append(s)
scores.sort()
print(p1)
print(scores[len(scores) // 2])
