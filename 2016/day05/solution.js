// Brute-force md5(door id + counter) for hashes starting with five zeros; part 1 reads the 6th hex digit in order,
// part 2 uses it as a position and the 7th digit as the character.
const crypto = require("crypto");
const id = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
let p1 = "";
const p2 = Array(8).fill(null);
for (let i = 0; p2.includes(null); i++) {
  const d = crypto.createHash("md5").update(id + i).digest("hex");
  if (!d.startsWith("00000")) continue;
  if (p1.length < 8) p1 += d[5];
  if (d[5] >= "0" && d[5] <= "7" && p2[+d[5]] === null) p2[+d[5]] = d[6];
}
console.log(p1);
console.log(p2.join(""));
