// Recursive-descent parse of the BITS bitstream; returns [version sum, value, next position] per packet.
const fs = require("fs");

function parse(bits, pos) {
  let version = parseInt(bits.slice(pos, pos + 3), 2);
  const typeId = parseInt(bits.slice(pos + 3, pos + 6), 2);
  pos += 6;
  if (typeId === 4) {
    let value = 0;
    for (;;) {
      const group = bits.slice(pos, pos + 5);
      pos += 5;
      value = value * 16 + parseInt(group.slice(1), 2);
      if (group[0] === "0") break;
    }
    return [version, value, pos];
  }
  const subs = [];
  if (bits[pos] === "0") {
    const end = pos + 16 + parseInt(bits.slice(pos + 1, pos + 16), 2);
    pos += 16;
    while (pos < end) {
      const [v, val, p] = parse(bits, pos);
      subs.push([v, val]); pos = p;
    }
  } else {
    const count = parseInt(bits.slice(pos + 1, pos + 12), 2);
    pos += 12;
    for (let i = 0; i < count; i++) {
      const [v, val, p] = parse(bits, pos);
      subs.push([v, val]); pos = p;
    }
  }
  const vals = subs.map((s) => s[1]);
  let value;
  switch (typeId) {
    case 0: value = vals.reduce((a, b) => a + b, 0); break;
    case 1: value = vals.reduce((a, b) => a * b, 1); break;
    case 2: value = Math.min(...vals); break;
    case 3: value = Math.max(...vals); break;
    case 5: value = vals[0] > vals[1] ? 1 : 0; break;
    case 6: value = vals[0] < vals[1] ? 1 : 0; break;
    default: value = vals[0] === vals[1] ? 1 : 0;
  }
  for (const s of subs) version += s[0];
  return [version, value, pos];
}

const hex = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const bits = [...hex].map((c) => parseInt(c, 16).toString(2).padStart(4, "0")).join("");
const [versionSum, value] = parse(bits, 0);
console.log(versionSum);
console.log(value);
