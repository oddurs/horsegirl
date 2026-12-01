#!/bin/sh
# The bench_gate step of scripts/task must return the status of the gate,
# print its report, write the report to the job summary, and hand the gate
# bench/gate.tsv as it is at the base. A fake cargo stands in for the gate.
# Run through scripts/task test.
set -eu
cd "$(dirname "$0")/.."

fail() {
  echo "tests/bench-gate.sh: FAIL: $1" >&2
  exit 1
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# scripts/task runs a verb when it is run, so the test takes the function out.
sed -n '/^bench_gate() {$/,/^}$/p' scripts/task >"$tmp/bench_gate.sh"
grep -q '^bench_gate() {$' "$tmp/bench_gate.sh" || fail "scripts/task has no bench_gate function"

mkdir "$tmp/bin"
cat >"$tmp/bin/cargo" <<'EOF'
#!/bin/sh
# Records the base file that the gate gets, and exits as FAKE_STATUS says.
: >"$FAKE_DIR/base"
while [ $# -gt 0 ]; do
  if [ "$1" = --base ]; then
    cp "$2" "$FAKE_DIR/base"
    echo yes >"$FAKE_DIR/based"
  fi
  shift
done
echo "fake gate report"
exit "$FAKE_STATUS"
EOF
chmod +x "$tmp/bin/cargo"

run_gate() {
  rm -f "$tmp/based"
  FAKE_DIR=$tmp FAKE_STATUS=$1 GITHUB_STEP_SUMMARY=$tmp/summary PATH="$tmp/bin:$PATH" \
    sh -c '. "$1"; set -eu; bench_gate' sh "$tmp/bench_gate.sh" >"$tmp/out" 2>"$tmp/err"
}

: >"$tmp/summary"
if BENCH_BASE=HEAD run_gate 1; then
  fail "bench_gate passed when the gate failed"
fi
grep -q 'fake gate report' "$tmp/out" || fail "bench_gate does not print the report of a failed gate"
grep -q 'fake gate report' "$tmp/summary" || fail "bench_gate does not write the report to the summary"

BENCH_BASE=HEAD run_gate 0 || fail "bench_gate failed when the gate passed: $(cat "$tmp/err")"
[ -f "$tmp/based" ] || fail "bench_gate does not give the gate a base"
if git cat-file -e HEAD:bench/gate.tsv 2>/dev/null; then
  git show HEAD:bench/gate.tsv >"$tmp/want"
else
  : >"$tmp/want"
fi
cmp -s "$tmp/base" "$tmp/want" || fail "the base file is not bench/gate.tsv at the base commit"

if BENCH_BASE=no-such-commit run_gate 0; then
  fail "bench_gate passed with a base that is not a commit"
fi
grep -q "is not a commit" "$tmp/err" || fail "the message does not say that the base is not a commit"
