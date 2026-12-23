# API reference

pirbaba-ratatui 0.16.0, mirroring ratatui 0.30.2 core
(including Flex layout) and the
List/Table/Tabs/Scrollbar/Gauge/LineGauge/
Sparkline/BarChart/Canvas/Chart/Fill/RatatuiLogo/
RatatuiMascot/calendar Monthly widgets plus the
crossterm backend and events, serde JSON, macros and
the termion, termina and termwiz backends.
Import with `byabohar ratatui;` (plus `alloc`, `io`,
`string` as usual). Types are handle structs with
upstream English names; constructors and entry points
are `rat_*` free functions. Every `rat_*` free function
also has a Banglish alias (for example `rat_rect_notun`
for `rat_rect_new`), and a Bangla alias where the
identifier is legal. All counts and coordinates are
`songkhya`; booleans are `bul` (`sotto`/`mittha`).
String outputs use the nijlekha out-parameter pattern:
the caller creates `nijlekha_notun()` +
`nijlekha_shuru(&bodlano s)`, then the function appends
to it (clear it first with `nijlekha_khali` when
reusing).

## Constants

- Direction: `RAT_DIR_VERTICAL` (0), `RAT_DIR_HORIZONTAL` (1)
- Alignment: `RAT_ALIGN_LEFT` (0), `RAT_ALIGN_CENTER` (1),
  `RAT_ALIGN_RIGHT` (2)
- Constraint kinds: `RAT_CON_LENGTH`, `RAT_CON_PERCENTAGE`,
  `RAT_CON_RATIO`, `RAT_CON_MIN`, `RAT_CON_MAX`, `RAT_CON_FILL`
- Flex modes: `RAT_FLEX_LEGACY` (0),
  `RAT_FLEX_START` (1, Layout and Table default),
  `RAT_FLEX_END` (2),
  `RAT_FLEX_CENTER` (3), `RAT_FLEX_SPACE_BETWEEN` (4),
  `RAT_FLEX_SPACE_EVENLY` (5), `RAT_FLEX_SPACE_AROUND` (6);
  trilingual names (`rat_flex_shuru`, `রাট_ফ্লেক্স_শুরু`, ...)
- Color kinds: `RAT_COLOR_RESET`, `RAT_COLOR_BLACK`,
  `RAT_COLOR_RED`, `RAT_COLOR_GREEN`, `RAT_COLOR_YELLOW`,
  `RAT_COLOR_BLUE`, `RAT_COLOR_MAGENTA`, `RAT_COLOR_CYAN`,
  `RAT_COLOR_GRAY`, `RAT_COLOR_DARKGRAY`,
  `RAT_COLOR_LIGHTRED`, `RAT_COLOR_LIGHTGREEN`,
  `RAT_COLOR_LIGHTYELLOW`, `RAT_COLOR_LIGHTBLUE`,
  `RAT_COLOR_LIGHTMAGENTA`, `RAT_COLOR_LIGHTCYAN`,
  `RAT_COLOR_WHITE`, `RAT_COLOR_RGB`, `RAT_COLOR_INDEXED`
- Modifier bits: `RAT_MOD_BOLD`, `RAT_MOD_DIM`,
  `RAT_MOD_ITALIC`, `RAT_MOD_UNDERLINED`,
  `RAT_MOD_SLOW_BLINK`, `RAT_MOD_RAPID_BLINK`,
  `RAT_MOD_REVERSED`, `RAT_MOD_HIDDEN`,
  `RAT_MOD_CROSSED_OUT`
- Border bits: `RAT_BORDER_NONE`, `RAT_BORDER_TOP`,
  `RAT_BORDER_RIGHT`, `RAT_BORDER_BOTTOM`,
  `RAT_BORDER_LEFT`, `RAT_BORDER_ALL`
- Border types: `RAT_BORDER_TYPE_PLAIN`,
  `RAT_BORDER_TYPE_ROUNDED`, `RAT_BORDER_TYPE_DOUBLE`,
  `RAT_BORDER_TYPE_THICK`
- List direction: `RAT_LIST_TOP_TO_BOTTOM` (0),
  `RAT_LIST_BOTTOM_TO_TOP` (1)
- Highlight spacing (List and Table):
  `RAT_HIGHLIGHT_SPACING_ALWAYS` (0),
  `RAT_HIGHLIGHT_SPACING_WHEN_SELECTED` (1, default),
  `RAT_HIGHLIGHT_SPACING_NEVER` (2)
- Selection mode: `RAT_SELECTION_CLAMP` (0, default),
  `RAT_SELECTION_WRAP` (1)
- Scrollbar orientation: `RAT_SCROLLBAR_VERTICAL_RIGHT`
  (0), `RAT_SCROLLBAR_VERTICAL_LEFT` (1),
  `RAT_SCROLLBAR_HORIZONTAL_BOTTOM` (2),
  `RAT_SCROLLBAR_HORIZONTAL_TOP` (3)
- Scrollbar symbol sets:
  `RAT_SCROLLBAR_SET_DOUBLE_VERTICAL` (0),
  `RAT_SCROLLBAR_SET_DOUBLE_HORIZONTAL` (1),
  `RAT_SCROLLBAR_SET_VERTICAL` (2),
  `RAT_SCROLLBAR_SET_HORIZONTAL` (3)
- Line symbol sets (LineGauge): `RAT_LINE_SET_NORMAL`
  (0, default), `RAT_LINE_SET_ROUNDED` (1),
  `RAT_LINE_SET_DOUBLE` (2), `RAT_LINE_SET_THICK` (3),
  plus six dashed variants (4-9)
- Sparkline direction: `RAT_SPARKLINE_LEFT_TO_RIGHT`
  (0, default), `RAT_SPARKLINE_RIGHT_TO_LEFT` (1)
- Bar symbol sets (Sparkline/BarChart):
  `RAT_BAR_SET_NINE_LEVELS` (0, default),
  `RAT_BAR_SET_THREE_LEVELS` (1), `RAT_BAR_SET_CUSTOM`
  (2, Sparkline custom glyphs only)
- Logo sizes: `RAT_LOGO_TINY` (0, default, 15x2),
  `RAT_LOGO_SMALL` (1, 27x2)
- Mascot eye: `RAT_MASCOT_EYE_DEFAULT` (0),
  `RAT_MASCOT_EYE_RED` (1)
- Marker kinds (Sparkline): `RAT_MARKER_DOT` (0),
  `RAT_MARKER_BLOCK` (1), `RAT_MARKER_BAR` (2, Sparkline
  default), `RAT_MARKER_BRAILLE` (3),
  `RAT_MARKER_HALF_BLOCK` (4), `RAT_MARKER_QUADRANT` (5),
  `RAT_MARKER_SEXTANT` (6), `RAT_MARKER_OCTANT` (7),
  `RAT_MARKER_CUSTOM` (8)
- Border symbol positions: `RAT_SYM_TOP_LEFT`,
  `RAT_SYM_TOP_RIGHT`, `RAT_SYM_BOTTOM_LEFT`,
  `RAT_SYM_BOTTOM_RIGHT`, `RAT_SYM_HORIZONTAL`,
  `RAT_SYM_VERTICAL`, plus per-side
  `RAT_SYM_VERTICAL_LEFT` (6), `RAT_SYM_VERTICAL_RIGHT`
  (7), `RAT_SYM_HORIZONTAL_TOP` (8),
  `RAT_SYM_HORIZONTAL_BOTTOM` (9)
- Shade symbol levels: `RAT_SYM_SHADE_EMPTY` (0),
  `RAT_SYM_SHADE_LIGHT` (1), `RAT_SYM_SHADE_MEDIUM`
  (2), `RAT_SYM_SHADE_DARK` (3), `RAT_SYM_SHADE_FULL`
  (4)
- Block title positions: `RAT_TITLE_TOP` (0),
  `RAT_TITLE_BOTTOM` (1); custom border set kind
  `RAT_BORDER_TYPE_CUSTOM` (4, set only by
  `border_set_glyph`; passing it to `border_type` is
  rejected). Each with Banglish + Bangla spellings.

## Color

A color is one `songkhya`. Named colors encode as their
kind (0..16); RGB and indexed colors pack their payload.

- `rat_color_named(kind) -> songkhya`
- `rat_color_rgb(r, g, b) -> songkhya`
- `rat_color_indexed(i) -> songkhya`
- `rat_color_kind(c)`, `rat_color_r(c)`, `rat_color_g(c)`,
  `rat_color_b(c)`, `rat_color_index(c)`
- `rat_color_parse(&lekha) -> songkhya`: upstream
  `Color::from_str`; named colors (case-insensitive,
  spaces/`-`/`_` ignored, bright/grey/silver aliases),
  `#RRGGBB`, indexed `0`..`255`; `-2` when upstream
  would reject the string (distinct from unset `-1`).
  `rat_color_parse_ok(&lekha) -> bul` is the boolean
  form. `rgb(1,2,3)` and CSS names are rejected, as
  upstream.

Unset fg/bg in a Style or Cell is `-1`, distinct from
`RAT_COLOR_RESET` (0).

## Geometry

- `rat_rect_new(x, y, w, h) -> Rect`; methods `x()`,
  `y()`, `width()`, `height()`, `area()`, `right()`
  (first column outside), `bottom()` (first row
  outside), `is_empty() -> bul`, `contains(px, py) -> bul`,
  `inner(horizontal_margin, vertical_margin) -> Rect`,
  `intersection(&Rect) -> Rect`, `union(&Rect) -> Rect`
- `rat_position_new(x, y) -> Position`; `x()`, `y()`
- `rat_size_new(w, h) -> Size`; `width()`, `height()`, `area()`
- `rat_margin_new(horizontal, vertical) -> Margin`;
  `horizontal()`, `vertical()`

## Layout

- `rat_layout_new(direction) -> Layout`
- Methods: `direction()`, `spacing()`,
  `set_spacing(n)` (signed; negative overlaps segments,
  upstream `Spacing::Overlap`), `flex()`,
  `set_flex(mode)` (default `RAT_FLEX_START`, unknown
  modes normalise to Legacy), `margin_horizontal()`,
  `margin_vertical()`, `set_margin(h, v)`,
  `add_length(n)`, `add_percentage(n)`,
  `add_ratio(num, den)`, `add_min(n)`, `add_max(n)`,
  `add_fill(n)` (each `add_*` returns the new constraint
  count), `constraint_count()`, `split(&Rect) -> count`,
  `rect_at(i) -> Rect`, `spacer_count()`,
  `spacer_at(i) -> Rect` (n+1 spacers around the
  segments, upstream `split_with_spacers`)

Solver: the same weighted constraint system upstream
ratatui-core 0.1.2 builds for its cassowary solver
(boundary positions, spacers, flex rules, strength
hierarchy: spacer equality/min/fixed strongest, then
Min>=/Max<=, Length, Percentage, Ratio, Min==/Max==,
Fill/Min grow, spacer grow, all-segment-equal
weakest), solved as a linear program minimising the
strength-weighted constraint error (kasuari's
objective) with a Bland-rule simplex. Percentage/Ratio
are proportions of the full extent, spacing included
(0.30.2 semantics). Positions round half away from
zero. Zero constraints give one spacer: full area for
Center/SpaceEvenly/SpaceAround, empty at the start
otherwise. Degenerate optima are tie-broken toward
the last segment absorbing Legacy excess/shrink; one
matrix record's vertex flips between oracle runs
(see docs/PARITY.md). For more than 10 constraints the
all-pairs spacer/fill equality constraints become
adjacent-pair chains.

## Style

- `rat_style_new() -> Style` (fg/bg unset, no modifiers)
- Methods mutate in place and return 1: `fg(color)`,
  `bg(color)`, `add_modifier(bits)`, `sub_modifier(bits)`
- `patch(&Style) -> Style` returns a new style: the
  other style wins where it sets fg/bg, its added
  modifiers are added, its subtracted modifiers removed
- `has_fg() -> bul`, `has_bg() -> bul`, `fg_color()`,
  `bg_color()` (-1 when unset), `modifier()`
- Stylize shorthands (copy-returning, original
  unchanged): `rat_style_fg/bg/reset/add_modifier/
  remove_modifier/bold/dim/italic/underlined/
  slow_blink/rapid_blink/reversed/hidden/crossed_out
  (&Style, ...) -> Style`, and the same set as
  `rat_span_*`, `rat_line_*`, `rat_text_*`. Span also
  has named-color shorthands `rat_span_red`,
  `rat_span_on_blue`, ... (sixteen colors, fg and
  `on_` bg). Line/Text shorthands set the line/text
  style, not the inner spans.

## Text

- `rat_span_new(&lekha) -> Span`,
  `rat_span_styled(&lekha, &Style) -> Span`; methods
  `width()`, `content(&bodlano nijlekha) -> bul`,
  `style() -> Style`
