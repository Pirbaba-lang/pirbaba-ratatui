# Parity vs ratatui 0.30.2

Honest matrix for Step 6 (core + List/Table/Tabs/
Scrollbar/Gauge/LineGauge/Sparkline/BarChart/Canvas/
Chart/Fill/RatatuiLogo/RatatuiMascot/calendar Monthly
+ crossterm backend/events), measured against
upstream ratatui 0.30.2. "Have" means implemented and
covered by the counted cases (tests/cases) and/or the
61 differential buffer scenes + 6 byte scenes
(tools/scenes vs tools/oracle, real ratatui 0.30.2,
byte-for-byte in CI), plus the pty end-to-end proof
(tools/pty-harness). "Partial" means present but
narrower than upstream. "Missing" means not
implemented; later steps may add it.

Counts: **18 have, 23 partial, 4 missing** (45 rows).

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
| Cell | have | symbol, fg, bg, modifier, reset, snapshot copy via cell_at |
| Block borders + border types | have | plain, rounded, double, thick; corners only where both sides meet |
| Block title / alignment / padding / inner | have | single top title, truncated to the titles area |
| Paragraph wrap (trim) / alignment / scroll / block | have | word wrap, left/center/right, vertical scroll |
| Clear | have | resets cells in the area |
| Terminal (test backend) + Frame | have | frame render_block/render_paragraph/render_clear/set_string, flush diff |
| ANSI diff emitter | have | cursor moves + SGR for named/RGB/indexed colors and modifiers |
| Border symbols | have | rat_border_symbol for the four border types |
| Layout solver | partial | deterministic documented solver, NOT upstream cassowary; see below |
| Layout constraints | partial | Length/Percentage/Ratio/Min/Max/Fill + spacing present, semantics diverge outside unambiguous sets |
| Style extras | partial | no underline color, no Stylize shorthand helpers |
| Text extras | partial | no Masked; grapheme handling simplified vs unicode-segmentation |
| Buffer extras | partial | no with_lines/filled/resize/merge; diff is a count, not an iterator |
| Block extras | partial | no bottom/multiple titles, no shadow, no custom border set, no border merging |
| Paragraph extras | partial | no horizontal scroll; wrap edge cases simplified vs upstream WordWrapper |
| Terminal / backends | partial | test backend + ANSI emitter + crossterm backend (raw mode, alt screen, mouse/paste/focus, ioctl size, autoresize, cursor set); no viewport, no cursor get, resize by poll-timeout size re-check (no SIGWINCH) |
| Symbols sets | partial | border + scrollbar + line + bar sets and marker tables; no shade set |
| Color parsing / palette | partial | no FromStr color parsing, no palette-crate conversions |
| Frame extras | partial | render_list/table/tabs/scrollbar/gauge/line_gauge/sparkline/bar_chart/canvas/chart/fill/logo/mascot/monthly; no cursor positioning |
| List | have | ListItem/ListState, highlight symbol/style/spacing, direction, scroll_padding, stateful scrolling; symbol is plain text, not a styled Line |
| Table | partial | TableCell/Row/TableState, header/footer, widths, spacing, highlight row/column/cell; no flex/scroll_padding, solver divergence on undistributed space |
| Tabs | partial | titles (styled via Line), selection, divider/padding, block; divider/padding unstyled, no bulk titles()/width() |
| Chart | partial | Axis/Dataset, scatter/line/bar/area + fill_to_y, legend 8 positions + hidden constraints, exact 0.30.2 layout; no Chart::default shape, hidden-legend constraint rounding vs cassowary at .5 boundaries may differ by a cell |
| Canvas | partial | bounds, all markers, layers, labels, Points/Line/FilledLine/Rectangle/Circle/Map (data exact); paint closure becomes recorded commands copied at draw time, Circle trig is Taylor (RT6), custom wide marker spills |
| Scrollbar | partial | ScrollbarState, 4 orientations, 4 symbol sets, 0.30.2 thumb math (not upstream main's later flush-at-end fix); state values clamp at 1e9, no orientation_and_symbol |
| Sparkline | partial | data/absent items, per-bar styles, max auto/explicit, direction, bar sets + custom glyphs, all markers incl. braille/quadrant/sextant/octant; values clamp 0..1e15 (upstream u64), no SparklineBar type |
| BarChart | partial | Bar/BarGroup, vertical+horizontal, widths/gaps, group labels, text_value, style layers; plain-text labels (no span styling), no custom bar set, values clamp 0..1e12 |
| Gauge / LineGauge | partial | percent/ratio (doshomik64), labels with upstream rounding + inversion, unicode eighths, line sets, deprecated line_set/gauge_style kept; percent/ratio clamp instead of upstream panic |
| calendar (Monthly) | partial | Sunday-start month grid, month/weekday headers, surrounding days, CalendarEventStore + today (libc localtime), block, width/height; dates are (year, month, day) triples clamped to 1..=9999 (no Date type), first_day_of_week/week numbers are post-0.30.2 upstream and absent, stored styles lose sub_modifier |
| macros | missing | later step |
| crossterm backend + events | partial | cell-diff draw byte-matched in 6 byte scenes; key/mouse/paste/focus parser + stdin poll/read; NO_COLOR not honoured, no SIGWINCH resize event, kitty functional keys map to RAT_KEY_NULL, no underline colour |
| termion / termwiz / termina backends | missing | later step |
| Fill widget | have | symbol + style per cell, clipping, empty symbol clears (0.30.2 behaviour; the empty-symbol panic is post-0.30.2) |
| RatatuiLogo / RatatuiMascot | partial | logo tiny/small exact; mascot art/colours/eye exact, half-block pairing; mascot clips where upstream would panic outside the buffer, wide-glyph overwrite blanks the first half |
| StatefulWidget + widget states | partial | ListState/TableState/ScrollbarState with explicit render_stateful; no generic trait |
| Flex layout modes | missing | upstream Flex (Start/Center/End/SpaceBetween/...) not implemented |
| serde support | missing | no serialization of style/color/buffer types |

## Interactive backend route

RT3 (no raw-mode/key std API) is still open and no
fix is released, so Step 5 binds libc directly:
termios/ioctl/poll/read/write externs in src/lib.prr,
following the shapes pirbaba-libc proved (fixed-arity
ioctl, winsize row/col at bytes 0/2, termios 60
bytes). Depending on the pirbaba-libc package was
tried first: the registry carries no libc package
(only clap/gui at Step 5 time), so the bindings ship
inside this package instead. That choice has a cost
recorded as RT8: extern names are global, so a
consumer of both this package and pirbaba-libc gets
colliding declarations. Resize has no SIGWINCH
surface; rat_terminal_autoresize re-checks the ioctl
size, and the interactive example calls it on poll
timeout. NO_COLOR is not honoured (crossterm
degrades colour commands to ESC[m under it);
scene_compare.sh unsets it so byte scenes are
environment-independent.

## Layout solver divergence

Upstream solves layouts with a cassowary constraint
solver, so mixed constraint sets (for example
`[Min(20), Percentage(50), Percentage(50)]`) can land
anywhere in a range of valid solutions. This package
uses a documented deterministic solver instead (see
docs/API.md): base sizes per constraint, extra space
to weighted Fill entries (or the last entry), shrink
from last to first respecting Min floors. It matches
upstream on unambiguous sets — Length+Fill,
Percentage splits that sum to 100, exact ratios — and
the differential scenes only use those. Exotic mixes
will differ from upstream; that is a known, accepted
divergence, not a bug to chase scene by scene. The
same solver drives Table column widths, where extra
space goes to the Fill/last column instead of staying
undistributed as upstream Flex::Start leaves it.

## Snapshot format

Buffer snapshots concatenate cell symbols per row,
joined by newline, no trailing newline, trailing
spaces kept. A cell hidden behind a wide character
contributes nothing. Upstream does not store an empty
symbol there (the cell is reset, so `symbol()` returns
a space), so the oracle applies the same width-based
skipping upstream's own buffer view uses; the compared
bytes are the visual rows on both sides.
