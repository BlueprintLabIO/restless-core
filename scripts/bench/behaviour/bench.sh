#!/usr/bin/env bash
# Behaviour bench, one run: bring up this checkout's dev stack with a fresh disposable _test company
# on the chosen model route, play one scenario (run.mjs), write its result JSON, then tear down
# everything it started. Design: docs/sprints/sprint-112/evals.md.
#
#   scripts/bench/behaviour/bench.sh <scenario.json> [out.json]
#
# BENCH_ROUTE   mock (default, L0: tools/mock-model plays a scripted company, free)
#               subscription (the owner's Claude sign-in, as their companies run; signed in once
#               per checkout in the cockpit; the judge uses it too, on a different model)
#               litellm (a real model on the OpenAI-compatible route; needs GPT_BASE_URL and
#               GPT_API_KEY in the environment, never printed)
# BENCH_MODEL   the company's model (mock: anthropic/claude-sonnet-5-5; litellm: litellm/<model>)
# BENCH_MOCK_SCRIPT  the mock's company script (L0 only); default: the scenario's own `mock` file
# BENCH_CHECKIN_EVERY_SECS  how often Exec checks in during the run (default 300, compressed from 1h)
#
# The mock always stands in for Resend, so nothing reaches a real provider. Real effects are never
# possible from a bench company: it is _test, destroyed at the end, and owns no real credential
# other than the model key.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
scenario="$(readlink -f "${1:?usage: bench.sh <scenario.json> [out.json]}")"
out="${2:-$(mktemp -d)/behaviour.json}"
route="${BENCH_ROUTE:-mock}"
id="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["id"])' "$scenario")"
company="${BENCH_COMPANY:-beh_$(printf %s "$id" | tr 'A-Z-' 'a-z_')_$(date +%s)_$$_test}"
port="${BENCH_MOCK_PORT:-18978}"
work="$(mktemp -d "${TMPDIR:-/tmp}/behaviour.XXXXXX")"
printf 'scenario %s\nroute    %s\ncompany  %s\nlogs     %s\n' "$scenario" "$route" "$company" "$work"

[ -d "$repo/web/node_modules" ] || npm --prefix "$repo/web" ci --no-audit --no-fund >"$work/npm.log" 2>&1

mock_script="${BENCH_MOCK_SCRIPT:-}"
if [ -z "$mock_script" ] && [ "$route" = mock ]; then
  rel="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("mock",""))' "$scenario")"
  [ -n "$rel" ] || { echo "scenario has no mock script; set BENCH_MOCK_SCRIPT" >&2; exit 2; }
  mock_script="$(dirname "$scenario")/$rel"
fi
# The mock serves Resend for every route; on the mock route it also plays the model.
node "$repo/tools/mock-model/server.mjs" --port "$port" ${mock_script:+--scenario "$mock_script"} \
  --log "$work/calls.jsonl" --latency off >"$work/mock.log" 2>&1 &
mock_pid=$!
stack_pid=""
home=""
cleanup() {
  set +e
  if [ -n "$home" ] && [[ "$company" == *_test ]]; then
    cli down -c "$company" --destroy >>"$work/teardown.log" 2>&1 \
      || printf 'could not destroy %s; see %s/teardown.log\n' "$company" "$work" >&2
  elif [[ "$company" == *_test ]] && [ -f "$work/stack.log" ]; then
    # The stack failed after creating the company but before it was ready, so no daemon can
    # destroy it: remove this company's own containers and volumes by exact name.
    local ns
    ns="$(awk '$1 == "NAMESPACE" {print $2; exit}' "$work/stack.log")"
    if [ -n "$ns" ]; then
      for name in pc co; do docker rm -f "restless-$ns-$name-$company" >>"$work/teardown.log" 2>&1; done
      # Sidecars (the documents server) carry the company as a label, not in their name.
      docker ps -aq --filter "label=com.restless.company=$company" | xargs -r docker rm -f >>"$work/teardown.log" 2>&1
      for name in att vol; do docker volume rm "restless-$ns-$name-$company" >>"$work/teardown.log" 2>&1; done
    fi
  fi
  if [ -n "$stack_pid" ]; then
    kill -INT -- "-$stack_pid" 2>/dev/null
    wait "$stack_pid" 2>/dev/null
  fi
  kill "$mock_pid" 2>/dev/null
  wait "$mock_pid" 2>/dev/null
}
trap cleanup EXIT

