#!/usr/bin/env bash
# tools/commit-day.sh YEAR DAY   verify (all 5 languages agree with accepted answers), log time, commit ONLY
# YEAR/dayNN + times.csv, push. Serialized with a lock so parallel solvers can share the repo.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; Y=$1; D=$(printf "%02d" $((10#$2)))
cd "$ROOT"
if [ -f ".build/claimed/$Y-$D" ] && [ "${CLAIMED:-}" != 1 ]; then echo "SKIP: $Y day $D is assigned to another solver; move on to your next day"; exit 3; fi
if [ -f ".build/escalated/$Y-$D" ] && [ "${ESCALATED:-}" != 1 ]; then echo "SKIP: $Y day $D was escalated to another solver; move on to your next day"; exit 3; fi
acc=$(python3 tools/aoc.py answers "$Y" "$D")
echo "$acc" | grep -q '"1": null' && { echo "part 1 not accepted yet"; exit 1; }
LAST=25; [ "$Y" -ge 2025 ] && LAST=12
if [ "$((10#$D))" -ne "$LAST" ] && echo "$acc" | grep -q '"2": null'; then echo "part 2 not accepted yet: submit it first"; exit 1; fi
tools/run.sh "$Y" "$D" >.build/run-$Y-$D.log 2>&1 || { cat .build/run-$Y-$D.log; echo "NOT COMMITTING: run.sh failed"; exit 1; }
cat .build/run-$Y-$D.log
start=$(cat ".build/start/$Y-$D" 2>/dev/null || date +%s); end=$(date +%s)
exec 9>"$ROOT/.git/aoc-commit.lock"; flock 9
[ -f times.csv ] || echo "year,day,started,finished,minutes" > times.csv
grep -q "^$Y,$D," times.csv || echo "$Y,$D,$(date -d @$start '+%F %T'),$(date -d @$end '+%F %T'),$(( (end - start + 59) / 60 ))" >> times.csv
git add "$Y/day$D" times.csv
# Retry: a transient "failed to write commit object" (seen 2026-12-06) otherwise leaves the day staged but uncommitted.
for i in 1 2 3; do
  git commit -q -m "$Y day $D: python, javascript, go, rust, c++" -m "Co-Authored-By: ${AOC_COAUTHOR:-Claude Sonnet 5.5 <noreply@anthropic.com>}" && break
  [ "$i" = 3 ] && { echo "commit failed 3 times; $Y/day$D is staged, not committed" >&2; exit 1; }
  sleep 3
done
for i in 1 2 3; do git push -q origin master && break; sleep 5; done
git log --oneline -1
