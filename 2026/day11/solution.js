// Every instruction maps acc -> sign*acc + offset, optionally only when acc < Y or acc > Y.
// Part 1: run the program on 2026.
// Part 2: count every start value that ends at 2026. Work backwards from the set {2026},
// kept as sorted, merged integer intervals: the values an instruction sends into S are the
// condition-true values whose image lands in S, plus the condition-false values already in
// S. Each step is a bijection or an intersection, so the intervals stay finite.
// (All values here stay far below 2^53.)
const fs = require("fs");

const ITEM = 2026;
const LINE = /^acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc ([<>]) (-?\d+))?$/;

function parse(path) {
  return fs.readFileSync(path, "utf8").split("\n").filter((l) => l.trim()).map((line) => {
    const m = line.match(LINE);
    if (!m) throw new Error("bad line: " + line);
    const [sign, off] = m[1] !== undefined ? [1, +m[1]] : [-1, +m[2]];
    return { sign, off, op: m[3] || null, y: m[4] !== undefined ? +m[4] : null };
  });
}

const applies = ({ op, y }, acc) => op === null || (op === "<" && acc < y) || (op === ">" && acc > y);

function run(prog, acc) {
  for (const ins of prog) if (applies(ins, acc)) acc = ins.sign * acc + ins.off;
  return acc;
}

// [lo, hi] intersected with the values where the condition is `want`.
function clip(lo, hi, { op, y }, want) {
  if (op === null) return want ? [lo, hi] : null;
  if ((op === "<") === want) hi = Math.min(hi, op === "<" ? y - 1 : y);
  else lo = Math.max(lo, op === ">" ? y + 1 : y);
  return lo <= hi ? [lo, hi] : null;
}

function merge(ivs) {
  ivs.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const out = [];
  for (const [lo, hi] of ivs) {
    if (out.length && lo <= out[out.length - 1][1] + 1) out[out.length - 1][1] = Math.max(out[out.length - 1][1], hi);
    else out.push([lo, hi]);
  }
  return out;
}

function preimages(prog, target) {
  let s = [[target, target]];
  for (let i = prog.length - 1; i >= 0; i--) {
    const ins = prog[i];
    const nxt = [];
    for (const [lo, hi] of s) {
      const ends = [(lo - ins.off) * ins.sign, (hi - ins.off) * ins.sign]; // values mapped into [lo, hi]
      for (const part of [clip(Math.min(...ends), Math.max(...ends), ins, true), clip(lo, hi, ins, false)]) {
        if (part) nxt.push(part);
      }
    }
    s = merge(nxt);
  }
  return s;
}

const prog = parse(process.argv[2] || "input.txt");
console.log(run(prog, ITEM));
const total = preimages(prog, ITEM).reduce((n, [lo, hi]) => n + hi - lo + 1, 0);
if (!Number.isSafeInteger(total)) throw new Error("count exceeds 2^53");
console.log(total);
