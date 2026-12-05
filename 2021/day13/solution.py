# Fold the dot set (reflect coordinates past each fold line); part 1 = dots after first fold,
# part 2 = OCR the final 4x6 letter art.
import sys
FONT = {
    ".##."+"#..#"+"#..#"+"####"+"#..#"+"#..#": "A", "###."+"#..#"+"###."+"#..#"+"#..#"+"###.": "B",
    ".##."+"#..#"+"#..."+"#..."+"#..#"+".##.": "C", "####"+"#..."+"###."+"#..."+"#..."+"####": "E",
    "####"+"#..."+"###."+"#..."+"#..."+"#...": "F", ".##."+"#..#"+"#..."+"#.##"+"#..#"+".###": "G",
    "#..#"+"#..#"+"####"+"#..#"+"#..#"+"#..#": "H", ".###"+"..#."+"..#."+"..#."+"..#."+".###": "I",
    "..##"+"...#"+"...#"+"...#"+"#..#"+".##.": "J", "#..#"+"#.#."+"##.."+"#.#."+"#.#."+"#..#": "K",
    "#..."+"#..."+"#..."+"#..."+"#..."+"####": "L", ".##."+"#..#"+"#..#"+"#..#"+"#..#"+".##.": "O",
    "###."+"#..#"+"#..#"+"###."+"#..."+"#...": "P", "###."+"#..#"+"#..#"+"###."+"#.#."+"#..#": "R",
    ".###"+"#..."+"#..."+".##."+"...#"+"###.": "S", "#..#"+"#..#"+"#..#"+"#..#"+"#..#"+".##.": "U",
    "####"+"...#"+"..#."+".#.."+"#..."+"####": "Z",
}

def ocr(dots, width):
    out = ""
    for i in range((width + 1) // 5):
        key = "".join("#" if (5 * i + x, y) in dots else "." for y in range(6) for x in range(4))
        out += FONT.get(key, "?")
    return out

def main():
    top, bottom = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n\n")
    dots = {tuple(map(int, l.split(","))) for l in top.split()}
    folds = [(l.split()[2][0], int(l.split("=")[1])) for l in bottom.split("\n") if l]
    part1 = None
    width = None
    for n, (axis, v) in enumerate(folds):
        if axis == "x":
            dots = {(x if x < v else 2 * v - x, y) for x, y in dots}; width = v
        else:
            dots = {(x, y if y < v else 2 * v - y) for x, y in dots}
        if n == 0: part1 = len(dots)
    print(part1)
    print(ocr(dots, width))

main()
