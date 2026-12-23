#!/bin/sh
# pirbaba-ratatui tests: build demo + consumer + cases +
# scenes, then assert stdout / exit codes.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
#        sh scripts/run_tests.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0

build_pkg() { # dir
  (cd "$1" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}
for pkg in examples/demo examples/consumer examples/interactive tests/cases tools/scenes; do
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg"
  else fail=$((fail+1)); echo "FAIL build $pkg"; fi
done

check() {
  name=$1; want=$2; out_sub=$3; err_sub=$4; shift 4
  set +e; "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?; set -e
  ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "$out_sub" != "-" ]; then grep -qF -- "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$err_sub" != "-" ]; then grep -qF -- "$err_sub" "$TMP/err" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

check "in-binary cases" 0 "PASS " - tests/cases/ratatui-cases
check "demo title"      0 "pirbaba-ratatui" - examples/demo/demo
check "demo border"     0 "┌" - examples/demo/demo
check "demo menu"       0 "Menu" - examples/demo/demo
check "demo status"     0 "all systems nominal" - examples/demo/demo
check "demo serde"      0 'serde style={"fg":"#FF00FF","add_modifier":"BOLD"} roundtrip=ok' - examples/demo/demo
check "demo flush"      0 "flush changed cells: " - examples/demo/demo
check "demo tabs"       0 "Settings" - examples/demo/demo
check "demo table"      0 "Services" - examples/demo/demo
check "demo table row"  0 "worker" - examples/demo/demo
check "demo scrollbar"  0 "▲" - examples/demo/demo
check "demo gauge"      0 "62%" - examples/demo/demo
check "demo traffic"    0 "Traffic" - examples/demo/demo
check "demo sales"      0 "Sales" - examples/demo/demo
check "demo world"      0 "World" - examples/demo/demo
check "demo trend"      0 "Trend" - examples/demo/demo
check "demo calendar"   0 "December 2026" - examples/demo/demo
check "demo logo"       0 "█▀▀▄" - examples/demo/demo
check "consumer line"   0 "consumer: area=60 split=10,10 span=11 title=2 tabs=3 list=2 table=1 gauge=40 spark=3 chart=1 canvas=1 plot=1 event=106 drawn=2 fill=6 logo=15 mascot=32 cal=21 flex=15 viewport=10 masked=7 serde=36" - examples/consumer/consumer
check "scenes header"   0 "SCENE plain-title 20x5" - tools/scenes/ratatui-scenes
check "scenes last"     0 "SCENE sparkline-bars" - tools/scenes/ratatui-scenes
check "scenes bytes first" 0 "BYTESCENE bytes-plain" - tools/scenes/ratatui-scenes
check "scenes bytes last"  0 "BYTESCENE bytes-termwiz-seq" - tools/scenes/ratatui-scenes
check "demo termion"    0 "termion draw bytes: 30" - examples/demo/demo
check "demo termina"    0 "termina draw bytes: 16" - examples/demo/demo
check "demo termwiz"    0 "termwiz draw bytes: 42" - examples/demo/demo

echo "run_tests: $pass passed, $fail failed"
[ "$fail" = 0 ]
