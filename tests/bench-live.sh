#!/bin/sh
# scripts/bench-live must pass a model that writes its recorded replies again,
# fail a model whose replies got worse, and fail when no model command is set.
# The commands replay files, so the test needs no network. Run through
# scripts/task test.
set -eu
cd "$(dirname "$0")/.."

fail() {
  echo "tests/bench-live.sh: FAIL: $1" >&2
  exit 1
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
unset HORSEGIRL_BENCH_M1 HORSEGIRL_BENCH_M2 HORSEGIRL_BENCH_M3 GITHUB_STEP_SUMMARY
replies=$PWD/bench/runs/m1

# A model that gives the recorded reply of m1 for each id scores as m1 did.
HORSEGIRL_BENCH_M1="cat '$replies/'\"\$HORSEGIRL_TASK\".txt" \
  scripts/bench-live "$tmp/same" >"$tmp/out" 2>"$tmp/err" ||
  fail "a live run that scores as the recorded run failed the gate: $(cat "$tmp/err")"
grep -q '^The gate passes\.$' "$tmp/out" || fail "the report does not say that the gate passes"
grep -q 'less a tolerance of 5 tasks' "$tmp/out" || fail "the report does not state the tolerance"
grep -q '^| Score | 514aab8 | 1673bb2 | v0.2.0 | Threshold | Now | Gate |$' "$tmp/out" ||
  fail "the report does not show the last three scores and the threshold"
[ -f "$tmp/same/m1.md" ] || fail "the report of the live run is not written"

# A model that ends every reply with a link that has no name after its arrow
# writes no valid file, and the scores fall far below the tolerance.
HORSEGIRL_BENCH_M1="cat '$replies/'\"\$HORSEGIRL_TASK\".txt; echo 'A ->'" \
  scripts/bench-live "$tmp/worse" >"$tmp/out" 2>"$tmp/err" &&
  fail "a live run that scores worse passed the gate"
grep -q '^- m1: Valid on the first try is ' "$tmp/out" || fail "the report does not name the score that fell"

# The command never reaches the output: it can hold a key.
HORSEGIRL_BENCH_M1="cat '$replies/'\"\$HORSEGIRL_TASK\".txt # secret-marker" \
  scripts/bench-live "$tmp/secret" >"$tmp/out" 2>"$tmp/err" ||
  fail "a live run with a comment in its command failed"
if grep -rq secret-marker "$tmp/out" "$tmp/err" "$tmp/secret"; then
  fail "the command of a model reached the output"
fi

# With no command, nothing runs live, and the job must not pass in silence.
scripts/bench-live "$tmp/none" >"$tmp/out" 2>"$tmp/err" &&
  fail "a run with no model command passed"
grep -q 'no model command is set' "$tmp/err" || fail "the message does not say that no command is set"
