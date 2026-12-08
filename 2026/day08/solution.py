"""Step N appends the N letters starting at the Nth letter, reversed, so after step N the
string has L0 + N(N+1)/2 letters. A letter at any index can be traced back to the earlier
letter it was copied from without building the string."""
import re
import sys
from math import isqrt


SHIFT = 100000000000000  # part 2 offset to the password start


def parse(path):
    text = open(path).read()
    seed = re.search(r"Seed: (\w+)", text)[1]
    start = int(re.search(r"Password start: (\d+)", text)[1])
    length = int(re.search(r"Password length: (\d+)", text)[1])
    return seed, start, length


def letter(seed, i):
    """The letter at 0-based index i of the fully extended string."""
    l0 = len(seed)
    while i >= l0:
        # smallest step n with l0 + n(n+1)/2 > i
        t = i - l0
        n = (isqrt(8 * t + 1) - 1) // 2
        while n * (n + 1) // 2 <= t:
            n += 1
        while n > 0 and (n - 1) * n // 2 > t:
            n -= 1
        k = t - (n - 1) * n // 2  # offset within the n letters appended at step n
        i = (n - 1) + (n - 1 - k)  # they are letters n-1 .. 2n-2, reversed
    return seed[i]


def password(seed, start, length):
    return "".join(letter(seed, start - 1 + j) for j in range(length))


def main():
    seed, start, length = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    print(password(seed, start, length))
    print(password(seed, start + SHIFT, length))


main()
