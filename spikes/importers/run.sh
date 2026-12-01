#!/bin/sh
# Every experiment of SPIKE-89 that needs no private input.
#   spikes/importers/run.sh HORSEGIRL
# HORSEGIRL is a horsegirl binary built from this checkout. Output goes to out/
# under the current folder.
set -eu
hg=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
repo=$(realpath "$here/../..")
mkdir -p out

echo "== 1. The samples, converted by hand: fmt --check, check, then verify"
for source in otel terraform catalog; do
  if "$hg" fmt --check "$here/samples/$source.horse"; then f=same; else f=differs; fi
  printf '%s\tfmt=%s\tcheck: %s\tverify: %s\n' "$source" "$f" \
    "$("$hg" check "$here/samples/$source.horse" 2>&1 | tail -n 1 | sed 's/.*: //')" \
    "$("$hg" verify --root "$here/samples" "$here/samples/$source.horse" 2>&1 | tail -n 1 | sed 's/.*: //')"
done

echo "== 2. The Cargo importer on the workspace of this repository"
"$here/measure.sh" "$hg" cargo-horsegirl "$repo" cargo "$repo"
cat out/cargo-horsegirl.horse

echo "== 3. Drift: a line added above the citations, then a new import"
copy=out/drift
rm -rf "$copy"
mkdir -p "$copy/.git"
git -C "$repo" archive HEAD Cargo.toml Cargo.lock rust-toolchain.toml crates | tar -x -C "$copy"
python3 -I "$here/imp.py" cargo "$copy" > out/drift-before.horse 2> /dev/null
sed -i '1i # a new first line' "$copy/crates/horsegirl/Cargo.toml"
# verify exits 1 here: the old citations no longer hold.
if "$hg" verify --root "$copy" out/drift-before.horse > out/drift-before.txt 2>&1; then
  echo "verify found no stale citation"
else
  grep -E '^error|horse:' out/drift-before.txt
fi
python3 -I "$here/imp.py" cargo "$copy" > out/drift-after.horse 2> /dev/null
"$hg" verify --root "$copy" out/drift-after.horse 2>&1 | tail -n 1