- `rat_line_new() -> Line`, `rat_line_from(&lekha) -> Line`;
  methods `push_span(&Span) -> count`, `span_count()`,
  `span_at(i) -> Span`, `width()`, `set_alignment(a)`,
  `alignment()`, `style() -> Style`, `set_style(&Style)`
- `rat_text_new() -> Text`,
  `rat_text_from(&lekha) -> Text` (splits on newline);
  methods `push_line(&Line) -> count`, `line_count()`,
  `line_at(i) -> Line`, `width()`, `height()`
- `rat_char_width(cp) -> songkhya`: 0 for combining /
  zero-width / control codepoints, 2 for wide CJK
  ranges, 1 otherwise
- `rat_str_width(&lekha) -> songkhya`: UTF-8 decoded
  cell width; an invalid byte counts 1 and advances 1
- `rat_text_style(&Text) -> Style`,
  `rat_text_set_style(&bodlano Text, &Style)` (stored
  and readable; the Paragraph renderer does not yet
  apply it to the whole area)
- Masked: `rat_masked_value(value, mask,
  &bodlano nijlekha) -> bul`, `rat_masked_width`,
  `rat_masked_span(value, mask) -> Span`,
  `rat_masked_text(value, mask) -> Text`. The mask is
  the first codepoint of `mask` (`*` when empty);
  the masked form repeats it once per codepoint of
  `value`; the original value is not retained.

## Buffer and Cell

- `rat_buffer_new(&Rect) -> Buffer`,
  `rat_buffer_empty(w, h) -> Buffer` (area at 0,0)
- Methods: `area() -> Rect`, `width()`, `height()`,
  `cell_symbol(x, y, &bodlano nijlekha) -> bul`,
  `cell_fg(x, y)`, `cell_bg(x, y)`, `cell_modifier(x, y)`,
  `cell_at(x, y) -> Cell` (snapshot copy)
- `set_string(x, y, &lekha, &Style) -> next x`: clipped
  at the right edge; a wide character leaves a skip
  cell (symbol `""`) behind it, style applied
- `set_span(x, y, &Span) -> next x`,
  `set_line(x, y, &Line) -> next x` (no alignment,
  starts at x)
- `set_style(&Rect, &Style)`, `reset()`
- `diff_count(&Buffer) -> songkhya`: differing cells
  between self and other
- `snapshot(&bodlano nijlekha) -> bul`: rows joined by
  newline, each row the concatenation of cell symbols,
  skip cells contribute nothing, no trailing newline,
  trailing spaces kept
- `rat_cell_new() -> Cell`; methods `symbol(out) -> bul`,
  `set_symbol(&lekha)`, `fg()`, `bg()`, `modifier()`,
  `reset()`
- `rat_border_symbol(border_type, position, &bodlano nijlekha) -> bul`
  (per-side positions 6-9 read the preset side glyph)
- `rat_buffer_with_lines(&Text) -> Buffer`: height =
  line count, width = widest line, area at (0,0)
- `rat_buffer_filled(&Rect, &Cell) -> Buffer`: every
  cell a copy of the given cell
- `rat_buffer_resize(&bodlano Buffer, &Rect) -> 1`:
  upstream flat truncate/extend; a width change
  reflows cells row-major, it is not a top-left crop
- `rat_buffer_merge(&bodlano Buffer, &Buffer) -> 1`:
  area becomes the union; other's cells (including
  reset cells) overwrite
- `rat_buffer_diff_len(prev, next)`,
  `rat_buffer_diff_nth_x/y(prev, next, n)` (-1 out of
  range), `rat_buffer_diff_nth_cell(prev, next, n)
  -> Cell`: upstream-shaped diff updates (skip cells
  never emitted, wide-glyph invalidation, unset ==
  Reset). `diff_count` remains the symmetric
  union-area count.
- `rat_symbol_shade(level, &bodlano nijlekha) -> bul`:
  shade glyph for level 0..4, appends nothing and
  returns mittha out of range

## Widgets

Block:

- `rat_block_new() -> Block`
- Builder-style setters (mutate, return 1):
  `borders(bits)`, `border_type(t)`,
  `title_alignment(a)` (default alignment),
  `title_position(RAT_TITLE_TOP|RAT_TITLE_BOTTOM)`
  (default position; unknown values return 0,
  unchanged), `padding(left, right, top, bottom)`,
  `style(&Style)`, `border_style(&Style)`,
  `title_style(&Style)` (all titles)
- `title(&lekha) -> count` appends a title at the
  default position/alignment; `title_top` /
  `title_bottom` pin the row; `title_aligned(&lekha, a)`
  / `title_top_aligned` / `title_bottom_aligned` give
  a title its own alignment (upstream aligned Line);
  `title_styled(&lekha, &Style)` / `title_top_styled`
  / `title_bottom_styled` give it its own style,
  patched over `title_style`; `title_count()`
- `border_set_glyph(position, &lekha)`: custom border
  set one glyph per call (RAT_SYM_* corner/per-side
  positions; RAT_SYM_HORIZONTAL/VERTICAL set both
  sides); first call starts from the current preset;
  `border_type(preset)` overwrites it,
  `border_type(RAT_BORDER_TYPE_CUSTOM)` is rejected;
  `get_border_type()`
- `inner(&Rect) -> Rect`: area inside borders, title
  rows, and padding (a title consumes its row even
  without a border on that side, as upstream)
- `render(&bodlano Buffer, &Rect)`: fills the area
  style, draws borders (corners only where both
  adjacent borders are present), then the titles on
  their rows inside the side borders, truncated to
  fit (left group, then center, then right, upstream
  overlap order)

Paragraph:

- `rat_paragraph_new(&lekha) -> Paragraph`,
  `rat_paragraph_from_text(&Text) -> Paragraph`
- Setters: `wrap(trim: bul)` (word wrap on/off plus
  trim of leading whitespace on wrapped lines),
  `alignment(a)`, `scroll(y)` vertical (skips wrapped
  lines), `scroll_xy(y, x)` upstream `scroll((y, x))`,
  `scroll_x(x)`, `get_scroll_y()`, `get_scroll_x()`
  (x applies only without wrap and only to
  left-aligned lines, as upstream; negatives clamp
  to 0), `style(&Style)`, `block(&Block)`
- `render(&bodlano Buffer, &Rect)`,
  `line_count(width) -> songkhya`
- Without wrap, lines are clipped to the width and
  aligned within it.

Clear:

- `rat_clear_render(&bodlano Buffer, &Rect)`: resets
  every cell in the area

## Terminal, Frame, ANSI

- `rat_terminal_new_test(w, h) -> Terminal` (in-memory
  test backend)
- Methods: `frame() -> Frame`, `area() -> Rect`,
  `buffer() -> Buffer` (current),
  `snapshot(&bodlano nijlekha) -> bul`,
  `flush() -> songkhya` (changed-cell count vs the
  previous frame, then swaps),
  `ansi_flush(&bodlano nijlekha) -> songkhya` (emits
  the ANSI diff, then swaps like flush)
- Frame methods: `area() -> Rect`, `buffer() -> Buffer`,
  `render_block(&Block, &Rect)`,
  `render_paragraph(&Paragraph, &Rect)`,
  `render_clear(&Rect)`,
  `render_list(&List, &Rect)`,
  `render_list_stateful(&List, &Rect, &ListState)`,
  `render_table(&Table, &Rect)`,
  `render_table_stateful(&Table, &Rect, &TableState)`,
  `render_tabs(&Tabs, &Rect)`,
  `render_scrollbar(&Scrollbar, &Rect, &ScrollbarState)`,
  `render_gauge(&Gauge, &Rect)`,
  `render_line_gauge(&LineGauge, &Rect)`,
  `render_sparkline(&Sparkline, &Rect)`,
  `render_bar_chart(&BarChart, &Rect)`,
  `set_string(x, y, &lekha, &Style) -> next x`
- `rat_ansi_diff(&Buffer prev, &Buffer cur, &bodlano nijlekha) -> changed cells`:
  emits `ESC[{y+1};{x+1}H` cursor moves plus SGR
  sequences (reset, bold/dim/italic/underline/blink/
  reverse/hidden/crossed-out; fg 30-37/90-97,
  bg 40-47/100-107, RGB `38;2;r;g;b` / `48;2;r;g;b`,
  indexed `38;5;n` / `48;5;n`) and the cell symbol.
  Grouping of sequences is an implementation detail.

## List

State is passed explicitly (upstream StatefulWidget):
`render` uses a fresh default state, `render_stateful`
mutates the state's offset/selection clamp in place.

- `rat_list_item_new(&lekha) -> ListItem` (multi-line),
  `rat_list_item_from_text(&Text) -> ListItem`; methods
  `style(&Style)`, `height()`, `width()`
- `rat_list_new() -> List`; methods
  `push_item(&ListItem) -> count`,
  `push_text(&lekha) -> count`, `item_count()`,
  `block(&Block)`, `style(&Style)`,
  `highlight_style(&Style)`, `highlight_symbol(&lekha)`,
  `highlight_symbol_line(&Line)` (styled symbol; the
  plain setter clears it), `highlight_symbol_width()`,
  `repeat_highlight_symbol(bul)`,
  `highlight_spacing(kind)`, `direction(kind)`,
  `scroll_padding(n)`, `render(&bodlano Buffer, &Rect)`,
  `render_stateful(&bodlano Buffer, &Rect, &ListState)`
- `rat_list_state_new() -> ListState`; methods
  `selected()` (-1 = none), `select(i)` (-1 clears),
  `offset()`, `set_offset(n)`, `select_next()`,
  `select_previous()`, `select_first()`,
  `select_last()`, `set_selection_mode(kind)`,
  `selection_mode()`. Navigation uses the item count
  stored by the last render.
- `rat_list_render(&List, &bodlano Buffer, &Rect)`,
  `rat_list_render_stateful(&List, &bodlano Buffer,
  &Rect, &ListState)`
- Stored styles keep add_modifier, sub_modifier and
  underline colour (packed style word).

## Table

The table cell type is `TableCell` (upstream `Cell`;
the buffer `Cell` already exists and Pirbaba has no
type aliases, CL1).

- `rat_table_cell_new(&lekha) -> TableCell`,
  `rat_table_cell_from_text(&Text) -> TableCell`;
  methods `style(&Style)`, `column_span(n)`, `width()`,
  `height()`
- `rat_row_new() -> Row`; methods
  `push_cell(&TableCell) -> count`,
  `push_text(&lekha) -> count`, `cell_count()`,
  `set_height(n)`, `height()`, `top_margin(n)`,
  `bottom_margin(n)`, `style(&Style)`
- `rat_table_new() -> Table`; methods
  `push_row(&Row) -> count`, `row_count()`,
  `header(&Row)`, `footer(&Row)`,
  `add_width_length(n)`, `add_width_percentage(n)`,
  `add_width_ratio(num, den)`, `add_width_min(n)`,
  `add_width_max(n)`, `add_width_fill(n)` (each returns
  the width count; no widths = equal columns),
  `widths_begin() -> 0` (bulk replace step: empties
  the widths, refill with `add_width_*` /
  `widths_push(kind, a, b) -> count`; unknown kind
  returns 0, unchanged), `widths_count()`,
  `width_kind_at(i)` / `width_a_at(i)` /
  `width_b_at(i)` (-1 out of range),
  `column_spacing(n)` (default 1), `flex()`,
  `set_flex(mode)` (default `RAT_FLEX_START`, upstream
  Table default), `block(&Block)`,
  `style(&Style)`, `highlight_style(&Style)` (row
  highlight; upstream's current name is
  row_highlight_style), `column_highlight_style(&Style)`,
  `cell_highlight_style(&Style)`,
  `highlight_symbol(&lekha)`, `highlight_spacing(kind)`,
  `render(&bodlano Buffer, &Rect)`,
  `render_stateful(&bodlano Buffer, &Rect, &TableState)`
- `rat_table_state_new() -> TableState`; methods
  `selected()`, `select(i)`, `selected_column()`,
  `select_column(i)`, `selected_cell_row()`,
  `selected_cell_column()`, `select_cell(row, col)`,
  `offset()`, `set_offset(n)`, `select_next()`,
  `select_previous()`, `select_first()`,
  `select_last()`, `select_next_column()`,
  `select_previous_column()`, `select_first_column()`,
  `select_last_column()` (-1 = none; navigation uses
  row/column counts stored by the last render)
- `rat_table_render(...)`, `rat_table_render_stateful(...)`
- Column widths go through the Layout solver with the
  table flex mode: by default `Flex::Start`, so extra
  space stays undistributed after the last column, as
  upstream. `set_flex(RAT_FLEX_LEGACY)` restores the
  stretch-last behaviour.

