# Expand with the dragon curve, then checksum: the final checksum bit of each block of 2^k chars (2^k = largest
# power of two dividing the length) is 1 iff the block has an even number of ones.
import sys

FLIP = str.maketrans("01", "10")

def fill(state, length):
    while len(state) < length:
        state = state + "0" + state[::-1].translate(FLIP)
    return state[:length]

def checksum(data):
    block = len(data) & -len(data)
    return "".join("1" if data[i:i + block].count("1") % 2 == 0 else "0" for i in range(0, len(data), block))

def solve(state, length):
    return checksum(fill(state, length))

if __name__ == "__main__":
    init = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
    print(solve(init, 272))
    print(solve(init, 35651584))
