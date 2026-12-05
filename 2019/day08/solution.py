# Split into 25x6 layers; part 1 checks the layer with fewest zeros, part 2 stacks layers (first non-2 pixel) and OCRs.
import sys
W, H = 25, 6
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


data = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
n = W * H
layers = [data[i:i + n] for i in range(0, len(data), n)]
best = min(layers, key=lambda l: l.count("0"))
print(best.count("1") * best.count("2"))
pix = [next(l[i] for l in layers if l[i] != "2") for i in range(n)]
rows = ["".join("#" if p == "1" else "." for p in pix[r * W:(r + 1) * W]) for r in range(H)]
print(ocr(rows))
