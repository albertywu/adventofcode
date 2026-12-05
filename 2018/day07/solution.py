# Topological order picking the alphabetically first ready step; part 2 simulates workers with an event clock.
import sys
deps = {}
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    w = l.split()
    if len(w) > 7:
        deps.setdefault(w[7], set()).add(w[1])
        deps.setdefault(w[1], set())
steps = sorted(deps)

done, order = set(), ""
while len(order) < len(steps):
    s = min(x for x in steps if x not in done and deps[x] <= done)
    done.add(s)
    order += s
print(order)

workers, base = (5, 60) if len(steps) > 6 else (2, 0)  # the example uses 2 workers, no base time
done, started, running, t = set(), set(), [], 0  # running: (finish time, step)
while len(done) < len(steps):
    ready = sorted(x for x in steps if x not in started and deps[x] <= done)
    while ready and len(running) < workers:
        s = ready.pop(0)
        started.add(s)
        running.append((t + base + ord(s) - 64, s))
    running.sort()
    t, s = running.pop(0)
    done.add(s)
print(t)
