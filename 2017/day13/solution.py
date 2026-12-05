# Layer d with range r catches a packet delayed by t iff (t+d) % (2*(r-1)) == 0.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
layers = [tuple(int(x) for x in l.replace(":", " ").split()) for l in open(path) if l.strip()]
p1 = sum(d * r for d, r in layers if d % (max(1, 2 * (r - 1))) == 0)
t = 0
while any((t + d) % (max(1, 2 * (r - 1))) == 0 for d, r in layers):
    t += 1
print(p1)
print(t)
