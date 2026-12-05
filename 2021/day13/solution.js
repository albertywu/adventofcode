// Fold the dot set (reflect coordinates past each fold line); part 1 = dots after first fold,
// part 2 = OCR the final 4x6 letter art.
const fs = require("fs");
const LETTERS = "ABCEFGHIJKLOPRSUZ";
const GLYPHS = [
    ".##.#..##..######..##..#",
    "###.#..####.#..##..####.",
    ".##.#..##...#...#..#.##.",
    "#####...###.#...#...####",
    "#####...###.#...#...#...",
    ".##.#..##...#.###..#.###",
    "#..##..######..##..##..#",
    ".###..#...#...#...#..###",
    "..##...#...#...##..#.##.",
    "#..##.#.##..#.#.#.#.#..#",
    "#...#...#...#...#...####",
    ".##.#..##..##..##..#.##.",
    "###.#..##..####.#...#...",
    "###.#..##..####.#.#.#..#",
    ".####...#....##....####.",
    "#..##..##..##..##..#.##.",
    "####...#..#..#..#...####",
];
const FONT = {};
GLYPHS.forEach((g, i) => (FONT[g] = LETTERS[i]));

function ocr(dots, width) {
  let out = "";
  for (let i = 0; i < Math.floor((width + 1) / 5); i++) {
    let key = "";
    for (let y = 0; y < 6; y++) for (let x = 0; x < 4; x++) key += dots.has((5 * i + x) + "," + y) ? "#" : ".";
    out += FONT[key] || "?";
  }
  return out;
}

const [top, bottom] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n\n");
let dots = new Set(top.trim().split("\n"));
let part1 = 0, width = 0;
bottom.trim().split("\n").forEach((line, n) => {
  const v = parseInt(line.split("=")[1]);
  const axisX = line.includes("x=");
  const next = new Set();
  for (const d of dots) {
    let [x, y] = d.split(",").map(Number);
    if (axisX && x > v) x = 2 * v - x;
    if (!axisX && y > v) y = 2 * v - y;
    next.add(x + "," + y);
  }
  if (axisX) width = v;
  dots = next;
  if (n === 0) part1 = dots.size;
});
console.log(part1);
console.log(ocr(dots, width));
