# Stack-based reaction (adjacent same letter, opposite case). Part 2: try removing each letter type.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()

def react(units):
    st = []
    for c in units:
        if st and st[-1] != c and st[-1].lower() == c.lower():
            st.pop()
        else:
            st.append(c)
    return len(st)

print(react(s))
print(min(react(c for c in s if c.lower() != t) for t in "abcdefghijklmnopqrstuvwxyz"))
