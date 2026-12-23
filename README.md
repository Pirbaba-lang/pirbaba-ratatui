# pirbaba-ratatui

A Pirbaba copy of [ratatui](https://github.com/ratatui/ratatui)
(the Rust terminal UI library), built by dogfooding:
real projects written in Pirbaba, with every compiler
problem logged with a minimal repro (see
docs/PIRBABA_PROBLEMS.md).

Against ratatui **0.30.2** on released Pirbaba
**0.13.1**: layout, style, text, buffer, symbols, the
Block/Paragraph/Clear/List/Table/Tabs/Scrollbar/Gauge/
LineGauge/Sparkline/BarChart widgets (with
ListState/TableState/ScrollbarState), Terminal/Frame
over a test backend, and an ANSI diff emitter.
Everything else (Chart, Canvas, calendar, macros,
crossterm and events) is missing and listed honestly
in [docs/PARITY.md](docs/PARITY.md).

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
LineGauge, Sparkline, BarChart, BarGroup, Bar,
Terminal, Frame; the table cell is TableCell because
Cell is the
buffer cell and Pirbaba has no type aliases);
constructors and entry points are `rat_*` free
functions with Banglish and Bangla aliases.

## Examples and tests

- `examples/demo` — dashboard scene (layout split,
  bordered blocks, Tabs, List, Table, styled
  paragraph, Scrollbar, Gauge, Sparkline, BarChart)
  through Terminal/Frame, printed as a snapshot.
- `examples/consumer` — small downstream consumer
  proof; prints one deterministic line.
- `tests/cases` — counted in-binary assertions;
  prints `PASS n/n` and exits nonzero on any failure.
- `tools/scenes` + `tools/oracle` — differential
  harness: 39 fixed scenes rendered by this package
  and by real ratatui 0.30.2, compared byte for byte.

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
PIRBABA_SCENES=tools/scenes/ratatui-scenes \
ORACLE=tools/oracle/target/release/ratatui-oracle \
  sh scripts/scene_compare.sh
```

Proof is GitHub Actions CI only (`.github/workflows/ci.yml`):
one job builds demo/consumer/cases/scenes and runs the
counted cases, the other builds the real-ratatui oracle
and diffs the 39 scenes.

## Status

0.2.0, Step 2 widgets breadth. Proven in CI run
51219970972 (commit dc551fb, Pirbaba 0.13.1, both jobs
green): in-binary cases PASS 413/413 (235 Step 1 + 51
List + 52 Table + 31 Tabs + 44 Scrollbar), run_tests
17/17, differential scenes exact 25/25 vs real ratatui
0.30.2 (12 Step 1 + 13 new).
Free-function aliases: 55 English / 55 Banglish / 55
Bangla (type names English-only, CL1; method names
English-only). Parity vs 0.30.2: 17 have / 15 partial /
13 missing (docs/PARITY.md). Compiler problems RT1-RT3
in docs/PIRBABA_PROBLEMS.md; Step 2 found no new ones.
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
