// Intcode hull-painting robot: part 1 counts painted panels from a black start, part 2 starts on white and OCRs the painted panels.
const fs = require("fs");

class Intcode {
  // Intcode computer: run() executes until halt or until it needs input that is not queued.
  constructor(prog) {
    this.mem = prog.slice();
    this.ip = 0;
    this.rel = 0;
    this.inputs = [];
    this.outputs = [];
    this.halted = false;
  }

  addr(n) {
    const mode = Math.floor(this.mem[this.ip] / 10 ** (n + 1)) % 10;
    let a = this.ip + n;
    if (mode === 0) a = this.mem[a];
    else if (mode === 2) a = this.mem[a] + this.rel;
    while (this.mem.length <= a) this.mem.push(0);
    return a;
  }

  run() {
    for (;;) {
      const op = this.mem[this.ip] % 100;
      if (op === 99) { this.halted = true; return; }
      if (op === 1 || op === 2 || op === 7 || op === 8) {
        const a = this.addr(1), b = this.addr(2), c = this.addr(3);
        const x = this.mem[a], y = this.mem[b];
        this.mem[c] = op === 1 ? x + y : op === 2 ? x * y : op === 7 ? +(x < y) : +(x === y);
        this.ip += 4;
      } else if (op === 3) {
        if (this.inputs.length === 0) return;
        this.mem[this.addr(1)] = this.inputs.shift();
        this.ip += 2;
      } else if (op === 4) {
        this.outputs.push(this.mem[this.addr(1)]);
        this.ip += 2;
      } else if (op === 5 || op === 6) {
        const a = this.addr(1), b = this.addr(2);
        if ((this.mem[a] !== 0) === (op === 5)) this.ip = this.mem[b];
        else this.ip += 3;
      } else if (op === 9) {
        this.rel += this.mem[this.addr(1)];
        this.ip += 2;
      } else {
        throw new Error(`bad opcode ${op} at ${this.ip}`);
      }
    }
  }
}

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

const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);

// Run the robot; return a Map "x,y" -> color for every panel it painted.
function paint(startColor) {
  const cpu = new Intcode(prog);
  const panels = new Map();
  let x = 0, y = 0, dx = 0, dy = -1, color = startColor;
  for (;;) {
    cpu.inputs.push(color);
    cpu.run();
    if (cpu.outputs.length === 0) return panels;
    const [paintColor, turn] = cpu.outputs.splice(0);
    panels.set(x + "," + y, paintColor);
    [dx, dy] = turn === 0 ? [dy, -dx] : [-dy, dx]; // turn left / right (y grows downward)
    x += dx; y += dy;
    color = panels.get(x + "," + y) || 0;
    if (cpu.halted) return panels;
  }
}

console.log(paint(0).size);
const panels = paint(1);
const white = [...panels].filter(([, c]) => c === 1).map(([k]) => k.split(",").map(Number));
const xs = white.map((p) => p[0]), ys = white.map((p) => p[1]);
const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
const width = Math.floor((x1 - x0 + 5) / 5) * 5;
const rows = [];
for (let y = y0; y <= y1; y++) {
  let row = "";
  for (let x = x0; x < x0 + width; x++) row += panels.get(x + "," + y) === 1 ? "#" : ".";
  rows.push(row);
}
console.log(ocr(rows));
