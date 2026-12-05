// Stack-match brackets. A mismatched closer scores for part 1; lines that just run out leave a stack whose
// completion string is scored base-5 for part 2 (answer = median).
const PAIRS = { "(": ")", "[": "]", "{": "}", "<": ">" };
const ERR = { ")": 3, "]": 57, "}": 1197, ">": 25137 };
const FIX = { ")": 1, "]": 2, "}": 3, ">": 4 };
let p1 = 0;
const scores = [];
for (const line of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)) {
  const stack = [];
  let corrupt = false;
  for (const ch of line) {
    if (PAIRS[ch]) stack.push(PAIRS[ch]);
    else if (stack.pop() !== ch) { p1 += ERR[ch]; corrupt = true; break; }
  }
  if (!corrupt) {
    let s = 0;
    for (const ch of stack.reverse()) s = s * 5 + FIX[ch];
    scores.push(s);
  }
}
scores.sort((a, b) => a - b);
console.log(p1);
console.log(scores[Math.floor(scores.length / 2)]);
