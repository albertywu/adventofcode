// Split into 25x6 layers; part 1 checks the layer with fewest zeros, part 2 stacks layers (first non-2 pixel) and OCRs.
const fs = require("fs");
const W = 25, H = 6;

const FONT = {
    ".##.#..##..######..##..#": "A", "###.#..####.#..##..####.": "B",
    ".##.#..##...#...#..#.##.": "C", "#####...###.#...#...####": "E",
    "#####...###.#...#...#...": "F", ".##.#..##...#.###..#.###": "G",
    "#..##..######..##..##..#": "H", ".###..#...#...#...#..###": "I",
    "..##...#...#...##..#.##.": "J", "#..##.#.##..#.#.#.#.#..#": "K",
    "#...#...#...#...#...####": "L", ".##.#..##..##..##..#.##.": "O",
    "###.#..##..####.#...#...": "P", "###.#..##..####.#.#.#..#": "R",
    ".####...#....##....####.": "S", "#..##..##..##..##..#.##.": "U",
    "#..##..#.#.#..#...#...#.": "Y", "####...#..#..#..#...####": "Z",
};

// Read 4x6 glyphs spaced 5 columns apart; "?" for unknown shapes.
function ocr(rows) {
  let out = "";
  for (let x = 0; x + 4 <= rows[0].length; x += 5) {
    out += FONT[rows.map((r) => r.slice(x, x + 4)).join("")] || "?";
  }
  return out;
}

const data = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const n = W * H;
const layers = [];
for (let i = 0; i < data.length; i += n) layers.push(data.slice(i, i + n));
const count = (l, ch) => [...l].filter((c) => c === ch).length;
const best = layers.reduce((a, b) => (count(b, "0") < count(a, "0") ? b : a));
console.log(count(best, "1") * count(best, "2"));
const pix = [];
for (let i = 0; i < n; i++) pix.push(layers.find((l) => l[i] !== "2")[i]);
const rows = [];
for (let r = 0; r < H; r++) rows.push(pix.slice(r * W, (r + 1) * W).map((p) => (p === "1" ? "#" : ".")).join(""));
console.log(ocr(rows));
