# pirbaba-ratatui

A Pirbaba copy of [ratatui](https://github.com/ratatui/ratatui)
(the Rust terminal UI library), built by dogfooding:
real projects written in Pirbaba, with every compiler
problem logged with a minimal repro (see
docs/PIRBABA_PROBLEMS.md).

Against ratatui **0.30.2** on released Pirbaba
**0.13.1**: Flex layout, style, text, buffer, symbols,
the Block/Paragraph/Clear/List/Table/Tabs/Scrollbar/
Gauge/LineGauge/Sparkline/BarChart/Canvas/Chart/Fill/
RatatuiLogo/RatatuiMascot/calendar Monthly widgets
(with ListState/TableState/ScrollbarState),
Terminal/Frame over a test backend, an ANSI diff
emitter, and the crossterm backend + events (raw
mode incl. /dev/tty, alternate screen, viewport
Fullscreen/Inline/Fixed, NO_COLOR, SIGWINCH resize,
cursor get, underline colour, key/mouse/paste/focus
parser incl. kitty functional/media/modifier keys,
over direct libc FFI). Serde-format JSON serialization (exact upstream
shapes, differential-proven in CI) covers the core
types and widget states. Macros equivalent to
ratatui-macros 0.7.2 (span/line/text/row/vertical/
horizontal, trilingual names, 4-element cap — RT13).
The termion backend (ratatui-termion 0.1.2: draw,
clear, cursor, size, scroll regions,
alternate-screen/mouse/raw wrappers, termion input
parser), the termina backend (ratatui-termina
0.1.0 / termina 0.3.3: grouped-SGR draw with
palette collapse, underline colour and chunk
splitting, clear, cursor, size, scroll regions,
alternate-screen/mouse/bracketed-paste/focus/raw
wrappers, termina input parser) and the termwiz
backend (ratatui-termwiz 0.1.2 / termwiz 0.23.3:
stateful surface mirror with queue + flush, first-
flush repaint and queued-change delta replay,
colour-level degradation, clear, cursor mirror,
size, scroll regions, alternate-screen/mouse/
bracketed-paste/raw wrappers, termwiz input parser)
are byte-matched against the real backends in CI.
What remains narrower than upstream is listed
honestly in [docs/PARITY.md](docs/PARITY.md).

## Usage

```toml
[dependencies]
ratatui = { path = "../pirbaba-ratatui" }
```

```pirbaba
byabohar alloc;
byabohar io;
byabohar string;
byabohar ratatui;

kaj mul() -> songkhya {
  dhoro bodlano term: Terminal = rat_terminal_new_test(20, 5);
  dhoro bodlano frame: Frame = term.frame();
  dhoro bodlano area: Rect = frame.area();
  dhoro bodlano block: Block = rat_block_new();
  dhoro b1: songkhya = block.borders(RAT_BORDER_ALL);
  dhoro b2: songkhya = block.title("Hello");
  dhoro bodlano para: Paragraph = rat_paragraph_new("world");
  dhoro b3: songkhya = para.block(&block);
  dhoro r: songkhya = frame.render_paragraph(&para, &area);
  dhoro bodlano snap: nijlekha = nijlekha_notun();
  dhoro a: songkhya = nijlekha_shuru(&bodlano snap);
  dhoro ok: bul = term.snapshot(&bodlano snap);
  dhoro p1: songkhya = nijlekha_chhapao(&snap);
  dhoro p2: songkhya = chhapao_line("");
  ferot 0;
}
```

The full API is in [docs/API.md](docs/API.md). Types
keep their upstream English names (Rect, Layout,
Style, Span, Line, Text, Buffer, Cell, Block,
Paragraph, List, ListItem, ListState, Table, Row,
TableState, Tabs, Scrollbar, ScrollbarState, Gauge,
LineGauge, Sparkline, BarChart, BarGroup, Bar, Canvas,
Points, CanvasLine, FilledLine, Rectangle, Circle, Map,
Chart, Axis, Dataset, Fill, RatatuiLogo,
RatatuiMascot, Monthly, CalendarEventStore, Terminal,
Frame; the table cell
is TableCell because
Cell is the
buffer cell and Pirbaba has no type aliases);
constructors and entry points are `rat_*` free
functions with Banglish and Bangla aliases.

## Examples and tests

- `examples/demo` — dashboard scene (layout split,
  bordered blocks, Tabs, List, Table, styled
  paragraph, Scrollbar, Gauge, Sparkline, BarChart,
  Canvas world map, Chart, calendar, logo, mascot,
  Fill) through Terminal/Frame,
  printed as a snapshot.
- `examples/consumer` — small downstream consumer
  proof; prints one deterministic line.
- `examples/interactive` — raw mode + alternate
  screen + event loop list demo (j/k/arrows, q quit);
  run it in a real terminal. Pass `termion` to run
  the same demo on the termion backend, `termina`
  for the termina backend (mouse, bracketed paste
  and focus tracking included), or `termwiz` for
  the termwiz backend (surface repaint/delta,
  mouse and bracketed paste included).
- `tests/cases` — counted in-binary assertions;
  prints `PASS n/n` and exits nonzero on any failure.
- `tools/scenes` + `tools/oracle` — differential
  harness: 89 buffer scenes + 39 byte scenes rendered
  by this package and by real ratatui 0.30.2,
  compared byte for byte, plus 1820 layout Flex
  matrix records (rects and spacers).
- `tools/pty-harness` — runs the interactive demo
  on a real pty in CI and asserts keys, clean exit
  and termios restore.

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
PIRBABA_SCENES=tools/scenes/ratatui-scenes \
ORACLE=tools/oracle/target/release/ratatui-oracle \
  sh scripts/scene_compare.sh
```

Proof is GitHub Actions CI only (`.github/workflows/ci.yml`):
one job builds demo/consumer/interactive/cases/scenes
and runs the counted cases, the other builds the
real-ratatui oracle, diffs the 89 buffer scenes + 39
byte scenes (both NO_COLOR modes) + 1820 layout Flex
matrix records, and runs the interactive demo on a
pty (incl. resize, in crossterm, termion, termina
and termwiz modes).

## Status

0.15.0, Step 15 termwiz backend (ratatui-termwiz
0.1.2 / termwiz 0.23.3 stateful surface mirror,
queue + flush repaint/delta draw, colour levels,
clear, cursor mirror, size, scroll regions,
alternate-screen/mouse/bracketed-paste/raw
wrappers, termwiz input parser), on released
Pirbaba 0.13.1. The library body lives in src/ratatui/*.prr
(core, layout, style, buffer, widgets, block,
terminal, list, table, tabs, scrollbar, gauge,
sparkline, barchart, canvas, chart, backend, events,
termion, termina, termwiz, fill_logo, calendar, serde, aliases,
macros), spliced by
src/lib.prr in original source order under the
~1 MiB per-module cap (CL52); largest module is
canvas.prr at ~128 KB. Widget-stored styles keep
sub_modifier and underline colour in a packed
style word. CI
verdict and exact counts are in CHANGELOG.md. One layout matrix record (f0-fam34,
Legacy Length(3)+Min(4)+Length(1)+Min(4) in extent
10) is a degenerate optimum whose vertex flips
between oracle runs, so an occasional rerun can show
1819/1820 on that record alone. No matrix class is
excluded.
Free-function aliases: 584 English / 584
Banglish / 584 Bangla (69 Step 15 termwiz
free fns, counted from src/ratatui/termwiz.prr at
integration; type names English-only, CL1; method
names English-only). Parity vs 0.30.2: 22 have /
25 partial / 0 missing (docs/PARITY.md). Compiler
problems RT1-RT14 in docs/PIRBABA_PROBLEMS.md. RT3 is worked around with
direct libc FFI, not fixed. Not 1.0, no API freeze.

## License

MIT. See LICENSE and NOTICE. Upstream ratatui is
Copyright (c) 2016-2022 Florian Dehau and
Copyright (c) 2023-2026 The Ratatui Developers.
