# Validate rooms by letter-frequency checksum; part 2 rotates names by the sector ID and finds the northpole room.
import sys
from collections import Counter
total, north = 0, None
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    line = line.strip()
    if not line: continue
    body, rest = line.rsplit("-", 1)
    sector, check = int(rest[:rest.index("[")]), rest[rest.index("[") + 1:-1]
    cnt = Counter(body.replace("-", ""))
    top = "".join(sorted(cnt, key=lambda ch: (-cnt[ch], ch))[:5])
    if top != check: continue
    total += sector
    name = "".join(" " if ch == "-" else chr((ord(ch) - 97 + sector) % 26 + 97) for ch in body)
    if "northpole" in name: north = sector
print(total)
print(north)
