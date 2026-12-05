# Simulate the 50x6 screen (rect / rotate row / rotate column); part 2 reads the lit pixels with a 5x6-cell OCR.
import sys
W, H = 50, 6
FONT = {  # 6 rows per glyph, '/'-separated; narrower rows are padded to the 5-column cell
    "A": ".##./#..#/#..#/####/#..#/#..#", "B": "###./#..#/###./#..#/#..#/###.", "C": ".##./#..#/#.../#.../#..#/.##.",
    "E": "####/#.../###./#.../#.../####", "F": "####/#.../###./#.../#.../#...", "G": ".##./#..#/#.../#.##/#..#/.###",
    "H": "#..#/#..#/####/#..#/#..#/#..#", "I": ".###/..#./..#./..#./..#./.###", "J": "..##/...#/...#/...#/#..#/.##.",
    "K": "#..#/#.#./##../#.#./#.#./#..#", "L": "#.../#.../#.../#.../#.../####", "O": ".##./#..#/#..#/#..#/#..#/.##.",
    "P": "###./#..#/#..#/###./#.../#...", "R": "###./#..#/#..#/###./#.#./#..#", "S": ".###/#.../#.../.##./...#/###.",
    "U": "#..#/#..#/#..#/#..#/#..#/.##.", "Y": "#...#/#...#/.#.#./..#../..#../..#..",
    "Z": "####/...#/..#./.#../#.../####",
}
GLYPHS = {"".join(r.ljust(5, ".") for r in v.split("/")): k for k, v in FONT.items()}

g = [[0] * W for _ in range(H)]
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    t = l.split()
    if not t: continue
    if t[0] == "rect":
        a, b = map(int, t[1].split("x"))
        for y in range(b):
            for x in range(a): g[y][x] = 1
    elif t[1] == "row":
        y, n = int(t[2][2:]), int(t[4])
        g[y] = g[y][W - n:] + g[y][:W - n]
    else:
        x, n = int(t[2][2:]), int(t[4])
        col = [g[y][x] for y in range(H)]
        for y in range(H): g[(y + n) % H][x] = col[y]
print(sum(map(sum, g)))
out = ""
for c in range(0, W, 5):
    cell = "".join("".join(".#"[g[y][x]] if x < W else "." for x in range(c, c + 5)) for y in range(H))
    out += GLYPHS.get(cell, "?")
print(out)
