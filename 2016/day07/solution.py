# Split each address into supernet/hypernet parts; TLS = ABBA outside only, SSL = ABA outside with matching BAB inside.
import re, sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
def abba(s): return any(s[i] == s[i+3] and s[i+1] == s[i+2] and s[i] != s[i+1] for i in range(len(s) - 3))
def abas(s): return {s[i:i+3] for i in range(len(s) - 2) if s[i] == s[i+2] and s[i] != s[i+1]}
p1 = p2 = 0
for l in lines:
    parts = re.split(r"[\[\]]", l)
    out, hyp = parts[0::2], parts[1::2]
    p1 += any(map(abba, out)) and not any(map(abba, hyp))
    p2 += any(b[1] + b[0] + b[1] in abas(h) for o in out for b in abas(o) for h in hyp)
print(p1)
print(p2)
