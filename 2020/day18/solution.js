// Recursive-descent evaluator; part 1: + and * share precedence, part 2: + binds tighter than *.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
function evaluate(s, adv) {
  const toks = s.replace(/\(/g, "( ").replace(/\)/g, " )").split(/\s+/);
  let pos = 0;
  const atom = () => {
    const t = toks[pos++];
    if (t === "(") {
      const v = adv ? exprMul() : exprFlat();
      pos++;
      return v;
    }
    return Number(t);
  };
  const exprFlat = () => {
    let v = atom();
    while (pos < toks.length && (toks[pos] === "+" || toks[pos] === "*")) {
      const op = toks[pos++];
      const r = atom();
      v = op === "+" ? v + r : v * r;
    }
    return v;
  };
  const exprAdd = () => {
    let v = atom();
    while (pos < toks.length && toks[pos] === "+") { pos++; v += atom(); }
    return v;
  };
  const exprMul = () => {
    let v = exprAdd();
    while (pos < toks.length && toks[pos] === "*") { pos++; v *= exprAdd(); }
    return v;
  };
  return adv ? exprMul() : exprFlat();
}
let a = 0, b = 0;
for (const l of lines) { a += evaluate(l, false); b += evaluate(l, true); }
console.log(String(a));
console.log(String(b));
