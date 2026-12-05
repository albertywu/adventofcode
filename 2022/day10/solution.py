# Run the CPU: x is tracked per cycle. p1 sums cycle*x at cycles 20,60,..; p2 draws a CRT and OCRs the 4x6 letters.
import sys
FONT = {
    ".##.#..##..######..##..#": "A",
    "###.#..####.#..##..####.": "B",
    ".##.#..##...#...#..#.##.": "C",
    "#####...###.#...#...####": "E",
    "#####...###.#...#...#...": "F",
    ".##.#..##...#.###..#.###": "G",
    "#..##..######..##..##..#": "H",
    ".###..#...#...#...#..###": "I",
    "..##...#...#...##..#.##.": "J",
    "#..##.#.##..#.#.#.#.#..#": "K",
    "#...#...#...#...#...####": "L",
    ".##.#..##..##..##..#.##.": "O",
    "###.#..##..####.#...#...": "P",
    "###.#..##..####.#.#.#..#": "R",
    ".####...#....##....####.": "S",
    "#..##..##..##..##..#.##.": "U",
    "#..##..#.##...#...#...#.": "Y",
    "####...#..#..#..#...####": "Z",
}
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
xs = []  # x during each cycle
x = 1
for line in open(path).read().split("\n"):
    if line == "noop":
        xs.append(x)
    elif line:
        xs += [x, x]
        x += int(line.split()[1])
print(sum((i + 1) * xs[i] for i in range(19, len(xs), 40)))
screen = ["".join("#" if abs(i % 40 - xs[i]) <= 1 else "." for i in range(r * 40, r * 40 + 40)) for r in range(6)]
print("".join(FONT["".join(row[c:c + 4] for row in screen)] for c in range(0, 40, 5)))
