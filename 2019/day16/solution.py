# Day 16: part 1 simulates FFT directly (prefix sums per phase); part 2's offset is in the second half, where each
# output digit is just the suffix sum of the digits after it, so only the tail from the offset is computed.
import sys
text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
digits = [int(c) for c in text]

def fft(d):
    n = len(d); pre = [0]
    for x in d: pre.append(pre[-1] + x)
    out = []
    for i in range(n):
        s = 0; k = i; sign = 1
        while k < n:
            s += sign * (pre[min(k + i + 1, n)] - pre[k])
            sign = -sign; k += 2 * (i + 1)
        out.append(abs(s) % 10)
    return out

d = digits
for _ in range(100): d = fft(d)
print("".join(map(str, d[:8])))

offset = int(text[:7]); total = len(digits) * 10000
assert offset >= total // 2
tail = [digits[i % len(digits)] for i in range(offset, total)]
for _ in range(100):
    s = 0
    for i in range(len(tail) - 1, -1, -1):
        s = (s + tail[i]) % 10; tail[i] = s
print("".join(map(str, tail[:8])))
