#!/bin/sh
# Exercises scripts/agent and the commit-msg hook against a scratch clone with
# a bare origin. Run through scripts/task test.
set -eu
src=$(cd "$(dirname "$0")/.." && pwd)

# A hook sets GIT_DIR and friends; they must not leak into the scratch repos.
for var in $(env | sed -n 's/^\(GIT_[A-Z0-9_]*\)=.*/\1/p'); do
  unset "$var"
done

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() {
  echo "tests/agent.sh: FAIL: $*" >&2
  exit 1
}

git init -q --bare "$tmp/origin.git"
git init -q -b main "$tmp/repo"
cd "$tmp/repo"
git config user.name test
git config user.email test@example.invalid
mkdir scripts
cp "$src/scripts/agent" "$src/scripts/attribution-patterns" "$src/scripts/commit-pattern" scripts/
echo tracked >TRACKED
git add -A
git commit -q -m "chore: initial commit"
git remote add origin "$tmp/origin.git"
git push -q -u origin main
git remote set-head origin main

echo local >LOCAL.md
mkdir .localdir
echo inner >.localdir/file
printf '%s\n' '# comment' /LOCAL.md /.localdir '/*.glob' /absent /TRACKED >.git/info/exclude

scripts/agent start Bad/Name >/dev/null 2>&1 && fail "an invalid branch name was accepted"
scripts/agent start chore/links >/dev/null

wt=$tmp/.worktrees/repo/chore/links
[ -L "$wt/LOCAL.md" ] || fail "a literal file was not linked"
[ -L "$wt/.localdir" ] || fail "a directory was not linked"
[ "$(cat "$wt/.localdir/file")" = inner ] || fail "the linked directory does not resolve"
[ ! -e "$wt/absent" ] || fail "an absent path was created"
[ ! -L "$wt/TRACKED" ] || fail "a tracked file was replaced by a link"
[ -z "$(git -C "$wt" status --porcelain)" ] || fail "the new worktree is not clean"
scripts/agent start chore/links >/dev/null 2>&1 && fail "an existing branch was accepted"

git worktree remove "$wt"
[ -f LOCAL.md ] && [ -f .localdir/file ] || fail "removing the worktree removed the primary's files"

# A push must carry a keepalive, keep a caller's own setting, and fail when the
# remote head differs from the local head. No test reaches the network: ssh is a
# stub that runs the remote command on this machine.
mkdir "$tmp/sshbin"
cat >"$tmp/sshbin/ssh" <<'SSH'
#!/bin/sh
echo "$*" >>"$SSH_LOG"
while [ $# -gt 0 ]; do
  case "$1" in
    -o) shift 2 ;;
    -*) shift ;;
    *) break ;;
  esac
done
shift # the host
exec sh -c "$*"
SSH
cat >"$tmp/sshbin/gh" <<'GH'
#!/bin/sh
case "$1 $2" in
  "pr view") exit 1 ;;
  "pr create") echo "https://example.invalid/pr/1" ;;
esac
GH
chmod +x "$tmp/sshbin/ssh" "$tmp/sshbin/gh"
SSH_LOG=$tmp/ssh.log
export SSH_LOG

cd "$tmp/repo"
git remote set-url origin "ssh://host$tmp/origin.git"
git checkout -q -b chore/push
echo one >push.txt
git add push.txt
git commit -q -m "chore: push"
(unset GIT_SSH_COMMAND; PATH=$tmp/sshbin:$PATH checked=1 scripts/agent pr >/dev/null 2>&1) ||
  fail "pr failed with GIT_SSH_COMMAND unset"
grep -q "ServerAliveInterval=15" "$SSH_LOG" || fail "the push set no keepalive"

echo two >push.txt
git commit -q -am "chore: push again"
: >"$SSH_LOG"
(GIT_SSH_COMMAND="ssh -o ServerAliveInterval=99" PATH=$tmp/sshbin:$PATH checked=1 scripts/agent pr >/dev/null 2>&1) ||
  fail "pr failed with GIT_SSH_COMMAND set"
grep -q "ServerAliveInterval=99" "$SSH_LOG" || fail "the caller's GIT_SSH_COMMAND was not used"
grep -q "ServerAliveInterval=15" "$SSH_LOG" && fail "the caller's GIT_SSH_COMMAND was replaced"

echo 2b >push.txt
git commit -q -am "chore: push with core.sshCommand"
: >"$SSH_LOG"
git config core.sshCommand "ssh -o ServerAliveInterval=77"
(unset GIT_SSH_COMMAND; PATH=$tmp/sshbin:$PATH checked=1 scripts/agent pr >/dev/null 2>&1) ||
  fail "pr failed with core.sshCommand set"
