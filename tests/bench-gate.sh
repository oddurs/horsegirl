#!/bin/sh
# The bench_gate step of scripts/task must return the status of the gate,
# print its report, write the report to the job summary, hand the gate
# bench/gate.tsv as it is at the base and the backlog items that the change
# touches, and refuse a change to a recorded reply. A fake cargo stands in
# for the gate, and a scratch repository stands in for the change.
# Run through scripts/task test.
set -eu
self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
cd "$(dirname "$0")/.."

# A hook sets GIT_DIR and friends. They would send every git command of the
# test, even one with -C, to the repository that runs the hook.
for var in $(env | sed -n 's/^\(GIT_[A-Z0-9_]*\)=.*/\1/p'); do
  unset "$var"
done

fail() {
  echo "tests/bench-gate.sh: FAIL: $1" >&2
  exit 1
}

tmp=$(mktemp -d)
unset CI BENCH_BASE GITHUB_STEP_SUMMARY
trap 'rm -rf "$tmp"' EXIT

# The test runs itself once more with GIT_DIR and GIT_WORK_TREE on a decoy
# repository, as a hook would set them, and the decoy must not change.
if [ -z "${BENCH_GATE_DECOY:-}" ]; then
  decoy=$tmp/decoy
  mkdir "$decoy"
  git -C "$decoy" init -q
  echo decoy >"$decoy/file"
  git -C "$decoy" add file
  git -C "$decoy" -c user.name=test -c user.email=test@example.com commit -q -m decoy
  snapshot() {
    git -C "$decoy" for-each-ref
    cat "$decoy/.git/HEAD" "$decoy/.git/config"
    git -C "$decoy" status --porcelain --untracked-files=all
  }
  snapshot >"$tmp/decoy-before"
  BENCH_GATE_DECOY=1 GIT_DIR=$decoy/.git GIT_WORK_TREE=$decoy sh "$self" ||
    fail "the test fails when a hook sets GIT_DIR and GIT_WORK_TREE"
  snapshot >"$tmp/decoy-after"
  cmp -s "$tmp/decoy-before" "$tmp/decoy-after" ||
    fail "the test changed the repository that GIT_DIR names: $(diff "$tmp/decoy-before" "$tmp/decoy-after")"
fi

# scripts/task runs a verb when it is run, so the test takes the function out.
sed -n '/^bench_gate() {$/,/^}$/p' scripts/task >"$tmp/bench_gate.sh"
grep -q '^bench_gate() {$' "$tmp/bench_gate.sh" || fail "scripts/task has no bench_gate function"

mkdir "$tmp/bin"
cat >"$tmp/bin/cargo" <<'EOF'
#!/bin/sh
# Records what the gate gets, and exits as FAKE_STATUS says.
echo yes >"$FAKE_DIR/ran"
while [ $# -gt 0 ]; do
  case "$1" in
    --base) cp "$2" "$FAKE_DIR/base" ;;
    --changed) cp "$2" "$FAKE_DIR/changed" ;;
  esac
  shift
done
echo "fake gate report"
exit "$FAKE_STATUS"
EOF
chmod +x "$tmp/bin/cargo"

# A scratch repository with one commit: the base.
repo=$tmp/repo
mkdir -p "$repo/bench/runs/m1" "$repo/cairn/items"
printf 'm1\tv1\t1\t1\t1\t1\n' >"$repo/bench/gate.tsv"
echo 'A -> B' >"$repo/bench/runs/m1/001.txt"
echo 'B -> C' >"$repo/bench/runs/m1/002.txt"
echo '# report' >"$repo/bench/runs/m1/report.txt"
printf -- '---\nid: 7\ntype: decision\nstatus: done\n---\n' >"$repo/cairn/items/ADR-7-a.md"
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" -c user.name=test -c user.email=test@example.com commit -q -m base
git -C "$repo" tag base
branch=$(git -C "$repo" symbolic-ref --short HEAD)

# Runs bench_gate in the scratch repository. $1 is the status of the gate.
run_gate() {
  rm -f "$tmp/ran" "$tmp/base" "$tmp/changed"
  (cd "$repo" && FAKE_DIR=$tmp FAKE_STATUS=$1 GITHUB_STEP_SUMMARY=$tmp/summary \
    PATH="$tmp/bin:$PATH" sh -c '. "$1"; set -eu; bench_gate' sh "$tmp/bench_gate.sh") \
    >"$tmp/out" 2>"$tmp/err"
}

: >"$tmp/summary"
if BENCH_BASE=base run_gate 1; then
  fail "bench_gate passed when the gate failed"
fi
grep -q 'fake gate report' "$tmp/out" || fail "bench_gate does not print the report of a failed gate"
grep -q 'fake gate report' "$tmp/summary" || fail "bench_gate does not write the report to the summary"

