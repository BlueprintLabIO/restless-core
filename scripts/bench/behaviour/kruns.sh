#!/usr/bin/env bash
# Run scenarios k times each, then aggregate. Each run is a fresh stack and _test company.
#
#   scripts/bench/behaviour/kruns.sh <k> <results dir> <scenario.json>...
#
# Pass the same env as bench.sh (BENCH_ROUTE, BENCH_MODEL, ...). Afterwards:
#   node report.mjs <dir> --history ~/.local/state/restless-release/behaviour/history.jsonl \
#     [--noise noise.json] [--baseline earlier-report.json] [--expect expect.json]
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
k="${1:?k}"; dir="$(mkdir -p "${2:?results dir}" && cd "$2" && pwd)"; shift 2
for scenario in "$@"; do
  id="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["id"])' "$scenario")"
  for i in $(seq 1 "$k"); do
    out="$dir/${id}-run${i}.json"
    [ -s "$out" ] && { echo "skip $out (exists)"; continue; }
    echo "== $id run $i/$k"
    bash "$here/bench.sh" "$scenario" "$out" || echo "run failed: $id $i (see its logs)"
  done
done
node "$here/report.mjs" "$dir" --out "$dir/report.json"
