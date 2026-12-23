# pirbaba-ratatui

A Pirbaba copy of [ratatui](https://github.com/ratatui/ratatui)
(the Rust terminal UI library), built by dogfooding:
real projects written in Pirbaba, with every compiler
problem logged with a minimal repro (see
docs/PIRBABA_PROBLEMS.md).

Against ratatui **0.30.2** on released Pirbaba
**0.13.1**: layout, style, text, buffer, symbols, the
Block/Paragraph/Clear/List/Table/Tabs/Scrollbar/Gauge/
LineGauge/Sparkline/BarChart/Canvas/Chart widgets (with
ListState/TableState/ScrollbarState), Terminal/Frame
over a test backend, and an ANSI diff emitter.
Everything else (calendar, macros, crossterm and
events) is missing and listed honestly in
[docs/PARITY.md](docs/PARITY.md).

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
Chart, Axis, Dataset, Terminal, Frame; the table cell
is TableCell because
Cell is the
buffer cell and Pirbaba has no type aliases);
constructors and entry points are `rat_*` free
functions with Banglish and Bangla aliases.

## Examples and tests

- `examples/demo` — dashboard scene (layout split,
  bordered blocks, Tabs, List, Table, styled
  paragraph, Scrollbar, Gauge, Sparkline, BarChart,
  Canvas world map, Chart) through Terminal/Frame,
  printed as a snapshot.
- `examples/consumer` — small downstream consumer
  proof; prints one deterministic line.
- `examples/interactive` — raw mode + alternate
  screen + event loop list demo (j/k/arrows, q quit);
  run it in a real terminal.
- `tests/cases` — counted in-binary assertions;
  prints `PASS n/n` and exits nonzero on any failure.
- `tools/scenes` + `tools/oracle` — differential
  harness: 51 buffer scenes + 6 byte scenes rendered
  by this package and by real ratatui 0.30.2,
  compared byte for byte.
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
real-ratatui oracle, diffs the 51 buffer scenes + 6
byte scenes, and runs the interactive demo on a pty.

## Status

0.5.0, Step 5 interactive backend. Proven in CI run
51259473646 (commit ca9c30d, Pirbaba 0.13.1, both
jobs green): cases PASS 1323/1323 (861 Steps 1-4 +
61 backend + 401 events), run_tests 25/25,
differential buffer scenes exact 51/51 and byte
scenes exact 6/6 vs real ratatui 0.30.2, and the
interactive demo proven on a real pty (raw mode,
j/Down/k/Up move the selection, q exits 0, termios
restored). Free-function aliases: 112 English / 112
Banglish / 112 Bangla (type names English-only, CL1;
method names English-only). Parity vs 0.30.2: 17
have / 21 partial / 7 missing (docs/PARITY.md).
Compiler problems RT1-RT9 in
docs/PIRBABA_PROBLEMS.md; Step 5 found RT7 (mutable
globals unsupported prebuilt), RT8 (extern names
pollute the global namespace) and RT9 (path-dep
fetch walks unrelated cargo target dirs). RT3 is
worked around with direct libc FFI, not fixed.
The layout solver is a documented deterministic
approximation, not upstream's cassowary solver; it
matches on unambiguous constraint sets (the
differential scenes use only those) and diverges
elsewhere — see docs/PARITY.md before relying on
exotic constraint mixes. Not 1.0, no API freeze.

## License

MIT. See LICENSE and NOTICE. Upstream ratatui is
Copyright (c) 2016-2022 Florian Dehau and
Copyright (c) 2023-2026 The Ratatui Developers.
