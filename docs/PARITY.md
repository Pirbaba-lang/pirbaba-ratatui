# Parity vs ratatui 0.30.2

Honest matrix for Step 16 (core + List/Table/Tabs/
Scrollbar/Gauge/LineGauge/Sparkline/BarChart/Canvas/
Chart/Fill/RatatuiLogo/RatatuiMascot/calendar Monthly
+ crossterm backend/events + Flex layout + serde
JSON + macros equivalent + termion backend +
termina backend + termwiz backend + symbols sets
+ Stylize not_*/color shorthands + BufferDiff
iterator), measured
against upstream ratatui 0.30.2. "Have" means
implemented and covered by the counted cases
(tests/cases) and/or the 91 differential buffer scenes
+ 39 byte scenes (both NO_COLOR modes) + the layout
matrix differential
(tools/scenes vs tools/oracle, real ratatui 0.30.2,
byte-for-byte in CI, plus 103 serde records exact
with both-direction roundtrips), plus the pty
end-to-end proof
(tools/pty-harness). "Partial" means present but
narrower than upstream. "Missing" means not
implemented; later steps may add it.

Counts: **22 have, 25 partial, 0 missing** (47 rows).
Step 16 hardened partials without flipping a row:
symbols braille/half_block/pixel (quadrant/sextant/
octant) accessors + MergeStrategy merge +
Cell::merge_symbol (2 new differential scenes,
89 -> 91); Stylize not_* forms for Style/Span/Line/
Text + named-color shorthands for Style/Line/Text;
BufferDiff iterator type; buffer clone and the ansi
diff emitter now preserve/honour CellDiffOption and
skip; Paragraph graphemes now patch Text.style under
line/span styles (upstream styled_graphemes base).
Step 15 added the termwiz backend (ratatui-termwiz
0.1.2 / termwiz 0.23.3 stateful surface mirror with
queue + flush repaint/delta draw, colour levels,
clear, cursor mirror, size, scroll regions,
alternate-screen/mouse/bracketed-paste/raw wrappers
and the termwiz input parser), flipping the termwiz
row missing -> partial; 10 termwiz byte scenes added
to the differential (29 -> 39, both NO_COLOR modes)
and the pty harness now also drives the demo in
termwiz mode. Step 14 added the termina backend (ratatui-termina
0.1.0 / termina 0.3.3 grouped-SGR draw, clear,
cursor, size, scroll regions, alternate-screen/
mouse/bracketed-paste/focus/raw wrappers and the
termina input parser), splitting the old
termwiz/termina missing row into termina partial +
termwiz missing; 9 termina byte scenes added to the
differential (20 -> 29, identical bytes in both
NO_COLOR modes, since the upstream backend ignores
NO_COLOR) and the pty harness now also drives the
demo in termina mode. Step 13 added the termion
backend (ratatui-termion 0.1.2 / termion 4.x),
splitting the old termion/termwiz/termina missing
row into termion partial + termwiz/termina missing;
9 termion byte scenes added to the differential
(11 -> 20) and the pty harness drives the demo in
termion mode. Step 12 added the macros equivalent (real Pirbaba
macros for ratatui-macros 0.7.2 span/line/text/row/
vertical/horizontal, 4-element cap RT13), flipping
the macros row missing -> partial; 12 macro scenes
added to the differential (77 -> 89). Step 11 added serde support (exact upstream JSON
shapes for core types + widget states, Cell
diff_option/skip storage with diff honouring),
flipping the serde row missing -> partial; the
Buffer extras partial reason narrowed. Step 10 was
structural (module split + widget style storage
widened); no row flipped then. Step 9 hardened
parity across core and widgets
(Buffer extras, shade, Color parsing, Masked,
Stylize, Block titles/custom border set, Paragraph
horizontal scroll, Table/Tabs bulk + styled
segments, SparklineBar, BarChart label Lines/custom
bar set, Scrollbar orientation_and_symbol,
Chart::default), flipping Table and Tabs to have;
the sharpened partial rows below name what remains.
Step 8 hardened the interactive surface, so the
crossterm row counts as have with the divergences
noted in its row and the Interactive backend route
section. Step 7 proved the
Flex solver (layout matrix 1820/1820); one degenerate
record's vertex flips between oracle runs (see Layout
solver divergence).

