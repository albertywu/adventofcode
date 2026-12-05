// Split each address into supernet/hypernet parts; TLS = ABBA outside only, SSL = ABA outside with matching BAB inside.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const abba = (s) => { for (let i = 0; i + 3 < s.length; i++) if (s[i] === s[i + 3] && s[i + 1] === s[i + 2] && s[i] !== s[i + 1]) return true; return false; };
const abas = (s) => { const r = new Set(); for (let i = 0; i + 2 < s.length; i++) if (s[i] === s[i + 2] && s[i] !== s[i + 1]) r.add(s.slice(i, i + 3)); return r; };
let p1 = 0, p2 = 0;
for (const l of lines) {
  const parts = l.split(/[\[\]]/);
  const out = parts.filter((_, i) => i % 2 === 0), hyp = parts.filter((_, i) => i % 2 === 1);
  if (out.some(abba) && !hyp.some(abba)) p1++;
  const hs = new Set(); hyp.forEach((h) => abas(h).forEach((a) => hs.add(a)));
  let ssl = false;
  for (const o of out) for (const a of abas(o)) if (hs.has(a[1] + a[0] + a[1])) ssl = true;
  if (ssl) p2++;
}
console.log(p1);
console.log(p2);