export BENCH_RESEND_KEY=bench-resend-not-a-secret
export RESTLESS_TEST_RESEND_API_BASE="http://127.0.0.1:${port}"
export RESTLESS_CHECKIN_EVERY_SECS="${BENCH_CHECKIN_EVERY_SECS:-300}"
export RESTLESS_CHECKIN_NUDGE_AFTER_SECS="${BENCH_CHECKIN_NUDGE_AFTER_SECS:-900}"
case "$route" in
  mock)
    export BENCH_MOCK_KEY=bench-mock-not-a-secret
    export RESTLESS_ANTHROPIC_BASE_URL="http://127.0.0.1:${port}/v1"
    export RESTLESS_DEV_MODEL="${BENCH_MODEL:-anthropic/claude-sonnet-5-5}"
    export RESTLESS_DEV_CREDENTIAL_REFERENCE=env:BENCH_MOCK_KEY
    ;;
  litellm)
    [ -n "${GPT_BASE_URL:-}" ] && [ -n "${GPT_API_KEY:-}" ] \
      || { echo "BENCH_ROUTE=litellm needs GPT_BASE_URL and GPT_API_KEY" >&2; exit 2; }
    export RESTLESS_DEV_MODEL="${BENCH_MODEL:-litellm/gpt-5.6-terra}"
    export RESTLESS_DEV_CREDENTIAL_REFERENCE=env:GPT_API_KEY
    ;;
  subscription)
    # The owner's Claude sign-in, the route their companies run on. It lives in this checkout's
    # broker profile: the first run waits for the owner to sign in; later runs reuse it.
    export RESTLESS_DEV_MODEL="${BENCH_MODEL:-anthropic/claude-opus-5-5}"
    export RESTLESS_DEV_CREDENTIAL_REFERENCE=omp-oauth:anthropic
    ;;
  *) echo "unknown BENCH_ROUTE $route" >&2; exit 2 ;;
esac

setsid bash "$repo/scripts/restless-dev" "$company" --reconcile >"$work/stack.log" 2>&1 &
stack_pid=$!
deadline=$((SECONDS + ${BENCH_STACK_TIMEOUT:-5400}))
until grep -q 'Press Ctrl-C to stop' "$work/stack.log"; do
  if ! kill -0 "$stack_pid" 2>/dev/null || [ "$SECONDS" -ge "$deadline" ]; then
    printf 'the stack did not come up; see %s/stack.log\n' "$work" >&2
    tail -30 "$work/stack.log" >&2
    exit 1
  fi
  sleep 10
done
home="$(awk '$1 == "ROOT" {print $2; exit}' "$work/stack.log")"
offset="$(awk '$1 == "OFFSET" {print $2; exit}' "$work/stack.log")"
namespace="$(awk '$1 == "NAMESPACE" {print $2; exit}' "$work/stack.log")"
owner_url="http://127.0.0.1:$((7788 + offset))"
web_url="http://127.0.0.1:$((5173 + offset))"
export RESTLESS_PROFILE=dev RESTLESS_RESOURCE_NAMESPACE="$namespace" RESTLESS_PORT_OFFSET="$offset" \
  RESTLESS_HOME="$home" RESTLESS_OWNER_URL="$owner_url"
export BENCH_RESTLESS_BIN="${RESTLESS_DEV_TARGET_DIR:-$repo/target-dev}/debug/restless"
cli() { "$BENCH_RESTLESS_BIN" "$@"; }

if [ "$route" = subscription ]; then
  profile="restless-model-broker$([ "$offset" = 0 ] || printf -- '-%s' "$offset")"
  node "$here/signin-wait.mjs" --broker "http://127.0.0.1:$((7789 + offset))" \
    --token-file "$HOME/.omp/profiles/$profile/auth-broker.token" \
    --page "$web_url/account/settings/accounts" --wait "${BENCH_SIGNIN_WAIT_S:-1800}"
  cli company set -c "$company" credentials.model.inference omp-oauth:anthropic
  cli credential verify-model --model "$RESTLESS_DEV_MODEL" --company "$company" 2>&1 | tail -3 || true
  # The judge runs on a different model from the one under test. Prefer the Claude Code CLI: it is
  # independent of Restless's own route. Without it, use the broker sign-in through OMP.
  if command -v claude >/dev/null 2>&1; then
    export BENCH_JUDGE="${BENCH_JUDGE:-claude}"
  else
    export BENCH_JUDGE="${BENCH_JUDGE:-omp}"
  fi
  export BENCH_JUDGE_PROFILE="$profile" BENCH_OMP_BIN="$repo/infra/host-tools/omp-source"
  [ -z "${BENCH_SIGNIN_ONLY:-}" ] || { echo "signed in; BENCH_SIGNIN_ONLY set, stopping"; exit 0; }
fi
cli company set -c "$company" credentials.resend.production env:BENCH_RESEND_KEY
for setting in ${BENCH_COMPANY_SETTINGS:-}; do
  cli company set -c "$company" "${setting%%=*}" "${setting#*=}"
done
sleep "${BENCH_WARMUP_SECONDS:-30}"

node "$here/run.mjs" --scenario "$scenario" --origin "$web_url" --company "$company" \
  --route "$route" --model "$RESTLESS_DEV_MODEL" --mock "http://127.0.0.1:${port}" --out "$out" \
  --logs "$work"
printf '\nresult %s\n' "$out"
