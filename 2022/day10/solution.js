// Run the CPU: x is tracked per cycle. p1 sums cycle*x at cycles 20,60,..; p2 draws a CRT and OCRs the 4x6 letters.
const fs = require("fs");
const FONT = {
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
};
const xs = []; // x during each cycle
let x = 1;
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (line === "noop") xs.push(x);
  else if (line) {
    xs.push(x, x);
    x += parseInt(line.split(" ")[1]);
  }
}
let p1 = 0;
for (let i = 19; i < xs.length; i += 40) p1 += (i + 1) * xs[i];
console.log(p1);
const screen = [];
for (let r = 0; r < 6; r++) {
  let row = "";
  for (let c = 0; c < 40; c++) row += Math.abs(c - xs[r * 40 + c]) <= 1 ? "#" : ".";
  screen.push(row);
}
let word = "";
for (let c = 0; c < 40; c += 5) word += FONT[screen.map((row) => row.slice(c, c + 4)).join("")] || "?";
console.log(word);
