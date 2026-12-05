// Discrete log of the card key by repeated multiplication (subject 7, mod 20201227), then transform the door key. Part 2 is the free star.
const [card, door] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(/\s+/).map(Number);
const M = 20201227;
let v = 1, loops = 0;
while (v !== card) { v = (v * 7) % M; loops++; }
let key = 1;
for (let i = 0; i < loops; i++) key = (key * door) % M;
console.log(String(key));
console.log("*");
