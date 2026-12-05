// Simulate bingo: draw numbers, mark boards, record each board's win in order. Score = sum of unmarked * last draw.
const blocks = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const draws = blocks[0].split(",").map(Number);
const boards = blocks.slice(1).map((b) => b.split("\n").map((l) => l.trim().split(/\s+/).map(Number)));
const marked = boards.map(() => Array.from({ length: 5 }, () => Array(5).fill(false)));
const won = boards.map(() => false);
const scores = [];
for (const d of draws) {
  boards.forEach((b, k) => {
    if (won[k]) return;
    const m = marked[k];
    for (let r = 0; r < 5; r++) for (let c = 0; c < 5; c++) if (b[r][c] === d) m[r][c] = true;
    let win = false;
    for (let i = 0; i < 5; i++) {
      if (m[i].every(Boolean)) win = true;
      if (m.every((row) => row[i])) win = true;
    }
    if (win) {
      won[k] = true;
      let s = 0;
      for (let r = 0; r < 5; r++) for (let c = 0; c < 5; c++) if (!m[r][c]) s += b[r][c];
      scores.push(s * d);
    }
  });
}
console.log(scores[0]);
console.log(scores[scores.length - 1]);
