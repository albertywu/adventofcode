// Day 11: increment the password like a base-26 counter until it meets the three rules; part 2 = next after that.
function increment(p) {
  const c = p.split("");
  let i = c.length - 1;
  while (c[i] === "z") c[i--] = "a";
  c[i] = String.fromCharCode(c[i].charCodeAt(0) + 1);
  return c.join("");
}

function valid(p) {
  if (/[iol]/.test(p)) return false;
  let straight = false;
  for (let i = 0; i + 2 < p.length; i++) {
    if (p.charCodeAt(i) + 1 === p.charCodeAt(i + 1) && p.charCodeAt(i) + 2 === p.charCodeAt(i + 2)) straight = true;
  }
  if (!straight) return false;
  const pairs = new Set();
  for (let i = 0; i + 1 < p.length; i++) if (p[i] === p[i + 1]) pairs.add(p[i]);
  return pairs.size >= 2;
}

function nextPassword(p) {
  do p = increment(p);
  while (!valid(p));
  return p;
}

const p1 = nextPassword(require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim());
console.log(p1);
console.log(nextPassword(p1));
