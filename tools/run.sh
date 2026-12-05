#!/usr/bin/env bash
# tools/run.sh YEAR DAY [lang...]   build + run every language on YEAR/dayNN/input.txt (or $INPUT),
# print timings, check all languages agree and match accepted answers. Exit 1 on any mismatch.
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
Y=$1; D=$(printf "%02d" $((10#$2))); shift 2
LANGS=("$@"); [ ${#LANGS[@]} -eq 0 ] && LANGS=(python javascript go rust cpp)
DIR="$ROOT/$Y/day$D"; B="$ROOT/.build/$Y/day$D"; mkdir -p "$B"
IN="$(realpath -m "${INPUT:-$DIR/input.txt}")"
cd "$DIR" || exit 1
declare -A OUT; fail=0
for L in "${LANGS[@]}"; do
  case $L in
    python)     f=solution.py;  cmd=(python3 solution.py "$IN") ;;
    javascript) f=solution.js;  cmd=(node solution.js "$IN") ;;
    go)         f=solution.go;  go build -o "$B/go" solution.go 2>"$B/go.err" || { echo "go: BUILD FAILED"; cat "$B/go.err" | head -20; fail=1; continue; }; cmd=("$B/go" "$IN") ;;
    rust)       f=solution.rs;  rustc -O --edition 2021 -o "$B/rust" solution.rs 2>"$B/rust.err" || { echo "rust: BUILD FAILED"; grep -E "^error" -A5 "$B/rust.err" | head -30; fail=1; continue; }; cmd=("$B/rust" "$IN") ;;
    cpp)        f=solution.cpp; g++ -O2 -std=c++20 -o "$B/cpp" solution.cpp 2>"$B/cpp.err" || { echo "cpp: BUILD FAILED"; head -20 "$B/cpp.err"; fail=1; continue; }; cmd=("$B/cpp" "$IN") ;;
    *) echo "unknown lang $L"; exit 2 ;;
  esac
  [ -f "$f" ] || { echo "$L: MISSING $f"; fail=1; continue; }
  s=$(date +%s.%N); o=$(timeout "${TIMEOUT:-300}" "${cmd[@]}" 2>"$B/$L.stderr"); rc=$?; e=$(date +%s.%N)
  OUT[$L]="$o"
  printf "%-10s %6.2fs rc=%d  %s\n" "$L" "$(awk "BEGIN{print $e - $s}")" $rc "$(echo "$o" | tr '\n' '|')"
  [ $rc -eq 0 ] || { fail=1; tail -5 "$B/$L.stderr"; }
done
ref="${OUT[${LANGS[0]}]:-}"
for L in "${LANGS[@]}"; do [ "${OUT[$L]:-}" == "$ref" ] || { echo "MISMATCH: $L differs from ${LANGS[0]}"; fail=1; }; done
if [ -z "${INPUT:-}" ]; then
  acc=$(python3 "$ROOT/tools/aoc.py" answers "$Y" "$D")
  p1=$(echo "$ref" | sed -n 1p); p2=$(echo "$ref" | sed -n 2p)
  python3 - "$acc" "$p1" "$p2" <<'PY' || fail=1
import json, sys
acc = json.loads(sys.argv[1]); outs = {"1": sys.argv[2], "2": sys.argv[3]}
bad = [k for k in "12" if acc.get(k) is not None and acc[k] != outs[k] and not (k == "2" and outs[k] == "*")]  # final day: part 2 is the free star, printed as *
print("accepted:", acc, "| check:", "OK" if not bad else "WRONG part " + ",".join(bad))
sys.exit(1 if bad else 0)
PY
fi
exit $fail