grep -q "ServerAliveInterval=77" "$SSH_LOG" || fail "core.sshCommand was not used"
grep -q "ServerAliveInterval=15" "$SSH_LOG" && fail "core.sshCommand was replaced"
git config --unset core.sshCommand

# A remote that moves the branch back after a push that exits 0.
cat >"$tmp/origin.git/hooks/post-receive" <<HOOK
#!/bin/sh
git update-ref refs/heads/chore/push $(git rev-parse HEAD~1)
HOOK
chmod +x "$tmp/origin.git/hooks/post-receive"
echo three >push.txt
git commit -q -am "chore: push a third time"
local_head=$(git rev-parse HEAD)
out=$(PATH=$tmp/sshbin:$PATH checked=1 scripts/agent pr 2>&1) && fail "pr accepted a push the remote did not keep"
echo "$out" | grep -q "chore/push" || fail "the message lacks the branch"
echo "$out" | grep -q "$local_head" || fail "the message lacks the local head"
echo "$out" | grep -q "$(git rev-parse HEAD~2)" || fail "the message lacks the remote head"
rm "$tmp/origin.git/hooks/post-receive"
git checkout -q main
git remote set-url origin "$tmp/origin.git"

# land must finish after a rebase conflict it asked to resolve, and still
# refuse when another clone pushed a commit to the branch between the two runs.
mkdir "$tmp/landbin"
cat >"$tmp/landbin/gh" <<'GH'
#!/bin/sh
echo "$*" >>"$LAND_GH_LOG"
case "$1 $2" in
  "pr view")
    if [ -f "$LAND_MERGED" ]; then
      echo "MERGED CLEAN"
    else
      echo "OPEN DIRTY"
    fi
    ;;
  "pr merge")
    : >"$LAND_MERGED"
    ;;
  "pr checks")
    echo "pass"
    ;;
esac
GH
chmod +x "$tmp/landbin/gh"
LAND_GH_LOG=$tmp/land-gh.log
LAND_MERGED=$tmp/land-merged
export LAND_GH_LOG LAND_MERGED

printf '## [Unreleased]\n\n- base entry\n' >CHANGELOG.md
git add CHANGELOG.md
git commit -q -m "docs: add changelog"
git push -q origin main

# Two branches both add a line under Unreleased in CHANGELOG.md.
scripts/agent start feat/changelog-a >/dev/null
wt_a=$tmp/.worktrees/repo/feat/changelog-a
printf '## [Unreleased]\n\n- base entry\n- change a\n' >"$wt_a/CHANGELOG.md"
git -C "$wt_a" commit -q -am "feat: change a"
git -C "$wt_a" push -q -u origin feat/changelog-a

scripts/agent start feat/changelog-b >/dev/null
wt_b=$tmp/.worktrees/repo/feat/changelog-b
printf '## [Unreleased]\n\n- base entry\n- change b\n' >"$wt_b/CHANGELOG.md"
git -C "$wt_b" commit -q -am "feat: change b"
git -C "$wt_b" push -q -u origin feat/changelog-b

# Merge the first branch onto main.
git -C "$tmp/repo" merge --quiet --ff-only feat/changelog-a
git -C "$tmp/repo" push -q origin main
git -C "$tmp/repo" worktree remove "$wt_a"

# Run land on the second branch: it stops on the CHANGELOG.md conflict.
rm -f "$LAND_MERGED" "$LAND_GH_LOG"
out=$(cd "$wt_b" && LAND_POLL_INTERVAL=1 PATH=$tmp/landbin:$PATH scripts/agent land 2>&1) &&
  fail "land succeeded despite a rebase conflict"
echo "$out" | grep -q "CHANGELOG.md" || fail "land did not name the conflicting file"
echo "$out" | grep -q "git rebase --continue" || fail "land did not tell how to continue"

# Resolve the conflict. land refuses while the rebase has not ended, even
# with a clean tree, and keeps its record for the run after it.
printf '## [Unreleased]\n\n- base entry\n- change a\n- change b\n' >"$wt_b/CHANGELOG.md"
git -C "$wt_b" add CHANGELOG.md
git -C "$wt_b" commit -q -m "feat: change b"
out=$(cd "$wt_b" && LAND_POLL_INTERVAL=1 PATH=$tmp/landbin:$PATH scripts/agent land 2>&1) &&
  fail "land ran in the middle of a rebase"
echo "$out" | grep -q "no branch is checked out" || fail "land did not name the open rebase: $out"

