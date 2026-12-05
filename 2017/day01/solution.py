# Sum digits equal to the digit `step` ahead (circular): step 1 for part 1, len/2 for part 2.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
n = len(s)
def solve(step):
    return sum(int(s[i]) for i in range(n) if s[i] == s[(i + step) % n])
print(solve(1))
print(solve(n // 2))
