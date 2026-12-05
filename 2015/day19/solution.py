# Part 1: apply every rule at every match, count distinct results.
# Part 2: the grammar is binary-ish except Rn/Ar (parens) and Y (comma): steps = tokens - #Rn - #Ar - 2*#Y - 1.
import sys, re
text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()
rules_txt, mol = text.strip().split("\n\n")
rules = [tuple(l.split(" => ")) for l in rules_txt.splitlines()]
mol = mol.strip()
out = set()
for a, b in rules:
    for m in re.finditer(re.escape(a), mol):
        out.add(mol[:m.start()] + b + mol[m.end():])
print(len(out))
tokens = re.findall(r"[A-Z][a-z]?", mol)
print(len(tokens) - tokens.count("Rn") - tokens.count("Ar") - 2 * tokens.count("Y") - 1)
