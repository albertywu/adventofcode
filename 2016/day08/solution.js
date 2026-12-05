// Simulate the 50x6 screen (rect / rotate row / rotate column); part 2 reads the lit pixels with a 5x6-cell OCR.
const W = 50, H = 6;
const FONT = { // 6 rows per glyph, '/'-separated; narrower rows are padded to the 5-column cell
  A: ".##./#..#/#..#/####/#..#/#..#", B: "###./#..#/###./#..#/#..#/###.", C: ".##./#..#/#.../#.../#..#/.##.",
  E: "####/#.../###./#.../#.../####", F: "####/#.../###./#.../#.../#...", G: ".##./#..#/#.../#.##/#..#/.###",
  H: "#..#/#..#/####/#..#/#..#/#..#", I: ".###/..#./..#./..#./..#./.###", J: "..##/...#/...#/...#/#..#/.##.",
  K: "#..#/#.#./##../#.#./#.#./#..#", L: "#.../#.../#.../#.../#.../####", O: ".##./#..#/#..#/#..#/#..#/.##.",
  P: "###./#..#/#..#/###./#.../#...", R: "###./#..#/#..#/###./#.#./#..#", S: ".###/#.../#.../.##./...#/###.",
  U: "#..#/#..#/#..#/#..#/#..#/.##.", Y: "#...#/#...#/.#.#./..#../..#../..#..",
  Z: "####/...#/..#./.#../#.../####",
};
const GLYPHS = {};
for (const [k, v] of Object.entries(FONT)) GLYPHS[v.split("/").map((r) => r.padEnd(5, ".")).join("")] = k;

const g = Array.from({ length: H }, () => Array(W).fill(0));
for (const l of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const t = l.split(" ");
  if (t[0] === "rect") {
    const [a, b] = t[1].split("x").map(Number);
    for (let y = 0; y < b; y++) for (let x = 0; x < a; x++) g[y][x] = 1;
  } else if (t[1] === "row") {
    const y = +t[2].slice(2), n = +t[4];
    g[y] = g[y].slice(W - n).concat(g[y].slice(0, W - n));
  } else if (t[1] === "column") {
    const x = +t[2].slice(2), n = +t[4];
    const col = g.map((r) => r[x]);
    for (let y = 0; y < H; y++) g[(y + n) % H][x] = col[y];
  }
}
console.log(g.flat().reduce((a, b) => a + b, 0));
let out = "";
for (let c = 0; c < W; c += 5) {
  let cell = "";
  for (let y = 0; y < H; y++) for (let x = c; x < c + 5; x++) cell += g[y][x] ? "#" : ".";
  out += GLYPHS[cell] || "?";
}
console.log(out);
