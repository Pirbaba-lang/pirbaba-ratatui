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
# matched whole-line by class+seq). Then the Step 11
# serde differential: both tools print SERDE records
# (family/name/compact JSON) for an identical value
# table, the records are diffed exact, and each side's
# records are round-tripped through the other side's
# parser (oracle serde-check on the Pirbaba records,
# scenes serde-parse on the oracle records), printing
# "serde differential: N/N exact, roundtrip-oracle
# N/N, roundtrip-pirbaba N/N". Exit status: 0 if
# identical, 1 on divergence (scene diff, layout
# mismatches grouped by class, first differing layout
# lines shown, serde diffs), 2 on usage/setup error.

set -u
# Step 8: both NO_COLOR modes are proven. The pair
# runs once with NO_COLOR unset and once with
# NO_COLOR=1 (crossterm degrades colour commands to
# ESC[m / ESC[;m; the Pirbaba backend probes the same
# env at construction). Separate processes each run,
# so crossterm's memoized probe is honest. Step 15
# termwiz byte scenes ride the same pair: the oracle
# reads NO_COLOR itself and forces termwiz
# ColorLevel::MonoChrome when it is set non-empty,
# mirroring the Pirbaba termwiz backend probe.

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

env -u NO_COLOR "$PIRBABA_SCENES" > "$SCENE_OUT/pirbaba.txt" 2> "$SCENE_OUT/pirbaba.err"
pirbaba_status=$?
if [ "$pirbaba_status" -ne 0 ]; then
    echo "scene_compare: scenes binary exited $pirbaba_status" >&2
    cat "$SCENE_OUT/pirbaba.err" >&2
    cat "$SCENE_OUT/pirbaba.txt" >&2
    exit 1
fi

env -u NO_COLOR "$ORACLE" > "$SCENE_OUT/oracle.txt" 2> "$SCENE_OUT/oracle.err"
oracle_status=$?
if [ "$oracle_status" -ne 0 ]; then
    echo "scene_compare: oracle binary exited $oracle_status" >&2
    cat "$SCENE_OUT/oracle.err" >&2
    cat "$SCENE_OUT/oracle.txt" >&2
    exit 1
fi

env NO_COLOR=1 "$PIRBABA_SCENES" > "$SCENE_OUT/pirbaba-nocolor.txt" 2> "$SCENE_OUT/pirbaba-nocolor.err"
pirbaba_nc_status=$?
if [ "$pirbaba_nc_status" -ne 0 ]; then
    echo "scene_compare: scenes binary (NO_COLOR) exited $pirbaba_nc_status" >&2
    cat "$SCENE_OUT/pirbaba-nocolor.err" >&2
    exit 1
