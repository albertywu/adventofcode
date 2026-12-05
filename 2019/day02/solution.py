# Intcode (add/mul/halt); part 2 searches noun/verb in 0..99 for the target output.
import sys
prog = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split(",")))

def run(noun, verb):
    m = prog[:]
    m[1], m[2] = noun, verb
    ip = 0
    while m[ip] != 99:
        a, b, c = m[ip + 1], m[ip + 2], m[ip + 3]
        m[c] = m[a] + m[b] if m[ip] == 1 else m[a] * m[b]
        ip += 4
    return m[0]

print(run(12, 2))
print(next(100 * n + v for n in range(100) for v in range(100) if run(n, v) == 19690720))
