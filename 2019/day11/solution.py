# Intcode hull-painting robot: part 1 counts painted panels from a black start, part 2 starts on white and OCRs the painted panels.
import sys
from collections import deque


class Intcode:
    """Intcode computer: run() executes until halt or until it needs input that is not queued."""

    def __init__(self, prog):
        self.mem = list(prog)
        self.ip = 0
        self.rel = 0
        self.inputs = deque()
        self.outputs = []
        self.halted = False

    def _addr(self, n):
        """Address of the n-th parameter (1-based) of the current instruction."""
        mode = self.mem[self.ip] // 10 ** (n + 1) % 10
        a = self.ip + n
        if mode == 1:
            pass
        elif mode == 2:
            a = self.mem[a] + self.rel
        else:
            a = self.mem[a]
        if a >= len(self.mem):
            self.mem.extend([0] * (a + 1 - len(self.mem)))
        return a

    def run(self):
        m = self.mem
        while True:
            op = m[self.ip] % 100
            if op == 99:
                self.halted = True
                return
            if op in (1, 2, 7, 8):
                a, b, c = self._addr(1), self._addr(2), self._addr(3)
                m = self.mem
                x, y = m[a], m[b]
                m[c] = x + y if op == 1 else x * y if op == 2 else int(x < y) if op == 7 else int(x == y)
                self.ip += 4
            elif op == 3:
                if not self.inputs:
                    return
                a = self._addr(1)
                self.mem[a] = self.inputs.popleft()
                self.ip += 2
            elif op == 4:
                self.outputs.append(self.mem[self._addr(1)])
                self.ip += 2
            elif op in (5, 6):
                a, b = self._addr(1), self._addr(2)
                m = self.mem
                if (m[a] != 0) == (op == 5):
                    self.ip = m[b]
                else:
                    self.ip += 3
            elif op == 9:
                self.rel += self.mem[self._addr(1)]
                self.ip += 2
            else:
                raise ValueError(f"bad opcode {op} at {self.ip}")


FONT = {
    ".##.#..##..######..##..#": "A", "###.#..####.#..##..####.": "B",
    ".##.#..##...#...#..#.##.": "C", "#####...###.#...#...####": "E",
    "#####...###.#...#...#...": "F", ".##.#..##...#.###..#.###": "G",
    "#..##..######..##..##..#": "H", ".###..#...#...#...#..###": "I",
    "..##...#...#...##..#.##.": "J", "#..##.#.##..#.#.#.#.#..#": "K",
    "#...#...#...#...#...####": "L", ".##.#..##..##..##..#.##.": "O",
    "###.#..##..####.#...#...": "P", "###.#..##..####.#.#.#..#": "R",
    ".####...#....##....####.": "S", "#..##..##..##..##..#.##.": "U",
    "#..##..#.#.#..#...#...#.": "Y", "####...#..#..#..#...####": "Z",
}


def ocr(rows):
    """Read 4x6 glyphs spaced 5 columns apart; '?' for unknown shapes."""
    out = ""
    for x in range(0, len(rows[0]) - 3, 5):
        out += FONT.get("".join(r[x:x + 4] for r in rows), "?")
    return out


prog = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split(",")))


def paint(start_color):
    """Run the robot; return {(x, y): color} for every panel it painted."""
    cpu = Intcode(prog)
    panels = {}
    x = y = 0
    dx, dy = 0, -1
    color = start_color
    while True:
        cpu.inputs.append(color)
        cpu.run()
        if cpu.halted and not cpu.outputs:
            return panels
        paint_color, turn = cpu.outputs
        cpu.outputs.clear()
        panels[(x, y)] = paint_color
        dx, dy = (dy, -dx) if turn == 0 else (-dy, dx)  # turn left / right (y grows downward)
        x, y = x + dx, y + dy
        color = panels.get((x, y), 0)
        if cpu.halted:
            return panels


print(len(paint(0)))
panels = paint(1)
white = [p for p, c in panels.items() if c == 1]
x0, x1 = min(p[0] for p in white), max(p[0] for p in white)
y0, y1 = min(p[1] for p in white), max(p[1] for p in white)
width = (x1 - x0 + 1 + 4) // 5 * 5
rows = ["".join("#" if panels.get((x, y)) == 1 else "." for x in range(x0, x0 + width)) for y in range(y0, y1 + 1)]
if len(sys.argv) > 2:
    print("\n".join(rows), file=sys.stderr)
print(ocr(rows))