## Tabs

- `rat_tabs_new() -> Tabs`; methods
  `push_title(&lekha) -> count`,
  `push_line(&Line) -> count` (styled titles),
  `titles_begin()` / `titles_end()` (bulk replace:
  begin empties, push refills, end applies the
  upstream selection rule — empty -> none, clamp,
  none -> first; forgetting `titles_end` leaves the
  selection unclamped), `title_count()`, `width()`
  (titles + dividers + paddings, no block; no
  width_cjk), `select(i)` (-1 = none, an extension;
  upstream takes an index or None), `selected()`,
  `block(&Block)`, `style(&Style)`,
  `highlight_style(&Style)` (default reversed),
  `divider(&lekha)` (default the vertical line glyph),
  `divider_span(&Span)` (styled divider; the plain
  setter clears the style), `padding(left, right)`,
  `padding_left(&lekha)`, `padding_right(&lekha)`
  (default one space each), `padding_line(&Line,
  &Line)`, `padding_left_line(&Line)`,
  `padding_right_line(&Line)` (styled padding, plain
  setters clear it), `render(&bodlano Buffer, &Rect)`
- `rat_tabs_render(&Tabs, &bodlano Buffer, &Rect)`
- The first pushed title selects index 0 if nothing is
  selected. Highlight covers the title cells only, as
  upstream.

## Scrollbar

- `rat_scrollbar_new(orientation) -> Scrollbar`
  (double-line symbol set for the orientation);
  methods `orientation(kind)` (resets symbols),
  `symbols(set_kind)`,
  `orientation_and_symbol(kind, set_kind)` (validates
  both first; removed parts stay removed),
  `get_orientation()`, `thumb_symbol(&lekha)`,
  `track_symbol(&lekha)`, `begin_symbol(&lekha)`,
  `end_symbol(&lekha)`, `no_track()`, `no_begin()`,
  `no_end()`, `thumb_style(&Style)`,
  `track_style(&Style)`, `begin_style(&Style)`,
  `end_style(&Style)`, `style(&Style)`,
  `render(&bodlano Buffer, &Rect, &ScrollbarState)`
  (draws on the area edge named by the orientation;
  returns 1 drawn, 0 when nothing renders)
- `rat_scrollbar_state_new(content_length)
  -> ScrollbarState`; methods `position(n)`,
  `get_position()`, `content_length(n)`,
  `get_content_length()`, `viewport_content_length(n)`,
  `get_viewport_content_length()`, `next()`, `prev()`,
  `first()`, `last()` (return the new position),
  `is_at_start() -> bul`, `is_at_end() -> bul`,
  `scroll_forward()`, `scroll_backward()`
- `rat_scrollbar_render(&Scrollbar, &bodlano Buffer,
  &Rect, &ScrollbarState)`
- Thumb start/length follow ratatui 0.30.2's
  part_lengths arithmetic exactly (historical
  thumb-start formula; upstream main later made the
  thumb travel over content - viewport so it sits
  flush at the end, issue 1681 — not 0.30.2 behaviour,
  and the differential scenes pin 0.30.2). State values clamp to
  0..1000000000 (upstream usize extremes are not
  reproduced). Viewport 0 means the render area extent.

## Gauge

A horizontal progress bar filling its area (upstream
`widgets::Gauge`). The label is centered horizontally
and vertically; without an explicit label it is the
rounded percentage (`50%`). Filled cells are the full
block glyph; label cells over the filled part render
with the gauge fg/bg swapped, then the label patches
over them, so an unstyled label reads inverted against
the bar while a styled label's set fields win.

- `rat_gauge_new() -> Gauge` (ratio 0, no label,
  `use_unicode` off, blank styles, no block); methods
  `percent(p)` (clamps to 0..=100; upstream panics
  outside), `ratio(doshomik64)` (clamps to 0.0..=1.0,
  NaN reads as 0.0; upstream panics outside),
  `get_ratio() -> doshomik64` and
  `get_percent() -> songkhya` (extensions; upstream has
  no getters; `get_percent` rounds halves away from
  zero, like the default label), `label(&lekha)`,
  `label_span(&Span)` (copies text and style),
  `label_style(&Style)` (extension; explicit label
  only, the default label stays unstyled),
  `gauge_style(&Style)`, `style(&Style)`,
  `use_unicode(bul)`, `block(&Block)`,
  `render(&bodlano Buffer, &Rect)`
- `rat_gauge_render(&Gauge, &bodlano Buffer, &Rect)`
  returns 1 when the clipped area was non-empty (even
  if the block inner area is empty), 0 when it was
  empty or fully outside the buffer
- Without unicode the filled end is
  `round(width * ratio)` (halves away from zero); with
  unicode it is `floor(width * ratio)` plus an eighths
  block (`▏▎▍▌▋▊▉█`) for `round(frac * 8)` when that
  is 1..=8 and the ratio is below 1; a 0 level leaves
  the cell untouched. Upstream Gauge has no
  filled/unfilled symbol setters.
- The base `style` patches the whole clipped area, the
  block renders over it, then `gauge_style` patches the
  inner area (unfilled cells keep their symbol under
  it). Filled and label-over-filled cells force fg/bg
  to the gauge fg/bg or `RAT_COLOR_RESET` when unset;
  the gauge modifier applies across the inner area.
- Banglish/Bangla aliases: `rat_gauge_notun`,
  `রাট_গেজ_নতুন`, `rat_gauge_anko`,
  `রাট_গেজ_লেখা_করো`

## LineGauge

A one-row progress line (upstream `widgets::LineGauge`).
The label is left-aligned; without an explicit label it
is the percentage right-aligned in three columns
(` 50%`, ties-to-even rounding, so ratio 0.125 reads
` 12%` where Gauge reads `13%`). The bar starts one
column after the label's written width and fills
`floor(remaining * ratio)` cells; height beyond one
row is untouched apart from the base/block styles.

- `rat_line_gauge_new() -> LineGauge` (ratio 0, no
  label, both symbols the normal horizontal glyph,
  blank styles, no block); methods `ratio(doshomik64)`
  (clamps as Gauge), `percent(p)` (extension; upstream
  LineGauge has ratio only), `get_ratio()`,
  `get_percent()` (extensions), `label(&lekha)`,
  `label_line(&Line)` (styled spans, stored shared),
  `label_style(&Style)` (extension; patched between
  the line style and each span style, explicit label
  only), `filled_style(&Style)`,
  `unfilled_style(&Style)`, `gauge_style(&Style)`
  (deprecated upstream since 0.27.0; filled takes the
  style fg on Reset, unfilled takes the style bg as fg
  on Reset), `filled_symbol(&lekha)`,
  `unfilled_symbol(&lekha)`, `line_set(kind)`
  (deprecated upstream since 0.30.0; both symbols take
  the set's horizontal glyph; returns 0 for an unknown
  kind and changes nothing), `style(&Style)`,
  `block(&Block)`, `render(&bodlano Buffer, &Rect)`
- `rat_line_gauge_render(&LineGauge, &bodlano Buffer,
  &Rect)` returns 1/0 on the same terms as Gauge,
  including when the label leaves no bar cell
- Line symbol sets for `line_set`:
  `RAT_LINE_SET_NORMAL` (0, default glyphs),
  `RAT_LINE_SET_ROUNDED` (1, same horizontal glyph),
  `RAT_LINE_SET_DOUBLE` (2), `RAT_LINE_SET_THICK` (3),
  `RAT_LINE_SET_LIGHT_DOUBLE_DASHED` (4),
  `RAT_LINE_SET_HEAVY_DOUBLE_DASHED` (5),
  `RAT_LINE_SET_LIGHT_TRIPLE_DASHED` (6),
  `RAT_LINE_SET_HEAVY_TRIPLE_DASHED` (7),
  `RAT_LINE_SET_LIGHT_QUADRUPLE_DASHED` (8),
  `RAT_LINE_SET_HEAVY_QUADRUPLE_DASHED` (9), each with
  a Banglish and a Bangla constant alias
  (`rat_line_set_*`, `রাট_লাইন_সেট_*`)
- Banglish/Bangla aliases: `rat_line_gauge_notun`,
  `রাট_লাইন_গেজ_নতুন`, `rat_line_gauge_anko`,
  `রাট_লাইন_গেজ_লেখা_করো`

Frame gains `render_gauge(&Gauge, &Rect)` and
`render_line_gauge(&LineGauge, &Rect)`.

Stored styles keep add_modifier, sub_modifier and
underline colour (packed style word), as for the
other widgets. A filled/unfilled symbol wider than one cell
or holding several codepoints advances per codepoint
through `Buffer.set_string`, where upstream stores the
whole symbol in one cell.

## Sparkline

- `rat_sparkline_new() -> Sparkline` (upstream
  `Sparkline::default()`); methods
  `push_value(v) -> count`,
  `push_value_styled(v, &Style) -> count` (upstream
  `SparklineBar::style`), `push_absent() -> count`
  (upstream a `None` data item),
  `push_absent_styled(&Style) -> count`,
  `data_begin()` / `push_bar(&SparklineBar) -> count`
  (bulk replace; the bar is copied in) / `bar_at(i)
  -> SparklineBar` (absent out of range),
  `clear_data() -> 0`, `data_count()`,
  `value_at(i)` (-1 absent or out of range),
  `is_absent(i) -> bul`, `max(v)`, `clear_max()`,
  `auto_max()`, `has_max() -> bul`, `max_value()`
  (-1 automatic), `direction(kind)`, `get_direction()`,
  `bar_set(kind)`, `bar_set_custom_glyph(level, glyph)`
  (level 0 empty .. 8 full, one glyph per call; a
  nine-string call exceeds the 12 argument-word
  cap, RT4), `get_bar_set()`,
  `marker(kind)`, `marker_custom(cp)`, `get_marker()`,
  `style(&Style)`, `absent_value_style(&Style)`,
  `absent_value_symbol(&lekha)` (default one space),
  `block(&Block)`, `render(&bodlano Buffer, &Rect)`
- `rat_sparkline_render(&Sparkline, &bodlano Buffer,
  &Rect)`; `Frame.render_sparkline(&Sparkline, &Rect)`
- `SparklineBar`: `rat_sparkline_bar_new(v)`,
  `rat_sparkline_bar_absent()`,
  `rat_sparkline_bar_styled(v, &Style)`; methods
  `style(&Style)`, `clear_style()`, `value()`,
  `is_absent() -> bul`, `has_style() -> bul`,
  `get_style() -> Style`
- Aliases: `rat_sparkline_notun`,
  `রাট_স্পার্কলাইন_নতুন`, `rat_sparkline_anko`,
  `রাট_স্পার্কলাইন_লেখা_করো`
- Constants: `RAT_SPARKLINE_LEFT_TO_RIGHT` (default),
  `RAT_SPARKLINE_RIGHT_TO_LEFT`;
  `RAT_BAR_SET_NINE_LEVELS` (default),
  `RAT_BAR_SET_THREE_LEVELS`, `RAT_BAR_SET_CUSTOM`;
  `RAT_MARKER_DOT`, `RAT_MARKER_BLOCK`, `RAT_MARKER_BAR`
  (the Sparkline default), `RAT_MARKER_BRAILLE`,
  `RAT_MARKER_HALF_BLOCK`, `RAT_MARKER_QUADRANT`,
  `RAT_MARKER_SEXTANT`, `RAT_MARKER_OCTANT`,
  `RAT_MARKER_CUSTOM` — each with a Banglish and a
  Bangla alias constant
- Setters mutate and return 1; `push_*` return the new
  data count; `direction` / `bar_set` / `marker` /
  `marker_custom` return 0 and change nothing on an
  unknown kind or invalid codepoint. `render` returns
  0 when the area clipped to the buffer is empty, else
  1 (even with no data or an empty block inner area).
- Values and the explicit max clamp to
  0..1000000000000000. Without `max(v)` the scale is
  the largest present value over the whole dataset
  (1 when there is none); an explicit `max(0)` renders
  every bar empty. Data past the width (2 × width for
  the double-width markers Braille/Quadrant/Sextant/
  Octant) is dropped from the end in both directions.
  Absent items fill their column with the absent
  symbol/style; beside a present item in a double-width
  cell they are an empty sub-column. The widget style
  applies per drawn cell only, patched under the bar
  or absent style; columns past the data are untouched.

## BarChart

### Free functions

