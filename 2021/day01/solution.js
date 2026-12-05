// Count increases between values, and between sliding windows of 3 (compare a[i] vs a[i-3]).
const a = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
const count = (k) => { let c = 0; for (let i = k; i < a.length; i++) if (a[i] > a[i - k]) c++; return c; };
console.log(count(1));
console.log(count(3));
