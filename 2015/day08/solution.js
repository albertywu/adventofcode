// Day 8: part 1 = code length minus decoded length; part 2 = re-encoded length minus code length.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);

function decodedLen(s) {
  const body = s.slice(1, -1);
  let i = 0, n = 0;
  while (i < body.length) {
    i += body[i] === "\\" ? (body[i + 1] === "x" ? 4 : 2) : 1;
    n++;
  }
  return n;
}

let p1 = 0, p2 = 0;
for (const s of lines) {
  p1 += s.length - decodedLen(s);
  p2 += 2 + [...s].filter((c) => c === '"' || c === "\\").length;
}
console.log(p1);
console.log(p2);
