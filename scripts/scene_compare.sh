#!/bin/sh
# scene_compare.sh — pirbaba-ratatui differential harness.
#
# Usage:
#   PIRBABA_SCENES=<ratatui-scenes binary> \
#   ORACLE=<ratatui-oracle binary> \
#     sh scripts/scene_compare.sh
#
# Runs both scene renderers, diffs their output byte for
# byte, and prints "scenes exact N/N bytes exact B/B
# layout exact L/L": buffer scenes, byte scenes, and
# the Step 7 layout Flex matrix records (LAYOUT lines,
# matched whole-line by class+seq). Exit status: 0 if
# identical, 1 on divergence (scene diff, layout
# mismatches grouped by class, first differing layout
# lines shown), 2 on usage/setup error.

set -u
# Crossterm honours NO_COLOR (colour commands degrade
# to ESC[m); unset it so byte scenes mean the same
# everywhere. The Pirbaba backend does not honour
# NO_COLOR yet (documented in docs/PARITY.md).
unset NO_COLOR

PIRBABA_SCENES=${PIRBABA_SCENES:-tools/scenes/ratatui-scenes}
ORACLE=${ORACLE:-tools/oracle/target/release/ratatui-oracle}
SCENE_OUT=${SCENE_OUT:-/tmp/scene-out}

if [ ! -x "$PIRBABA_SCENES" ]; then
    echo "scene_compare: PIRBABA_SCENES is not executable: $PIRBABA_SCENES" >&2
    exit 2
fi
if [ ! -x "$ORACLE" ]; then
    echo "scene_compare: ORACLE is not executable: $ORACLE" >&2
    exit 2
fi

mkdir -p "$SCENE_OUT" || exit 2

"$PIRBABA_SCENES" > "$SCENE_OUT/pirbaba.txt" 2> "$SCENE_OUT/pirbaba.err"
pirbaba_status=$?
if [ "$pirbaba_status" -ne 0 ]; then
    echo "scene_compare: scenes binary exited $pirbaba_status" >&2
    cat "$SCENE_OUT/pirbaba.err" >&2
    cat "$SCENE_OUT/pirbaba.txt" >&2
    exit 1
fi

"$ORACLE" > "$SCENE_OUT/oracle.txt" 2> "$SCENE_OUT/oracle.err"
oracle_status=$?
if [ "$oracle_status" -ne 0 ]; then
    echo "scene_compare: oracle binary exited $oracle_status" >&2
    cat "$SCENE_OUT/oracle.err" >&2
    cat "$SCENE_OUT/oracle.txt" >&2
    exit 1
fi

total=$(grep -c '^SCENE ' "$SCENE_OUT/oracle.txt" || true)
pirbaba_total=$(grep -c '^SCENE ' "$SCENE_OUT/pirbaba.txt" || true)
if [ "$total" != "$pirbaba_total" ]; then
    echo "scene_compare: scene count differs: pirbaba=$pirbaba_total oracle=$total" >&2
fi
byte_total=$(grep -c '^BYTESCENE ' "$SCENE_OUT/oracle.txt" || true)
pirbaba_byte_total=$(grep -c '^BYTESCENE ' "$SCENE_OUT/pirbaba.txt" || true)
if [ "$byte_total" != "$pirbaba_byte_total" ]; then
    echo "scene_compare: byte scene count differs: pirbaba=$pirbaba_byte_total oracle=$byte_total" >&2
fi
layout_total=$(grep -c '^LAYOUT ' "$SCENE_OUT/oracle.txt" || true)
pirbaba_layout_total=$(grep -c '^LAYOUT ' "$SCENE_OUT/pirbaba.txt" || true)
if [ "$layout_total" != "$pirbaba_layout_total" ]; then
    echo "scene_compare: layout record count differs: pirbaba=$pirbaba_layout_total oracle=$layout_total" >&2
fi

