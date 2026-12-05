# Walk the terminal log with a stack of running directory sizes; pop on "cd .." to finalize a directory total.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
sizes = []
stack = []
def pop():
    s = stack.pop()
    sizes.append(s)
    if stack:
        stack[-1] += s
for line in open(path).read().split("\n"):
    if line == "$ cd /":
        stack = [0]
    elif line == "$ cd ..":
        pop()
    elif line.startswith("$ cd "):
        stack.append(0)
    elif line and line[0].isdigit():
        stack[-1] += int(line.split()[0])
while stack:
    pop()
print(sum(s for s in sizes if s <= 100000))
need = 30000000 - (70000000 - sizes[-1])
print(min(s for s in sizes if s >= need))