# Finish the rebase, and run land again.
GIT_EDITOR=true git -C "$wt_b" rebase --continue >/dev/null 2>&1
out=$(cd "$wt_b" && LAND_POLL_INTERVAL=1 PATH=$tmp/landbin:$PATH scripts/agent land 2>&1) ||
  fail "second land failed after resolving the rebase conflict: $out"
echo "$out" | grep -q "merged" || fail "second land did not report merged"
grep -q "pr merge --auto --squash" "$LAND_GH_LOG" || fail "second land did not merge the pull request"
local_b=$(git -C "$wt_b" rev-parse HEAD)
remote_b=$(git -C "$wt_b" ls-remote origin refs/heads/feat/changelog-b | cut -f 1)
[ "$local_b" = "$remote_b" ] || fail "second land did not push the rebased branch"
git -C "$tmp/repo" worktree remove "$wt_b"

# A third branch hits the same conflict, but another clone pushes a commit to
# the branch between the two runs of land. The second run must refuse.
scripts/agent start feat/changelog-c >/dev/null
wt_c=$tmp/.worktrees/repo/feat/changelog-c
printf '## [Unreleased]\n\n- base entry\n- change a\n- change c\n' >"$wt_c/CHANGELOG.md"
git -C "$wt_c" commit -q -am "feat: change c"
git -C "$wt_c" push -q -u origin feat/changelog-c

# Move main so feat/changelog-c conflicts on CHANGELOG.md.
printf '## [Unreleased]\n\n- base entry\n- change a\n- change d\n' >"$tmp/repo/CHANGELOG.md"
git -C "$tmp/repo" commit -q -am "feat: change d"
git -C "$tmp/repo" push -q origin main

rm -f "$LAND_MERGED" "$LAND_GH_LOG"
(cd "$wt_c" && LAND_POLL_INTERVAL=1 PATH=$tmp/landbin:$PATH scripts/agent land >/dev/null 2>&1) &&
  fail "land succeeded despite a rebase conflict on feat/changelog-c"

# Resolve the conflict and continue the rebase.
printf '## [Unreleased]\n\n- base entry\n- change a\n- change d\n- change c\n' >"$wt_c/CHANGELOG.md"
git -C "$wt_c" add CHANGELOG.md
GIT_EDITOR=true git -C "$wt_c" rebase --continue >/dev/null 2>&1

# Another clone pushes a new commit to origin/feat/changelog-c before the rerun.
git clone -q -b feat/changelog-c "$tmp/origin.git" "$tmp/other-clone"
git -C "$tmp/other-clone" config user.name other
git -C "$tmp/other-clone" config user.email other@example.invalid
echo extra >"$tmp/other-clone/extra.txt"
git -C "$tmp/other-clone" add extra.txt
git -C "$tmp/other-clone" commit -q -m "feat: commit from another clone"
git -C "$tmp/other-clone" push -q origin feat/changelog-c
other_head=$(git -C "$tmp/other-clone" rev-parse HEAD)

out=$(cd "$wt_c" && LAND_POLL_INTERVAL=1 PATH=$tmp/landbin:$PATH scripts/agent land 2>&1) &&
  fail "land accepted a remote branch that moved between runs"
echo "$out" | grep -q "has commits that this worktree lacks" ||
  fail "land did not explain that origin has unseen commits: $out"
remote_c=$(git -C "$wt_c" ls-remote origin refs/heads/feat/changelog-c | cut -f 1)
[ "$remote_c" = "$other_head" ] || fail "land overwrote the commit pushed by another clone"
git -C "$tmp/repo" worktree remove "$wt_c"

# take and finish need the backlog tool. CI has it; a contributor may not.
if command -v cairn >/dev/null 2>&1; then
  cp "$src/cairn.toml" .
  mkdir -p cairn/items scripts docs
  cp "$src/docs/roadmap-intro.md" docs/
  printf '#!/bin/sh\nexit 0\n' >scripts/task
  chmod +x scripts/task
  body='## Problem\n\nNothing reads a file.\n\n## Proposal\n\nRead it.\n\n## Acceptance criteria\n\n- [ ] It reads a file.\n- [ ] It says so.\n'
  printf '%b' "$body" | cairn new "Read a File, please!" -t feature -s planned -q --no-hooks --stdin >/dev/null
  cairn render -q
  git add -A
  git commit -q -m "chore: add a backlog"
  git push -q origin main

  # A stand-in for gh that records how it was called.
  mkdir "$tmp/bin"
  cat >"$tmp/bin/gh" <<'GH'
