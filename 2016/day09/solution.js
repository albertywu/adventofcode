// Decompressed length without expanding: v1 skips marker data, v2 recurses into repeated data.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").replace(/\s+/g, "");
function length(s, recurse) {
  let i = 0, n = 0;
  while (i < s.length) {
    const m = /^\((\d+)x(\d+)\)/.exec(s.slice(i, i + 20));
    if (m) {
      const ln = +m[1], rep = +m[2];
      i += m[0].length;
      n += rep * (recurse ? length(s.slice(i, i + ln), true) : ln);
      i += ln;
    } else { n++; i++; }
  }
  return n;
}
console.log(length(s, false));
console.log(length(s, true));
