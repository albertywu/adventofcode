// Memory game: typed array of last-spoken turn per number; run to turn 2020 and 30000000.
const nums = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);
function play(n) {
  const last = new Int32Array(n);
  for (let i = 0; i < nums.length - 1; i++) last[nums[i]] = i + 1;
  let cur = nums[nums.length - 1];
  for (let t = nums.length; t < n; t++) {
    const nxt = last[cur] ? t - last[cur] : 0;
    last[cur] = t;
    cur = nxt;
  }
  return cur;
}
console.log(String(play(2020)));
console.log(String(play(30000000)));
