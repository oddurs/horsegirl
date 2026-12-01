#!/bin/sh
# measure.sh HG TAG ROOT KIND ARGS...: import twice, then fmt --check, check and verify.
set -eu
hg=$1 tag=$2 root=$3
shift 3
here=$(dirname "$0")
mkdir -p out
python3 -I "$here/imp.py" "$@" > "out/$tag.horse" 2> "out/$tag.counts"
python3 -I "$here/imp.py" "$@" 2>/dev/null > "out/$tag.again"
if cmp -s "out/$tag.horse" "out/$tag.again"; then det=same; else det=differs; fi
rm "out/$tag.again"
c=$("$hg" check "out/$tag.horse" 2>&1 | tail -n 1 | sed 's/.*: //')
if "$hg" fmt --check "out/$tag.horse" > /dev/null 2>&1; then f=same; else f=differs; fi
v=$("$hg" verify --root "$root" "out/$tag.horse" 2>&1 | tail -n 1 | sed 's/.*: //')
printf '%s\t%s\trepeat=%s\tfmt=%s\tcheck: %s\tverify: %s\n' "$tag" "$(cat "out/$tag.counts")" "$det" "$f" "$c" "$v"