fi
env NO_COLOR=1 "$ORACLE" > "$SCENE_OUT/oracle-nocolor.txt" 2> "$SCENE_OUT/oracle-nocolor.err"
oracle_nc_status=$?
if [ "$oracle_nc_status" -ne 0 ]; then
    echo "scene_compare: oracle binary (NO_COLOR) exited $oracle_nc_status" >&2
    cat "$SCENE_OUT/oracle-nocolor.err" >&2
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
nc_counts=$(awk '
  FNR == NR { if ($0 ~ /^LAYOUT /) next; if ($0 ~ /^(SCENE|BYTESCENE) /) { name = $2; kind[name] = $1 } oracle[name] = oracle[name] $0 "\n"; next }
  { if ($0 ~ /^LAYOUT /) next; if ($0 ~ /^(SCENE|BYTESCENE) /) name = $2; pirbaba[name] = pirbaba[name] $0 "\n" }
  END { s = 0; b = 0; for (name in oracle) if (oracle[name] == pirbaba[name]) { if (kind[name] == "BYTESCENE") b++; else s++ } print s, b }
' "$SCENE_OUT/oracle-nocolor.txt" "$SCENE_OUT/pirbaba-nocolor.txt")
nc_exact=${nc_counts% *}
nc_byte_exact=${nc_counts#* }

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

summary="scenes exact $exact/$total bytes exact $byte_exact/$byte_total nocolor scenes exact $nc_exact/$total nocolor bytes exact $nc_byte_exact/$byte_total layout exact $layout_exact/$layout_total"


# Step 11 serde differential (see header). Runs even
# when the scene/layout compare above diverged, so one
# CI run reports both. Exact counts are whole-line
# matches keyed by family+name (fields 2 and 3); the
# JSON payload may contain spaces inside strings
# (modifier/borders " | "), so fields past 3 are never
# split. Success also requires cmp on all three pairs
# and zero exit from all four invocations.
serde_ok=1
"$PIRBABA_SCENES" serde > "$SCENE_OUT/pirbaba-serde.txt" 2> "$SCENE_OUT/pirbaba-serde.err"
serde_pir_status=$?
if [ "$serde_pir_status" -ne 0 ]; then
    echo "scene_compare: scenes serde exited $serde_pir_status" >&2
    cat "$SCENE_OUT/pirbaba-serde.err" >&2
    serde_ok=0
fi
"$ORACLE" serde > "$SCENE_OUT/oracle-serde.txt" 2> "$SCENE_OUT/oracle-serde.err"
serde_ora_status=$?
if [ "$serde_ora_status" -ne 0 ]; then
    echo "scene_compare: oracle serde exited $serde_ora_status" >&2
    cat "$SCENE_OUT/oracle-serde.err" >&2
    serde_ok=0
fi
"$ORACLE" serde-check < "$SCENE_OUT/pirbaba-serde.txt" > "$SCENE_OUT/pirbaba-serde-rt.txt" 2> "$SCENE_OUT/pirbaba-serde-rt.err"
serde_rt_ora_status=$?
if [ "$serde_rt_ora_status" -ne 0 ]; then
    echo "scene_compare: oracle serde-check exited $serde_rt_ora_status" >&2
    cat "$SCENE_OUT/pirbaba-serde-rt.err" >&2
    serde_ok=0
fi
"$PIRBABA_SCENES" serde-parse < "$SCENE_OUT/oracle-serde.txt" > "$SCENE_OUT/oracle-serde-rt.txt" 2> "$SCENE_OUT/oracle-serde-rt.err"
serde_rt_pir_status=$?
if [ "$serde_rt_pir_status" -ne 0 ]; then
    echo "scene_compare: scenes serde-parse exited $serde_rt_pir_status" >&2
    cat "$SCENE_OUT/oracle-serde-rt.err" >&2
    serde_ok=0
fi
serde_total=$(grep -c '^SERDE ' "$SCENE_OUT/oracle-serde.txt" || true)
serde_pir_total=$(grep -c '^SERDE ' "$SCENE_OUT/pirbaba-serde.txt" || true)
count_serde_exact() {
    awk '
      FNR == NR { if ($0 ~ /^SERDE /) oracle[$2 " " $3] = $0; next }
      { if ($0 ~ /^SERDE /) pirbaba[$2 " " $3] = $0 }
      END { exact = 0; for (key in oracle) if (oracle[key] == pirbaba[key]) exact++; print exact }
    ' "$1" "$2"
}
serde_exact=$(count_serde_exact "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/pirbaba-serde.txt")
serde_rt_ora_exact=$(count_serde_exact "$SCENE_OUT/pirbaba-serde.txt" "$SCENE_OUT/pirbaba-serde-rt.txt")
serde_rt_pir_exact=$(count_serde_exact "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/oracle-serde-rt.txt")
serde_summary="serde differential: $serde_exact/$serde_total exact, roundtrip-oracle $serde_rt_ora_exact/$serde_pir_total, roundtrip-pirbaba $serde_rt_pir_exact/$serde_total"
if [ "$serde_pir_total" != "$serde_total" ] \
    || ! cmp -s "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/pirbaba-serde.txt" \
    || ! cmp -s "$SCENE_OUT/pirbaba-serde.txt" "$SCENE_OUT/pirbaba-serde-rt.txt" \
    || ! cmp -s "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/oracle-serde-rt.txt"; then
    serde_ok=0
fi

# Success is counted, not whole-file cmp: the NO_COLOR
# run repeats the layout matrix, whose one degenerate
# record flips in the oracle itself between processes
# (documented); colour mode cannot change layout, so
# the matrix is judged on the normal run and the
# NO_COLOR run on scenes/bytes only.
grep -v '^LAYOUT ' "$SCENE_OUT/oracle.txt" > "$SCENE_OUT/oracle-scenes.txt" || true
grep -v '^LAYOUT ' "$SCENE_OUT/pirbaba.txt" > "$SCENE_OUT/pirbaba-scenes.txt" || true
grep -v '^LAYOUT ' "$SCENE_OUT/oracle-nocolor.txt" > "$SCENE_OUT/oracle-nc-scenes.txt" || true
grep -v '^LAYOUT ' "$SCENE_OUT/pirbaba-nocolor.txt" > "$SCENE_OUT/pirbaba-nc-scenes.txt" || true
if [ "$exact" = "$total" ] && [ "$byte_exact" = "$byte_total" ] \
    && [ "$nc_exact" = "$total" ] && [ "$nc_byte_exact" = "$byte_total" ] \
    && [ "$layout_exact" = "$layout_total" ] \
    && cmp -s "$SCENE_OUT/oracle-scenes.txt" "$SCENE_OUT/pirbaba-scenes.txt" \
    && cmp -s "$SCENE_OUT/oracle-nc-scenes.txt" "$SCENE_OUT/pirbaba-nc-scenes.txt" \
    && [ "$serde_ok" -eq 1 ]; then
    echo "$summary"
    echo "$serde_summary"
    exit 0
fi

echo "$summary"
echo "$serde_summary"
if [ "$layout_bad_total" -gt 0 ]; then
    echo "---- layout mismatches by class ($layout_bad_total total) ----"
    printf '%s\n' "$layout_bad_by_class"
fi
# Scene/byte diff with the layout records split out, so
# a layout divergence does not bury it (and vice versa).
shown=0
if ! cmp -s "$SCENE_OUT/oracle-nc-scenes.txt" "$SCENE_OUT/pirbaba-nc-scenes.txt"; then
    echo "---- diff NO_COLOR scenes/bytes (oracle vs pirbaba) ----"
    diff -u "$SCENE_OUT/oracle-nc-scenes.txt" "$SCENE_OUT/pirbaba-nc-scenes.txt" || true
    shown=1
fi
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
if [ "$serde_ok" -ne 1 ]; then
    if ! cmp -s "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/pirbaba-serde.txt"; then
        echo "---- diff serde records (oracle vs pirbaba) ----"
        diff -u "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/pirbaba-serde.txt" || true
    fi
    if ! cmp -s "$SCENE_OUT/pirbaba-serde.txt" "$SCENE_OUT/pirbaba-serde-rt.txt"; then
        echo "---- diff serde roundtrip-oracle (pirbaba vs oracle-parsed) ----"
        diff -u "$SCENE_OUT/pirbaba-serde.txt" "$SCENE_OUT/pirbaba-serde-rt.txt" || true
    fi
    if ! cmp -s "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/oracle-serde-rt.txt"; then
        echo "---- diff serde roundtrip-pirbaba (oracle vs pirbaba-parsed) ----"
        diff -u "$SCENE_OUT/oracle-serde.txt" "$SCENE_OUT/oracle-serde-rt.txt" || true
    fi
    shown=1
fi
if [ "$shown" -eq 0 ]; then
    # Same scenes, same layout records, still not byte
    # identical: ordering or trailing bytes. Show all.
    echo "---- diff (oracle vs pirbaba) ----"
    diff -u "$SCENE_OUT/oracle.txt" "$SCENE_OUT/pirbaba.txt" || true
fi
exit 1