#!/bin/sh
echo "$*" >>"$GH_LOG"
case "$1 $2" in
  "pr view") exit 1 ;;
  "pr create")
    while [ $# -gt 0 ]; do
      [ "$1" = "--body-file" ] && cp "$2" "$GH_LOG.body"
      shift
    done
    echo "https://example.invalid/pr/1"
    ;;
esac
GH
  chmod +x "$tmp/bin/gh"
  GH_LOG=$tmp/gh.log
  export GH_LOG
  PATH=$tmp/bin:$PATH

  prompt=$(scripts/agent take 2>/dev/null)
  wt=$tmp/.worktrees/repo/feat/0001-read-a-file-please
  [ -d "$wt" ] || fail "take did not create the worktree named from the item"
  echo "$prompt" | grep -q "It reads a file" || fail "take did not print the item as a prompt"
  grep -q '^assignee:' "$wt"/cairn/items/0001-*.md || fail "take did not claim the item"

  cd "$wt"
  echo change >feature.txt
  git add -A
  git commit -q -m "feat: read a file"
  out=$(scripts/agent finish 2>&1) && fail "finish accepted an item with unticked criteria"
  echo "$out" | grep -q "It says so" || fail "finish did not name the unticked criterion"
  cairn tick 1 --all >/dev/null
  scripts/agent finish >/dev/null 2>&1 || fail "finish failed on a complete item"
  grep -q '^status: done' cairn/items/0001-*.md || fail "finish did not close the item"
  [ -z "$(git status --porcelain)" ] || fail "finish left uncommitted changes"
  grep -q "Nothing reads a file" "$GH_LOG.body" || fail "the pull request body lacks the problem"
  grep -q "^Refs: 0001" "$GH_LOG.body" || fail "the pull request body lacks the Refs line"
  grep -q "Acceptance criteria" "$GH_LOG.body" && fail "the pull request body repeats the criteria"
  grep -q "pr merge --auto --squash" "$GH_LOG" || fail "finish did not set the pull request to merge itself"

  # The default branch moves and touches the generated roadmap. sync must end
  # with a finished rebase, a current roadmap and a clean tree.
  cd "$tmp/repo"
  printf '%b' "$body" | cairn new "A second item" -t feature -s planned -q --no-hooks --stdin >/dev/null
  cairn render -q
  git add -A
  git commit -q -m "docs: add a second item"
  git push -q origin main
  cd "$wt"
  scripts/agent sync >/dev/null 2>&1 || fail "sync failed when the default branch had moved"
  git merge-base --is-ancestor origin/main HEAD || fail "sync reported success without a finished rebase"
  [ -z "$(git status --porcelain)" ] || fail "sync left uncommitted changes"
  cairn check --render --strict >/dev/null 2>&1 || fail "sync left a stale roadmap or an invalid backlog"
  [ -f feature.txt ] || fail "sync lost the branch's work"

  echo dirty >>feature.txt
  scripts/agent sync >/dev/null 2>&1 && fail "sync accepted a dirty working tree"
  git checkout -q feature.txt
  cd "$tmp/repo"
elif [ -n "${CI:-}" ]; then
  fail "cairn is required in CI, and it is missing"
else
  echo "tests/agent.sh: cairn not found; take, finish and sync were not tested" >&2
fi

hook=$src/.githooks/commit-msg
msg=$tmp/msg
accept() {
  printf '%s\n' "$1" >"$msg"
  (cd "$src" && sh "$hook" "$msg") >/dev/null 2>&1 || fail "rejected a valid message: $1"
}
reject() {
  printf '%b\n' "$1" >"$msg"
  (cd "$src" && sh "$hook" "$msg") >/dev/null 2>&1 && fail "accepted an invalid message: $1"
  return 0
}
accept "feat(parser): read fan-out links"
accept "fix!: refuse a name that contains an arrow"
reject "Added the parser"
reject "feat: ends with a period."
reject "feat: $(printf 'x%.0s' $(seq 1 80))"
reject "feat: add the parser\n\nCo-authored-by: Claude <noreply@anthropic.com>"

title_check=$src/scripts/check-pr-title
title_accept() {
  PR_TITLE=$1 PR_BODY=${2:-} sh "$title_check" >/dev/null 2>&1 || fail "rejected a valid title: $1"
}
title_reject() {
  PR_TITLE=$1 PR_BODY=${2:-} sh "$title_check" >/dev/null 2>&1 && fail "accepted an invalid title: $1 / ${2:-}"
  return 0
}
title_accept "feat(parser): read fan-out links"
title_accept "fix: a plain title" "A body with no credit line."
title_reject "Update stuff"
title_reject "feat: ends with a period."
title_reject "feat: $(printf 'x%.0s' $(seq 1 80))"
title_reject "feat: add the parser" "Generated with Claude"
title_reject "feat: add the parser" "Co-authored-by: Claude <noreply@anthropic.com>"
title_reject "" ""

echo "tests/agent.sh: ok"
