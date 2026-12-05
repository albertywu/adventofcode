# Pipes: connected components via DFS. p1 = size of component of program 0, p2 = number of components.
import sys, re
g = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    nums = list(map(int, re.findall(r"\d+", line)))
    if nums:
        g[nums[0]] = nums[1:]
seen = set()
def comp(s):
    st = [s]; seen.add(s); n = 0
    while st:
        x = st.pop(); n += 1
        for y in g[x]:
            if y not in seen:
                seen.add(y); st.append(y)
    return n
print(comp(0))
groups = 1
for k in g:
    if k not in seen:
        comp(k); groups += 1
print(groups)
