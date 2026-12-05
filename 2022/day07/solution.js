// Walk the terminal log with a stack of running directory sizes; pop on "cd .." to finalize a directory total.
const fs = require("fs");
const sizes = [];
let stack = [];
function pop() {
  const s = stack.pop();
  sizes.push(s);
  if (stack.length) stack[stack.length - 1] += s;
}
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (line === "$ cd /") stack = [0];
  else if (line === "$ cd ..") pop();
  else if (line.startsWith("$ cd ")) stack.push(0);
  else if (/^\d/.test(line)) stack[stack.length - 1] += parseInt(line);
}
while (stack.length) pop();
console.log(sizes.filter((s) => s <= 100000).reduce((a, b) => a + b, 0));
const need = 30000000 - (70000000 - sizes[sizes.length - 1]);
console.log(Math.min(...sizes.filter((s) => s >= need)));