# Count blocks whose whole text (header, body, END)
# matches the oracle block of the same name, buffer
# scenes and byte scenes counted separately. LAYOUT
# records trail the byte scenes; skip them here so
# they are not folded into the last byte block (they
# are counted separately below).
counts=$(awk '
  FNR == NR { if ($0 ~ /^LAYOUT /) next; if ($0 ~ /^(SCENE|BYTESCENE) /) { name = $2; kind[name] = $1 } oracle[name] = oracle[name] $0 "\n"; next }
  { if ($0 ~ /^LAYOUT /) next; if ($0 ~ /^(SCENE|BYTESCENE) /) name = $2; pirbaba[name] = pirbaba[name] $0 "\n" }
  END { s = 0; b = 0; for (name in oracle) if (oracle[name] == pirbaba[name]) { if (kind[name] == "BYTESCENE") b++; else s++ } print s, b }
' "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt")
exact=${counts% *}
byte_exact=${counts#* }

# Layout matrix: whole-line match by class+seq (fields
# 2 and 3). First output line is "exact mismatch_total"
# (mismatches include records missing on either side);
# the rest are "class count" lines for the grouping.
layout_counts=$(awk '
  FNR == NR {
    if ($0 ~ /^LAYOUT /) { key = $2 " " $3; oracle[key] = $0; oclass[key] = $2 }
    next
  }
  {
    if ($0 ~ /^LAYOUT /) { key = $2 " " $3; pirbaba[key] = $0; pclass[key] = $2 }
  }
  END {
    exact = 0; bad_total = 0
    for (key in oracle) {
      if (oracle[key] == pirbaba[key]) exact++
      else { bad[oclass[key]]++; bad_total++ }
    }
    for (key in pirbaba) {
      if (!(key in oracle)) { bad[pclass[key]]++; bad_total++ }
    }
    print exact, bad_total
    for (cls in bad) print cls, bad[cls]
  }
' "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt")
layout_head=$(printf '%s\n' "$layout_counts" | head -n 1)
layout_exact=${layout_head% *}
layout_bad_total=${layout_head#* }
layout_bad_by_class=$(printf '%s\n' "$layout_counts" | tail -n +2 | sort -k2,2nr -k1,1)

summary="scenes exact $exact/$total bytes exact $byte_exact/$byte_total layout exact $layout_exact/$layout_total"

if cmp -s "$SCENE_OUT/pirbaba.txt" "$SCENE_OUT/oracle.txt"; then
    echo "$summary"
    exit 0
fi

echo "$summary"
if [ "$layout_bad_total" -gt 0 ]; then
    echo "---- layout mismatches by class ($layout_bad_total total) ----"
    printf '%s\n' "$layout_bad_by_class"
fi
# Scene/byte diff with the layout records split out, so
# a layout divergence does not bury it (and vice versa).
grep -v '^LAYOUT ' "$SCENE_OUT/oracle.txt" > "$SCENE_OUT/oracle-scenes.txt" || true
grep -v '^LAYOUT ' "$SCENE_OUT/pirbaba.txt" > "$SCENE_OUT/pirbaba-scenes.txt" || true
shown=0
if ! cmp -s "$SCENE_OUT/oracle-scenes.txt" "$SCENE_OUT/pirbaba-scenes.txt"; then
    echo "---- diff scenes/bytes (oracle vs pirbaba) ----"
    diff -u "$SCENE_OUT/oracle-scenes.txt" "$SCENE_OUT/pirbaba-scenes.txt" || true
    shown=1
fi
if [ "$layout_bad_total" -gt 0 ]; then
    grep '^LAYOUT ' "$SCENE_OUT/oracle.txt" > "$SCENE_OUT/oracle-layout.txt" || true
    grep '^LAYOUT ' "$SCENE_OUT/pirbaba.txt" > "$SCENE_OUT/pirbaba-layout.txt" || true
    echo "---- diff layout, first 40 lines (oracle vs pirbaba) ----"
    diff -u "$SCENE_OUT/oracle-layout.txt" "$SCENE_OUT/pirbaba-layout.txt" | head -n 40 || true
    shown=1
fi
if [ "$shown" -eq 0 ]; then
    # Same scenes, same layout records, still not byte
    # identical: ordering or trailing bytes. Show all.
    echo "---- diff (oracle vs pirbaba) ----"
    diff -u "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt" || true
fi
exit 1