| Function | Banglish | Bangla | Upstream |
|---|---|---|---|
| `rat_bar_new(value) -> Bar` | `rat_bar_notun` | `রাট_বার_নতুন` | `Bar::new` |
| `rat_bar_with_label(label, value) -> Bar` | `rat_bar_label_soho` | `রাট_বার_লেবেল_সহ` | `Bar::with_label` |
| `rat_bar_with_label_line(&Line, value) -> Bar` | `rat_bar_line_label_soho` | `রাট_বার_লাইন_লেবেল_সহ` | `Bar::with_label` |
| `rat_bar_group_new() -> BarGroup` | `rat_bar_group_notun` | `রাট_বার_গ্রুপ_নতুন` | `BarGroup::default` |
| `rat_bar_group_with_label(label) -> BarGroup` | `rat_bar_group_label_soho` | `রাট_বার_গ্রুপ_লেবেল_সহ` | `BarGroup::with_label` |
| `rat_bar_group_with_label_line(&Line) -> BarGroup` | `rat_bar_group_line_label_soho` | `রাট_বার_গ্রুপ_লাইন_লেবেল_সহ` | `BarGroup::with_label` |
| `rat_bar_chart_new() -> BarChart` | `rat_bar_chart_notun` | `রাট_বার_চার্ট_নতুন` | `BarChart::default` |
| `rat_bar_chart_horizontal() -> BarChart` | `rat_bar_chart_anubhumik` | `রাট_বার_চার্ট_আনুভূমিক` | `BarChart::horizontal` |
| `rat_bar_chart_render(chart, buf, area) -> songkhya` | `rat_bar_chart_anko` | `রাট_বার_চার্ট_লেখা_করো` | `Widget::render` |

`rat_bar_chart_render` returns 0 when the area clipped
to the buffer is empty, else 1 (style and block paint
even when no bars do). `Frame.render_bar_chart(chart,
area)` is the frame fragment.

Defaults are upstream: `bar_width` 1, `bar_gap` 1,
`group_gap` 0, nine-level set, vertical, no block, no
explicit max, all styles unset.

### Bar methods

| Method | Upstream | Notes |
|---|---|---|
| `value(v)` / `get_value()` | `Bar::value` | clamps to 0..10^12 |
| `label(text)` | `Bar::label` | plain text; clears any label Line |
| `label_line(&Line)` / `label_width()` | `Bar::label` | styled label Line; `label_style` patches under it |
| `text_value(text)` | `Bar::text_value` | shown instead of the formatted value; empty is a real value (suppresses the horizontal paint) |
| `style(s)` | `Bar::style` | patched over the chart `bar_style` |
| `value_style(s)` | `Bar::value_style` | patched over the chart `value_style` |
| `label_style(s)` | label `Line` style | patched over the chart `label_style` vertically; alone horizontally (upstream quirk) |

### BarGroup methods

| Method | Upstream | Notes |
|---|---|---|
| `push_bar(&Bar) -> count` | `BarGroup::new/bars` | bar copied in |
| `bar_count()` | — | |
| `label(text)` | `BarGroup::label` | plain text; clears any label Line |
| `label_line(&Line)` / `label_width()` | `BarGroup::label` | styled label Line; alignment syncs from the Line |
| `bars_begin()` | `BarGroup::bars` | bulk replace step: empties, refill with `push_bar` |
| `label_alignment(a)` | label `Line` alignment | unknown normalises to left (upstream default); later call overrides the Line alignment |
| `style(s)` | label `Line` style | patched over the chart `label_style` for the group label |

### BarChart methods

| Method | Upstream | Notes |
|---|---|---|
| `push_group(&BarGroup) -> count` | `BarChart::data` | group copied in; an empty group is dropped, count unchanged (upstream filters empty groups) |
| `group_count()` | — | |
| `block(&Block)` | `BarChart::block` | |
| `style(s)` | `BarChart::style` | whole clipped area, before the block |
| `bar_style(s)` | `BarChart::bar_style` | default bar style |
| `value_style(s)` | `BarChart::value_style` | default value style |
| `label_style(s)` | `BarChart::label_style` | group labels + vertical bar labels (not horizontal bar labels, upstream) |
| `bar_width(n)` | `BarChart::bar_width` | thickness: columns vertical, rows horizontal; clamps 0..65535 |
| `bar_gap(n)` / `group_gap(n)` | same | clamp 0..65535 |
| `direction(kind)` | `BarChart::direction` | `RAT_DIR_*`; unknown normalises to vertical |
| `max(v)` | `BarChart::max` | value that reaches full length; larger caps; without it the data maximum is used, floored at 1 either way, so `max(0)` acts as `max(1)`; clamps 0..10^12 |
| `bar_set(kind)` | `BarChart::bar_set` | preset sets rewrite all nine glyphs; `RAT_BAR_SET_CUSTOM`/unknown returns 0, chart unchanged |
| `bar_set_custom_glyph(level, glyph)` / `get_bar_set()` | `BarChart::bar_set` | custom set one glyph per call, starting from the current preset |
| `groups_begin()` | `BarChart::data` | bulk replace step: empties, refill with `push_group` |
| `render(buf, area)` | `Widget::render` | same as `rat_bar_chart_render` |

### Render semantics

- Tick math is integer, no floats: a cell is 8 ticks,
  `ticks = min(value * (max_len * 8) / max, max_len * 8)`
  (floor division; computed bit-serially so it is
  provably the upstream `u128` result within the value
  cap). `max` is the explicit max or the largest value
  in the whole data (invisible bars included), floored
  at 1.
- Visibility walk (`group_ticks`): a group that fits
  whole consumes its width + `group_gap` + `bar_gap`;
  the first group that does not fit shows as many whole
  bar slots as remain and ends the walk.
- Vertical: label rows come from `label_info(height-1)`
  — height 1 has none (values paint over the bar row),
  height 2 keeps bar labels over group labels, taller
  keeps one row per label kind present. Bars paint
  every column cell (empty glyph included) with
  `bar_style` patched by the bar style, bottom cell
  from the remaining ticks. The value text centers on
  the bottom bar row, only for a non-zero value and
  only when narrower than the bar, or bar-wide with at
  least 8 ticks under it. Bar labels center/truncate
  in the bar width; group labels truncate to the
  visible group width and align inside it.
- Horizontal: the label column is the longest bar label
  in the data (clamped to the area) plus one margin
  column when any label exists. Bars paint the full
  bars width full/empty (`ticks / 8` full cells, the
  partial eighth drops); label and value paint on the
  middle row. The value paints from the left edge even
  for zero, split at the filled length: inside part in
  the value style, overflow in the bar style; an empty
  `text_value` paints nothing. A group label paints in
  the first gap row after its group, across the full
  bars width, only when `group_gap` leaves that row.

### Not modelled

`BarChart::new/vertical/grouped` bulk constructors
and `data(&[(&str, u64)])` (build groups and
`push_group`; `groups_begin`/`bars_begin` are the
bulk replace steps), clearing an explicit max back
to auto.

## Canvas

A drawing surface in mathematical coordinates (upstream
`widgets::canvas::Canvas` and its shapes `Points`,
`Line`, `FilledLine`, `Rectangle`, `Circle`, `Map`).
Upstream takes a paint closure; here draw commands are
recorded in order and replayed at render against the
actual block inner area, so one `Canvas` renders at any
area. Shape data is copied at `draw_*` time.

### Free functions

| Function | Banglish | Bangla | Upstream |
|---|---|---|---|
| `rat_canvas_new() -> Canvas` | `rat_canvas_notun` | `রাট_ক্যানভাস_নতুন` | `Canvas::default` |
| `rat_canvas_render(cv, buf, area) -> songkhya` | `rat_canvas_anko` | `রাট_ক্যানভাস_লেখা_করো` | `Widget::render` |
| `rat_points_new(color) -> Points` | `rat_points_notun` | `রাট_বিন্দুগুলো_নতুন` | `Points::new` (coords by `push`) |
| `rat_canvas_line_new(x1, y1, x2, y2, color) -> CanvasLine` | `rat_canvas_line_notun` | `রাট_ক্যানভাস_লাইন_নতুন` | `canvas::Line::new` |
| `rat_filled_line_new(x1, y1, x2, y2, color) -> FilledLine` | `rat_bhora_line_notun` | `রাট_ভরা_লাইন_নতুন` | `FilledLine::new` (see `fill_to_y`) |
| `rat_rectangle_new(x, y, width, height, color) -> Rectangle` | `rat_ayat_notun` | `রাট_আয়ত_নতুন` | `Rectangle::new` |
| `rat_circle_new(x, y, radius, color) -> Circle` | `rat_britto_notun` | `রাট_বৃত্ত_নতুন` | `Circle::new` |
| `rat_map_new(resolution, color) -> Map` | `rat_map_notun` | `রাট_মানচিত্র_নতুন` | `Map` struct literal |

`rat_canvas_render` returns 0 when the area clipped to
the buffer is empty, else 1 (background and block paint
even with no commands or an empty inner area).
`Frame.render_canvas(cv, area)` is the frame fragment.

Defaults are upstream: bounds `[0, 0]` on both axes,
Braille marker, `RAT_COLOR_RESET` background, no block,
no commands. Constants: `RAT_MAP_LOW` (0, the upstream
default), `RAT_MAP_HIGH` (1), each with a Banglish and a
Bangla alias (`rat_map_nichu`/`rat_map_uchu`,
`রাট_মানচিত্র_নিচু`/`রাট_মানচিত্র_উঁচু`); an unknown
resolution in `rat_map_new` reads as `RAT_MAP_LOW`.
Markers reuse `RAT_MARKER_*` from Sparkline.

### Canvas methods

| Method | Upstream | Notes |
|---|---|---|
| `block(&Block)` | `Canvas::block` | stored shared |
| `x_bounds(x0, x1)` / `y_bounds(y0, y1)` | `x_bounds([l, r])` / `y_bounds([b, t])` | stored verbatim |
| `x_left()` / `x_right()` / `y_bottom()` / `y_top()` | — | `doshomik64` getters |
| `marker(kind)` / `marker_custom(cp)` / `marker_kind()` | `Canvas::marker` | initial marker; unknown kind / invalid cp returns 0, unchanged |
| `background_color(color)` / `background()` | `background_color` | negative reads as `RAT_COLOR_RESET` |
| `draw_points(&Points)` | `ctx.draw(&Points)` | coords copied in |
| `draw_line(&CanvasLine)` | `ctx.draw(&Line)` | |
| `draw_filled_line(&FilledLine)` | `ctx.draw(&FilledLine)` | |
| `draw_rectangle(&Rectangle)` | `ctx.draw(&Rectangle)` | |
| `draw_circle(&Circle)` | `ctx.draw(&Circle)` | |
| `draw_map(&Map)` | `ctx.draw(&Map)` | |
| `layer()` | `ctx.layer()` | always saves a layer, even empty |
| `paint_marker(kind)` / `paint_marker_custom(cp)` | `ctx.marker(...)` | finishes the current layer only when a shape was drawn since the last layer, then switches grid; rejected switches record nothing and return 0 |
| `print(x, y, text)` / `print_line(x, y, &Line)` | `ctx.print(x, y, line)` | labels always on top |
| `command_count()` | — | recorded command count |
| `render(buf, area)` | `Widget::render` | same as `rat_canvas_render` |

`draw_*`, `layer`, `paint_marker*` and `print*` return
the new command count. Setters mutate in place and
return 1 unless noted.

### Shape methods

| Type | Methods |
|---|---|
| `Points` | `push(x, y) -> count`, `count()`, `color(c)`, `get_color()` |
| `CanvasLine` | `x1()` / `y1()` / `x2()` / `y2()`, `color(c)`, `get_color()` |
| `FilledLine` | `x1()` / `y1()` / `x2()` / `y2()`, `fill_to_y(y)`, `get_fill_to_y()`, `has_fill_to_y()`, `color(c)`, `get_color()` |
| `Rectangle` | `x()` / `y()` (bottom-left) / `width()` / `height()`, `color(c)`, `get_color()` |
| `Circle` | `x()` / `y()` / `radius()`, `color(c)`, `get_color()` |
| `Map` | `resolution()`, `set_resolution(r)` (unknown returns 0), `color(c)`, `get_color()` |

Upstream `FilledLine::new` takes `fill_to_y` as a sixth
argument; the constructor here omits it and fills to
the canvas `y_bottom` bound by default.
`FilledLine.fill_to_y(y)` sets the upstream value
(clamped to the y bounds at draw time).

### Render semantics

- Order: block, background style patched over the block
  inner area, recorded commands replayed into layers,
  layers composited in order, labels last.
- Coordinates map with upstream `Painter::get_point`:
  outside the bounds (or equal/inverted bounds) paints
  nothing; otherwise the dot is
  `round((x - left) * (res_x - 1) / width)` (halves away
  from zero), y flipped. Resolution per marker:
  Dot/Block/Bar/Custom 1×1, HalfBlock 1×2, Quadrant
  2×2, Sextant 2×3, Braille/Octant 2×4 dots per cell.
  A NaN coordinate passes upstream's comparisons and
  its NaN round casts to 0, painting at that edge;
  pinned.
