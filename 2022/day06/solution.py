# First position where the last N characters are all distinct (N=4 then 14); answer is the 1-based end index.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
s = open(path).read().strip()

def find(n):
    for i in range(n, len(s) + 1):
        if len(set(s[i - n:i])) == n:
            return i

print(find(4))
print(find(14))