BENCH_BASE=base run_gate 0 || fail "bench_gate failed when the gate passed: $(cat "$tmp/err")"
cmp -s "$tmp/base" "$repo/bench/gate.tsv" || fail "the base file is not bench/gate.tsv at the base"
[ ! -s "$tmp/changed" ] || fail "a change that touches no item lists items: $(cat "$tmp/changed")"

# A changed item is handed to the gate, so its decision can accept a drop.
printf -- '---\nid: 8\ntype: decision\nstatus: done\n---\n' >"$repo/cairn/items/ADR-8-b.md"
git -C "$repo" add cairn
BENCH_BASE=base run_gate 0 || fail "bench_gate failed with a new item: $(cat "$tmp/err")"
[ "$(cat "$tmp/changed")" = cairn/items/ADR-8-b.md ] ||
  fail "the gate does not get the item that the change adds: $(cat "$tmp/changed")"

# A new run with its replies, and a new report, are allowed.
mkdir "$repo/bench/runs/m2"
echo 'C -> D' >"$repo/bench/runs/m2/001.txt"
echo '# a new report' >"$repo/bench/runs/m1/report.txt"
git -C "$repo" add bench
BENCH_BASE=base run_gate 0 || fail "bench_gate refused a new run or a new report: $(cat "$tmp/err")"

# A new reply in a run of the base could make up for a lost one, because
# the totals are for each run. Committed or not, it is refused.
for staged in yes no; do
  echo 'C -> D' >"$repo/bench/runs/m1/003.txt"
  [ "$staged" = no ] || git -C "$repo" add bench/runs/m1/003.txt
  if BENCH_BASE=base run_gate 0; then
    fail "bench_gate passed with a reply added to a run of the base (staged: $staged)"
  fi
  grep -q 'bench/runs/m1/003.txt' "$tmp/err" || fail "the message does not name the added reply"
  grep -q 'into a new run' "$tmp/err" || fail "the message does not say to add a new run"
  [ ! -f "$tmp/ran" ] || fail "the gate ran after a reply was added to a run of the base"
  git -C "$repo" rm -q --cached --ignore-unmatch bench/runs/m1/003.txt
  rm "$repo/bench/runs/m1/003.txt"
done

# A reply replaced by a symlink is a change of type, and the gate would read
# the linked file.
ln -sf 002.txt "$repo/bench/runs/m1/001.txt"
git -C "$repo" add bench/runs/m1/001.txt
if BENCH_BASE=base run_gate 0; then
  fail "bench_gate passed with a reply replaced by a symlink"
fi
grep -q 'bench/runs/m1/001.txt' "$tmp/err" || fail "the message does not name the reply that became a symlink"
git -C "$repo" reset -q -- bench/runs/m1/001.txt
rm "$repo/bench/runs/m1/001.txt"
git -C "$repo" checkout -q -- bench/runs/m1/001.txt

# A changed, removed or renamed reply would hide a drop.
echo 'A -> C' >"$repo/bench/runs/m1/001.txt"
if BENCH_BASE=base run_gate 0; then
  fail "bench_gate passed with a changed reply"
fi
grep -q 'a recorded reply in bench/runs is changed, removed, renamed or replaced' "$tmp/err" ||
  fail "the message does not say that a reply changed"
grep -q 'bench/runs/m1/001.txt' "$tmp/err" || fail "the message does not name the reply"
[ ! -f "$tmp/ran" ] || fail "the gate ran after a reply changed"
git -C "$repo" checkout -q -- bench/runs/m1/001.txt
git -C "$repo" rm -q bench/runs/m1/002.txt
if BENCH_BASE=base run_gate 0; then
  fail "bench_gate passed with a removed reply"
fi
git -C "$repo" reset -q -- bench/runs/m1/002.txt
git -C "$repo" checkout -q -- bench/runs/m1/002.txt
git -C "$repo" mv bench/runs/m1/002.txt bench/runs/m1/004.txt
if BENCH_BASE=base run_gate 0; then
  fail "bench_gate passed with a renamed reply"
fi
git -C "$repo" mv bench/runs/m1/004.txt bench/runs/m1/002.txt

if BENCH_BASE=no-such-commit run_gate 0; then
  fail "bench_gate passed with a base that is not a commit"
fi
grep -q "is not a commit" "$tmp/err" || fail "the message does not say that the base is not a commit"

# An origin/main with no common history gives no merge base.
git -C "$repo" checkout -q --orphan other
git -C "$repo" -c user.name=test -c user.email=test@example.com commit -q -m other
git -C "$repo" update-ref refs/remotes/origin/main other
git -C "$repo" checkout -q "$branch"
if run_gate 0; then
  fail "bench_gate passed with no merge base"
fi
grep -q "have no merge base" "$tmp/err" || fail "the message does not say that there is no merge base"

# In CI the base is required.
git -C "$repo" update-ref -d refs/remotes/origin/main
if CI=1 run_gate 0; then
  fail "bench_gate passed in CI with no base"
fi
grep -q "set BENCH_BASE" "$tmp/err" || fail "the message does not say to set BENCH_BASE"
