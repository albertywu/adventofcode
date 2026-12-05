// Apply the scramble ops directly; part 2 finds the unscrambled password by trying all permutations.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const ops = fs.readFileSync(path, "utf8").trim().split("\n").map((l) => l.split(" "));

function scramble(str) {
  let s = str.split("");
  const n = s.length;
  const swap = (x, y) => { [s[x], s[y]] = [s[y], s[x]]; };
  const rotRight = (k) => { k = ((k % n) + n) % n; s = s.slice(n - k).concat(s.slice(0, n - k)); };
  for (const o of ops) {
    if (o[0] === "swap" && o[1] === "position") swap(+o[2], +o[5]);
    else if (o[0] === "swap") swap(s.indexOf(o[2]), s.indexOf(o[5]));
    else if (o[0] === "rotate" && o[1] === "left") rotRight(-+o[2]);
    else if (o[0] === "rotate" && o[1] === "right") rotRight(+o[2]);
    else if (o[0] === "rotate") { const i = s.indexOf(o[6]); rotRight(1 + i + (i >= 4 ? 1 : 0)); }
    else if (o[0] === "reverse") {
      const x = +o[2], y = +o[4];
      s = s.slice(0, x).concat(s.slice(x, y + 1).reverse(), s.slice(y + 1));
    } else {
      const c = s.splice(+o[2], 1)[0];
      s.splice(+o[5], 0, c);
    }
  }
  return s.join("");
}

function find(target, letters) {
  let found = null;
  const rec = (cur, rest) => {
    if (found) return;
    if (!rest.length) { if (scramble(cur) === target) found = cur; return; }
    for (let i = 0; i < rest.length; i++) rec(cur + rest[i], rest.slice(0, i) + rest.slice(i + 1));
  };
  rec("", letters);
  return found;
}

console.log(scramble("abcdefgh"));
console.log(find("fbgdceah", "abcdefgh"));
