# Part 1: min XOR-subset of buttons. Part 2: parity halving: f(t) = min over button subsets S whose
# effect matches t mod 2 (and <= t) of |S| + 2*f((t - effect(S)) / 2), memoized.
import sys, re
sys.setrecursionlimit(10000)
INF = 10**9

def solve1(diag, btns):
    target = sum(1 << i for i, c in enumerate(diag) if c == '#')
    masks = [sum(1 << x for x in b) for b in btns]
    best = INF
    for m in range(1 << len(masks)):
        v = 0
        for i, b in enumerate(masks):
            if m >> i & 1: v ^= b
        if v == target: best = min(best, bin(m).count('1'))
    return best

def solve2(btns, goal):
    n = len(goal)
    by_parity = {}
    for m in range(1 << len(btns)):
        eff = [0] * n
        cnt = 0
        for i, b in enumerate(btns):
            if m >> i & 1:
                cnt += 1
                for x in b: eff[x] += 1
        key = tuple(e & 1 for e in eff)
        by_parity.setdefault(key, []).append((cnt, eff))
    memo = {}
    def f(t):
        if not any(t): return 0
        if t in memo: return memo[t]
        best = INF
        for cnt, eff in by_parity.get(tuple(x & 1 for x in t), ()):
            if all(e <= x for e, x in zip(eff, t)):
                r = f(tuple((x - e) // 2 for e, x in zip(eff, t)))
                if r < INF: best = min(best, cnt + 2 * r)
        memo[t] = best
        return best
    return f(tuple(goal))

p1 = p2 = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt'):
    if not line.strip(): continue
    diag = re.search(r'\[([.#]+)\]', line).group(1)
    btns = [[int(x) for x in b.split(',')] for b in re.findall(r'\(([\d,]+)\)', line)]
    goal = [int(x) for x in re.search(r'\{([\d,]+)\}', line).group(1).split(',')]
    p1 += solve1(diag, btns)
    p2 += solve2(btns, goal)
print(p1)
print(p2)
