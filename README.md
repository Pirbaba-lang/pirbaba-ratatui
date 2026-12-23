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
mode, alternate screen, key/mouse/paste/focus parser
over direct libc FFI). Everything else (macros, serde,
termion/termwiz/termina backends) is missing and
listed honestly in [docs/PARITY.md](docs/PARITY.md).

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
  run it in a real terminal.
- `tests/cases` — counted in-binary assertions;
  prints `PASS n/n` and exits nonzero on any failure.
- `tools/scenes` + `tools/oracle` — differential
  harness: 61 buffer scenes + 6 byte scenes rendered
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
real-ratatui oracle, diffs the 61 buffer scenes + 6
byte scenes + 1820 layout Flex matrix records, and
runs the interactive demo on a pty.

## Status

0.7.0, Step 7 layout Flex hardening: **CI red, not
proven**. First push fc6aa4d (CI 51263521498, both
jobs red: cases 1543/1690, run_tests 12/27, scenes
54/61, bytes 6/6, layout matrix 419/1820) and one
consolidated fix round 7dfe928 (CI 51263796960, both
jobs red: cases 1579/1690, run_tests 18/27, scenes
57/61, bytes 6/6, layout matrix 978/1820; pty step
skipped after the differential failure). The last
proven release remains 0.6.0 Step 6 (CI 51261384983
green, cases 1539/1539, scenes 61/61 + bytes 6/6).
Free-function aliases: 130 English / 130 Banglish /
130 Bangla (type names English-only, CL1; method
names English-only). Parity vs 0.30.2: 18 have /
24 partial / 3 missing (docs/PARITY.md; Flex is
partial until the solver is proven). Compiler
problems RT1-RT10 in docs/PIRBABA_PROBLEMS.md; Step 7
found no new Pirbaba problem. RT3 is worked around
with direct libc FFI, not fixed. The layout solver
builds upstream's weighted cassowary constraint
system (Flex modes, spacers, strength hierarchy) and
solves the same objective as a linear program, but
the boundary-position indexing is off by one (the
extent is substituted at v(2n) instead of v(2n+1)),
so multi-segment splits are wrong; see
docs/PARITY.md. Not 1.0, no API freeze.

## License

MIT. See LICENSE and NOTICE. Upstream ratatui is
Copyright (c) 2016-2022 Florian Dehau and
Copyright (c) 2023-2026 The Ratatui Developers.