- Pattern cells (Braille/Octant/Quadrant/Sextant) OR
  their dots and take the last painted color as fg.
  Block paints fg and bg; Dot/Bar/Custom paint fg only.
  HalfBlock keeps an upper and a lower color per cell:
  upper only `▀`, lower only `▄`, both equal `█`, both
  different `▀` with fg upper and bg lower.
- Layers composite symbol, fg and bg independently: a
  Braille layer over a Block layer keeps the Block bg
  under the Braille symbol/fg. A blank pattern cell is
  transparent.
- `Line` is clipped to the bounds (Cohen–Sutherland)
  before mapping, then drawn with upstream's exact
  Bresenham (low/high forms, minor axis steps only when
  the decision value is strictly positive). `Rectangle`
  is its four edge lines in upstream order. `Circle`
  plots 360 one-degree steps. `FilledLine` fills every
  Bresenham column between the line and `fill_to_y`.
  `Points` and `Map` plot each coordinate through
  `get_point`.
- Labels print only inside the bounds (inclusive), at
  `trunc((x - left) * (area_w - 1) / abs(right - left))`
  (truncation, cell resolution — not `get_point`
  rounding), clipped to the canvas right edge, spans
  and styles honoured, alignment ignored. With equal
  bounds the division is 0/0 and upstream's NaN cast is
  0, so a label exactly on the bound prints at the
  inner top-left; inverted bounds filter every label
  out. Both quirks are pinned in the cases.

### Parity

Have: Canvas (block, bounds, marker, background,
recorded draw/layer/marker/print commands), Points,
Line, FilledLine, Rectangle, Circle, Map, all nine
markers, layer compositing, labels.
Partial: the paint closure is recorded commands, not a
closure (shape data copied at `draw_*` time, where
upstream reads it at render); `FilledLine`'s
`fill_to_y` is a setter with a `y_bottom` default, not
a constructor argument; custom `Shape` implementations
are not modelled (the `rcv_ctx_*` internals are the
extension point the Chart slice uses); circle trig is
a Taylor series (no `sin`/`cos` in Pirbaba 0.13.1 std),
accurate to below 1e-12, so only a point exactly on a
rounding boundary could differ from upstream's
`f64::sin`/`cos` + `mul_add`.

### Not modelled

The `Shape` trait / custom shapes, `Context` as a
public type (it is the internal `rcv_ctx_*` handle),
`Painter::bounds`, `MapResolution` string conversion,
`Styled`/`Stylize` sugar. A custom marker codepoint
wider than one cell advances per codepoint through
`Buffer.set_string`, where upstream stores it in one
cell. An area extending past the buffer is clipped
first (upstream would panic indexing the buffer).

## Chart

`Chart` plots one or more `Dataset`s in a cartesian
coordinate system with an X and a Y `Axis`, following
upstream `widgets::Chart` / `Dataset` / `Axis`
(ratatui 0.30.2). Datasets render through the internal
canvas with each dataset's marker; the legend lists
named datasets in a bordered box.

Constants: `RAT_GRAPH_SCATTER` 0, `RAT_GRAPH_LINE` 1,
`RAT_GRAPH_BAR` 2, `RAT_GRAPH_AREA` 3 (upstream
`GraphType` order; scatter is the default);
`RAT_LEGEND_TOP` 0, `RAT_LEGEND_TOP_RIGHT` 1 (the
default), `RAT_LEGEND_TOP_LEFT` 2, `RAT_LEGEND_LEFT` 3,
`RAT_LEGEND_RIGHT` 4, `RAT_LEGEND_BOTTOM` 5,
`RAT_LEGEND_BOTTOM_RIGHT` 6, `RAT_LEGEND_BOTTOM_LEFT`
7, `RAT_LEGEND_NONE` 8 (extension encoding
`legend_position(None)`, hides the legend). Each also
has a Banglish and a Bangla name (see the constants
block in `src/lib.prr`). Dataset markers are the
`RAT_MARKER_*` kinds; the default is `RAT_MARKER_DOT`.

### Free functions

| Function | Banglish | Bangla | Upstream |
|---|---|---|---|
| `rat_axis_new() -> Axis` | `rat_axis_notun` | `রাট_অক্ষ_নতুন` | `Axis::default` |
| `rat_dataset_new() -> Dataset` | `rat_dataset_notun` | `রাট_ডেটাসেট_নতুন` | `Dataset::default` |
| `rat_chart_new() -> Chart` | `rat_chart_notun` | `রাট_চার্ট_নতুন` | `Chart::new(vec![])` |
| `rat_chart_default() -> Chart` | `rat_chart_sadharon` | `রাট_চার্ট_সাধারণ` | `Chart::default` |
| `rat_chart_render(chart, buf, area) -> songkhya` | `rat_chart_anko` | `রাট_চার্ট_লেখা_করো` | `Widget::render` |

`rat_chart_render` returns 0 when the area clipped
to the buffer is empty, else 1 (style and block paint
even when no datasets do). `Frame.render_chart(chart,
area)` is the frame fragment. Defaults are upstream
`Chart::new`: no block, default axes (bounds `[0, 0]`,
no labels or titles), blank style, legend at
top-right, hidden-legend constraints `Ratio(1, 4)` for
both width and height. `rat_chart_default` is
upstream `Chart::default`: no legend, hidden-legend
constraints `Percentage(100)` for both (datasets can
still be pushed, where upstream cannot).

### Axis methods

| Method | Upstream | Notes |
|---|---|---|
| `title(text)` / `title_line(&Line)` | `Axis::title` | at the axis end: right for X, top for Y; shown only when it fits (see below) |
| `bounds(left, right)` / `bound_left()` / `bound_right()` | `Axis::bounds` | `doshomik64`, stored as-is; default `[0, 0]` |
| `push_label(text)` / `push_label_line(&Line)` -> count | `Axis::labels` | labels accumulate; X left to right, Y bottom to top |
| `clear_labels()` / `label_count()` | — | |
| `labels_alignment(a)` | `Axis::labels_alignment` | `RAT_ALIGN_*`; on X moves only the first label; unknown normalises to left |
| `style(s)` | `Axis::style` | axis line style |

### Dataset methods

| Method | Upstream | Notes |
|---|---|---|
| `name(text)` / `name_line(&Line)` | `Dataset::name` | only named datasets appear in the legend; an empty name still takes a legend row |
| `push_point(x, y)` -> count | `Dataset::data` | owned points in order; Y is bottom to top |
| `clear_points()` / `point_count()` | — | |
| `marker(kind)` / `get_marker()` | `Dataset::marker` | `RAT_MARKER_*`; unknown returns 0, unchanged |
| `marker_custom(cp)` | `Marker::Custom` | selects `RAT_MARKER_CUSTOM` with that codepoint; out of range returns 0 |
| `graph_type(kind)` / `get_graph_type()` | `Dataset::graph_type` | `RAT_GRAPH_*`; unknown returns 0, unchanged |
| `style(s)` | `Dataset::style` | legend name patched with the whole style; plotted points/lines use only the fg (Reset when unset) |
| `fill_to_y(y)` | `Dataset::fill_to_y` | area fill baseline, default 0.0 |

### Chart methods

| Method | Upstream | Notes |
|---|---|---|
| `push_dataset(&Dataset)` -> count | `Chart::new(datasets)` | dataset copied in |
| `dataset_count()` | — | |
| `x_axis(&Axis)` / `y_axis(&Axis)` | same | axis copied in |
| `block(&Block)` | `Chart::block` | |
| `style(s)` | `Chart::style` | whole clipped area before the block; its bg is the canvas background |
| `legend_position(kind)` | `Chart::legend_position` | `RAT_LEGEND_*`; `RAT_LEGEND_NONE` hides; unknown returns 0, unchanged |
| `hidden_legend_constraints(w_kind, w_a, w_b, h_kind, h_a, h_b)` | same | two `RAT_CON_*` constraints (width, height); unknown kind returns 0, unchanged |
| `get_legend_position()`, `hidden_legend_width_kind/a/b()`, `hidden_legend_height_kind/a/b()` | — | extension getters |
| `render(buf, area)` | `Widget::render` | same as `rat_chart_render` |

`hidden_legend_constraints` encodes each upstream
`Constraint` as `(kind, a, b)`: `RAT_CON_LENGTH`,
`RAT_CON_MIN`, `RAT_CON_MAX`, `RAT_CON_FILL` and
`RAT_CON_PERCENTAGE` take their value in `a`;
`RAT_CON_RATIO` is `a / b`. The legend is hidden when
it is wider or taller than the size the constraint
allows in the graph area; `Min` (and `Fill`) allow
the whole extent, so they always show it, and
`Length(0)` always hides it. Negative values clamp
to 0; `Ratio` with `b = 0` allows size 0.

### Render semantics

- Layout is upstream `Chart::layout`: x labels reserve
  the bottom row and the axis row above it; y labels
  reserve a left column (the widest y label or the
  first x label's claim, at most a third of the chart
  width) and the axis column; the rest is the graph
  area. Fewer than two labels on an axis render no
  labels but still reserve their space, exactly
  upstream. Axis lines are `─` / `│` with a `└`
  corner in the x-axis style.
- X labels: first label aligned by `labels_alignment`
  against the y axis, middle labels centred in equal
  ticks (more than three labels are therefore not at
  their values, upstream issue 334), last label
  right-aligned at the graph edge. Y labels are
  spaced by graph height, bottom to top, aligned in
  the left column.
- Axis titles show only when they fit: x title width
  < graph width at the graph bottom-right, y title
  width + 1 < graph width at the graph top-left, and
  the graph taller than 2 either way. Titles and the
  legend paint over the canvas with the style sampled
  at the chart area corner.
- Datasets paint in order through the internal
  canvas, each switching the marker first: points
  always draw, then `Line` connects consecutive
  points, `Bar` draws a line from `y = 0` to each
  point, `Area` fills between consecutive points and
  `fill_to_y`, `Scatter` draws points only. Points
  outside the axis bounds clip in the canvas.
- The legend is a bordered block of dataset names (no
  marker glyph, upstream), sized widest name + 2 by
  named datasets + 2, positioned by the upstream
  `LegendPosition` arithmetic (axis titles shift it
  by a row where upstream does), and hidden by
  `RAT_LEGEND_NONE`, by the hidden-legend constraints,
  or when every name is empty.

### Not modelled

`Chart::default` (no legend, zero constraints — use
`rat_chart_new`, the `Chart::new` shape), bulk
constructors taking dataset/axis values by move
(build and `push_dataset` / `x_axis` / `y_axis`),
removing a dataset name or axis title once set,
`Styled`/`Stylize` sugar, `GraphType` string
conversion. A legend larger than the graph area
(only reachable with an oversized hidden-legend
constraint, where upstream `u16` arithmetic wraps) is
hidden instead.

## Interactive backend + events (Steps 5 + 8)

Raw mode: `rat_raw_mode_enable()` saves the fd-0
termios and applies cfmakeraw (0 ok, -1 error,
idempotent); `rat_raw_mode_enable_tty()` does the
same on /dev/tty (O_RDWR|O_CLOEXEC, closed by
disable) for redirected stdin; `rat_raw_mode_fd()`
reports the fd. `rat_raw_mode_disable()` restores
the saved termios exactly; `rat_raw_mode_is_enabled()`
reports state. `rat_raw_mode_flags(iflag, oflag,
cflag, lflag, which)` is the pure cfmakeraw flag
transform (which 0..3), for testing without a tty.
`rat_errno()` / `rat_set_errno(v)` surface errno;
`rat_no_color_env()` is the NO_COLOR probe (set and
non-empty = 1).

