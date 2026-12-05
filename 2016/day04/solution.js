// Validate rooms by letter-frequency checksum; part 2 rotates names by the sector ID and finds the northpole room.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim());
let total = 0, north = null;
for (const line of lines) {
  const m = line.trim().match(/^(.*)-(\d+)\[(\w+)\]$/);
  const body = m[1], sector = parseInt(m[2]), check = m[3];
  const cnt = {};
  for (const ch of body) if (ch !== "-") cnt[ch] = (cnt[ch] || 0) + 1;
  const top = Object.keys(cnt).sort((a, b) => cnt[b] - cnt[a] || (a < b ? -1 : 1)).slice(0, 5).join("");
  if (top !== check) continue;
  total += sector;
  let name = "";
  for (const ch of body) name += ch === "-" ? " " : String.fromCharCode(((ch.charCodeAt(0) - 97 + sector) % 26) + 97);
  if (name.includes("northpole")) north = sector;
}
console.log(total);
console.log(north);
