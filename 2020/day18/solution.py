# Recursive-descent evaluator; part 1: + and * share precedence, part 2: + binds tighter than *.
import sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n")

def evaluate(s, adv):
    toks = s.replace("(", "( ").replace(")", " )").split()
    pos = 0

    def atom():
        nonlocal pos
        t = toks[pos]; pos += 1
        if t == "(":
            v = expr_mul() if adv else expr_flat()
            pos += 1  # ')'
            return v
        return int(t)

    def expr_flat():
        nonlocal pos
        v = atom()
        while pos < len(toks) and toks[pos] in "+*":
            op = toks[pos]; pos += 1
            r = atom()
            v = v + r if op == "+" else v * r
        return v

    def expr_add():
        nonlocal pos
        v = atom()
        while pos < len(toks) and toks[pos] == "+":
            pos += 1
            v += atom()
        return v

    def expr_mul():
        nonlocal pos
        v = expr_add()
        while pos < len(toks) and toks[pos] == "*":
            pos += 1
            v *= expr_add()
        return v

    return expr_mul() if adv else expr_flat()

print(sum(evaluate(l, False) for l in lines))
print(sum(evaluate(l, True) for l in lines))
