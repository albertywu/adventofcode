// Crab Cups as a successor array (linked list by label); part 2 uses 1M cups and 10M moves.
const digits = [...require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim()].map(Number);
function play(n, moves) {
  const order = digits.slice();
  for (let i = digits.length + 1; i <= n; i++) order.push(i);
  const nxt = new Int32Array(n + 1);
  for (let i = 0; i < n; i++) nxt[order[i]] = order[(i + 1) % n];
  let cur = order[0];
  for (let m = 0; m < moves; m++) {
    const a = nxt[cur], b = nxt[a], c = nxt[b];
    nxt[cur] = nxt[c];
    let d = cur - 1 || n;
    while (d === a || d === b || d === c) d = d - 1 || n;
    nxt[c] = nxt[d];
    nxt[d] = a;
    cur = nxt[cur];
  }
  return nxt;
}
let nxt = play(digits.length, 100);
let s = "";
for (let x = nxt[1]; x !== 1; x = nxt[x]) s += x;
console.log(s);
nxt = play(1000000, 10000000);
console.log(String(BigInt(nxt[1]) * BigInt(nxt[nxt[1]])));
