# Changelog

## 0.16.0

Step 16: remaining-partials hardening, on released
Pirbaba 0.13.1.

- Symbols sets: rat_symbol_braille (256 patterns),
  rat_symbol_half_block (RAT_SYM_HALF_UPPER/LOWER/
  FULL), rat_symbol_quadrant/sextant/octant pixel
  sets, rat_symbol_merge (MergeStrategy Replace/
  Exact/Fuzzy, RAT_MERGE_*) and
  rat_cell_merge_symbol, exact vs ratatui-core
  0.1.2 symbols.
- Stylize: not_* forms for Style/Span/Line/Text
  (36) and named-color fg/bg shorthands for
  Style/Line/Text (96), mirroring the Span set.
- BufferDiff iterator type (rat_buffer_diff/next/x/
  y/cell/remaining), rat_buffer_clone copying full
  cell records incl. diff_option/skip, and
  rat_ansi_diff honouring CellDiffOption/skip.
- Paragraph grapheme style now patches Text.style
  under line/span styles, as upstream.
- 146 new English free fns, each with Banglish +
  Bangla aliases (730 total per language).
- Differential: 2 new buffer scenes (symbols-sets,
  symbols-merge), buffer scenes 89 -> 91. Cases
  +92 partials section (3756 + 92 = 3848 by
  construction); consumer line gains partials=7.
- Parity: no row flips (22 have / 25 partial /
  0 missing, 47 rows); Style extras, Symbols sets,
  Buffer extras and Paragraph extras reasons
  narrowed in docs/PARITY.md.
- Proven in CI 51301945200 (pirbaba-ratatui job
  green; differential exact except the known
  degenerate layout record, 1819/1820): cases
  3848/3848, run_tests 31/31, buffer scenes 91/91,
  byte scenes 39/39 in both NO_COLOR modes, serde
  103/103 with both roundtrips, pty PASS in
  crossterm, termion, termina and termwiz modes.
- Not 1.0, no API freeze, no registry publish
  (RT7 blocks prebuilt).

## 0.15.0

Step 15: termwiz backend — ratatui-termwiz 0.1.2 /
termwiz 0.23.3, on released Pirbaba 0.13.1.

