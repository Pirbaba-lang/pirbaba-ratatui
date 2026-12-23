#!/bin/sh
# scene_compare.sh — pirbaba-ratatui differential harness.
#
# Usage:
#   PIRBABA_SCENES=<ratatui-scenes binary> \
#   ORACLE=<ratatui-oracle binary> \
#     sh scripts/scene_compare.sh
#
# Runs both scene renderers, diffs their output byte for
# byte, and prints "scenes exact N/N" where N is the
# number of SCENE headers. Exit status: 0 if identical,
# 1 on divergence (diff shown), 2 on usage/setup error.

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

# Count blocks whose whole text (header, body, END)
# matches the oracle block of the same name, buffer
# scenes and byte scenes counted separately.
counts=$(awk '
  FNR == NR { if ($0 ~ /^(SCENE|BYTESCENE) /) { name = $2; kind[name] = $1 } oracle[name] = oracle[name] $0 "\n"; next }
  { if ($0 ~ /^(SCENE|BYTESCENE) /) name = $2; pirbaba[name] = pirbaba[name] $0 "\n" }
  END { s = 0; b = 0; for (name in oracle) if (oracle[name] == pirbaba[name]) { if (kind[name] == "BYTESCENE") b++; else s++ } print s, b }
' "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt")
exact=${counts% *}
byte_exact=${counts#* }

if cmp -s "$SCENE_OUT/pirbaba.txt" "$SCENE_OUT/oracle.txt"; then
    echo "scenes exact $exact/$total bytes exact $byte_exact/$byte_total"
    exit 0
fi

echo "scenes exact $exact/$total bytes exact $byte_exact/$byte_total"
echo "---- diff (oracle vs pirbaba) ----"
diff -u "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt" || true
exit 1
