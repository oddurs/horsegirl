#!/bin/sh
# scripts/action-draw, the work of the GitHub Action, must draw every file,
# name each error as an annotation on its line, and say which version a .mmd
# file needs. Run through scripts/task test, after the binary is built.
set -eu
cd "$(dirname "$0")/.."

fail() {
  echo "tests/action.sh: FAIL: $1" >&2
  exit 1
}

horsegirl=$PWD/target/debug/horsegirl
[ -x "$horsegirl" ] || fail "$horsegirl is missing; build it with cargo build -p horsegirl"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# The fixtures of the CI job give one picture each.
scripts/action-draw "$horsegirl" tests/action "$tmp/good" >"$tmp/log" 2>&1 || {
  cat "$tmp/log" >&2
  fail "tests/action did not draw"
}
count=$(find "$tmp/good" -type f -name '*.svg' | wc -l | tr -d ' ')
[ "$count" = 10 ] || fail "tests/action gave $count pictures, not 10"
[ -z "$(find "$tmp/good" -type f ! -name '*.svg')" ] || fail "the pictures directory holds a file that is not a picture"

# An E0010 fails the run with an annotation on its line, and the other files
# still draw, at their relative paths.
mkdir -p "$tmp/src/nested dir"
printf 'A -> B -> C\n' >"$tmp/src/bad.horse"
printf 'A -> B\n' >"$tmp/src/nested dir/good one.horse"
if scripts/action-draw "$horsegirl" "$tmp/src" "$tmp/out" >"$tmp/log" 2>&1; then
  fail "a file with an E0010 passed"
fi
grep -q "^::error file=$tmp/src/bad.horse,line=1,col=8,endLine=1,endColumn=10,title=E0010::A line holds one arrow" "$tmp/log" || {
  cat "$tmp/log" >&2
  fail "the E0010 gave no annotation on line 1"
}
[ -f "$tmp/out/nested dir/good one.svg" ] || fail "the file beside the bad one gave no picture"
[ ! -e "$tmp/out/bad.svg" ] || fail "the file with an error gave a picture"

# A diagnostic of the converted text names the .mmd file and that line, never
# a line of the .mmd file.
mkdir "$tmp/mmd"
printf 'flowchart LR\n    A --> B\n    C\n' >"$tmp/mmd/lone.mmd"
scripts/action-draw "$horsegirl" "$tmp/mmd" "$tmp/mmd-out" >"$tmp/log" 2>&1 || {
  cat "$tmp/log" >&2
  fail "a .mmd file with a warning did not draw"
}
grep -q "^::warning file=$tmp/mmd/lone.mmd,title=W0107::Line of the converted text 2: " "$tmp/log" || {
  cat "$tmp/log" >&2
  fail "the warning of the converted text named a line of the .mmd file"
}

# Two files with one stem give one picture path. The first file in sorted
# order keeps the picture, and the second fails the run.
mkdir "$tmp/twin"
printf 'A -> B\n' >"$tmp/twin/a.horse"
printf 'flowchart LR\n    C --> D\n' >"$tmp/twin/a.mmd"
if scripts/action-draw "$horsegirl" "$tmp/twin" "$tmp/twin-out" >"$tmp/log" 2>&1; then
  cat "$tmp/log" >&2
  fail "a.horse and a.mmd gave one picture and the run passed"
fi
grep -q "^::error file=$tmp/twin/a.mmd::$tmp/twin/a.mmd gives the picture $tmp/twin-out/a.svg, which $tmp/twin/a.horse gives too" "$tmp/log" || {
  cat "$tmp/log" >&2
  fail "the second file with one stem gave no error"
}
grep -q '>A<' "$tmp/twin-out/a.svg" || fail "the picture of a.mmd replaced the picture of a.horse"

# A source and an output directory whose names start with - are directories,
# not options, and so is such a directory or file inside them.
mkdir -p "$tmp/dash/-in/-nested"
printf 'A -> B\n' >"$tmp/dash/-in/-nested/-a.horse"
root=$PWD
(cd "$tmp/dash" && "$root/scripts/action-draw" "$horsegirl" -in -out) >"$tmp/log" 2>&1 || {
  cat "$tmp/log" >&2
  fail "a directory whose name starts with - did not draw"
}
[ -f "$tmp/dash/-out/-nested/-a.svg" ] || fail "the picture of -in/-nested/-a.horse is missing"

# A name that an upload refuses gives an error that names the file, and the
# other files still draw.
mkdir -p "$tmp/names/what?"
printf 'A -> B\n' >"$tmp/names/a:b.horse"
printf 'A -> B\n' >"$tmp/names/what?/c.horse"
printf 'A -> B\n' >"$tmp/names/fine.horse"
if scripts/action-draw "$horsegirl" "$tmp/names" "$tmp/names-out" >"$tmp/log" 2>&1; then
  cat "$tmp/log" >&2
  fail "a name that cannot be uploaded passed"
fi
for name in 'a:b.horse' 'what?/c.horse'; do
  grep -qF "$tmp/names/$name has one of" "$tmp/log" || {
    cat "$tmp/log" >&2
    fail "$name gave no error"
  }
done
[ "$(cd "$tmp/names-out" && find . -type f)" = ./fine.svg ] || fail "only fine.horse should give a picture"

# A binary with no convert, as 0.1.0, names the version that a .mmd file needs.
cat >"$tmp/old" <<'EOF'
#!/bin/sh
[ "$1" = --version ] && echo "horsegirl 0.1.0" && exit 0
exit 2
EOF
chmod 755 "$tmp/old"
if scripts/action-draw "$tmp/old" "$tmp/mmd" "$tmp/old-out" >"$tmp/log" 2>&1; then
  fail "horsegirl 0.1.0 passed a .mmd file"
fi
grep -q '^::error::A .mmd file needs horsegirl 0.2.0 or later, which reads Mermaid, and this is horsegirl 0.1.0' "$tmp/log" || {
  cat "$tmp/log" >&2
  fail "horsegirl 0.1.0 did not name the version that a .mmd file needs"
}

echo "tests/action.sh: ok"