Command sequences append exact crossterm bytes to a
nijlekha out and return bytes appended:
`rat_enter_alternate_screen` / `rat_leave_alternate_screen`,
`rat_hide_cursor` / `rat_show_cursor`,
`rat_enable_mouse_capture` / `rat_disable_mouse_capture`
(1000/1002/1003/1015/1006 and exact reverse),
`rat_enable_bracketed_paste` / `rat_disable_bracketed_paste`,
`rat_enable_focus_tracking` / `rat_disable_focus_tracking`,
`rat_backend_clear_to` (ESC[2J),
`rat_backend_clear_line_to` (ESC[2K),
`rat_backend_clear_region_to(RAT_CLEAR_*, out)`,
`rat_cursor_position_query_to` (ESC[6n),
`rat_backend_set_cursor_position_to(x, y, out)`.

`CrosstermBackend`: `rat_backend_new()` (stdout,
NO_COLOR probed at construction;
`rat_backend_set_no_color(b, flag)` /
`rat_backend_no_color(b)` override/read),
`rat_backend_draw_to(b, prev, cur, out)` writes the
crossterm-faithful cell diff (MoveTo only when the
cursor is not already there, modifier delta, one
SetColors for changed fg/bg, SetUnderlineColor
SGR 58 when the underline colour changes, symbol;
draw always ends ESC[39m ESC[49m ESC[59m ESC[0m,
or ESC[m x3 + ESC[0m under NO_COLOR) and returns
changed cells; `rat_backend_draw(b, prev, cur)`
writes it to stdout; `rat_backend_clear(b)`;
`rat_backend_size(b)` via TIOCGWINSZ (fd 1, then 0,
then 2, then 80x24). Methods draw/clear/size mirror
the free fns. Cell fg/bg/underline -1 (unset) reads
as Reset. Style underline colour:
`set_underline_color(c)` / `underline_color()` /
`has_underline_color()`, patch-carried; Buffer
`cell_underline_color(x, y)`, Cell
`underline_color()` / `set_underline_color(c)`.
Widget-stored styles keep underline colour and
sub_modifier (packed style word).

Terminal glue + viewport: `rat_terminal_new_crossterm()`
(fullscreen), `rat_terminal_new_viewport(kind, x, y,
w, h)` (test backend) and
`rat_terminal_new_crossterm_viewport(kind, x, y, w, h,
cursor_row)` with kind RAT_VIEWPORT_FULLSCREEN /
INLINE / FIXED (trilingual constants). Inline takes
the cursor row to anchor at (-1 = row 0; pass
`rat_cursor_position`'s y to mirror upstream) and
appends bare newlines so the viewport fits.
`term.area()` / `rat_terminal_viewport_area(term)` is
the viewport rect, `term.size()` /
`rat_terminal_size(term)` the full terminal size,
`term.viewport_kind()`. Frame area is the viewport;
`frame.set_cursor_position(x, y)` / `hide_cursor()`
(also `rat_terminal_set_cursor_position` /
`rat_terminal_hide_cursor`, `term.cursor_position()`
(-1,-1) when hidden). `rat_terminal_autoresize(term)`
re-checks size (Fixed never; Inline width follows,
height/row clamp) and resets buffers on change (1)
or not (0). `rat_terminal_draw_crossterm(term, b)`
autoresizes, draws the diff, hides or shows+moves
the cursor, remembers the frame as previous;
`rat_terminal_draw_crossterm_to(term, b, out)` is
the capturing form. `rat_terminal_clear_crossterm_to
(term, out)` / `rat_terminal_clear_crossterm(term, b)`
clear per viewport shape.
`rat_terminal_insert_before_to(term, height, text,
out)` / `rat_terminal_insert_before(term, b, height,
text)` print lines above an inline viewport via
scroll regions (see docs/PARITY.md for the 0.30.2
fallback divergence).

Events: `EventParser` is a stateful byte parser —
`rat_event_parser_new/feed/next/pending/flush_esc`.
`next` returns an `Event` (kind RAT_EVENT_* incl.
RAT_EVENT_CURSOR_POSITION; methods
kind/code/ch/mods/x/y/button/width/height/key_kind/
state) or RAT_EVENT_NONE when no complete event is
buffered (incomplete sequences, including a lone
ESC, stay buffered; flush_esc emits that ESC as the
Esc key). Key codes RAT_KEY_* incl. kitty
functional/media/modifier keys (CAPS_LOCK..ISO_LEVEL5_SHIFT),
alternate shifted keys, state bits
RAT_KEY_STATE_KEYPAD/CAPS_LOCK/NUM_LOCK, modifiers
RAT_KEYMOD_*, key_kind RAT_KEY_PRESS/REPEAT/RELEASE
(kitty CSI u), mouse kinds RAT_MOUSE_* with button
LEFT/MIDDLE/RIGHT/NONE/BACK/FORWARD (back/forward
is an extension beyond crossterm 0.29), rxvt mouse,
bracketed paste text via `rat_event_text(ev, out)`,
focus gained/lost. Plain bytes follow crossterm
(LF = Ctrl+J, BS = Ctrl+H, 0x1c..0x1f = Ctrl+4..7).
`EventReader` owns a parser over stdin
(`rat_event_reader_new`) or /dev/tty
(`rat_event_reader_new_tty`, `rat_event_reader_close`):
`rat_event_reader_poll(r, timeout_ms)` /
`rat_event_reader_read(r)`; poll returns 1 when an
event is ready (timeout -1 blocks; a held lone ESC
flushes after a grace slice), read blocks and
returns NONE on EOF. SIGWINCH is installed on
reader creation (self-pipe; `rat_winch_install()` /
`rat_winch_restore()`, `rat_raise_signal(sig)`) and
queues RAT_EVENT_RESIZE with the new size.
`rat_cursor_position(reader, timeout_ms)` writes
ESC[6n and returns the 0-based Position or (-1,-1)
on timeout, queueing other events for later read.
`rat_event_reader_errno(r)` is the last poll/read
errno. See docs/PARITY.md for divergences.

## Fill

`rat_fill_new(symbol)`, `rat_fill_default()` (symbol
""), `rat_fill_render(fill, buf, area)` returns cells
painted. Methods: `symbol(s)` and `style(s)` replace
whole, `render(buf, area)`. Render intersects the
area with the buffer and writes the symbol whole into
every cell (wide/multi-codepoint symbols are stored
entire per cell, no skip cells), applying the style
patch-like: set fg/bg replace, unset leaves the cell
colour, modifier mask unions in. An empty symbol is
legal in 0.30.2 and clears cell symbols while the
style still applies. Aliases: `rat_fill_notun`,
`rat_fill_purbonirdharito`, `rat_fill_anko` (+ Bangla).

## RatatuiLogo / RatatuiMascot

`rat_logo_new(size)`, `rat_logo_tiny()`,
`rat_logo_small()`, `rat_logo_default()` (tiny),
`rat_logo_render(logo, buf, area)`. Methods:
`size(s)`, `size_kind()`, `width()` (15/27),
`height()` (2), `render(buf, area)`. The two art
lines render at the area top-left with the default
style (cell fg/bg/modifier survive), truncated to
the area width and clipped to the buffer.

`rat_mascot_new()`, `rat_mascot_default()`,
`rat_mascot_render(m, buf, area)`. Methods:
`set_eye(RAT_MASCOT_EYE_*)`, `eye()`, `width()` (32),
`height()` (16), `render(buf, area)`. Colours are
upstream's hardcoded indexed values (rat 252, hat
231, eye 236 / red 196, terminal 232, border 237,
cursor 248); only the fields upstream sets are
written, empty art pairs leave cells untouched.
Aliases: `rat_logo_notun/khudro/chhoto/
purbonirdharito/anko`, `rat_mascot_notun/
purbonirdharito/anko` (+ Bangla).

## calendar Monthly

Dates cross the API as (year, month, day) triples,
clamped to year 1..=9999, month 1..=12, day
1..=days_in_month (proleptic Gregorian, Sunday week
start — first_day_of_week and week numbers are
post-0.30.2 upstream and absent).

`rat_calendar_event_store_new()`,
`rat_calendar_event_store_today(style)` (libc
time + localtime_r, gmtime_r fallback). Store
methods: `add(year, month, day, style)` (last write
wins), `get_style(year, month, day)`, `len()`.

`rat_monthly_new(year, month, day, store)`,
`rat_monthly_render(cal, buf, area)` returns rows
drawn. Methods: `show_surrounding(style)`,
`show_weekdays_header(style)`,
`show_month_header(style)`, `default_style(style)`,
`block(blk)`, `width()` (21 + block space),
`height()` (week rows + headers + block space),
`render(buf, area)`. The store handle is shared:
later `add` calls are visible at render.

Date helpers: `rat_date_days_in_month(year, month)`,
`rat_date_weekday(year, month, day)` (0 = Sunday),
`rat_date_is_leap_year(year)`. Aliases:
`rat_monthly_notun/anko`,
`rat_calendar_ghotona_bhandar_notun/aj`,
`rat_tarikh_mashe_din/saptaher_din/leap_bachhor`
(+ Bangla).

## Serde JSON (Step 11)

Exact upstream ratatui 0.30.2 serde JSON shapes
(compact, declaration field order), so data
interchanges with Rust ratatui apps. Serialize fns
append to a caller-started `nijlekha` out-param and
return `bul` (nothing appended on failure); handle
parse fns take `(s: &lekha, &bodlano T) -> bul` and
leave the target untouched on failure (temp + commit
after trailing-garbage check). Scalar parses return
the value with an error sentinel. Malformed input
never crashes: depth cap 128, strict numbers,
duplicate known field rejected, unknown fields
ignored, trailing garbage rejected.

- Colour/modifier/borders: `rat_serde_color_json`
  (`"Red"`, `"#FF00FF"`, `"10"`; parse also accepts
  legacy `{"Rgb":[r,g,b]}` / `{"Indexed":n}` and
  FromStr spellings, error -2),
  `rat_serde_modifier_json` / `rat_serde_borders_json`
  (bitflags strings `"BOLD | ITALIC"`, empty `""`;
  parse error -1), `rat_serde_style_json`
  (skip unset colours and empty modifiers; default
  `{}`; parse tolerates null/missing modifiers).
- Geometry: `rat_serde_rect_json`,
  `rat_serde_position_json`, `rat_serde_size_json`,
  `rat_serde_margin_json`, `rat_serde_offset_json`,
  `rat_serde_padding_json` (u16 range enforced;
  Offset is i32). New handle types `Offset`,
  `Padding`, `Constraint` with
  `rat_offset_new/x/y`, `rat_padding_new/left/right/
  top/bottom`, `rat_constraint_new/kind/a/b`.
- Layout: `rat_serde_constraint_json`
  (externally tagged `{"Length":10}`,
  `{"Ratio":[1,3]}`), `rat_serde_spacing_json`
  (signed; `{"Space":n}` / `{"Overlap":n}`, parse
  error sentinel 2147483647),
  `rat_serde_direction_json`,
  `rat_serde_alignment_json`,
  `rat_serde_vertical_alignment_json`,
  `rat_serde_flex_json`, `rat_serde_layout_json`
  (direction/constraints/margin/flex/spacing).
- Cell/Buffer: `rat_serde_cell_json`,
  `rat_serde_buffer_json`. Cell carries
  diff_option/skip storage:
  `rat_cell_set_diff_option(cell, kind, width)`,
  `rat_cell_diff_option_kind/width`,
  `rat_cell_set_skip`, `rat_cell_skip`, constants
  `RAT_CELL_DIFF_NONE/SKIP/ALWAYS_UPDATE/
  FORCED_WIDTH`; diff accessors honour
  Skip/AlwaysUpdate/ForcedWidth. Fresh-empty cell
  serializes symbol `null` (upstream `Cell::EMPTY`);
  unset colour serializes as `"Reset"` (lossy).
- Text (extension — upstream has no text serde):
  `rat_serde_span_json` (`{"content":...,
  "style":{...}}`), `rat_serde_line_json`,
  `rat_serde_text_json` (spans/lines + style +
  alignment; Text alignment not stored, always
  `"Left"`).
- Widget states/enums:
  `rat_serde_list_state_json`,
  `rat_serde_table_state_json` (old shape without
  `selected_column` parses),
  `rat_serde_scrollbar_state_json`,
  `rat_serde_border_type_json` (Quadrant variants
  unparseable — not in this port),
  `rat_serde_highlight_spacing_json`,
  `rat_serde_list_direction_json`,
  `rat_serde_render_direction_json`,
  `rat_serde_scrollbar_orientation_json`,
  `rat_serde_scroll_direction_json`.
- Parse twins: `rat_serde_parse_<name>` for every
  serialize fn above.
- Aliases: Banglish `rat_serde_<noun>_json_lekha` /
  `rat_serde_<noun>_json_poro` and Bangla
  `রাট_সের্ডে_<noun>_জেসন_লেখা/পড়ো` forms
  (+ Bangla), 1:1:1 with the English fns.

## Macros (Step 12)

Equivalents of ratatui-macros 0.7.2 (the macros crate
ratatui 0.30.2 ships), as real Pirbaba macros in
src/ratatui/macros.prr. Pirbaba macro arms select by
argument count only (<= 4 args, no repetition or
token patterns — RT13), so each upstream form maps
to the closest arm; semantics are differential-proven
against the real macros in CI scenes.

- `rat_span!(content)` raw span;
  `rat_span!(style, content)` styled (upstream
  `span!(style; content)`, style is a Style value —
  build one with `rat_style_from_color(color)` /
  `rat_style_from_modifier(bits)`, the upstream
  Color/Modifier Into forms);
  `rat_span!(style, template, arg[, arg2])` styled
  {} format. `rat_span_fmt!(template, arg[, arg2])`
  and `rat_span_fmt_num!(template, n)` ({} / {:W} /
  {:0W}, Rust padding) are the unstyled format forms.
  Format helpers `rat_span_format/format2/format_num/
  styled_format/styled_format2`: {{ }} escapes
  collapse, extra/unknown placeholders stay literal.
- `rat_line!()` / `rat_line!(span1..span4)`,
  `rat_line_text!("a", ...)` 1-4 strings,
  `rat_line_repeat!(span, n)` (upstream
  `line![x; n]`; n<=0 empty). Same shapes for
  `rat_text!`/`rat_text_text!`/`rat_text_repeat!`
  (Line elements) and `rat_row!`/`rat_row_text!`/
  `rat_row_repeat!` (TableCell elements). Upstream
  Into conversions become the *_text! forms.
- `rat_vertical!(con1..con4)` /
  `rat_horizontal!(con1..con4)` Layout builders
  (upstream vertical!/horizontal!/constraints!);
  constraint constructors `rat_constraint_length/
  percentage/ratio/min/max/fill` replace the
  ==n / ==n% / >=n / <=n / ==a/b / *=n token forms.
  Longer lists: `rat_layout_add_constraint(layout,
  con)` and `rat_table_add_width_constraint(table,
  con)` append past the 4-arg macro cap.
- Builders behind the macros are public:
  `rat_line_of1..4`, `rat_line_of_text1..4`,
  `rat_text_of1..4`, `rat_text_of_text1..4`,
  `rat_row_of1..4`, `rat_row_of_text1..4`,
  `rat_vertical_of1..4`, `rat_horizontal_of1..4`,
  `rat_line_repeat`, `rat_text_repeat`,
  `rat_row_repeat`. 50 new English free fns, each
  with Banglish + Bangla aliases (1:1:1).
- Macro names are trilingual: English `rat_span!`
  etc., Banglish `rat_span_banao!` etc., Bangla
  রাট_স্প্যান! / রাট_লাইন! / রাট_লেখা! /
  রাট_সারি! / রাট_খাড়া! / রাট_আড়াআড়ি! etc.
  (42 macros = 14 x 3).

## Termion backend (Step 13)

`TermionBackend` (fd + NO_COLOR flag; methods
draw/clear/size/set_no_color/no_color mirror the
free fns) is the ratatui-termion 0.1.2 backend shape:
`rat_termion_new()` (stdout) / `rat_termion_new_fd(fd)`,
`rat_termion_fd(b)`, `rat_termion_set_no_color(b, flag)`
/ `rat_termion_no_color(b)` (NO_COLOR probed at
construction; non-Reset fg/bg sequences suppressed
under it, Reset and style still emit),
`rat_termion_flush(b)` (no-op success; fd writes are
unbuffered). Draw: `rat_termion_draw_to(b, prev, cur,
out)` appends the diff bytes to a nijlekha and
returns the emitted cell count; `rat_termion_draw(b,
prev, cur)` writes to the fd (count, or -1). Per cell:
Goto unless the previous emitted cell is x-1 on the
same row (width-blind, published 0.1.2), modifier
diff (remove-then-add, bold/dim 22 dance, blink
collapse, HIDDEN silent), fg, bg (256-indexed forms,
Gray=7/DarkGray=8/White=15, RGB, Reset 39/49),
symbol; trailer ESC[39m ESC[49m ESC[m always.
Underline colour is never emitted (termion has none).

Commands, each as a `*_to(out)` byte appender
(returning bytes appended) and an fd form on the
backend (bytes written, or -1):
`rat_termion_clear_to` / `rat_termion_clear(b)`,
`rat_termion_clear_region_to(kind, out)` /
`rat_termion_clear_region(b, kind)` (RAT_CLEAR_*),
`rat_termion_append_lines_to(n, out)` /
`rat_termion_append_lines(b, n)`,
`rat_termion_hide_cursor_to` / `rat_termion_hide_cursor(b)`,
`rat_termion_show_cursor_to` / `rat_termion_show_cursor(b)`,
`rat_termion_set_cursor_position_to(x, y, out)` /
`rat_termion_set_cursor_position(b, x, y)`,
`rat_termion_scroll_region_up_to(start, end, amount,
out)` / `rat_termion_scroll_region_down_to(...)` and
fd forms `rat_termion_scroll_region_up(b, ...)` /
`rat_termion_scroll_region_down(b, ...)` (the
scrolling-regions feature byte form).

Size and cursor: `rat_termion_terminal_size()` and
`rat_termion_size(b)` / `rat_termion_window_size(b)`
probe fd 1 always (upstream quirk), 0x0 on failure;
`rat_termion_window_pixels(b)` is the pixel size;
`rat_termion_is_tty(fd)` is 1/0.
`rat_termion_get_cursor_position(b)` writes ESC[6n to
the backend fd and reads the reply from /dev/tty
(100 ms timeout), Position 0-based or (-1, -1);
`rat_termion_parse_cursor_position(text)` is the pure
CPR parser.

Wrappers: `rat_termion_enter_alternate_screen_to(out)`
/ `rat_termion_leave_alternate_screen_to(out)`
(ESC[?1049h/l), `rat_termion_enable_mouse_capture_to(out)`
(1000/1002/1015/1006) /
`rat_termion_disable_mouse_capture_to(out)` (exact
reverse), `rat_termion_raw_mode_enable_fd(fd)` /
`rat_termion_raw_mode_disable()` /
`rat_termion_raw_mode_suspend()` /
`rat_termion_raw_mode_activate(fd)` (cfmakeraw on the
fd, shared saved-termios globals, RT7).
Conversions: `rat_termion_color_from_ansi(index)` /
`rat_termion_color_to_ansi(color)` (-1 for Reset/RGB),
`rat_termion_style_fg(color)` /
`rat_termion_style_bg(color)` (FromTermion Fg/Bg).

Terminal glue: `rat_terminal_new_termion()`,
`rat_terminal_new_termion_viewport(kind, x, y, w, h,
cursor_row)`, `rat_terminal_autoresize_termion(term,
b)`, `rat_terminal_draw_termion(term, b)` /
`rat_terminal_draw_termion_to(term, b, out)`,
`rat_terminal_clear_termion_to(term, out)` /
`rat_terminal_clear_termion(term, b)`; same viewport
rules as the crossterm glue.

Input: `TermionEventParser` with
`rat_termion_event_parser_new/feed/next/pending/
flush_esc` parses termion event shapes into Event:
Char('\n')/Char('\t') (no Enter/Tab variants),
Backspace 0x7f, Ctrl letters as Char + CONTROL,
Alt prefix, arrows/Home/End/BackTab, Shift/Alt/Ctrl
arrows, Insert/Delete/PageUp/PageDown and F1-F12
tilde/SS3/console forms (no modifier params), mouse
Press/Release/Hold/wheel in X10, SGR and rxvt
encodings; unknown sequences are
RAT_EVENT_UNSUPPORTED (8) with the raw bytes in the
event text (`rat_event_text`). No resize/paste/focus
events (termion has none).

Aliases: every termion free fn has a Banglish alias
(termion stays Latin, e.g. `rat_termion_notun`,
`rat_termion_anko_te`, `rat_terminal_anko_termion`)
and a Bangla alias (রাট_টার্মিয়ন_নতুন,
রাট_টার্মিয়ন_আঁকো_তে, রাট_টার্মিনাল_আঁকো_টার্মিয়ন),
1:1:1; 55 new English free fns, 454/454/454 total.

## Termina backend (Step 14)

`TerminaBackend` (fd; methods mirror the free fns)
is the ratatui-termina 0.1.0 / termina 0.3.3 backend
shape: `rat_termina_new()` (stdout) /
`rat_termina_new_fd(fd)`, `rat_termina_fd(b)`,
`rat_termina_flush(b)` (no-op success; fd writes are
unbuffered). NO_COLOR is ignored by the upstream
backend (only termina's Stylized type honours it),
so draw bytes are identical in both modes and there
is no set_no_color override. Draw:
`rat_termina_draw_to(b, prev, cur, out)` appends the
diff bytes to a nijlekha and returns the emitted
cell count; `rat_termina_draw(b, prev, cur)` writes
to the fd (count, or -1). Per cell: Goto unless the
previous emitted cell is x-1 on the same row
(width-blind), then one grouped SGR sequence for
whatever changed, in fg, bg, underline colour,
modifier order, then the symbol; trailer ESC[m
always, even for an empty diff. Palette colours
0-15 collapse to 30-37/90-97 (fg) and 40-47/100-107
(bg), including via Indexed(0..15); Indexed 16-255
is 38;5;n / 48;5;n, RGB is 38;2;r;g;b /
48;2;r;g;b, Reset is 39/49. Underline colour never
collapses: 58:5:n for any palette index,
58:2::r:g:b for RGB, 59 for Reset. The grouped
sequence is chunk-split when the estimated
parameter count exceeds 10 (named colours estimate
3, truecolor fg/bg 5, underline truecolor 6), the
split closing with `m` and reopening ESC[. Modifier
diffs are remove-then-add in termina's fixed order
(22,2,1 / 24,4 / 25,5,6 / 3,23 / 7,27 / 8,28 /
9,29), so bold->dim is 22;2, slow->rapid blink is
25;6 and HIDDEN emits 8/28.

Commands, each as a `*_to(out)` byte appender
(returning bytes appended) and an fd form on the
backend (bytes written, or -1):
`rat_termina_clear_to` / `rat_termina_clear(b)`
(ESC[2J), `rat_termina_clear_region_to(kind, out)` /
`rat_termina_clear_region(b, kind)` (RAT_CLEAR_*:
All ESC[2J, AfterCursor ESC[0J, BeforeCursor ESC[J,
CurrentLine ESC[2K, UntilNewLine ESC[0K — a
parameter of exactly 1 is elided),
`rat_termina_append_lines_to(n, out)` /
`rat_termina_append_lines(b, n)` (bare newlines),
`rat_termina_hide_cursor_to` /
`rat_termina_hide_cursor(b)` (ESC[?25l),
`rat_termina_show_cursor_to` /
`rat_termina_show_cursor(b)` (ESC[?25h),
`rat_termina_set_cursor_position_to(x, y, out)` /
`rat_termina_set_cursor_position(b, x, y)`
(ESC[{y+1};{x+1}H, no default elision),
`rat_termina_scroll_region_up_to(start, end,
amount, out)` /
`rat_termina_scroll_region_down_to(...)` and fd
forms `rat_termina_scroll_region_up(b, ...)` /
`rat_termina_scroll_region_down(b, ...)`
(ESC[{start+1};{end}r + ESC[S/T with amount 1
elided and 0 explicit + ESC[r; end 0 is an upstream
error, here nothing is appended and 0 returned).

Size and cursor: `rat_termina_terminal_size()` and
`rat_termina_size(b)` / `rat_termina_window_size(b)`
probe the backend fd, with a COLUMNS/LINES fallback
when the ioctl fails, 0x0 when both fail;
`rat_termina_window_pixels(b)` is the pixel size;
`rat_termina_is_tty(fd)` is 1/0.
`rat_termina_get_cursor_position(b)` writes ESC[6n
to the backend fd and reads the reply, Position
0-based or (-1, -1);
`rat_termina_parse_cursor_position(text)` is the
pure CPR parser (ESC[{row};{col}R, both one-based;
malformed or zero reads as (-1, -1)).

Wrappers: `rat_termina_enter_alternate_screen_to(out)`
/ `rat_termina_leave_alternate_screen_to(out)`
(ESC[?1049h/l), `rat_termina_enable_mouse_capture_to(out)`
(1000/1002/1006, no 1003, no 1015) /
`rat_termina_disable_mouse_capture_to(out)` (exact
reverse), `rat_termina_enable_bracketed_paste_to(out)`
/ `rat_termina_disable_bracketed_paste_to(out)`
(ESC[?2004h/l), `rat_termina_enable_focus_tracking_to(out)`
/ `rat_termina_disable_focus_tracking_to(out)`
(ESC[?1004h/l), `rat_termina_raw_mode_enable_fd(fd)` /
`rat_termina_raw_mode_disable()` /
`rat_termina_raw_mode_suspend()` /
`rat_termina_raw_mode_activate(fd)` (cfmakeraw on
the fd, shared saved-termios globals, RT7).
Conversions: `rat_termina_color_from_ansi(index)` /
`rat_termina_color_to_ansi(color)` (0-15 named,
7 Gray, 8 DarkGray, 15 White; 16-255 Indexed; -1
for Reset/RGB), `rat_termina_style_fg(color)` /
`rat_termina_style_bg(color)`,
`rat_termina_style_to(style, out)` (the grouped SGR
sequence for a Style, sub_modifier as the diff
source and add_modifier as the target; an empty
style appends nothing and returns 0), and
`rat_termina_modifier_from_intensity(n)` (Normal/
Bold/Dim = 0/1/2), `rat_termina_modifier_from_underline(n)`
(None/Single/Double/Curly/Dotted/Dashed = 0..5, any
non-None reads as UNDERLINED),
`rat_termina_modifier_from_blink(n)` (None/Slow/
Rapid = 0/1/2).

Terminal glue: `rat_terminal_new_termina()`,
`rat_terminal_new_termina_viewport(kind, x, y, w, h,
cursor_row)`, `rat_terminal_autoresize_termina(term,
b)`, `rat_terminal_draw_termina(term, b)` /
`rat_terminal_draw_termina_to(term, b, out)`,
`rat_terminal_clear_termina_to(term, out)` /
`rat_terminal_clear_termina(term, b)`; same viewport
rules as the crossterm glue.

Input: `TerminaEventParser` with
`rat_termina_event_parser_new/feed/next/pending/
flush_esc` parses termina event shapes into Event:
plain chars (uppercase carries SHIFT), Enter/Tab,
LF as Ctrl+J, BS as Ctrl+H, 0x00 as Ctrl+Space,
Ctrl letters, Alt prefix, ESC ESC as one Escape,
SS3 and CSI arrows/Home/End/BackTab, modifier mask
and key kind (press/repeat/release; caps/num lock
bits land in state in the tilde/kitty forms and are
dropped in the modifier form, as upstream),
Insert/Delete/PageUp/PageDown and
F keys in tilde form (the upstream table as
written: 28~ is F13, 31~ is F14), kitty CSI-u
(functional/media/modifier keys, shifted alternate
consumes SHIFT), mouse in SGR (release and drag
keep the button, modifier bits reported), X10 and
rxvt encodings, bracketed paste text via
`rat_event_text`, focus gained/lost and CPR as
RAT_EVENT_CURSOR_POSITION; unsupported sequences
(modifyOtherKeys, unknown tilde keys) are
RAT_EVENT_UNSUPPORTED (8) and parsing resyncs on
the following bytes. No resize event from the
parser (upstream resize comes from SIGWINCH); the
interactive demo in termina mode still reads keys
through the crossterm-shaped reader, which supplies
the SIGWINCH resize.

Aliases: every termina free fn has a Banglish alias
(termina stays Latin, e.g. `rat_termina_notun`,
`rat_termina_anko_te`, `rat_terminal_anko_termina`)
and a Bangla alias (রাট_টার্মিনা_নতুন,
রাট_টার্মিনা_আঁকো_তে, রাট_টার্মিনাল_আঁকো_টার্মিনা),
1:1:1; 61 new English free fns, 515/515/515 total.

## Termwiz backend (Step 15)

`TermwizBackend` (fd + stateful surface mirror;
methods mirror the free fns) is the
ratatui-termwiz 0.1.2 / termwiz 0.23.3 backend
shape, pinned to an xterm-256color profile:
`rat_termwiz_new()` (stdout, probed size) /
`rat_termwiz_new_fd(fd)` /
`rat_termwiz_new_sized(fd, w, h)`, `rat_termwiz_fd(b)`,
`rat_termwiz_resize(b, w, h)` (resizes the surface
mirror). Colour: `rat_termwiz_set_color_level(b,
level)` / `rat_termwiz_color_level(b)` with levels
Mono 0, Sixteen 1, TwoFiftySix 2, TrueColor 3
(probed at construction), and
`rat_termwiz_set_no_color(b, flag)` /
`rat_termwiz_no_color(b)` (NO_COLOR probed at
construction; on reads as mono).

Draw is queue + flush, unlike the stateless
backends: `rat_termwiz_draw_to(b, prev, cur, out)`
queues the buffer diff into the surface, appends
nothing to `out`, and returns the queued cell
count; `rat_termwiz_draw(b, prev, cur)` queues and
flushes to the fd. `rat_termwiz_flush_to(b, out)`
emits and returns the byte count;
`rat_termwiz_flush(b)` emits to the fd. The first
flush repaints: hide ESC[?25l, clear ESC[H ESC[2J,
CRLF-separated lines with trailing default spaces
trimmed (styled spaces kept), per attr run a
grouped reset ESC(B ESC[0[;1][;2][;4][;7][;5][;8]m
(bold, dim, underlined, reversed, slow blink,
hidden in that order) followed by rapid ESC[6m,
italic ESC[3m and crossed-out ESC[9m when set,
then fg/bg (palette colours classic 30-37/90-97
and 40-47/100-107, Indexed 38;5;n / 48;5;n, RGB
38:2::r:g:b / 48:2::r:g:b at truecolor, degraded
to ESC[39m / ESC[49m below truecolor, no colour
sequences at mono or under NO_COLOR; underline
colour is never emitted), cursor absolute at the
end ((0, 0) is ESC[H, otherwise ESC[{y+1};{x+1}H)
and show ESC[?12l ESC[?25h when the cursor is
visible. Later flushes replay the queued changes
as a delta: per cell cup + attrs + symbol (cup
before attr bytes, attr dedup across cells),
cursor absolute and show trailer as above; when
the queue exceeds 3 + 1.2 * w * h changes the
flush repaints instead. A red "hi" on a sized 4x1
surface flushes 43 bytes (demo/consumer line).

Commands queue like draw (the `*_to` form appends
nothing and the change rides the next flush; the
fd form queues and flushes):
`rat_termwiz_clear_to(b, out)` /
`rat_termwiz_clear(b)`,
`rat_termwiz_clear_region_to(b, kind, out)` /
`rat_termwiz_clear_region(b, kind)` (RAT_CLEAR_*;
All is ok, every other kind returns -1 and queues
nothing), `rat_termwiz_append_lines_to(b, n, out)`
/ `rat_termwiz_append_lines(b, n)` (no-op, returns
0), `rat_termwiz_hide_cursor_to(b, out)` /
`rat_termwiz_hide_cursor(b)`,
`rat_termwiz_show_cursor_to(b, out)` /
`rat_termwiz_show_cursor(b)`,
`rat_termwiz_set_cursor_position_to(b, x, y, out)`
/ `rat_termwiz_set_cursor_position(b, x, y)`,
`rat_termwiz_scroll_region_up_to(b, start, end,
amount, out)` / `rat_termwiz_scroll_region_up(b,
...)` and the `down` pair (replayed in the delta
flush as ESC[{start+1};{end}r + ESC[{amount}S/T +
ESC[1;{rows}r), `rat_termwiz_set_title_to(b, title,
out)` / `rat_termwiz_set_title(b, title)` (rides
the repaint flush).

Size and cursor: `rat_termwiz_size(b)` is the
surface size (stale until resize/autoresize);
`rat_termwiz_terminal_size()`,
`rat_termwiz_window_size(b)` and
`rat_termwiz_window_pixels(b)` probe live;
`rat_termwiz_is_tty(fd)` is 1/0.
`rat_termwiz_get_cursor_position(b)` reads the
surface mirror Position, 0-based; no CPR query is
written.

Wrappers (byte appenders returning bytes appended,
plus `rat_termwiz_drop(b)` on the fd):
`rat_termwiz_enter_alternate_screen_to(out)` /
`rat_termwiz_leave_alternate_screen_to(out)`
(ESC[?1049h/l), `rat_termwiz_enable_mouse_capture_to(out)`
(1003/1006, no 1000/1002/1015) /
`rat_termwiz_disable_mouse_capture_to(out)` (exact
reverse), `rat_termwiz_enable_bracketed_paste_to(out)`
/ `rat_termwiz_disable_bracketed_paste_to(out)`
(ESC[?2004h/l), `rat_termwiz_drop_to(b, out)` /
`rat_termwiz_drop(b)` (cnorm ESC[?12l ESC[?25h,
2004l, 1006l, 1003l, ESC[>4;0m, 1049l; 51 bytes),
`rat_termwiz_raw_mode_enable_fd(fd)` (cfmakeraw on
the fd and emits bracketed paste, mouse capture
and modifyOtherKeys) /
`rat_termwiz_raw_mode_disable()` /
`rat_termwiz_raw_mode_suspend()` /
`rat_termwiz_raw_mode_activate(fd)` (shared
saved-termios globals, RT7; the interactive demo
restores through the shared `rat_raw_mode_disable`,
which is silent). Conversions:
`rat_termwiz_color_from_palette(index)` (always
Indexed, even below 16) /
`rat_termwiz_color_to_palette(color)` (named and
indexed map back, -1 for Reset/RGB),
`rat_termwiz_style_fg(color)` /
`rat_termwiz_style_bg(color)`, and
`rat_termwiz_modifier_from_intensity(n)` (Normal/
Bold/Dim = 0/1/2),
`rat_termwiz_modifier_from_underline(n)` (None/
Single/Double/Curly/Dotted/Dashed = 0..5, any
non-None reads as UNDERLINED),
`rat_termwiz_modifier_from_blink(n)` (None/Slow/
Rapid = 0/1/2).

Terminal glue: `rat_terminal_new_termwiz()`,
`rat_terminal_new_termwiz_viewport(kind, x, y, w, h,
cursor_row)`, `rat_terminal_autoresize_termwiz(term,
b)` (also resizes the surface mirror, so the next
draw repaints), `rat_terminal_draw_termwiz(term, b)`
/ `rat_terminal_draw_termwiz_to(term, b, out)`,
`rat_terminal_clear_termwiz_to(term, b, out)` /
`rat_terminal_clear_termwiz(term, b)`; same viewport
rules as the crossterm glue.

Input: `TermwizEventParser` with
`rat_termwiz_event_parser_new/feed/next/pending/
flush_esc` parses termwiz event shapes into Event:
plain chars carry no SHIFT (uppercase included),
Enter/Tab/Backspace, Ctrl letters as Char +
CONTROL, Alt prefix (ESC + key, still no SHIFT),
ESC ESC as Escape with ALT, CSI and SS3
arrows/Home/End/BackTab with modifier mask, F keys
in SS3 and tilde form, Insert/Delete/PageUp/
PageDown tilde keys, kitty CSI-u and
modifyOtherKeys (both parse), SGR mouse with
1-based wire coordinates kept as-is and release
carrying RAT_MOUSE_NONE (upstream MouseButtons::NONE),
drag keeps its button, moved/wheel shapes,
bracketed paste text via `rat_event_text`;
unsupported sequences are RAT_EVENT_UNSUPPORTED
(8) and parsing resyncs on the following bytes.
No resize event from the parser; the interactive
demo in termwiz mode still reads keys through the
crossterm-shaped reader, which supplies the
SIGWINCH resize.

Aliases: every termwiz free fn has a Banglish alias
(termwiz stays Latin, e.g. `rat_termwiz_notun`)
and a Bangla alias (রাট_টার্মউইজ_নতুন), 1:1:1;
69 new English free fns, 584/584/584 total
(N counted from src/ratatui/termwiz.prr at
integration).

## Step 16 partials hardening

- Symbols: `rat_symbol_braille(pattern, out)`,
  `rat_symbol_half_block(kind, out)` with
  `RAT_SYM_HALF_UPPER/LOWER/FULL`,
  `rat_symbol_quadrant/sextant/octant(pattern, out)`
  (upstream row-major bit-pattern order), and
  `rat_symbol_merge(strategy, prev, next, out)` with
  `RAT_MERGE_REPLACE/EXACT/FUZZY` plus
  `rat_cell_merge_symbol(cell, strategy, symbol)`.
  Out-of-range pattern/kind/strategy appends nothing
  and returns false (cell form returns 0, unchanged).
- Stylize: `rat_<style|span|line|text>_not_<modifier>`
  for the nine modifiers, and named-color shorthands
  `rat_<style|line|text>_<color>` /
  `rat_<style|line|text>_on_<color>` for the sixteen
  named colors, mirroring the existing Span set.
  Copy-return; Line/Text set the line/text style only.
- BufferDiff iterator: `rat_buffer_diff(prev, next)`,
  `rat_buffer_diff_next(diff)` (1 current / 0 done),
  `rat_buffer_diff_x/y/cell(diff)`,
  `rat_buffer_diff_remaining(diff)`; same updates and
  order as `rat_buffer_diff_len` / `_nth_*`.
- `rat_buffer_clone(src)` copies the full cell records
  including diff_option/skip; `rat_ansi_diff` honours
  CellDiffOption Skip/AlwaysUpdate/ForcedWidth and
  the skip flag.
- Paragraph grapheme style is now
  Text.style patched by line style patched by span
  style, as upstream.

Aliases: every Step 16 free fn has a Banglish and a
Bangla alias, 1:1:1 (not_* is `_na` / `_না`);
146 new English free fns, 730/730/730 total.