- New src/ratatui/termwiz.prr (spliced after
  termina): TermwizBackend as a stateful surface
  mirror with queue + flush (draw_to queues the
  buffer diff and appends nothing, flush_to emits;
  first flush repaints — hide, clear, CRLF-separated
  lines with trailing default spaces trimmed,
  grouped reset ESC(B ESC[0[;1][;2][;4][;7][;5][;8]m
  then rapid/italic/crossed-out, palette-classic /
  indexed 38;5;n / RGB 38:2::r:g:b colours, cursor
  absolute and show trailer — later flushes replay
  queued changes as a per-cell cup + attrs + symbol
  delta with attr dedup, repainting when the queue
  exceeds 3 + 1.2 * w * h), colour levels (Mono /
  Sixteen / TwoFiftySix / TrueColor probed, RGB
  degraded below truecolor, mono and NO_COLOR emit
  no colour sequences, underline colour never
  emitted), clear (clear_region All only, other
  kinds -1), append_lines no-op, cursor hide/show/
  set with a mirror get (no CPR), size from the
  surface mirror vs live window size/pixels, scroll
  regions (csr pair), alternate-screen, mouse
  (1003/1006), bracketed-paste (2004) and raw
  wrappers (raw enable also emits paste, mouse and
  modifyOtherKeys), drop sequence (cnorm, paste/
  mouse/modifyOtherKeys off, leave alternate
  screen), title, FromTermwiz colour/style
  conversions (palette index always Indexed,
  modifier_from_intensity/underline/blink),
  Terminal glue (new/viewport/autoresize/draw/
  clear; autoresize resizes the surface) and the
  termwiz input parser (plain chars with no SHIFT,
  Ctrl letters, Alt prefix, ESC ESC as Escape +
  ALT, arrows/F/tilde keys, SGR mouse with 1-based
  wire coordinates and release/motion/wheel button RAT_MOUSE_NONE, bracketed
  paste, CSI-u, modifyOtherKeys, unsupported
  sequences resync). 69 new English free fns, each
  with Banglish + Bangla aliases (584 total per
  language).
- Differential: 10 termwiz byte scenes vs real
  ratatui-termwiz, byte scenes 29 -> 39, both
  NO_COLOR modes; pty harness also drives the
  interactive demo in termwiz mode (mouse 1003/1006
  and paste 2004 present, no 1000/1002/1015/1004,
  keys, SIGWINCH resize repaint, drop-sequence
  restore, termios). Cases +347 termwiz section
  (3409 + 347 = 3756 by construction);
  run_tests 30 -> 31 (demo termwiz line, 43 bytes).
- Proven in CI 51299653902 (pirbaba-ratatui job
  green; differential exact except the known
  degenerate layout record, 1819/1820, and fully
  green in 51298153314): cases 3756/3756,
  run_tests 31/31, buffer scenes 89/89, byte
  scenes 39/39 in both NO_COLOR modes, serde
  103/103 with both roundtrips, pty PASS in
  crossterm, termion, termina and termwiz modes.
- Parity: termwiz missing row becomes termwiz
  partial (22 have / 25 partial / 0 missing, 47
  rows). Divergences in docs/PARITY.md (pinned
  xterm-256color profile + colour-level probe,
  stateful surface mirror, queue + flush, clear_
  region errors, append no-op, cursor mirror with
  no CPR, stale size vs live window size, writer
  is fd + nijlekha *_to forms, one raw terminal
  per process, RT7).
- Not 1.0, no API freeze, no registry publish
  (RT7 blocks prebuilt).

## 0.14.0

Step 14: termina backend — ratatui-termina 0.1.0 /
termina 0.3.3, on released Pirbaba 0.13.1.

- New src/ratatui/termina.prr (spliced after
  termion): TerminaBackend draw (per-call fg/bg/
  underline-colour/modifier caches, width-blind goto
  skip, one grouped SGR sequence per changed cell in
  fg, bg, underline colour, modifier order; palette
  0-15 collapse to 30-37/90-97 and 40-47/100-107,
  Indexed 16-255 as 38;5;n / 48;5;n, RGB as
  38;2;r;g;b, underline colour as 58:5:n or
  58:2::r:g:b, chunk split when the estimated
  parameter count exceeds 10, ModifierDiff
  remove-then-add with bold->dim as 22;2 and HIDDEN
  as 8/28, trailer ESC[m), clear/clear_region
  (After ESC[0J, Before ESC[J, UntilNewLine ESC[0K),
  append_lines, cursor hide/show/set, CPR get,
  size/window size/pixels on the backend fd with a
  COLUMNS/LINES fallback, scroll regions (amount 1
  elided, reset ESC[r), alternate-screen, mouse
  (1000/1002/1006), bracketed-paste (2004) and
  focus-tracking (1004) wrapper sequences, raw mode
  on a chosen fd (shared saved-termios globals),
  FromTermina colour/style conversions
  (style_to grouped form, modifier_from_intensity/
  underline/blink), Terminal glue
  (new/viewport/autoresize/draw/clear) and the
  termina input parser (plain/Ctrl/Alt keys, ESC ESC
  as one Escape, SS3 and CSI arrows with modifier
  mask and key kind, tilde F keys, kitty CSI-u,
  SGR/X10/rxvt mouse, bracketed paste, focus, CPR,
  unsupported sequences resync). 61 new English free
  fns, each with Banglish + Bangla aliases
  (515/515/515 total).
- NO_COLOR is ignored by the upstream termina
  backend (only termina's Stylized type honours it),
  so draw bytes are identical with NO_COLOR unset
  and set; there is no set_no_color override.
- Differential: 9 termina byte scenes vs real
  ratatui-termina, byte scenes 20 -> 29, both
  NO_COLOR modes; pty harness also drives the
  interactive demo in termina mode (mouse 1006
  present, no 1003, no 1015, paste 2004 and focus
  1004 present, keys, SIGWINCH resize, exact-reverse
  restore, termios). Cases +423 termina section
  (2986 + 423 = 3409 by construction);
  run_tests 29 -> 30 (demo termina line).
- Proven (CI 51293526743, Pirbaba 0.13.1):
  pirbaba-ratatui job green (cases 3409/3409,
  run_tests 30/30); differential scenes 89/89,
  byte scenes 29/29 in both NO_COLOR modes, serde
  103/103 with both roundtrips, pty PASS in
  crossterm, termion and termina modes; layout
  matrix 1819/1820 on the known degenerate
  f0-fam34 record alone (oracle vertex flip,
  documented in docs/PARITY.md; matrix not
  weakened). First push CI 51293276835 was red on
  oracle compile errors + one case byte count,
  fixed in 370ca63.
- Parity: termwiz/termina missing row split into
  termina partial + termwiz missing (22 have /
  24 partial / 1 missing, 47 rows). Divergences in
  docs/PARITY.md (fd/nijlekha writer not generic
  Write, no event reader thread or OSC/DCS/DA
  response events, malformed CPR returns (-1, -1),
  one raw terminal per process).
- No new compiler problem found in this slice;
  RT1-RT14 workarounds held. Not 1.0, no API
  freeze, no registry publish (RT7 blocks prebuilt).

## 0.13.0

Step 13: termion backend — ratatui-termion 0.1.2 /
termion 4.x (the backend crate ratatui 0.30.2
pairs with), on released Pirbaba 0.13.1.

- New src/ratatui/termion.prr (49,838 bytes, spliced
  after events): TermionBackend draw (per-call
  fg/bg/modifier caches, width-blind goto skip,
  ModifierDiff remove-then-add with the bold/dim 22
  dance and blink collapse, HIDDEN and underline
  colour silent, trailer ESC[39m ESC[49m ESC[m),
  clear/clear_region/append_lines, cursor
  hide/show/set, CPR get from /dev/tty (100 ms),
  size/window size/pixels probing fd 1 always,
  scroll regions (scrolling-regions byte form),
  alternate-screen and mouse-terminal wrapper
  sequences (1000/1002/1015/1006, no 1003), raw
  mode on a chosen fd (shared saved-termios
  globals), FromTermion colour/style conversions,
  Terminal glue (new/viewport/autoresize/draw/clear)
  and the termion input parser (Char newline/tab,
  Ctrl letters, X10/SGR/rxvt mouse, Unsupported raw
  bytes as RAT_EVENT_UNSUPPORTED). 55 new English
  free fns, each with Banglish + Bangla aliases
  (454/454/454 total).
- NO_COLOR follows termion: non-Reset fg/bg
  sequences suppressed, Reset and style still emit;
  probed at construction (termion memoizes on first
  colour write), set_no_color overrides.
- Differential: 9 termion byte scenes vs real
  ratatui-termion (oracle termion feature + direct
  ratatui-termion dep for scroll methods), byte
  scenes 11 -> 20, both NO_COLOR modes; pty harness
  also drives the interactive demo in termion mode
  (mouse 1006 present, no 1003, keys, SIGWINCH
  resize, restore, termios). Cases +235 termion
  section; run_tests 28 -> 29 (demo termion line).
- Parity: termion/termwiz/termina missing row split
  into termion partial + termwiz/termina missing
  (22 have / 23 partial / 1 missing, 46 rows).
  Divergences in docs/PARITY.md (fd/nijlekha writer
  not generic Write, CPR malformed returns (-1,-1)
  not upstream's panic, one raw terminal per
  process, no TermRead iterators/read_line/
  read_passwd, save/restore cursor is post-0.1.2).
- One new compiler problem, RT14 (drop-check
  rejects returning a droppable handle built from a
  borrow of a local copy; bind-then-return
  workaround, CI 51290074412 red on the direct
  form). RT1-RT13 workarounds held (module splices after events, so no new
  ghoshona declarations; no new extern symbols, RT8
  surface unchanged; RT7 still blocks prebuilt).
  Not 1.0, no API freeze, no registry publish
  (RT7 blocks prebuilt).
- Proven (CI 51290643049 on ac58fd4, Pirbaba
  0.13.1): pirbaba-ratatui job green — run_tests
  29/29, cases 2986/2986 (2751 + 235 termion);
  differential exact except the known degenerate
  layout record (scenes 89/89, byte scenes 20/20 in
  both NO_COLOR modes, serde 103/103 + both
  roundtrips 103/103, layout 1819/1820 on
  f0-fam34 seq 137 alone, oracle vertex flip, see
  docs/PARITY.md); pty harness PASS in both
  crossterm and termion modes. Earlier reds:
  51290074412 (RT14 drop-check, both jobs),
  51290370567 (oracle E0046, scrolling-regions
  feature unification).

## 0.12.0

Step 12: macros equivalent — real Pirbaba macros
for ratatui-macros 0.7.2 (the macros crate ratatui
0.30.2 ships), on released Pirbaba 0.13.1.

- New src/ratatui/macros.prr: 42 macros (14 x
  English/Banglish/Bangla) — rat_span! (raw, styled,
  styled format), rat_span_fmt!/rat_span_fmt_num!
  ({} / {:W} / {:0W}), rat_line!/rat_text!/rat_row!
  (0-4 elements, *_text! string forms, *_repeat!
  repetition forms), rat_vertical!/rat_horizontal!
  layout builders. Arms expand to builder free fns;
  50 new English free fns (format helpers, style-from
  color/modifier, constraint constructors, adders,
  of1..4 builders, repeat builders), each with
  Banglish + Bangla aliases (399/399/399 total).
- Pirbaba macro limits (arm by argument count only,
  <=4 args, no repetition/token patterns) cap lists
  at 4 elements and replace ==n/==n% constraint
  tokens and Into conversions with constructor and
  *_text! forms: RT13, macros parity row
  missing -> partial (22 have / 22 partial /
  1 missing).
- Differential: 12 macro scenes vs real
  ratatui-macros (oracle macros feature; row! needs
  a direct ratatui-widgets dep), buffer scenes
  77 -> 89; cases +243 macros section.

Proven in CI run 51287472157 on Pirbaba 0.13.1:
pirbaba-ratatui job green (cases 2751/2751 by
construction, PASS + exit 0 asserted, run_tests
28/28); differential scenes exact 89/89, byte
11/11, both repeated under NO_COLOR=1 exact,
serde 103/103 exact with both roundtrips 103/103,
pty PASS; layout matrix 1819/1820 — the one
mismatch is the known degenerate f0-fam34 record
whose vertex flips between oracle runs (documented
in README/PARITY, not chased), so the differential
job is red on that record alone. Fix rounds:
51283419590 (&($x) borrow syntax in macro bodies),
51284550081 (oracle row! E0433). Largest module
canvas.prr 128,489 bytes; macros.prr 48,999 bytes.

## 0.11.0

Step 11: serde support — exact upstream ratatui
0.30.2 JSON shapes for core types and widget
states, on released Pirbaba 0.13.1.

Proven in CI run 51281694822 (both jobs green, first
push, no fix rounds) on Pirbaba 0.13.1: cases
2508/2508 (2237 prior + 271 serde; PASS line +
exit 0 in run_tests), run_tests 28/28, buffer
scenes 77/77, byte scenes 11/11, both repeated
under NO_COLOR=1 exact, layout matrix 1820/1820
(degenerate-record flip caveat stands), serde
differential 103/103 exact with roundtrip-oracle
103/103 and roundtrip-pirbaba 103/103, pty harness
PASS. Largest module canvas.prr 128,489 bytes;
serde.prr 110,644 bytes; lib.prr splice 4,601
bytes.

- New src/ratatui/serde.prr: own JSON writer +
  strict parser (std JSON is DOM-only with no
  builder API, RT12; lean imports kept). Color as
  Display string with legacy object parse,
  Modifier/Borders bitflags strings, Style
  skip-none/empty, geometry (Rect/Position/Size/
  Margin/Offset/Padding), Constraint/Spacing/
  Direction/Alignment/VerticalAlignment/Flex/
  Layout, Cell/Buffer, ListState/TableState/
  ScrollbarState and widget enums. Span/Line/Text
  shapes are a documented extension (upstream has
  no text serde). 74 English free fns, each with
  Banglish + Bangla aliases.
- Cell diff_option/skip storage (record 6 -> 8
  words) with rat_cell_set_diff_option/skip API;
  diff accessors and backend draw honour
  Skip/AlwaysUpdate/ForcedWidth (ansi diff emitter
  and buffer clone still drop them).
- Differential: 103 serde records vs real ratatui
  0.30.2 (serde + underline-color features),
  byte-for-byte, with both-direction roundtrips
  (our JSON -> upstream deserialize -> identical;
  upstream JSON -> our parse -> identical).
- Cases: 271 new serde cases (round-trips, edge
  values, Bangla spans, malformed-JSON battery).
- Parity 22 have / 21 partial / 2 missing (serde
  row missing -> partial). Aliases 349/349/349.
- New problem RT12 (std JSON builder gap) logged
  for the creator chat. Not 1.0, no API freeze, no
  registry publish (RT7 blocks prebuilt).

## 0.10.0

Step 10: structural — module split before the CL52
cap bites, plus style-storage widening, on released
Pirbaba 0.13.1.

Proven in CI run 51278292622 (both jobs green) on
Pirbaba 0.13.1: cases 2237/2237 (2195 prior + 42
Step 10 underline/sub_modifier), run_tests 27/27,
buffer scenes 77/77, byte scenes 11/11 (9 prior + 2
underline/sub-modifier widget scenes), both repeated
under NO_COLOR=1, layout matrix 1820/1820
(degenerate-record flip caveat stands), pty harness
PASS. Largest module canvas.prr 128,489 bytes;
lib.prr splice 4,585 bytes. Fix rounds: 51277021561
(gopon file-private fields, CL53), 51277241163
(cross-module forward free fns, RT11 ghoshona decls),
51277589239 (c_int alias ordering, RT11), 51277884509
(calendar drop-check), 51278072498 (oracle
Widget::render ambiguity).

- Module split: src/lib.prr (825,197 bytes, ~175 KB
  of headroom under the ~1 MiB per-module cap) is now
  a splice over src/ratatui/*.prr in original source
  order (core, layout, style, buffer, widgets, block,
  terminal, list, table, tabs, scrollbar, gauge,
  sparkline, barchart, canvas, chart, backend,
  events, fill_logo, calendar, aliases). Largest
  module canvas.prr ~128 KB (world-map data); every
  module is under 300 KB. Consumer API unchanged:
  `byabohar ratatui;` brings in the same names in the
  same order (impls stay hoisted in widgets.prr, RT1).
  Handle `st` fields lose `gopon`: field privacy is
  per defining file with no pub(crate) form (clap
  CL53), so modules could not build each other's
  handles; additive widening, outputs unchanged.
- Style-storage widening: widget-stored styles were
  fg/bg/effective-modifier triples and dropped
  sub_modifier and underline colour. The third word
  now packs add_modifier (bits 0..15), sub_modifier
  (bits 16..31) and underline colour + 1 (bits 32..),
  lossless for every colour encoding, so every widget
  layout keeps its offsets while stored styles keep
  the full Style. Block titles, List item patch,
  LineGauge gauge_style, calendar style patching,
  Paragraph grapheme records and Chart original style
  carry the packed word end to end.

## 0.9.0

Step 9: parity hardening (Table and Tabs partial ->
have), on released Pirbaba 0.13.1.

Proven in CI run 51275587221 (both jobs green) on
Pirbaba 0.13.1: cases 2195/2195 (1878 prior + 317
Step 9), run_tests 27/27, buffer scenes 77/77
(61 prior + 16 Step 9), byte scenes 9/9, both
repeated under NO_COLOR=1, layout matrix 1820/1820
(degenerate-record flip caveat stands), pty harness
PASS. Lib 19,530 lines / 825,197 bytes. Fix rounds:
51274170576 (corner cells missing buf argument),
51274614645 (cases 2185/2189), 51274965928,
51275217213 (layout degenerate flip 1819/1820),
51275399469 (hex diagnostic). The hex cases exposed
a pre-existing color-encoding overlap: indexed base
2097152 sat inside the RGB range, so large-RGB
colors decoded as indexed; indexed base is now
17825792, above the RGB maximum.

- Core extras: Buffer with_lines/filled/resize (flat
  reflow, upstream semantics)/merge plus diff_len +
  diff_nth_x/y/cell accessors (classic diff rule; no
  BufferDiff iterator / CellDiffOption semantics);
  symbols::shade set + rat_symbol_shade; Color
  FromStr parsing exact (rat_color_parse, -2 on
  error); Masked as free functions (per-codepoint,
  original value not retained); Stylize shorthands
  for Style/Span/Line/Text plus Span named-color
  shorthands; Text style accessors.
- Block: multiple titles, top/bottom, per-title
  alignment and style, title_position/title_count;
  custom border set one glyph per call
  (border_set_glyph, first call starts from the
  current preset). Paragraph horizontal scroll
  (scroll_xy/scroll_x; wrap and center/right lines
  ignore x, as upstream).
- Widgets: Table bulk widths (widths_begin/push +
  getters); Tabs bulk titles (titles_begin/push/
  titles_end with upstream selection rule), width(),
  styled divider Span and padding Lines; List
  highlight_symbol_line; BarChart label Lines,
  custom bar set, bulk bars/groups,
  rat_bar_chart_horizontal; SparklineBar type +
  data_begin/push_bar/bar_at; Scrollbar
  orientation_and_symbol + get_orientation;
  rat_chart_default (Chart::default, hidden
  constraints Percentage(100)).
- Aliases 270/270/270 (157 prior + 113 Step 9 free
  functions; Block/Paragraph additions are methods
  and constants). Parity 22 have / 20 partial /
  3 missing. No new Pirbaba problem (RT1-RT10 stand).

## 0.8.0

Step 8: interactive hardening (crossterm row
partial -> have), on released Pirbaba 0.13.1.

**Proven:** CI 51270698686, both jobs green: cases
1878/1878 (1725 prior + 153 Step 8), run_tests
27/27, buffer scenes 61/61, byte scenes 9/9, both
repeated exact under NO_COLOR=1, layout matrix
1820/1820 (degenerate-record flip caveat stands),
pty harness PASS including SIGWINCH resize redraw
60x20. Lib 17,197 lines / 716,756 bytes.

- NO_COLOR honoured with exact crossterm degradation
  (SetColors ESC[;m, underline/reset ESC[m, tail
  ESC[m x3 + ESC[0m); probed at backend construction,
  rat_backend_set_no_color overrides. scene_compare
  proves all byte scenes with NO_COLOR unset and set.
- SIGWINCH resize event: sigaction + plain onirapod
  handler via fn_addr + self-pipe; reader polls stdin
  and pipe, queues Resize with probed size. Pty
  harness resizes 80x24 -> 60x20 and asserts footer
  redraw at row 20; demo poll-timeout re-check removed.
- Cursor position get: ESC[6n query, CPR as
  RAT_EVENT_CURSOR_POSITION, rat_cursor_position with
  timeout and bycatch ring; F3/CPR direction matches
  crossterm (ESC[;5R F3, ESC[1;5R CPR, bare ESC[R drops).
- Viewport Fullscreen/Inline/Fixed (test + crossterm
  constructors), frame area = viewport, draw cursor
  hide/show+move, clear per shape, insert_before via
  scroll regions (0.30.2 fallback bytes unverified,
  documented). Fixed viewport draw byte-scene proven.
- Kitty functional/media/modifier keys with forced
  modifier bits, alternate shifted keys, keypad/caps/
  num state; plain-byte table follows crossterm
  (LF Ctrl+J, BS Ctrl+H, 0x1c..0x1f Ctrl+4..7).
- Mouse parse_cb parity (scroll+drag Moved, SGR
  release Down->Up only, rxvt, missing/oversize
  dropped) plus back/forward buttons as a documented
  extension beyond crossterm 0.29. Mouse capture now
  includes 1015, disable is exact reverse order,
  byte-scene proven.
- Underline colour cell field (Style/Cell/Buffer,
  patch, SGR 58 in crossterm order); widget style
  triples drop it (documented).
- Raw mode and event reader on /dev/tty; errno
  surface (rat_errno, reader errno).
- Aliases 157/157/157. Parity 20 have / 22 partial /
  3 missing. No new Pirbaba problem (RT1-RT10 stand).

## 0.7.0

Step 7: layout Flex hardening, on released
Pirbaba 0.13.1. Semantics pinned to ratatui-core
0.1.2 (ratatui 0.30.2's layout crate; the upstream
clone is ahead and was not used for solver semantics).

**Proven:** CI 51265936972, both jobs green: cases
1725/1725, run_tests 27/27, scenes 61/61, bytes
6/6, layout matrix 1820/1820, pty harness PASS.
One matrix record is a degenerate optimum whose
vertex flips between oracle runs (real ratatui
returned both optima in different CI runs, so a
rerun can show 1819/1820 on that record alone);
see docs/PARITY.md.
Fix rounds after the first red pushes corrected the
LP boundary indexing (extent at v(2n+1)), the
Layout default flex (Start, not Legacy), the
zero-constraint spacer per flex mode, the spacer
strength tier, Fill(0) pair normalisation, and
degenerate-optima tie-breaking.

- Flex modes Legacy / Start (Layout and Table
  default) / End / Center / SpaceBetween /
  SpaceEvenly / SpaceAround, with spacers
  (spacer_count/spacer_at), signed spacing (negative
  overlaps segments), and layout margin.
- Solver replaced: the deterministic base-size solver
  is gone. The new solver builds upstream's weighted
  constraint system (same configure order and strength
  hierarchy) and minimises the strength-weighted error
  as a linear program (Bland-rule simplex), which is
  kasuari's objective. Percentage/Ratio are proportions
  of the full extent, spacing included (0.30.2).
  Behaviour changes where the old solver diverged:
  excess goes to the lowest-priority segment (Min
  absorbs before Length), Fill(0) grows like Fill(1)
  when alone, Table underfull width stays
  undistributed by default (Flex::Start).
- Table set_flex/flex; calendar Monthly headers go
  through the real vertical [Length, Length, Fill]
  layout split.
- Layout matrix differential in CI: flex modes x
  constraint families x extents x spacings, rects and
  spacers byte-compared against real ratatui 0.30.2.
  Degenerate-optima vertex differences vs kasuari, if
  any, are documented by class in docs/PARITY.md.
- Cases grow 1539 -> 1725 (137 layout Flex + 10 Table
  flex + 4 undersized calendar + 35 zero-constraint
  spacer; old expectations corrected to upstream
  Start semantics where they assumed Legacy). Aliases
  stay 130 per language (method-only API; flex
  constants are trilingual). Parity 19 have /
  23 partial / 3 missing (Flex partial -> have).

Not yet: macros, serde, termion/termwiz/termina
backends, viewport, cursor get, SIGWINCH resize,
NO_COLOR. See docs/PARITY.md.

## 0.6.0

Step 6: remaining small widgets, on released
Pirbaba 0.13.1. Semantics pinned to the exact
ratatui-widgets 0.3.2 crate (the upstream clone is
ahead: Fill's empty-symbol panic, calendar
first_day_of_week/week numbers and the calendar
crate split are post-0.30.2 and not copied).

- Fill: symbol + style per cell, clipping, empty
  symbol clears (0.30.2 behaviour).
- RatatuiLogo tiny/small and RatatuiMascot (art,
  hardcoded indexed colours, eye default/red,
  half-block pairing) exact; mascot clips where
  upstream would panic outside the buffer.
- calendar Monthly: Sunday-start month grid,
  month/weekday headers, surrounding days,
  CalendarEventStore + today (libc time/localtime_r,
  gmtime_r fallback), block, width/height. Dates are
  (year, month, day) triples clamped to 1..=9999;
  proleptic Gregorian date math in Pirbaba
  (days-from-civil), no chrono/time dependency.
- Frame render_fill/render_logo/render_mascot/
  render_monthly; demo gains a calendar/logo/mascot/
  Fill row; consumer line extended.
- Cases grow 1323 -> 1539 (34 Fill + 53 Logo +
  69 Mascot + 60 calendar); differential buffer
  scenes 51 -> 61, byte scenes stay 6. Aliases
  112 -> 130 per language. Parity 18 have /
  23 partial / 4 missing.
- One new Pirbaba problem, RT10 (const/fn name
  collision reported as a generic const error);
  RT1-RT10 remain open with workarounds (today
  extends RT8's extern surface).

Not yet: macros, Flex layout, serde, termion/
termwiz/termina backends, viewport, cursor get,
SIGWINCH resize, NO_COLOR. See docs/PARITY.md.

## 0.5.0

Step 5: interactive backend (crossterm-equivalent),
on released Pirbaba 0.13.1. RT3 is worked around,
not fixed: the registry has no libc package to
depend on, so termios/ioctl/poll bindings ship in
src/lib.prr following pirbaba-libc's proven shapes.

- Raw mode enter/restore (saved termios, cfmakeraw),
  alternate screen, hide/show cursor, mouse capture,
  bracketed paste, focus tracking — exact crossterm
  command sequences.
- CrosstermBackend: cell-diff draw byte-matched
  against real ratatui-crossterm in 6 new byte
  scenes, clear/clear-line, ioctl window size,
  cursor position set, Terminal autoresize + draw.
  Resize re-checks size on poll timeout (no
  SIGWINCH surface).
- Events: stateful parser (keys incl. Bangla/unicode
  codepoints, modifiers, F keys, kitty press/repeat/
  release, SGR + X10 mouse, bracketed paste, focus,
  partial sequences split across feeds, lone-ESC
  flush) and stdin poll/read reader over poll(2).
- examples/interactive: navigable list demo, proven
  end to end on a real pty in CI (tools/pty-harness:
  keys move selection, q exits cleanly, termios
  restored). The ANSI backend finally runs on a
  real (pty) terminal.
- Cases grow 861 -> 1323 (61 backend + 401 events);
  differential buffer scenes stay 51, byte scenes
  6. Free-function aliases 78 -> 112 per language.
- Three new Pirbaba problems. RT7: mutable globals
  unsupported in prebuilt packages (raw-mode saved
  state). RT8: extern symbol names pollute the
  global namespace (collides with pirbaba-libc).
  RT9: path-dependency fetch walks unrelated cargo
  target dirs and fails on dangling entries.
  RT1-RT6 remain open with workarounds.

Not yet: calendar, macros, Fill/Logo/Mascot, Flex
layout, serde, termion/termwiz/termina backends,
viewport, cursor get, SIGWINCH resize, NO_COLOR.
See docs/PARITY.md.

## 0.4.0

Step 4: Chart and Canvas, on released Pirbaba 0.13.1.

- Canvas: x/y bounds, all markers (dot/block/bar/
  half-block/braille/quadrant/sextant/octant/custom),
  background color, block, layering with independent
  symbol/fg/bg compositing, text labels, and the
  Points/CanvasLine/FilledLine/Rectangle/Circle/Map
  shapes (world-map data adapted from upstream,
  MIT, re-encoded packed; low 1166 + high 5125 points
  exact). The upstream paint closure becomes recorded
  draw commands replayed at render; shape data is
  copied at draw time. Circle trig is a Taylor-series
  workaround (RT6: no sin/cos in std).
- Chart/Axis/Dataset: scatter/line/bar/area graph
  types with fill_to_y, per-dataset markers and
  layering, axis titles/labels/alignment, legend at
  all eight positions with hidden-legend constraints,
  block and base style. Exact 0.30.2 layout, label and
  legend arithmetic, quirks pinned.
- Frame gains render_canvas/render_chart. Demo shows
  a world map and a line chart; consumer extended.
- Cases grow 689 -> 861; differential scenes 39 -> 51
  vs real ratatui 0.30.2. Free-function aliases
  66 -> 78 per language.
- One new Pirbaba problem. RT6: std has no sin/cos
  (or wider math surface), so Circle hand-rolls
  Taylor trig. RT1-RT5 remain open with workarounds.

Not yet: calendar, macros, Fill/Logo/Mascot, Flex
layout, serde, and crossterm/event backends (the
interactive backend waits on RT3). See
docs/PARITY.md.

## 0.3.0

Step 3: Gauge/LineGauge, Sparkline and BarChart, on
released Pirbaba 0.13.1.

- Gauge: percent/ratio (doshomik64, clamped instead of
  upstream's panic), styled label with upstream rounding
  and filled-part inversion, gauge style, unicode
  eighths partial cell, block. LineGauge: ratio, label,
  filled/unfilled styles and symbols, line sets
  (including the deprecated line_set/gauge_style, kept
  for parity), block.
- Sparkline: values and absent items with per-bar
  styles, explicit/auto max, left-to-right and
  right-to-left, nine/three-level and custom bar sets,
  all upstream markers (dot/block/bar/half-block and
  the double-width braille/quadrant/sextant/octant
  pixel tables), absent symbol/style, block. Exact
  upstream integer tick quantization; values clamp to
  0..1e15 instead of u64.
- BarChart/BarGroup/Bar: vertical and horizontal,
  bar width/gaps, group gap and labels, text_value,
  value/label/group style layers, explicit/auto max,
  nine/three-level bar sets, block. Exact upstream
  integer tick math; plain-text labels, values clamp
  to 0..1e12.
- Frame gains render_gauge/render_line_gauge/
  render_sparkline/render_bar_chart. Demo dashboard
  shows the new widgets; consumer proof extended.
- Cases grow 413 -> 689; differential scenes 25 -> 39
  vs real ratatui 0.30.2. Free-function aliases
  55 -> 66 per language (English/Banglish/Bangla).
- Two new Pirbaba problems. RT4: the 12 argument-word
  cap (&lekha counts 2) makes a nine-string custom
  bar-set call impossible, and the diagnostic location
  did not map to source; workaround
  bar_set_custom_glyph(level, glyph). RT5: an inline
  doshomik64 cast-times-call expression miscompiled
  (filled width read as floor(ratio)); workaround binds
  locals first. RT1-RT3 remain open with their
  workarounds.

Not yet: Chart, Canvas, calendar, macros, and
crossterm/event backends (the interactive backend
waits on RT3). See docs/PARITY.md.

## 0.2.0

Step 2: widgets breadth, on released Pirbaba 0.13.1.

- List/ListItem/ListState: styled multi-line items,
  block, highlight style/symbol/spacing
  (Always/WhenSelected/Never), repeat highlight symbol,
  TopToBottom/BottomToTop, scroll_padding, stateful
  scrolling with upstream bounds arithmetic,
  SelectionMode clamp/wrap navigation.
- Table/TableCell/Row/TableState: header/footer,
  constraint column widths, column spacing, row
  height/margins, column_span, highlight
  symbol/spacing, row/column/cell highlight styles,
  selected row/column/cell, offset scrolling.
- Tabs: styled titles, selection, divider, padding,
  block, highlight on title cells.
- Scrollbar/ScrollbarState: four orientations, four
  symbol sets, custom/removed parts, per-part styles,
  0.30.2 thumb math, state navigation helpers.
- Frame gains render_list/render_table/render_tabs/
  render_scrollbar (+ stateful variants). Demo dashboard
  shows the new widgets; consumer proof extended.
- Cases grow 235 -> 413; differential scenes 12 -> 25
  vs real ratatui 0.30.2. Free-function aliases
  37 -> 55 per language (English/Banglish/Bangla).
- No new Pirbaba problems found in Step 2; RT1-RT3
  remain open with their workarounds.

Not yet: Chart, Canvas, Sparkline, BarChart, Gauge,
calendar, macros, and crossterm/event backends (the
interactive backend waits on RT3). See docs/PARITY.md.

## 0.1.0

First release (Step 1): core only, proven in GitHub
Actions CI against Pirbaba 0.13.1.

- Layout: Rect, Position, Size, Margin, and a
  deterministic Layout solver (Length, Percentage,
  Ratio, Min, Max, Fill, spacing). The solver is
  documented in docs/API.md and diverges from
  upstream's cassowary solver outside unambiguous
  cases; see docs/PARITY.md.
- Style: Color (named, RGB, indexed), Modifier bits,
  Style with patch/add/sub semantics.
- Text: Span, Line, Text, Unicode cell widths
  (combining marks, wide CJK).
- Buffer/Cell: set_string/set_span/set_line/set_style,
  reset, diff counting, text snapshots with wide-char
  skip cells.
- Widgets: Block (borders, border types, titles with
  alignment, padding, styles), Paragraph (word wrap
  with trim, alignment, scroll, optional block), Clear.
- Terminal/Frame over a test backend, plus an ANSI
  diff emitter for real terminals.
- Differential harness: 12 fixed scenes rendered by
  this package and by real ratatui 0.30.2 in CI and
  compared byte for byte (tools/scenes, tools/oracle,
  scripts/scene_compare.sh).
- Counted in-binary cases (tests/cases), a dashboard
  demo (examples/demo), and a consumer proof
  (examples/consumer).

Not yet at 0.1.0: List, Table, Tabs, Chart, Canvas,
Scrollbar, Sparkline, BarChart, Gauge, calendar,
macros, and crossterm/event backends.
