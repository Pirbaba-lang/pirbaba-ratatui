# Changelog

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

Not yet: List, Table, Tabs, Chart, Canvas, Scrollbar,
Sparkline, BarChart, Gauge, calendar, macros, and
crossterm/event backends. See docs/PARITY.md for the
honest have/partial/missing matrix.
