# Cookies: enumerate every split of 100 teaspoons across the ingredients; part 2 requires exactly 500 calories.
import sys, re

ings = [list(map(int, re.findall(r"-?\d+", l))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
n = len(ings)
best1 = best2 = 0

def rec(i, left, tot):
    global best1, best2
    if i == n - 1:
        t = [tot[k] + left * ings[i][k] for k in range(5)]
        score = 1
        for k in range(4): score *= max(t[k], 0)
        best1 = max(best1, score)
        if t[4] == 500: best2 = max(best2, score)
        return
    for a in range(left + 1):
        rec(i + 1, left - a, [tot[k] + a * ings[i][k] for k in range(5)])

rec(0, 100, [0] * 5)
print(best1)
print(best2)
