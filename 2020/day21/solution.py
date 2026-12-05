# Intersect ingredient sets per allergen; part 1 counts uses of non-candidates, part 2 resolves allergens by elimination.
import sys
foods = []
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    ing, al = l.rstrip(")").split(" (contains ")
    foods.append((ing.split(), al.split(", ")))
cand = {}
for ing, als in foods:
    for a in als:
        cand[a] = cand[a] & set(ing) if a in cand else set(ing)
risky = set().union(*cand.values())
print(sum(1 for ing, _ in foods for i in ing if i not in risky))
res = {}
while cand:
    a = next(a for a, s in cand.items() if len(s) == 1)
    i = next(iter(cand.pop(a)))
    res[a] = i
    for s in cand.values():
        s.discard(i)
print(",".join(res[a] for a in sorted(res)))