| Area | Status | Notes |
| --- | --- | --- |
| Rect / Position / Size / Margin | have | area, right/bottom, contains, inner, intersection, union |
| Direction / Alignment | have | constants RAT_DIR_*, RAT_ALIGN_* |
| Color (named / RGB / indexed) | have | encoded in one songkhya; unset is -1, distinct from Reset |
| Modifier bits | have | bold, dim, italic, underlined, blink, reversed, hidden, crossed out |
| Style patch / add / sub | have | fg/bg/add_modifier/sub_modifier/patch |
| Span / Line / Text | have | styled spans, line alignment/style, multi-line text |
| Unicode cell width | have | combining marks width 0, wide CJK width 2, control width 0 |
| Buffer set_string/span/line/style, reset, diff, snapshot | have | wide-char skip cells; snapshot rows joined by newline |
| Cell | have | symbol, fg, bg, modifier, underline, diff_option/skip storage + diff honouring, reset, snapshot copy via cell_at |
| Block borders + border types | have | plain, rounded, double, thick; corners only where both sides meet |
| Block title / alignment / padding / inner | have | multiple titles, top/bottom, per-title alignment/style, truncated to the titles area |
| Paragraph wrap (trim) / alignment / scroll / block | have | word wrap, left/center/right, vertical + horizontal scroll (wrap and center/right ignore x, as upstream) |
| Clear | have | resets cells in the area |
| Terminal (test backend) + Frame | have | frame render_block/render_paragraph/render_clear/set_string, flush diff |
| ANSI diff emitter | have | cursor moves + SGR for named/RGB/indexed colors and modifiers |
| Border symbols | have | rat_border_symbol for the four border types |
| Layout solver | partial | same weighted constraint system + strengths as upstream cassowary, solved as LP (Bland simplex); degenerate optima can pick a different vertex than kasuari, n>10 equality pairs become chains; see below |
| Layout constraints | partial | Length/Percentage/Ratio/Min/Max/Fill + signed spacing (overlap) + margin + spacers; percentage/ratio of full extent (0.30.2) |
| Style extras | partial | underline colour (Style/Cell/Buffer + widget-stored styles, SGR 58); Stylize shorthands for Style/Span/Line/Text incl. not_* forms and named-color fg/bg shorthands on all four; no widget Stylize, StyledGrapheme/&str forms, or underline-variant modifiers |
| Text extras | partial | Masked as free fns (per-codepoint, value not retained); grapheme handling simplified vs unicode-segmentation |
| Buffer extras | partial | with_lines/filled/resize (flat reflow)/merge exact; diff_len + diff_nth_* + BufferDiff iterator (rat_buffer_diff/next/x/y/cell/remaining) honour CellDiffOption Skip/AlwaysUpdate/ForcedWidth + deprecated skip; buffer clone copies full cell records incl. diff_option/skip; ansi diff emitter honours diff options (no wide-glyph invalidation shadow, unset colour compares raw) |
| Block extras | partial | bottom/multiple titles and custom border set (per-glyph, starts from preset) have; no shadow or border merging (post-0.30.2 upstream), no styled-span titles |
| Paragraph extras | partial | horizontal scroll exact (wrap/center/right ignore x); paragraph style over whole area + Text.style patched under line/span grapheme styles, as upstream; wrap edge cases simplified vs upstream WordWrapper |
| Terminal / backends | partial | test backend + ANSI emitter + crossterm + termion + termina + termwiz backends; viewport Fullscreen/Inline/Fixed, cursor set/get, SIGWINCH resize; inline autoresize/insert_before divergences below |
| Symbols sets | partial | border + scrollbar + line + bar + shade + braille (256) + half_block + pixel quadrant/sextant/octant accessors and MergeStrategy Replace/Exact/Fuzzy merge + Cell merge_symbol, differential-scene pinned; fresh-cell merge keeps the space symbol where upstream None takes the next symbol |
| Color parsing / palette | partial | Color::from_str exact (rat_color_parse, -2 on error); no palette-crate conversions |
| Frame extras | partial | render_list/table/tabs/scrollbar/gauge/line_gauge/sparkline/bar_chart/canvas/chart/fill/logo/mascot/monthly, set_cursor_position/hide_cursor; no render_widget generic |
| List | have | ListItem/ListState, highlight symbol (plain or styled Line)/style/spacing, direction, scroll_padding, stateful scrolling |
| Table | have | TableCell/Row/TableState, header/footer, widths incl. bulk widths_begin/push + getters, spacing, flex (default Start, upstream), highlight row/column/cell |
| Tabs | have | titles incl. bulk titles_begin/push/titles_end (upstream selection rule), width(), selection, styled divider Span/padding Lines, block; no width_cjk |
| Chart | partial | Axis/Dataset, scatter/line/bar/area + fill_to_y, legend 8 positions + hidden constraints, Chart::default shape (rat_chart_default), exact 0.30.2 layout; hidden-legend constraint rounding vs cassowary at .5 boundaries may differ by a cell |
| Canvas | partial | bounds, all markers, layers, labels, Points/Line/FilledLine/Rectangle/Circle/Map (data exact); paint closure becomes recorded commands copied at draw time, Circle trig is Taylor (RT6), custom wide marker spills |
| Scrollbar | partial | ScrollbarState, 4 orientations, 4 symbol sets, orientation_and_symbol, 0.30.2 thumb math (not upstream main's later flush-at-end fix); state values clamp at 1e9 |
| Sparkline | partial | SparklineBar type + bulk data_begin/push_bar, data/absent items, per-bar styles, max auto/explicit, direction, bar sets + custom glyphs, all markers incl. braille/quadrant/sextant/octant; values clamp 0..1e15 (upstream u64) |
| BarChart | partial | Bar/BarGroup, vertical+horizontal, widths/gaps, group labels, label Lines, custom bar set, bulk bars/groups, text_value, style layers; values clamp 0..1e12 |
| Gauge / LineGauge | partial | percent/ratio (doshomik64), labels with upstream rounding + inversion, unicode eighths, line sets, deprecated line_set/gauge_style kept; percent/ratio clamp instead of upstream panic |
| calendar (Monthly) | partial | Sunday-start month grid, month/weekday headers, surrounding days, CalendarEventStore + today (libc localtime), block, width/height; dates are (year, month, day) triples clamped to 1..=9999 (no Date type), first_day_of_week/week numbers are post-0.30.2 upstream and absent |
| macros | partial | real Pirbaba macros (42 = 14 x English/Banglish/Bangla) for span/line/text/row/vertical/horizontal + format/constraint constructors, differential scenes vs ratatui-macros 0.7.2; capped at 4 elements, no token-pattern (==n/==n%) or `value; count` syntax, Into conversions become *_text! forms (RT13) |
| crossterm backend + events | have | cell-diff draw byte-matched in 11 byte scenes in both NO_COLOR modes; NO_COLOR degradation exact (ESC[;m/ESC[m), SIGWINCH self-pipe Resize (pty-proven), CPR cursor get, kitty functional/media/modifier + alternate keys + state, mouse parse_cb + rxvt + back/forward extension (crossterm 0.29 drops 128+), underline SGR 58, mouse capture incl. 1015 order, /dev/tty raw mode + reader, errno surface; divergences below |
| termion backend | partial | ratatui-termion 0.1.2 draw byte-matched in 9 termion byte scenes in both NO_COLOR modes (indexed colours Gray=7/DarkGray=8/White=15, ModifierDiff remove-then-add, width-blind goto skip, trailer ESC[39m ESC[49m ESC[m, NO_COLOR suppresses non-Reset fg/bg), clear/clear_region/append_lines/cursor/scroll regions, size on fd 1 always, CPR get from /dev/tty (100 ms), alternate-screen/mouse-terminal/raw wrappers, FromTermion colour/style conversions, termion input parser (Char('\n')/Char('\t'), Ctrl letters, X10/SGR/rxvt mouse, Unsupported raw bytes); writer is fd + nijlekha *_to forms not a generic Write, NO_COLOR probed at construction (termion memoizes on first colour write), malformed CPR returns (-1,-1) not upstream's panic, raw state is the shared backend globals (one raw terminal per process), no TermRead iterators/read_line/read_passwd/async input, no DetectColors, save/restore cursor is post-0.1.2 upstream and absent; divergences below |
| termina backend | partial | ratatui-termina 0.1.0 / termina 0.3.3 draw byte-matched in 9 termina byte scenes in both NO_COLOR modes (grouped SGR fg/bg/underline-colour/modifier order, palette 0-15 collapse, underline 58:5:n / 58:2::r:g:b, estimated-parameter chunk split over 10, ModifierDiff remove-then-add, HIDDEN 8/28, trailer ESC[m, NO_COLOR ignored upstream), clear/clear_region (After ESC[0J, Before ESC[J, UntilNewLine ESC[0K)/append_lines/cursor/scroll regions (amount 1 elided, reset ESC[r), size on the backend fd with COLUMNS/LINES fallback, CPR get, alternate-screen/mouse (1000/1002/1006)/bracketed-paste (2004)/focus (1004)/raw wrappers, FromTermina colour/style conversions (style_to, modifier_from_intensity/underline/blink), termina input parser (ESC ESC one Escape, modifier mask + key kind, tilde F keys as written upstream, kitty CSI-u, SGR/X10/rxvt mouse, paste, focus, CPR, unsupported resync); writer is fd + nijlekha *_to forms not a generic termina Terminal, no event reader thread or OSC/DCS/DA response events, malformed CPR returns (-1, -1), raw state is the shared backend globals (one raw terminal per process); divergences below |
| termwiz backend | partial | ratatui-termwiz 0.1.2 / termwiz 0.23.3 draw byte-matched in 10 termwiz byte scenes in both NO_COLOR modes (stateful surface mirror, queue + flush: first-flush repaint hide/clear/CRLF lines with trailing default spaces trimmed, grouped reset ESC(B ESC[0[;1][;2][;4][;7][;5][;8]m then rapid/italic/crossed-out, palette-classic / indexed 38;5;n / RGB 38:2::r:g:b colours, cursor-absolute + show trailer; queued-change delta per cell cup + attrs + symbol with attr dedup, repaint over 3 + 1.2 * w * h queued; colour levels Mono/Sixteen/TwoFiftySix/TrueColor with RGB degraded below truecolor and no colour sequences at mono/NO_COLOR, underline colour never emitted), clear (clear_region All only, other kinds -1), append_lines no-op, cursor hide/show/set with mirror get (no CPR), surface size vs live window size/pixels, scroll regions (csr pair), title, alternate-screen/mouse (1003/1006)/bracketed-paste (2004)/raw wrappers (raw enable emits paste + mouse + modifyOtherKeys), drop sequence (cnorm, 2004l, 1006l, 1003l, modifyOtherKeys off, 1049l), FromTermwiz colour/style conversions (palette index always Indexed, modifier_from_intensity/underline/blink), termwiz input parser (plain chars no SHIFT, Ctrl letters, Alt prefix, ESC ESC as Escape + ALT, arrows/F/tilde, SGR mouse 1-based wire coordinates with release/motion/wheel button RAT_MOUSE_NONE, bracketed paste, CSI-u, modifyOtherKeys, unsupported resync); pinned xterm-256color profile with colour-level probe, writer is fd + nijlekha *_to forms not a generic termwiz Terminal, raw state is the shared backend globals (one raw terminal per process); divergences below |
| Fill widget | have | symbol + style per cell, clipping, empty symbol clears (0.30.2 behaviour; the empty-symbol panic is post-0.30.2) |
| RatatuiLogo / RatatuiMascot | partial | logo tiny/small exact; mascot art/colours/eye exact, half-block pairing; mascot clips where upstream would panic outside the buffer, wide-glyph overwrite blanks the first half |
| StatefulWidget + widget states | partial | ListState/TableState/ScrollbarState with explicit render_stateful; no generic trait |
| Flex layout modes | have | Legacy/Start/End/Center/SpaceBetween/SpaceEvenly/SpaceAround + spacers + overlap spacing + margin, Layout default Start; layout matrix exact 1820/1820 in CI 51265936972, one degenerate record's vertex flips between oracle runs (see below) |
| serde support | partial | exact upstream JSON shapes (Color Display string + legacy object parse, Modifier/Borders bitflags strings, Style skip-none/empty, geometry, Constraint/Spacing/Layout, Cell/Buffer, widget states/enums) differential-proven 103 records both roundtrip directions; Span/Line/Text shapes are a documented extension (upstream has no text serde); no palette/TestBackend serde, BorderType Quadrant unparseable, unset colour serializes as Reset (lossy) |

## Interactive backend route

RT3 (no raw-mode/key std API) is still open and no
fix is released, so the backend binds libc directly:
termios/ioctl/poll/read/write/sigaction/pipe2/open/
close/getenv/raise externs in src/ratatui/backend.prr
and events.prr, following
the shapes pirbaba-libc proved. Depending on the
pirbaba-libc package is still impossible (registry
carries no libc package; RT8 extern collisions), so
the bindings ship inside this package.

Step 8 surface and honest divergences:

- NO_COLOR: probed at backend construction (set and
  non-empty disables, crossterm semantics);
  rat_backend_set_no_color overrides. Crossterm
  memoizes on first colour command and has
  force_color_output; construction-time probe is the
  divergence. Degradation bytes are exact: SetColors
  ESC[;m, underline/reset ESC[m, tail ESC[m x3 +
  ESC[0m. scene_compare.sh proves all 39 byte scenes
  with NO_COLOR unset and NO_COLOR=1.
- SIGWINCH: sigaction with a plain onirapod handler
  installed via fn_addr (pirbaba-libc precedent; fat
  closures cannot cross to glibc, LC5), handler only
  write()s to a self-pipe, reader polls stdin + pipe
  and queues Resize with the probed size. One global
  pipe/handler per process; rat_winch_restore puts
  back the saved disposition. Pty harness resizes
  80x24 -> 60x20 and asserts the footer redraw at
  row 20 with no poll-timeout size re-check in the
  demo, so the signal path is what is proven.
- Cursor get: rat_cursor_position writes ESC[6n,
  waits in 10 ms slices up to the timeout, queues
  non-CPR events in an 8-slot reader ring. CPR is
  RAT_EVENT_CURSOR_POSITION (crossterm keeps it
  internal); ESC[1;5R reads as CPR, ESC[;5R as F3,
  bare ESC[R drops, matching crossterm's direction.
- Viewport: Fullscreen/Inline/Fixed constructors
  (test + crossterm), frame area = viewport, draw
  hides or shows+moves the cursor after the diff.
  Fixed draw is byte-scene proven vs the oracle.
  Inline construction appends bare newlines like
  upstream but takes the cursor row as an argument
  (pass rat_cursor_position's y; upstream queries
  internally). Inline autoresize keeps the row
  (upstream re-queries the cursor and appends);
  insert_before uses the upstream scroll-region
  byte form, while ratatui 0.30.2 without the
  scrolling-regions feature used a move/clear
  fallback whose bytes are not oracle-verified.
  Fixed clear shapes are likewise not oracle-verified
  for 0.30.2. Both are case-pinned as implemented.
- Underline colour: Style/Cell/Buffer field, patch
  semantics, SGR 58 emission in crossterm order,
  byte-scene proven. Widget-stored styles carry it
  (and sub_modifier) in a packed style word
  (add/sub/underline), so no widget drops either.
- Kitty: functional/media/modifier key codes,
  forced modifier bits, alternate shifted keys,
  keypad/caps/num state bits, unmapped PUA as Char,
  invalid codepoints dropped. Plain-byte table
  follows crossterm (LF = Ctrl+J, BS = Ctrl+H,
  0x1c..0x1f = Ctrl+4..7); Latin-1 uppercase carries
  SHIFT (crossterm: full Unicode is_uppercase).
  modifyOtherKeys is kept as an extension (crossterm
  drops it). Mouse back/forward (128/129) is an
  extension: crossterm 0.29 has no such buttons.
- /dev/tty: rat_raw_mode_enable_tty and
  rat_event_reader_new_tty open O_RDWR|O_CLOEXEC;
  errno via rat_errno/rat_set_errno and
  rat_event_reader_errno (last poll/read error).

Step 13 termion surface and honest divergences:

- Draw is the published ratatui-termion 0.1.2 form,
  not later upstream main: per-call fg/bg/modifier
  caches, width-blind goto skip (a cell after a wide
  glyph always gets a Goto), underline colour and
  HIDDEN emit nothing, trailer ESC[39m ESC[49m
  ESC[m even for an empty diff. The emitted set is
  the buffer diff iterator's (skip / AlwaysUpdate /
  ForcedWidth honoured), as upstream Terminal hands
  Backend::draw. Save/restore cursor and the
  width-aware skip are post-0.1.2 and not copied.
- NO_COLOR: termion suppresses every non-Reset
  fg/bg sequence and still emits Reset and style;
  probed at construction here (termion memoizes on
  first colour write), rat_termion_set_no_color
  overrides. Byte-scene proven in both modes.
- Size probes fd 1 always, even for a backend on
  another fd (upstream quirk kept); strict size
  returns 0x0 on probe failure (upstream errors),
  Terminal glue falls back 80x24 like the crossterm
  glue. Cursor get writes ESC[6n to the backend fd
  and reads /dev/tty with a 100 ms timeout;
  malformed replies return (-1, -1) where upstream
  panics, and pending input before the reply is
  discarded as upstream discards it.
- Wrappers: alternate screen ESC[?1049h/l and
  mouse terminal 1000/1002/1015/1006 (exact reverse
  on leave, no 1003) as *_to sequence forms; raw
  mode is cfmakeraw on a chosen fd sharing the
  backend module's saved-termios globals, so one
  raw terminal per process (upstream wrappers each
  own their saved state) and RT7 still blocks
  prebuilt shipping. No new extern symbols (RT8
  surface unchanged).
- Input: termion event shapes parsed into the
  shared Event model (Char('\n')/Char('\t') not
  Enter/Tab, Ctrl letters as Char + CONTROL,
  X10/SGR/rxvt mouse, modifier mouse bits and
  unknown sequences as RAT_EVENT_UNSUPPORTED with
  raw bytes). No TermRead iterators, read_line,
  read_passwd or async input; the interactive demo
  in termion mode still reads keys through the
  crossterm-shaped reader, which also supplies the
  SIGWINCH resize termion has no event for.

Step 14 termina surface and honest divergences:

- Draw is the ratatui-termina 0.1.0 form: per-call
  fg/bg/underline-colour/modifier caches,
  width-blind goto skip (a cell after a wide glyph
  always gets a Goto), one grouped SGR sequence per
  changed cell in fg, bg, underline colour, modifier
  order, trailer ESC[m even for an empty diff. The
  emitted set is the buffer diff iterator's (skip /
  AlwaysUpdate / ForcedWidth honoured), as upstream
  Terminal hands Backend::draw. Palette 0-15
  collapse to the classic codes (including via
  Indexed), underline colour is always the colon
  form, and the grouped sequence chunk-splits on
  the estimated parameter count over 10 (named
  colours estimate 3, underline truecolor 6), all
  byte-scene proven.
- NO_COLOR: the upstream backend never consults it
  (only termina's Stylized convenience type does,
  and even there Sgr::Attributes entries are not
  filtered), so both NO_COLOR differential modes
  expect identical bytes and there is no
  set_no_color override.
- Size probes the backend fd (not fd 1 always,
  unlike termion), falling back to COLUMNS/LINES
  and then 0x0 where upstream errors; Terminal glue
  falls back like the crossterm glue. Cursor get
  writes ESC[6n and reads the CPR reply; malformed
  or zero replies return (-1, -1).
- Wrappers: alternate screen ESC[?1049h/l, mouse
  1000/1002/1006 (no 1003, no 1015), bracketed
  paste 2004 and focus tracking 1004 as *_to
  sequence forms, disable in exact reverse; raw
  mode is cfmakeraw on a chosen fd sharing the
  backend module's saved-termios globals, so one
  raw terminal per process and RT7 still blocks
  prebuilt shipping.
- Input: termina event shapes parsed into the
  shared Event model. Upstream quirks kept: ESC ESC
  is one Escape, the tilde F-key table as written
  (28~/29~ read as F13/F14, 31~..34~ as F14..F17),
  modified F3 via CSI 1;2R reads as CPR, SGR mouse
  release/drag keep the button, caps/num lock mask
  bits land in state in the tilde/kitty forms and
  are dropped in the modifier form. Unsupported sequences
  (modifyOtherKeys, unknown tilde keys) read as
  RAT_EVENT_UNSUPPORTED and parsing resyncs, where
  upstream discards malformed input silently; the
  upstream parser's unknown CSI ?/> wedge and its
  OSC/DCS/DA/kitty-flags response events are not
  copied. No event reader thread: the interactive
  demo in termina mode still reads keys through the
  crossterm-shaped reader, which also supplies the
  SIGWINCH resize (upstream resize likewise comes
  from SIGWINCH, not the parser).

Step 15 termwiz surface and honest divergences:

- Profile is pinned to xterm-256color with a
  colour-level probe (Mono / Sixteen / TwoFiftySix /
  TrueColor, settable per backend); there is no
  terminfo database lookup and no other terminal
  profile. NO_COLOR reads as mono. RGB degrades to
  the default colour sequences (ESC[39m / ESC[49m)
  below truecolor instead of a nearest-palette
  approximation, mono emits no colour sequences at
  all (modifiers still group), and underline colour
  is never emitted.
- The backend is a stateful surface mirror with
  queue + flush, unlike the stateless diff emitters:
  draw_to queues the buffer diff into the surface
  and appends nothing, flush_to emits. The first
  flush repaints (hide, clear, CRLF-separated lines,
  trailing default spaces trimmed, grouped reset
  ESC(B ESC[0[;1][;2][;4][;7][;5][;8]m with rapid /
  italic / crossed-out after the group, cursor
  absolute at the end, show ESC[?12l ESC[?25h when
  visible); later flushes replay queued changes as
  a delta (per cell cup + attrs + symbol, cup before
  attr bytes, attr dedup), repainting instead when
  the queue exceeds 3 + 1.2 * w * h. Resize
  autoresizes the surface mirror and repaints.
- clear_region accepts All only; AfterCursor,
  BeforeCursor, CurrentLine and UntilNewLine return
  -1 and queue nothing. append_lines is a no-op
  returning 0. Cursor get reads the surface mirror;
  no CPR query is ever written. size() is the
  surface size (stale until resize/autoresize),
  while window_size / window_pixels probe live.
- Scroll regions emit the csr pair
  ESC[{start+1};{end}r + ESC[{amount}S/T +
  ESC[1;{rows}r in the delta flush. Mouse capture
  is 1003/1006 (no 1000/1002/1015), bracketed paste
  is 2004 with the raw paste text surfaced, and raw
  enable emits paste + mouse + modifyOtherKeys.
  Drop is cnorm + 2004l + 1006l + 1003l +
  ESC[>4;0m + 1049l. Title queues and rides the
  repaint flush.
- Input: termwiz event shapes parsed into the
  shared Event model. Upstream quirks kept: plain
  chars carry no SHIFT (uppercase included), ESC +
  key is Alt, ESC ESC is Escape with ALT, SGR mouse
  coordinates stay 1-based wire coordinates and
  release/motion/wheel carry RAT_MOUSE_NONE, CSI-u and modifyOtherKeys
  both parse. Unsupported sequences read as
  RAT_EVENT_UNSUPPORTED and parsing resyncs. No
  resize event from the parser; the interactive
  demo in termwiz mode still reads keys through the
  crossterm-shaped reader, which supplies the
  SIGWINCH resize.
- Writer is fd + nijlekha *_to forms, not a generic
  termwiz Terminal/Write; raw state is the shared
  backend globals, so one raw terminal per process
  and RT7 still blocks prebuilt shipping.

## Layout solver divergence

Upstream ratatui-core 0.1.2 builds a cassowary system
over boundary positions v0..v(2n+1) (spacers and
segments alternating) with a strength hierarchy, and
kasuari minimises the strength-weighted sum of
constraint errors. This package builds the same
system — same configure order and spacer/flex rules,
strengths scaled by 1e-6 with the REQUIRED-derived
spacer tier (equality/min/fixed) kept above the
STRONG-derived Min/Max tier, as kasuari's symbolic
hierarchy orders them — and solves the same objective
as a linear program with a Bland-rule dictionary
simplex. Degenerate optima are tie-broken by a small
epsilon on every error weight except the last
segment's own constraints, so Legacy excess/shrink
lands on the last segment. Positions round half away
from zero, as upstream. Layout default flex is Start.

Measured verdict (Step 7, Pirbaba 0.13.1): first push
fc6aa4d CI 51263521498 red (matrix 419/1820); fix
round 7dfe928 CI 51263796960 red (978/1820);
boundary-indexing + Start-default + empty-spacer
round cf21e7e CI 51264547051 red (1784/1820, cases
1703/1725, scenes 61/61); degenerate tie-break rounds
fad4453 (1748/1820) and 3067915 (1819/1820, cases
job green); final code head 432e6bd, docs head
52654c1, CI 51265936972 both jobs green: cases
1725/1725, run_tests 27/27, scenes 61/61, bytes
6/6, layout matrix 1820/1820, pty harness PASS.
No matrix class is excluded.

One degenerate record (f0-fam34 seq 137, Legacy
Length(3)+Min(4)+Length(1)+Min(4) in extent 10) has
two optimal vertices with equal strength-weighted
error: 1/4/1/4 and 2/4/0/4 (Length error 2 either
way, Min constraints exact). The oracle itself flips
between them across CI runs (1/4/1/4 in CI
51264547051, 51265016130, 51265386568 and
51265936972; 2/4/0/4 in CI 51265585853 both
attempts), consistent with kasuari hash-order pivot
nondeterminism. This solver returns 1/4/1/4, so a
rerun can show 1819/1820 on that record alone; the
matrix is not weakened to hide it.

Other known divergence:

- More than 10 constraints: all-pairs spacer/fill
  equality constraints become adjacent-pair chains
  (same feasible set; objective differs only where
  equality itself must be violated).

Table column widths use the same solver with the
table flex mode (default Start, as upstream), and
calendar Monthly headers use the real vertical
[Length, Length, Fill] split.

## Snapshot format

Buffer snapshots concatenate cell symbols per row,
joined by newline, no trailing newline, trailing
spaces kept. A cell hidden behind a wide character
contributes nothing. Upstream does not store an empty
symbol there (the cell is reset, so `symbol()` returns
a space), so the oracle applies the same width-based
skipping upstream's own buffer view uses; the compared
bytes are the visual rows on both sides.
