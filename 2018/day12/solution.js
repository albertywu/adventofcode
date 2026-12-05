// Keep the plant pattern as (offset, trimmed string); once the pattern stops changing shape it just drifts, so extrapolate.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const init = lines[0].split(": ")[1].trim();
const rules = new Set(lines.slice(2).filter((l) => l.trim().endsWith("#")).map((l) => l.slice(0, 5)));

function trim(off, s) {
  const lead = s.length - s.replace(/^\.+/, "").length;
  return [off + lead, s.replace(/^\.+|\.+$/g, "")];
}
function total(off, s) {
  let t = 0n;
  for (let i = 0; i < s.length; i++) if (s[i] === "#") t += BigInt(off + i);
  return t;
}
function after(gens) {
  let [off, s] = trim(0, init);
  for (let g = 0n; g < gens; g++) {
    const p = "...." + s + "....";
    let nw = "";
    for (let i = 0; i < p.length - 4; i++) nw += rules.has(p.slice(i, i + 5)) ? "#" : ".";
    const [noff, ns] = trim(off - 2, nw);
    if (ns === s) {
      // same shape: it only slides by (noff - off) each generation
      const base = total(noff, ns);
      const n = BigInt(ns.split("#").length - 1);
      return base + n * BigInt(noff - off) * (gens - g - 1n);
    }
    off = noff;
    s = ns;
  }
  return total(off, s);
}
console.log(String(after(20n)));
console.log(String(after(50000000000n)));
