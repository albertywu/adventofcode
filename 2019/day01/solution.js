// Fuel = floor(mass/3)-2; part 2 repeats on the fuel itself until non-positive.
const fs = require("fs");
const ms = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
const fuel = (m) => Math.floor(m / 3) - 2;
const total = (m) => { let t = 0; for (let f = fuel(m); f > 0; f = fuel(f)) t += f; return t; };
console.log(ms.reduce((a, m) => a + fuel(m), 0));
console.log(ms.reduce((a, m) => a + total(m), 0));
