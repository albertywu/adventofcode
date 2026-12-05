# Count increases between values, and between sliding windows of 3 (compare a[i] vs a[i-3]).
import sys
a = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
print(sum(a[i] > a[i-1] for i in range(1, len(a))))
print(sum(a[i] > a[i-3] for i in range(3, len(a))))
