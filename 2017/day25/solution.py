# Parse the blueprint, simulate the Turing machine on a flat byte tape, count the ones.
import re, sys

def main():
    text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()
    start = re.search(r"Begin in state (\w)", text).group(1)
    steps = int(re.search(r"after (\d+) steps", text).group(1))
    rules = {}
    for st, body in re.findall(r"In state (\w):(.*?)(?=In state|\Z)", text, re.S):
        for val, w, d, nx in re.findall(
                r"current value is (\d):\s*- Write the value (\d)\.\s*- Move one slot to the (\w+)\.\s*- Continue with state (\w)", body):
            rules[(st, int(val))] = (int(w), 1 if d == "right" else -1, nx)
    tape = bytearray(2 * steps + 3)
    pos, st = steps + 1, start
    for _ in range(steps):
        w, d, st2 = rules[(st, tape[pos])]
        tape[pos] = w
        pos += d
        st = st2
    print(sum(tape))
    print("*")

main()
