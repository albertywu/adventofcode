#!/usr/bin/env bash
# tools/start-day.sh YEAR DAY   mark when work on a day started (for times.csv)
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; D=$(printf "%02d" $((10#$2)))
mkdir -p "$ROOT/.build/start"; f="$ROOT/.build/start/$1-$D"; [ -f "$f" ] || date +%s > "$f"; echo "started $1 day $D at $(date -d @"$(cat "$f")" '+%F %T %Z')"
