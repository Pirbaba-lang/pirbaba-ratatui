# API reference

pirbaba-ratatui 0.1.0, mirroring ratatui 0.30.2 core.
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
- Border symbol positions: `RAT_SYM_TOP_LEFT`,
  `RAT_SYM_TOP_RIGHT`, `RAT_SYM_BOTTOM_LEFT`,
  `RAT_SYM_BOTTOM_RIGHT`, `RAT_SYM_HORIZONTAL`,
  `RAT_SYM_VERTICAL` (plus any `RAT_SYM_BLOCK_*` subset
  the library exposes)

## Color

A color is one `songkhya`. Named colors encode as their
kind (0..16); RGB and indexed colors pack their payload.

- `rat_color_named(kind) -> songkhya`
- `rat_color_rgb(r, g, b) -> songkhya`
- `rat_color_indexed(i) -> songkhya`
- `rat_color_kind(c)`, `rat_color_r(c)`, `rat_color_g(c)`,
  `rat_color_b(c)`, `rat_color_index(c)`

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
  `set_spacing(n)`, `add_length(n)`, `add_percentage(n)`,
  `add_ratio(num, den)`, `add_min(n)`, `add_max(n)`,
  `add_fill(n)` (each `add_*` returns the new constraint
  count), `constraint_count()`, `split(&Rect) -> count`,
  `rect_at(i) -> Rect`

Solver (deterministic; diverges from upstream cassowary
outside unambiguous sets, see docs/PARITY.md):
available extent is `extent - spacing * (n - 1)`,
clamped at 0. Base sizes: Length = n,
Percentage = floor(avail * p / 100),
Ratio = floor(avail * num / den), Min = n, Max = n,
Fill = 0. Extra space goes to Fill entries weighted by
their weight (largest remainder, ties to the first), or
to the last entry when there is no Fill. Overfull
layouts shrink from last to first, never below the Min
floor for Min entries and never below 0. Rects run
along the direction; the cross axis is the full extent.

## Style

- `rat_style_new() -> Style` (fg/bg unset, no modifiers)
- Methods mutate in place and return 1: `fg(color)`,
  `bg(color)`, `add_modifier(bits)`, `sub_modifier(bits)`
- `patch(&Style) -> Style` returns a new style: the
  other style wins where it sets fg/bg, its added
  modifiers are added, its subtracted modifiers removed
- `has_fg() -> bul`, `has_bg() -> bul`, `fg_color()`,
  `bg_color()` (-1 when unset), `modifier()`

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

## Widgets

Block:

- `rat_block_new() -> Block`
- Builder-style setters (mutate, return 1):
  `borders(bits)`, `border_type(t)`, `title(&lekha)`,
  `title_alignment(a)`, `padding(left, right, top, bottom)`,
  `style(&Style)`, `border_style(&Style)`,
  `title_style(&Style)`
- `inner(&Rect) -> Rect`: area inside borders, title
  row, and padding (a top title consumes the top row
  even without a top border, as upstream)
- `render(&bodlano Buffer, &Rect)`: fills the area
  style, draws borders (corners only where both
  adjacent borders are present), then the title on the
  top row inside the side borders, truncated to fit

Paragraph:

- `rat_paragraph_new(&lekha) -> Paragraph`,
  `rat_paragraph_from_text(&Text) -> Paragraph`
- Setters: `wrap(trim: bul)` (word wrap on/off plus
  trim of leading whitespace on wrapped lines),
  `alignment(a)`, `scroll(y)` (skips wrapped lines),
  `style(&Style)`, `block(&Block)`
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
  `set_string(x, y, &lekha, &Style) -> next x`
- `rat_ansi_diff(&Buffer prev, &Buffer cur, &bodlano nijlekha) -> changed cells`:
  emits `ESC[{y+1};{x+1}H` cursor moves plus SGR
  sequences (reset, bold/dim/italic/underline/blink/
  reverse/hidden/crossed-out; fg 30-37/90-97,
  bg 40-47/100-107, RGB `38;2;r;g;b` / `48;2;r;g;b`,
  indexed `38;5;n` / `48;5;n`) and the cell symbol.
  Grouping of sequences is an implementation detail.
