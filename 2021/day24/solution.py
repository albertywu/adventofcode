# The program is 14 near-identical blocks: "div z 1" blocks push (digit index, add-y constant), "div z 26" blocks pop
# and force digit[j] = digit[i] + push_const + check_const. Solve each pair independently for max and min.
import sys

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n")
stack, pairs = [], []  # pairs: (i, j, diff) meaning digit[j] = digit[i] + diff
for k in range(14):
    block = lines[18 * k:18 * k + 18]
    div, check, const = (int(block[n].split()[2]) for n in (4, 5, 15))
    if div == 1:
        stack.append((k, const))
    else:
        i, c = stack.pop()
        pairs.append((i, k, c + check))

hi, lo = [0] * 14, [0] * 14
for i, j, d in pairs:
    hi[i], hi[j] = min(9, 9 - d), min(9, 9 - d) + d
    lo[i], lo[j] = max(1, 1 - d), max(1, 1 - d) + d
print("".join(map(str, hi)))
print("".join(map(str, lo)))
