//! Scene oracle: renders the fixed pirbaba-ratatui scene
//! list with the real ratatui 0.30.2 and prints each
//! scene in the identical format as tools/scenes:
//!   SCENE <name> <w>x<h>
//!   <snapshot rows>
//!   END
//! Snapshot rows are the concatenation of cell symbols,
//! joined by '\n' with no trailing newline; trailing
//! spaces are kept. Cells hidden behind a multi-width
//! symbol contribute nothing: upstream does not store an
//! empty symbol there (the following cells are reset, so
//! `symbol()` returns " "), so this mirrors the width
//! skipping in upstream's own buffer view instead.

use ratatui::buffer::{Buffer, Cell as BufferCell, CellDiffOption, CellWidth};
use ratatui::backend::{Backend, CrosstermBackend, TermionBackend};
use ratatui::{Terminal, TerminalOptions, Viewport};
use ratatui::layout::{
    Alignment, Constraint, Direction, Flex, Layout, Margin, Offset, Position, Rect, Size,
    Spacing, VerticalAlignment,
};
use ratatui::macros::{constraints, horizontal, line, row, span, text, vertical};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Masked, Span, Text};
use ratatui::symbols;
use ratatui::widgets::canvas::{
    Canvas, Circle, FilledLine, Line as CanvasLine, Map, MapResolution, Points, Rectangle,
};
use ratatui::widgets::calendar::{CalendarEventStore, Monthly};
use ratatui::widgets::{
    Axis, Bar, BarChart, BarGroup, Block, BorderType, Borders, Cell, Chart, Clear, Dataset, Fill,
    Gauge, GraphType, HighlightSpacing, LegendPosition, LineGauge, List, ListDirection,
    ListState, MascotEyeColor, Padding, Paragraph, RatatuiLogo, RatatuiMascot, RenderDirection,
    Row, ScrollDirection, Scrollbar, ScrollbarOrientation, ScrollbarState, Sparkline,
    SparklineBar, StatefulWidget, Table, TableState, Tabs,
    Widget, Wrap,
};
use time::{Date, Month};

fn snapshot(buf: &Buffer) -> String {
    let width = usize::from(buf.area.width);
    let mut rows: Vec<String> = Vec::new();
    if width == 0 {
        return String::new();
    }
    for cells in buf.content.chunks(width) {
        let mut row = String::new();
        let mut skip: u16 = 0;
        for cell in cells {
            if skip == 0 {
                row.push_str(cell.symbol());
            }
            skip = skip.max(cell.cell_width()).saturating_sub(1);
        }
        rows.push(row);
    }
    rows.join("\n")
}

fn print_scene(name: &str, buf: &Buffer) {
    println!("SCENE {} {}x{}", name, buf.area.width, buf.area.height);
    println!("{}", snapshot(buf));
    println!("END");
}

fn scene_plain_title() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    Block::bordered().title("Hello").render(area, &mut buf);
    print_scene("plain-title", &buf);
}

fn scene_rounded_centered() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Hi")
        .title_alignment(Alignment::Center)
        .render(area, &mut buf);
    print_scene("rounded-centered", &buf);
}

fn scene_double_borders() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .render(area, &mut buf);
    print_scene("double-borders", &buf);
}

fn scene_thick_padding() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .padding(Padding::new(2, 1, 1, 0));
    Paragraph::new("inside text")
        .block(block)
        .render(area, &mut buf);
    print_scene("thick-padding", &buf);
}

fn scene_wrap_trim() {
    let area = Rect::new(0, 0, 16, 6);
    let mut buf = Buffer::empty(area);
    Paragraph::new("alpha beta gamma delta epsilon")
        .wrap(Wrap { trim: true })
        .render(area, &mut buf);
    print_scene("wrap-trim", &buf);
}

fn scene_nowrap_right() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Paragraph::new("short\nlonger line here ok")
        .alignment(Alignment::Right)
        .render(area, &mut buf);
    print_scene("nowrap-right", &buf);
}

fn scene_layout_vertical() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    let outer = Block::bordered().title("Layout");
    let inner = outer.inner(area);
    outer.render(area, &mut buf);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Fill(1)])
        .split(inner);
    Block::bordered().title("Top").render(rows[0], &mut buf);
    Block::bordered().title("Body").render(rows[1], &mut buf);
    print_scene("layout-vertical", &buf);
}

fn scene_layout_horizontal() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);
    Block::bordered().title("Left").render(cols[0], &mut buf);
    Block::bordered().title("Right").render(cols[1], &mut buf);
    print_scene("layout-horizontal", &buf);
}

fn scene_styled_spans() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    let line = Line::from(vec![
        Span::styled(
            "Hello ",
            Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::styled("world", Style::new().fg(Color::Green)),
        Span::raw("!"),
    ]);
    Paragraph::new(line).render(area, &mut buf);
    print_scene("styled-spans", &buf);
}

fn scene_wide_cjk() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Paragraph::new("a世界b")
        .block(Block::bordered().title("Wide"))
        .render(area, &mut buf);
    print_scene("wide-cjk", &buf);
}

fn scene_clear_area() {
    let area = Rect::new(0, 0, 12, 4);
    let mut buf = Buffer::empty(area);
    for y in 0..4 {
        buf.set_string(0, y, "XXXXXXXXXXXX", Style::new());
    }
    Clear.render(Rect::new(2, 1, 6, 2), &mut buf);
    print_scene("clear-area", &buf);
}

fn scene_paragraph_scroll() {
    let area = Rect::new(0, 0, 16, 5);
    let mut buf = Buffer::empty(area);
    Paragraph::new("one\ntwo\nthree\nfour\nfive\nsix")
        .scroll((2, 0))
        .render(area, &mut buf);
    print_scene("paragraph-scroll", &buf);
}

// List scenes (Step 2), oracle side. Coordinator:
// merge the imports into tools/oracle/src/main.rs
// (extend the existing ratatui::widgets use with List,
// ListDirection, ListState, StatefulWidget), insert
// these fns before main, and add the four calls in
// main, in this order, matching tools/scenes.
// print_scene / snapshot already exist there.
//
// use ratatui::widgets::{
//     Block, BorderType, Borders, Clear, List, ListDirection,
//     ListState, Padding, Paragraph, StatefulWidget, Widget, Wrap,
// };

fn scene_list_plain() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    let block = Block::bordered().title("Fruits");
    Widget::render(
        List::new(["Apple", "Banana", "Cherry", "Date"]).block(block),
        area,
        &mut buf,
    );
    print_scene("list-plain", &buf);
}

fn scene_list_selected() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    let list = List::new(["Apple", "Banana", "Cherry", "Date", "Elderberry"])
        .highlight_symbol(">> ")
        .highlight_style(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    let mut state = ListState::default();
    state.select(Some(2));
    StatefulWidget::render(list, area, &mut buf, &mut state);
    print_scene("list-selected", &buf);
}

fn scene_list_scrolled() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    let list = List::new([
        "Item 0", "Item 1", "Item 2", "Item 3", "Item 4", "Item 5", "Item 6", "Item 7",
        "Item 8", "Item 9",
    ])
    .highlight_symbol(">> ");
    let mut state = ListState::default();
    state.select(Some(8));
    StatefulWidget::render(list, area, &mut buf, &mut state);
    print_scene("list-scrolled", &buf);
}

fn scene_list_bottom_to_top() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    Widget::render(
        List::new(["Apple", "Banana", "Cherry"]).direction(ListDirection::BottomToTop),
        area,
        &mut buf,
    );
    print_scene("list-bottom-to-top", &buf);
}
// Table scenes for tools/oracle/src/main.rs (real ratatui
// 0.30.2). Coordinator: add Cell, Row, Table, TableState
// and StatefulWidget to the existing use lines, e.g.
//   use ratatui::widgets::{..., Cell, Row, StatefulWidget,
//       Table, TableState};
// (Constraint, Block, Style, Modifier already imported.)
// Cell is used in scene_table_header_rows to exercise the
// upstream Cell type; the rest use Row::new([&str, ..]).

fn scene_table_header_rows() {
    let area = Rect::new(0, 0, 24, 6);
    let mut buf = Buffer::empty(area);
    let header = Row::new(vec![Cell::from("Name"), Cell::from("Age")]);
    let rows = vec![
        Row::new(vec!["Alice", "30"]),
        Row::new(vec!["Bob", "25"]),
    ];
    let table = Table::new(rows, [Constraint::Length(10), Constraint::Fill(1)])
        .header(header)
        .block(Block::bordered().title("People"));
    Widget::render(table, area, &mut buf);
    print_scene("table-header-rows", &buf);
}

fn scene_table_selected() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    let header = Row::new(vec!["Name", "City"]);
    let rows = vec![
        Row::new(vec!["Alice", "Dhaka"]),
        Row::new(vec!["Bob", "Khulna"]),
        Row::new(vec!["Cid", "Sylhet"]),
    ];
    let table = Table::new(rows, [Constraint::Length(8), Constraint::Fill(1)])
        .header(header)
        .highlight_symbol(">> ")
        .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED));
    let mut state = TableState::default().with_selected(Some(1));
    StatefulWidget::render(table, area, &mut buf, &mut state);
    print_scene("table-selected", &buf);
}

fn scene_table_footer() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    let header = Row::new(vec!["Item", "Qty"]);
    let rows = vec![
        Row::new(vec!["Apples", "4"]),
        Row::new(vec!["Pears", "7"]),
    ];
    let footer = Row::new(vec!["Total", "11"]);
    let table = Table::new(
        rows,
        [Constraint::Percentage(50), Constraint::Percentage(50)],
    )
    .header(header)
    .footer(footer)
    .column_spacing(0);
    Widget::render(table, area, &mut buf);
    print_scene("table-footer", &buf);
}

fn scene_table_scrolled() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    let rows = vec![
        Row::new(vec!["row0"]),
        Row::new(vec!["row1"]),
        Row::new(vec!["row2"]),
        Row::new(vec!["row3"]),
        Row::new(vec!["row4"]),
        Row::new(vec!["row5"]),
        Row::new(vec!["row6"]),
        Row::new(vec!["row7"]),
    ];
    let table = Table::new(rows, [Constraint::Fill(1)]).highlight_symbol("> ");
    let mut state = TableState::default().with_selected(Some(6));
    StatefulWidget::render(table, area, &mut buf, &mut state);
    print_scene("table-scrolled", &buf);
}
// Tabs scenes for tools/oracle/src/main.rs (real
// ratatui 0.30.2). The coordinator adds Tabs to the
// widgets import:
//   use ratatui::widgets::{Block, BorderType, Borders,
//       Clear, Padding, Paragraph, Tabs, Widget, Wrap};
// and two calls in main() (order must match
// tools/scenes mul()):
//   scene_tabs_selected();
//   scene_tabs_divider();

fn scene_tabs_selected() {
    let area = Rect::new(0, 0, 30, 3);
    let mut buf = Buffer::empty(area);
    Tabs::new(["Tab1", "Tab2", "Tab3", "Tab4"])
        .block(Block::bordered().title("Tabs"))
        .select(1)
        .render(area, &mut buf);
    print_scene("tabs-selected", &buf);
}

fn scene_tabs_divider() {
    let area = Rect::new(0, 0, 24, 1);
    let mut buf = Buffer::empty(area);
    Tabs::new(["One", "Two", "Three"])
        .select(2)
        .divider("--")
        .padding("[", "]")
        .render(area, &mut buf);
    print_scene("tabs-divider", &buf);
}
// Scrollbar scenes for tools/oracle/src/main.rs.
// Extend the widgets use-line to:
//   use ratatui::widgets::{
//       Block, BorderType, Borders, Clear, Padding, Paragraph, Scrollbar,
//       ScrollbarOrientation, ScrollbarState, StatefulWidget, Widget, Wrap,
//   };
// Register in main() after scene_paragraph_scroll():
//   scene_scrollbar_vertical();
//   scene_scrollbar_horizontal();
//   scene_scrollbar_vertical_end();
// Identical construction to tools/scenes: bordered
// block first, scrollbar over the same area.

fn scene_scrollbar_vertical() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    Block::bordered().title("Scroll").render(area, &mut buf);
    let mut state = ScrollbarState::new(20)
        .viewport_content_length(6)
        .position(7);
    Scrollbar::new(ScrollbarOrientation::VerticalRight).render(area, &mut buf, &mut state);
    print_scene("scrollbar-vertical", &buf);
}

fn scene_scrollbar_horizontal() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    Block::bordered().title("Scroll").render(area, &mut buf);
    let mut state = ScrollbarState::new(30)
        .viewport_content_length(10)
        .position(12);
    Scrollbar::new(ScrollbarOrientation::HorizontalBottom).render(area, &mut buf, &mut state);
    print_scene("scrollbar-horizontal", &buf);
}

fn scene_scrollbar_vertical_end() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    Block::bordered().title("Scroll").render(area, &mut buf);
    let mut state = ScrollbarState::new(20)
        .viewport_content_length(6)
        .position(14);
    Scrollbar::new(ScrollbarOrientation::VerticalRight).render(area, &mut buf, &mut state);
    print_scene("scrollbar-vertical-end", &buf);
}

// Gauge / LineGauge scenes for tools/oracle/src/main.rs
// (real ratatui 0.30.2). Coordinator: add Gauge and
// LineGauge to the existing ratatui::widgets use line,
// insert these fns before main, and add the six calls
// in main, in this order, matching tools/scenes mul():
//   scene_gauge_empty();
//   scene_gauge_partial();
//   scene_gauge_full();
//   scene_gauge_block();
//   scene_line_gauge();
//   scene_line_gauge_label();
// print_scene / snapshot already exist there. The
// construction is identical to tools/scenes: same
// areas, ratios, labels, symbols and styles.

fn scene_gauge_empty() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Gauge::default().percent(0).render(area, &mut buf);
    print_scene("gauge-empty", &buf);
}

fn scene_gauge_partial() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Gauge::default()
        .percent(42)
        .label("42% done")
        .use_unicode(true)
        .gauge_style(Style::new().fg(Color::Green))
        .render(area, &mut buf);
    print_scene("gauge-partial", &buf);
}

fn scene_gauge_full() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Gauge::default().percent(100).render(area, &mut buf);
    print_scene("gauge-full", &buf);
}

fn scene_gauge_block() {
    let area = Rect::new(0, 0, 22, 5);
    let mut buf = Buffer::empty(area);
    Gauge::default()
        .percent(65)
        .use_unicode(true)
        .block(Block::bordered().title("Progress"))
        .render(area, &mut buf);
    print_scene("gauge-block", &buf);
}

fn scene_line_gauge() {
    let area = Rect::new(0, 0, 24, 1);
    let mut buf = Buffer::empty(area);
    LineGauge::default()
        .ratio(0.4)
        .filled_symbol("━")
        .filled_style(Style::new().fg(Color::Green))
        .render(area, &mut buf);
    print_scene("line-gauge", &buf);
}

fn scene_line_gauge_label() {
    let area = Rect::new(0, 0, 24, 1);
    let mut buf = Buffer::empty(area);
    LineGauge::default()
        .ratio(0.75)
        .label("Downloading")
        .filled_symbol("━")
        .render(area, &mut buf);
    print_scene("line-gauge-label", &buf);
}

// Sparkline scenes for tools/oracle/src/main.rs (real
// ratatui 0.30.2). The coordinator adds RenderDirection
// and Sparkline to the widgets import and the symbols
// import:
//   use ratatui::symbols;
//   use ratatui::widgets::{..., RenderDirection,
//       Sparkline, Widget};
// inserts these fns before main(), and adds the four
// calls in main(), in this order, matching
// tools/scenes mul():
//   scene_sparkline_levels();
//   scene_sparkline_rtl();
//   scene_sparkline_max_clamp();
//   scene_sparkline_block();
// Identical construction to tools/scenes.

fn scene_sparkline_levels() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Sparkline::default()
        .data([0, 2, 5, 9, 14, 20, 17, 11, 6, 3, 8, 15, 20, 12, 4, 1])
        .max(20)
        .render(area, &mut buf);
    print_scene("sparkline-levels", &buf);
}

fn scene_sparkline_rtl() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Sparkline::default()
        .data([0, 2, 5, 9, 14, 20, 17, 11, 6, 3, 8, 15, 20, 12, 4, 1])
        .max(20)
        .direction(RenderDirection::RightToLeft)
        .render(area, &mut buf);
    print_scene("sparkline-rtl", &buf);
}

fn scene_sparkline_max_clamp() {
    let area = Rect::new(0, 0, 16, 2);
    let mut buf = Buffer::empty(area);
    Sparkline::default()
        .data([
            Some(0),
            Some(3),
            None,
            Some(7),
            Some(12),
            Some(5),
            None,
            Some(9),
            Some(20),
            Some(4),
        ])
        .max(10)
        .absent_value_symbol("*")
        .render(area, &mut buf);
    print_scene("sparkline-max-clamp", &buf);
}

fn scene_sparkline_block() {
    let area = Rect::new(0, 0, 20, 4);
    let mut buf = Buffer::empty(area);
    Sparkline::default()
        .data([0, 1, 2, 3, 4, 5, 6, 7, 8, 7, 6, 5, 4, 3, 2, 1])
        .bar_set(symbols::bar::THREE_LEVELS)
        .block(Block::bordered().title("Spark"))
        .render(area, &mut buf);
    print_scene("sparkline-block", &buf);
}

// BarChart scenes for tools/oracle/src/main.rs (real
// ratatui 0.30.2). Coordinator: add Bar, BarChart and
// BarGroup to the existing ratatui::widgets use (Block,
// Direction, Alignment and Line are already imported),
// insert these fns before main, and add the four calls
// in main, in this order, matching tools/scenes:
//   scene_barchart_vertical();
//   scene_barchart_groups();
//   scene_barchart_horizontal();
//   scene_barchart_labels();
// Identical construction to tools/scenes: same areas,
// values, labels, widths, gaps and alignments. Group
// label alignment rides on the label Line upstream,
// which is BarGroup.label_alignment on the Pirbaba side.

fn scene_barchart_vertical() {
    let area = Rect::new(0, 0, 24, 9);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .block(Block::bordered().title("Sales"))
        .bar_width(3)
        .bar_gap(1)
        .data(BarGroup::new([
            Bar::with_label("Jan", 10),
            Bar::with_label("Feb", 20),
            Bar::with_label("Mar", 15),
            Bar::with_label("Apr", 5),
        ]));
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-vertical", &buf);
}

fn scene_barchart_groups() {
    let area = Rect::new(0, 0, 26, 8);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .block(Block::bordered().title("Groups"))
        .bar_width(2)
        .bar_gap(1)
        .group_gap(3)
        .data(
            BarGroup::new([Bar::with_label("A", 2), Bar::with_label("B", 8)])
                .label(Line::from("2024").alignment(Alignment::Center)),
        )
        .data(
            BarGroup::new([Bar::with_label("C", 4), Bar::with_label("D", 6)])
                .label(Line::from("2025").alignment(Alignment::Center)),
        );
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-groups", &buf);
}

fn scene_barchart_horizontal() {
    let area = Rect::new(0, 0, 20, 7);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .direction(Direction::Horizontal)
        .data(BarGroup::new([
            Bar::with_label("Jan", 10),
            Bar::with_label("Feb", 20),
            Bar::with_label("Mar", 5),
            Bar::with_label("Apr", 15),
        ]));
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-horizontal", &buf);
}

fn scene_barchart_labels() {
    let area = Rect::new(0, 0, 28, 8);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .bar_width(4)
        .bar_gap(2)
        .group_gap(2)
        .data(
            BarGroup::new([
                Bar::with_label("Alpha", 10).text_value("10u"),
                Bar::with_label("Beta", 4).text_value("4u"),
            ])
            .label(Line::from("first").alignment(Alignment::Right)),
        )
        .data(
            BarGroup::new([
                Bar::with_label("Gamma", 7).text_value("7u"),
                Bar::with_label("Delta", 1).text_value("1u"),
            ])
            .label(Line::from("second").alignment(Alignment::Center)),
        );
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-labels", &buf);
}

fn scene_canvas_points_braille() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    let coords = [
        (0.0, 0.0),
        (1.0, 3.0),
        (2.0, 5.0),
        (3.0, 6.0),
        (4.0, 6.5),
        (5.0, 6.0),
        (6.0, 5.0),
        (7.0, 3.0),
        (8.0, 1.0),
        (10.0, 10.0),
    ];
    let canvas = Canvas::default()
        .x_bounds([0.0, 10.0])
        .y_bounds([0.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&Points::new(&coords, Color::Red));
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-points-braille", &buf);
}

fn scene_canvas_line() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .x_bounds([0.0, 20.0])
        .y_bounds([0.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&CanvasLine::new(0.0, 0.0, 20.0, 10.0, Color::Red));
            ctx.draw(&CanvasLine::new(0.0, 10.0, 20.0, 0.0, Color::Green));
            ctx.layer();
            ctx.draw(&FilledLine::new(2.0, 2.0, 18.0, 6.0, 0.0, Color::Blue));
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-line", &buf);
}

fn scene_canvas_rectangle() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .x_bounds([0.0, 20.0])
        .y_bounds([0.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&Rectangle::new(2.0, 1.0, 16.0, 8.0, Color::Red));
            ctx.draw(&Rectangle::new(6.0, 3.0, 8.0, 4.0, Color::Green));
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-rectangle", &buf);
}

fn scene_canvas_circle() {
    let area = Rect::new(0, 0, 20, 10);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .x_bounds([-10.0, 10.0])
        .y_bounds([-10.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&Circle::new(0.0, 0.0, 8.0, Color::Red));
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-circle", &buf);
}

fn scene_canvas_labels() {
    let area = Rect::new(0, 0, 24, 8);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .block(Block::bordered().title("Canvas"))
        .x_bounds([0.0, 10.0])
        .y_bounds([0.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&CanvasLine::new(0.0, 0.0, 10.0, 10.0, Color::Red));
            ctx.print(0.0, 10.0, "top-left");
            ctx.print(5.0, 5.0, "mid");
            ctx.print(8.0, 0.0, "end");
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-labels", &buf);
}

fn scene_canvas_halfblock() {
    let area = Rect::new(0, 0, 20, 8);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .marker(symbols::Marker::HalfBlock)
        .x_bounds([0.0, 20.0])
        .y_bounds([0.0, 10.0])
        .paint(|ctx| {
            ctx.draw(&Rectangle::new(2.0, 1.0, 16.0, 8.0, Color::Red));
            ctx.draw(&CanvasLine::new(2.0, 1.0, 18.0, 9.0, Color::Green));
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-halfblock", &buf);
}

fn scene_canvas_map_low() {
    let area = Rect::new(0, 0, 40, 15);
    let mut buf = Buffer::empty(area);
    let canvas = Canvas::default()
        .marker(symbols::Marker::Dot)
        .x_bounds([-180.0, 180.0])
        .y_bounds([-90.0, 90.0])
        .paint(|ctx| {
            ctx.draw(&Map {
                resolution: MapResolution::Low,
                color: Color::White,
            });
        });
    canvas.render(area, &mut buf);
    print_scene("canvas-map-low", &buf);
}

fn scene_chart_line() {
    let area = Rect::new(0, 0, 40, 16);
    let mut buf = Buffer::empty(area);
    let data = [(0.0, 0.0), (2.0, 3.0), (4.0, 5.0), (6.0, 4.0), (8.0, 7.0), (10.0, 10.0)];
    let chart = Chart::new(vec![
        Dataset::default()
            .name("sin")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Cyan))
            .data(&data),
    ])
    .block(Block::bordered().title("Line"))
    .x_axis(Axis::default().title("X").bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .y_axis(Axis::default().title("Y").bounds([0.0, 10.0]).labels(["0", "5", "10"]));
    chart.render(area, &mut buf);
    print_scene("chart-line", &buf);
}

fn scene_chart_scatter() {
    let area = Rect::new(0, 0, 36, 14);
    let mut buf = Buffer::empty(area);
    let data = [(1.0, 2.0), (3.0, 6.0), (5.0, 4.0), (7.0, 9.0), (9.0, 7.0)];
    let chart = Chart::new(vec![
        Dataset::default()
            .name("pts")
            .marker(symbols::Marker::Dot)
            .graph_type(GraphType::Scatter)
            .data(&data),
    ])
    .x_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .y_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]));
    chart.render(area, &mut buf);
    print_scene("chart-scatter", &buf);
}

fn scene_chart_legend() {
    let area = Rect::new(0, 0, 40, 16);
    let mut buf = Buffer::empty(area);
    let data1 = [(0.0, 1.0), (5.0, 6.0), (10.0, 3.0)];
    let data2 = [(0.0, 8.0), (5.0, 4.0), (10.0, 9.0)];
    let chart = Chart::new(vec![
        Dataset::default().name("alpha").graph_type(GraphType::Line).data(&data1),
        Dataset::default().name("beta").graph_type(GraphType::Line).data(&data2),
    ])
    .x_axis(Axis::default().title("time").bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .y_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .legend_position(Some(LegendPosition::BottomLeft))
    .hidden_legend_constraints((Constraint::Ratio(1, 3), Constraint::Ratio(1, 3)));
    chart.render(area, &mut buf);
    print_scene("chart-legend", &buf);
}

fn scene_chart_two_datasets() {
    let area = Rect::new(0, 0, 40, 20);
    let mut buf = Buffer::empty(area);
    let data1 = [(0.0, 0.0), (10.0, 10.0)];
    let data2 = [(0.0, 10.0), (10.0, 0.0)];
    let chart = Chart::new(vec![
        Dataset::default()
            .name("up")
            .marker(symbols::Marker::Block)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Blue))
            .data(&data1),
        Dataset::default()
            .name("down")
            .marker(symbols::Marker::Dot)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Red))
            .data(&data2),
    ])
    .block(Block::bordered().title("Two"))
    .x_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .y_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]));
    chart.render(area, &mut buf);
    print_scene("chart-two-datasets", &buf);
}

fn scene_chart_bar() {
    let area = Rect::new(0, 0, 36, 15);
    let mut buf = Buffer::empty(area);
    let data = [(1.0, 3.0), (3.0, 7.0), (5.0, 5.0), (7.0, 9.0), (9.0, 4.0)];
    let chart = Chart::new(vec![
        Dataset::default()
            .name("bars")
            .marker(symbols::Marker::Dot)
            .graph_type(GraphType::Bar)
            .data(&data),
    ])
    .x_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]))
    .y_axis(Axis::default().bounds([0.0, 10.0]).labels(["0", "5", "10"]));
    chart.render(area, &mut buf);
    print_scene("chart-bar", &buf);
}


// ---- Step 6 scenes: Fill / Logo / Mascot / Monthly ----
fn scene_fill_basic() {
    let area = Rect::new(0, 0, 12, 4);
    let mut buf = Buffer::empty(area);
    Fill::new(".")
        .style(Style::new().fg(Color::Red))
        .render(Rect::new(1, 1, 10, 2), &mut buf);
    print_scene("fill-basic", &buf);
}
fn scene_fill_symbol() {
    let area = Rect::new(0, 0, 10, 3);
    let mut buf = Buffer::empty(area);
    Fill::new("•").render(area, &mut buf);
    print_scene("fill-symbol", &buf);
}
fn scene_logo_tiny() {
    let area = Rect::new(0, 0, 17, 3);
    let mut buf = Buffer::empty(area);
    RatatuiLogo::tiny().render(Rect::new(1, 0, 15, 2), &mut buf);
    print_scene("logo-tiny", &buf);
}
fn scene_logo_small() {
    let area = Rect::new(0, 0, 29, 3);
    let mut buf = Buffer::empty(area);
    RatatuiLogo::small().render(Rect::new(1, 0, 27, 2), &mut buf);
    print_scene("logo-small", &buf);
}
fn scene_logo_clipped() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    RatatuiLogo::tiny().render(area, &mut buf);
    print_scene("logo-clipped", &buf);
}
fn scene_mascot() {
    let area = Rect::new(0, 0, 34, 17);
    let mut buf = Buffer::empty(area);
    RatatuiMascot::new().render(Rect::new(1, 0, 32, 16), &mut buf);
    print_scene("mascot", &buf);
}
fn scene_mascot_clipped() {
    let area = Rect::new(0, 0, 20, 10);
    let mut buf = Buffer::empty(area);
    RatatuiMascot::new()
        .set_eye(MascotEyeColor::Red)
        .render(area, &mut buf);
    print_scene("mascot-clipped", &buf);
}
fn scene_calendar_dec_2026() {
    let area = Rect::new(0, 0, 23, 10);
    let mut buf = Buffer::empty(area);
    let mut store = CalendarEventStore::default();
    store.add(
        Date::from_calendar_date(2026, Month::December, 25).unwrap(),
        Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
    );
    let cal = Monthly::new(
        Date::from_calendar_date(2026, Month::December, 1).unwrap(),
        store,
    )
    .show_month_header(Style::new().add_modifier(Modifier::BOLD))
    .show_weekdays_header(Style::new().fg(Color::Cyan))
    .show_surrounding(Style::new().fg(Color::DarkGray))
    .block(Block::bordered().title("Calendar"));
    cal.render(area, &mut buf);
    print_scene("calendar-dec-2026", &buf);
}
fn scene_calendar_feb_2024() {
    let area = Rect::new(0, 0, 21, 7);
    let mut buf = Buffer::empty(area);
    let cal = Monthly::new(
        Date::from_calendar_date(2024, Month::February, 1).unwrap(),
        CalendarEventStore::default(),
    )
    .show_month_header(Style::new())
    .show_weekdays_header(Style::new());
    cal.render(area, &mut buf);
    print_scene("calendar-feb-2024", &buf);
}
fn scene_calendar_feb_2015() {
    let area = Rect::new(0, 0, 21, 4);
    let mut buf = Buffer::empty(area);
    let cal = Monthly::new(
        Date::from_calendar_date(2015, Month::February, 1).unwrap(),
        CalendarEventStore::default(),
    );
    cal.render(area, &mut buf);
    print_scene("calendar-feb-2015", &buf);
}

fn scene_buffer_filled_merge() {
    let area = Rect::new(0, 0, 6, 3);
    let mut buf = Buffer::filled(area, BufferCell::new("#"));
    let mut inner = Buffer::empty(Rect::new(2, 1, 2, 1));
    inner.set_string(2, 1, "OK", Style::new());
    buf.merge(&inner);
    print_scene("buffer-filled-merge", &buf);
}

fn scene_buffer_resize_flat() {
    let mut buf = Buffer::with_lines(["abcd", "efgh"]);
    buf.resize(Rect::new(0, 0, 3, 3));
    print_scene("buffer-resize-flat", &buf);
}

fn scene_buffer_merge_offset() {
    let mut buf = Buffer::filled(Rect::new(0, 0, 2, 2), BufferCell::new("1"));
    let other = Buffer::filled(Rect::new(2, 2, 2, 2), BufferCell::new("2"));
    buf.merge(&other);
    print_scene("buffer-merge-offset", &buf);
}

fn scene_masked_shade() {
    let area = Rect::new(0, 0, 14, 4);
    let mut buf = Buffer::empty(area);
    let masked = Masked::new("hunter2", '•');
    let shade = format!(
        "{}{}{}{}{}",
        symbols::shade::EMPTY,
        symbols::shade::LIGHT,
        symbols::shade::MEDIUM,
        symbols::shade::DARK,
        symbols::shade::FULL
    );
    let text = Text::from(vec![
        Line::raw(masked.value()),
        Line::raw(shade),
    ]);
    Paragraph::new(text)
        .block(Block::bordered().title("PIN"))
        .render(area, &mut buf);
    print_scene("masked-shade", &buf);
}

fn scene_block_bottom_title() {
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .title("Top")
        .title_bottom("Bottom")
        .title_bottom(Line::from("End").right_aligned())
        .render(area, &mut buf);
    print_scene("block-bottom-title", &buf);
}

fn scene_block_multi_titles() {
    let area = Rect::new(0, 0, 30, 5);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .title("Left")
        .title(Line::from("Center").centered())
        .title(Line::from("Right").right_aligned())
        .title("Again")
        .title_bottom("BotL")
        .title_bottom(Line::from("BotC").centered())
        .render(area, &mut buf);
    print_scene("block-multi-titles", &buf);
}

fn scene_block_titles_truncated() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .title(Line::from("ABCDEFGH").centered())
        .title(Line::from("IJKLMNOP").centered())
        .title(Line::from("XY").right_aligned())
        .title(Line::from("ZW").right_aligned())
        .title_bottom("LongBottomTitle")
        .title_bottom("Second")
        .render(area, &mut buf);
    print_scene("block-titles-truncated", &buf);
}

fn scene_block_custom_border() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .border_set(symbols::border::Set {
            top_left: "#",
            top_right: "#",
            bottom_left: "#",
            bottom_right: "#",
            vertical_left: "<",
            vertical_right: ">",
            horizontal_top: "=",
            horizontal_bottom: "=",
        })
        .title("Hi")
        .render(area, &mut buf);
    print_scene("block-custom-border", &buf);
}

fn scene_paragraph_hscroll() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Paragraph::new("alpha beta gamma delta\nsecond line here ok\nshort")
        .scroll((0, 6))
        .render(area, &mut buf);
    print_scene("paragraph-hscroll", &buf);
}

fn scene_paragraph_hscroll_wrap() {
    let area = Rect::new(0, 0, 16, 4);
    let mut buf = Buffer::empty(area);
    Paragraph::new("alpha beta gamma delta epsilon")
        .wrap(Wrap { trim: true })
        .scroll((0, 6))
        .render(area, &mut buf);
    print_scene("paragraph-hscroll-wrap", &buf);
}

fn scene_tabs_styled_divider() {
    let area = Rect::new(0, 0, 28, 3);
    let mut buf = Buffer::empty(area);
    Tabs::new(["One", "Two", "Three"])
        .block(Block::bordered().title("Tabs"))
        .select(1)
        .divider(Span::styled("--", Style::new().fg(Color::Red)))
        .padding(
            Line::from(vec![Span::styled("<", Style::new().fg(Color::Red))]),
            Line::from(vec![Span::styled(">", Style::new().fg(Color::Green))]),
        )
        .render(area, &mut buf);
    print_scene("tabs-styled-divider", &buf);
}

fn scene_list_styled_highlight() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    let list = List::new(["Apple", "Banana", "Cherry", "Date"])
        .block(Block::bordered().title("Fruit"))
        .highlight_symbol(Line::from(vec![
            Span::styled(">", Style::new().fg(Color::Red)),
            Span::styled(">", Style::new().fg(Color::Green)),
            Span::raw(" "),
        ]))
        .highlight_style(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    let mut state = ListState::default().with_selected(Some(1));
    StatefulWidget::render(list, area, &mut buf, &mut state);
    print_scene("list-styled-highlight", &buf);
}

fn scene_barchart_styled_labels() {
    let area = Rect::new(0, 0, 26, 9);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .bar_width(3)
        .bar_gap(1)
        .data(
            BarGroup::new([
                Bar::with_label(
                    Line::from(vec![
                        Span::styled("Ja", Style::new().fg(Color::Red)),
                        Span::styled("n", Style::new().fg(Color::Green)),
                    ]),
                    10,
                ),
                Bar::with_label(
                    Line::from(vec![
                        Span::styled("Fe", Style::new().fg(Color::Green)),
                        Span::styled("b", Style::new().fg(Color::Red)),
                    ]),
                    20,
                ),
                Bar::with_label("Mar", 15),
            ])
            .label(
                Line::from(vec![Span::styled(
                    "2026",
                    Style::new().fg(Color::Red),
                )])
                .alignment(Alignment::Center),
            ),
        );
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-styled-labels", &buf);
}

fn scene_barchart_custom_barset() {
    let area = Rect::new(0, 0, 20, 4);
    let mut buf = Buffer::empty(area);
    let chart = BarChart::default()
        .bar_width(1)
        .bar_gap(1)
        .max(8)
        .bar_set(symbols::bar::Set {
            empty: ".",
            one_eighth: "1",
            one_quarter: "2",
            three_eighths: "3",
            half: "4",
            five_eighths: "5",
            three_quarters: "6",
            seven_eighths: "7",
            full: "@",
        })
        .data(BarGroup::new([
            Bar::new(0).text_value(""),
            Bar::new(1).text_value(""),
            Bar::new(2).text_value(""),
            Bar::new(3).text_value(""),
            Bar::new(4).text_value(""),
            Bar::new(5).text_value(""),
            Bar::new(6).text_value(""),
            Bar::new(7).text_value(""),
            Bar::new(8).text_value(""),
        ]));
    Widget::render(chart, area, &mut buf);
    print_scene("barchart-custom-barset", &buf);
}

fn scene_table_widths_bulk() {
    let area = Rect::new(0, 0, 28, 7);
    let mut buf = Buffer::empty(area);
    let header = Row::new(vec!["Name", "Kind", "Note"]);
    let rows = vec![
        Row::new(vec!["alpha", "one", "first"]),
        Row::new(vec!["beta", "two", "second"]),
        Row::new(vec!["gamma", "three", "third"]),
    ];
    let table = Table::new(
        rows,
        [
            Constraint::Length(6),
            Constraint::Ratio(1, 2),
            Constraint::Fill(1),
        ],
    )
    .header(header)
    .highlight_symbol(">> ")
    .block(Block::bordered().title("Widths"));
    let mut state = TableState::default().with_selected(Some(1));
    StatefulWidget::render(table, area, &mut buf, &mut state);
    print_scene("table-widths-bulk", &buf);
}

fn scene_sparkline_bars() {
    let area = Rect::new(0, 0, 20, 4);
    let mut buf = Buffer::empty(area);
    Sparkline::default()
        .data([
            SparklineBar::from(0),
            SparklineBar::from(2),
            SparklineBar::from(None),
            SparklineBar::from(9).style(Style::new().fg(Color::Red)),
            SparklineBar::from(14),
            SparklineBar::from(20),
            SparklineBar::from(None),
            SparklineBar::from(6),
            SparklineBar::from(11),
            SparklineBar::from(4).style(Style::new().fg(Color::Red)),
        ])
        .max(20)
        .absent_value_symbol("*")
        .block(Block::bordered().title("Bars"))
        .render(area, &mut buf);
    print_scene("sparkline-bars", &buf);
}

// ---- Step 12: macros differential (oracle side) ----
// The 12 macro scenes render values built with the real
// ratatui-macros 0.7.2 macros (ratatui::macros, via the
// macros feature) through the same Paragraph / Table /
// layout-split Block rendering as the scenes above.
// tools/scenes builds the identical values with the
// Pirbaba rat_* macro equivalents. Snapshot rows carry
// symbols only, so styled spans pin their text and
// layout here; their styles are pinned by the cases.
// Layout extents are chosen so every constraint target
// is an exact integer (no .5 rounding, no degenerate
// vertex for the solver to flip on).

fn scene_macro_span_raw() {
    let area = Rect::new(0, 0, 24, 3);
    let mut buf = Buffer::empty(area);
    let name = "world";
    let s1 = span!("hello {}", name);
    let s2 = span!("{} {}", "raw", "span");
    let ln = line![s1, " / ", s2];
    Paragraph::new(ln).render(area, &mut buf);
    print_scene("macro-span-raw", &buf);
}

fn scene_macro_span_styled() {
    let area = Rect::new(0, 0, 24, 4);
    let mut buf = Buffer::empty(area);
    let style = Style::new()
        .fg(Color::Red)
        .add_modifier(Modifier::BOLD);
    let l1 = line![span!(style; "styled {}", "one")];
    let l2 = line![span!(Color::Green; "color two")];
    let l3 = line![span!(Modifier::ITALIC; "modifier three")];
    let txt = text![l1, l2, l3];
    Paragraph::new(txt).render(area, &mut buf);
    print_scene("macro-span-styled", &buf);
}

fn scene_macro_span_format_num() {
    let area = Rect::new(0, 0, 24, 3);
    let mut buf = Buffer::empty(area);
    let ln = line![
        span!("n={:04}", 7),
        span!(" w={:4}", 42),
        span!(" plain={}", 123)
    ];
    Paragraph::new(ln).render(area, &mut buf);
    print_scene("macro-span-format-num", &buf);
}

fn scene_macro_line_mixed() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    let l1 = line!["Name: ", span!(Color::Cyan; "Remy"), "!"];
    let l2 = line!["plain", " ", "text", " line"];
    let txt = text![l1, l2];
    Paragraph::new(txt).render(area, &mut buf);
    print_scene("macro-line-mixed", &buf);
}

fn scene_macro_line_repeat() {
    let area = Rect::new(0, 0, 16, 3);
    let mut buf = Buffer::empty(area);
    let l1 = line!["bye "; 3];
    let l2 = line![];
    let txt = text![l1, l2];
    Paragraph::new(txt).render(area, &mut buf);
    print_scene("macro-line-repeat", &buf);
}

fn scene_macro_text_lines() {
    let area = Rect::new(0, 0, 22, 4);
    let mut buf = Buffer::empty(area);
    let txt = text![
        "first",
        line!["second ", span!(Color::Yellow; "span")],
        span!(Modifier::BOLD; "third")
    ];
    Paragraph::new(txt).render(area, &mut buf);
    print_scene("macro-text-lines", &buf);
}

fn scene_macro_text_repeat() {
    let area = Rect::new(0, 0, 18, 4);
    let mut buf = Buffer::empty(area);
    let txt = text![line!["repeat me"]; 3];
    Paragraph::new(txt).render(area, &mut buf);
    print_scene("macro-text-repeat", &buf);
}

fn scene_macro_row_table() {
    let area = Rect::new(0, 0, 28, 6);
    let mut buf = Buffer::empty(area);
    let header = row!["Name", "Kind", "Note"];
    let rows = vec![
        row!["alpha", span!(Color::Green; "one"), "first"],
        row!["beta", "two", "second"],
    ];
    let table = Table::new(rows, constraints![==8, ==10, *=1])
        .header(header)
        .block(Block::bordered().title("Macro"));
    Widget::render(table, area, &mut buf);
    print_scene("macro-row-table", &buf);
}

fn scene_macro_row_repeat() {
    let area = Rect::new(0, 0, 24, 6);
    let mut buf = Buffer::empty(area);
    let rows = vec![row!["cell"; 3], row!["x", "y", "z"], row![]];
    let table = Table::new(rows, constraints![==6, ==6, *=1])
        .block(Block::bordered().title("Repeat"));
    Widget::render(table, area, &mut buf);
    print_scene("macro-row-repeat", &buf);
}

fn scene_macro_vertical_layout() {
    let area = Rect::new(0, 0, 20, 11);
    let mut buf = Buffer::empty(area);
    let rows = vertical![==3, *=1, >=2].split(area);
    Block::bordered().title("Top").render(rows[0], &mut buf);
    Block::bordered().title("Main").render(rows[1], &mut buf);
    Block::bordered()
        .title("Bottom")
        .render(rows[2], &mut buf);
    print_scene("macro-vertical-layout", &buf);
}

fn scene_macro_horizontal_layout() {
    let area = Rect::new(0, 0, 30, 5);
    let mut buf = Buffer::empty(area);
    let cols = horizontal![==30%, ==1/3, <=5].split(area);
    Block::bordered().title("Pct").render(cols[0], &mut buf);
    Block::bordered()
        .title("Ratio")
        .render(cols[1], &mut buf);
    Block::bordered().title("Max").render(cols[2], &mut buf);
    print_scene("macro-horizontal-layout", &buf);
}

fn scene_macro_constraints_mixed() {
    // Width 60: Length 5 + Percentage 30% (18) + Min 3 +
    // Max 1 + Ratio 1/2 (30) + Fill 1 (3) sums exactly,
    // so no constraint has to shrink or share a fraction.
    let area = Rect::new(0, 0, 60, 5);
    let mut buf = Buffer::empty(area);
    let cols =
        Layout::horizontal(constraints![==5, ==30%, >=3, <=1, ==1/2, *=1])
            .split(area);
    let titles = ["A", "B", "C", "D", "E", "F"];
    for (i, title) in titles.iter().enumerate() {
        Block::bordered().title(*title).render(cols[i], &mut buf);
    }
    print_scene("macro-constraints-mixed", &buf);
}

// ---- Step 11: serde differential (oracle side) ----
// `serde` mode prints one record per value:
//   SERDE <family> <name> <json>
// json is serde_json compact output (no spaces except
// inside strings; Modifier/Borders strings contain
// " | ", so parsers split on the first three spaces
// only). tools/scenes `serde` mode prints the identical
// table built through the Pirbaba rat_serde_* API;
// scripts/scene_compare.sh diffs the two byte for byte
// and round-trips each side's records through the other
// side's parser (`serde-check` here, `serde-parse`
// there). Span/Line/Text have no upstream serde in
// 0.30.2 and are excluded (Pirbaba-side extension only).
// BorderType is limited to Plain/Rounded/Double/Thick:
// upstream also has QuadrantInside/QuadrantOutside and
// dashed variants, which the Pirbaba port does not
// model yet. Flex SpaceEvenly is a real upstream
// variant and is included, in variant order between
// SpaceBetween and SpaceAround.
fn serde_rec<T: serde::Serialize>(family: &str, name: &str, value: &T) {
    let json = serde_json::to_string(value).expect("serde_rec: serialize");
    println!("SERDE {family} {name} {json}");
}

#[allow(deprecated)]
fn serde_cell_skip_true() -> BufferCell {
    let mut cell = BufferCell::new("x");
    cell.skip = true;
    cell
}

fn serde_records() {
    // color
    serde_rec("color", "reset", &Color::Reset);
    serde_rec("color", "black", &Color::Black);
    serde_rec("color", "red", &Color::Red);
    serde_rec("color", "gray", &Color::Gray);
    serde_rec("color", "dark-gray", &Color::DarkGray);
    serde_rec("color", "light-red", &Color::LightRed);
    serde_rec("color", "white", &Color::White);
    serde_rec("color", "rgb-000000", &Color::Rgb(0, 0, 0));
    serde_rec("color", "rgb-ff00ff", &Color::Rgb(255, 0, 255));
    serde_rec("color", "rgb-010203", &Color::Rgb(1, 2, 3));
    serde_rec("color", "indexed-0", &Color::Indexed(0));
    serde_rec("color", "indexed-10", &Color::Indexed(10));
    serde_rec("color", "indexed-255", &Color::Indexed(255));
    // modifier
    serde_rec("modifier", "empty", &Modifier::empty());
    serde_rec("modifier", "bold", &Modifier::BOLD);
    serde_rec("modifier", "bold-italic", &(Modifier::BOLD | Modifier::ITALIC));
    serde_rec(
        "modifier",
        "underlined-crossed-out",
        &(Modifier::UNDERLINED | Modifier::CROSSED_OUT),
    );
    serde_rec("modifier", "all", &Modifier::all());
    // borders
    serde_rec("borders", "empty", &Borders::empty());
    serde_rec("borders", "top", &Borders::TOP);
    serde_rec("borders", "top-left", &(Borders::TOP | Borders::LEFT));
    serde_rec("borders", "all", &Borders::ALL);
    serde_rec("borders", "right-bottom", &(Borders::RIGHT | Borders::BOTTOM));
    // style
    serde_rec("style", "default", &Style::default());
    serde_rec("style", "fg-red", &Style::new().fg(Color::Red));
    serde_rec(
        "style",
        "full",
        &Style {
            fg: Some(Color::Rgb(10, 20, 30)),
            bg: Some(Color::White),
            underline_color: Some(Color::Indexed(3)),
            add_modifier: Modifier::UNDERLINED,
            sub_modifier: Modifier::CROSSED_OUT,
        },
    );
    serde_rec(
        "style",
        "add-bold-italic",
        &Style::new().add_modifier(Modifier::BOLD | Modifier::ITALIC),
    );
    // reset-fields: fg/bg/underline all Some(Reset) with
    // empty add/sub. Style::reset() is NOT this value
    // (its sub_modifier is Modifier::all()), so both
    // sides construct it field-wise.
    serde_rec(
        "style",
        "reset-fields",
        &Style {
            fg: Some(Color::Reset),
            bg: Some(Color::Reset),
            underline_color: Some(Color::Reset),
            add_modifier: Modifier::empty(),
            sub_modifier: Modifier::empty(),
        },
    );
    // rect / position / size / margin / offset / padding
    serde_rec("rect", "zero", &Rect::new(0, 0, 0, 0));
    serde_rec("rect", "1-2-3-4", &Rect::new(1, 2, 3, 4));
    serde_rec("rect", "max", &Rect::new(0, 0, 65535, 65535));
    serde_rec("position", "origin", &Position { x: 0, y: 0 });
    serde_rec("position", "10-20", &Position { x: 10, y: 20 });
    serde_rec(
        "size",
        "zero",
        &Size {
            width: 0,
            height: 0,
        },
    );
    serde_rec(
        "size",
        "80x24",
        &Size {
            width: 80,
            height: 24,
        },
    );
    serde_rec(
        "margin",
        "zero",
        &Margin {
            horizontal: 0,
            vertical: 0,
        },
    );
    serde_rec(
        "margin",
        "2-1",
        &Margin {
            horizontal: 2,
            vertical: 1,
        },
    );
    serde_rec("offset", "zero", &Offset { x: 0, y: 0 });
    serde_rec("offset", "neg3-7", &Offset { x: -3, y: 7 });
    serde_rec("padding", "zero", &Padding::new(0, 0, 0, 0));
    serde_rec("padding", "1-2-3-4", &Padding::new(1, 2, 3, 4));
    // constraint / spacing
    serde_rec("constraint", "min-0", &Constraint::Min(0));
    serde_rec("constraint", "max-20", &Constraint::Max(20));
    serde_rec("constraint", "length-10", &Constraint::Length(10));
    serde_rec("constraint", "percentage-50", &Constraint::Percentage(50));
    serde_rec("constraint", "percentage-100", &Constraint::Percentage(100));
    serde_rec("constraint", "ratio-1-3", &Constraint::Ratio(1, 3));
    serde_rec("constraint", "fill-1", &Constraint::Fill(1));
    serde_rec("constraint", "fill-0", &Constraint::Fill(0));
    serde_rec("spacing", "space-0", &Spacing::Space(0));
    serde_rec("spacing", "space-2", &Spacing::Space(2));
    serde_rec("spacing", "overlap-1", &Spacing::Overlap(1));
    // enums
    serde_rec("direction", "horizontal", &Direction::Horizontal);
    serde_rec("direction", "vertical", &Direction::Vertical);
    serde_rec("alignment", "left", &Alignment::Left);
    serde_rec("alignment", "center", &Alignment::Center);
    serde_rec("alignment", "right", &Alignment::Right);
    serde_rec("vertical-alignment", "top", &VerticalAlignment::Top);
    serde_rec("vertical-alignment", "center", &VerticalAlignment::Center);
    serde_rec("vertical-alignment", "bottom", &VerticalAlignment::Bottom);
    serde_rec("flex", "legacy", &Flex::Legacy);
    serde_rec("flex", "start", &Flex::Start);
    serde_rec("flex", "end", &Flex::End);
    serde_rec("flex", "center", &Flex::Center);
    serde_rec("flex", "space-between", &Flex::SpaceBetween);
    serde_rec("flex", "space-evenly", &Flex::SpaceEvenly);
    serde_rec("flex", "space-around", &Flex::SpaceAround);
    serde_rec("border-type", "plain", &BorderType::Plain);
    serde_rec("border-type", "rounded", &BorderType::Rounded);
    serde_rec("border-type", "double", &BorderType::Double);
    serde_rec("border-type", "thick", &BorderType::Thick);
    serde_rec("highlight-spacing", "always", &HighlightSpacing::Always);
    serde_rec(
        "highlight-spacing",
        "when-selected",
        &HighlightSpacing::WhenSelected,
    );
    serde_rec("highlight-spacing", "never", &HighlightSpacing::Never);
    serde_rec("list-direction", "top-to-bottom", &ListDirection::TopToBottom);
    serde_rec("list-direction", "bottom-to-top", &ListDirection::BottomToTop);
    serde_rec(
        "render-direction",
        "left-to-right",
        &RenderDirection::LeftToRight,
    );
    serde_rec(
        "render-direction",
        "right-to-left",
        &RenderDirection::RightToLeft,
    );
    serde_rec(
        "scrollbar-orientation",
        "vertical-right",
        &ScrollbarOrientation::VerticalRight,
    );
    serde_rec(
        "scrollbar-orientation",
        "vertical-left",
        &ScrollbarOrientation::VerticalLeft,
    );
    serde_rec(
        "scrollbar-orientation",
        "horizontal-bottom",
        &ScrollbarOrientation::HorizontalBottom,
    );
    serde_rec(
        "scrollbar-orientation",
        "horizontal-top",
        &ScrollbarOrientation::HorizontalTop,
    );
    serde_rec("scroll-direction", "forward", &ScrollDirection::Forward);
    serde_rec("scroll-direction", "backward", &ScrollDirection::Backward);
    // layout
    serde_rec("layout", "default", &Layout::default());
    serde_rec(
        "layout",
        "custom",
        &Layout::horizontal([
            Constraint::Length(10),
            Constraint::Ratio(1, 3),
            Constraint::Fill(1),
        ])
        .horizontal_margin(2)
        .vertical_margin(1)
        .flex(Flex::End)
        .spacing(Spacing::Overlap(1)),
    );
    // cell
    serde_rec("cell", "empty", &BufferCell::EMPTY);
    let mut styled = BufferCell::new("x");
    styled.fg = Color::Red;
    styled.bg = Color::Blue;
    styled.modifier = Modifier::BOLD;
    serde_rec("cell", "styled-x", &styled);
    serde_rec("cell", "wide", &BufferCell::new("世"));
    let mut diff_skip = BufferCell::new("x");
    diff_skip.diff_option = CellDiffOption::Skip;
    serde_rec("cell", "diff-skip", &diff_skip);
    let mut diff_forced = BufferCell::new("x");
    diff_forced.diff_option =
        CellDiffOption::ForcedWidth(std::num::NonZeroU16::new(2).expect("nonzero"));
    serde_rec("cell", "diff-forced-width-2", &diff_forced);
    serde_rec("cell", "skip-true", &serde_cell_skip_true());
    // buffer
    serde_rec(
        "buffer",
        "empty-2x2",
        &Buffer::empty(Rect::new(0, 0, 2, 2)),
    );
    let mut lines = Buffer::with_lines(["ab", "cd"]);
    lines.content[0].fg = Color::Red;
    serde_rec("buffer", "with-lines", &lines);
    let mut rgb_cell = BufferCell::new("x");
    rgb_cell.fg = Color::Rgb(1, 2, 3);
    serde_rec(
        "buffer",
        "rgb-1x1",
        &Buffer::filled(Rect::new(0, 0, 1, 1), rgb_cell),
    );
    // states
    serde_rec("list-state", "default", &ListState::default());
    let mut list_state = ListState::default();
    *list_state.offset_mut() = 4;
    list_state.select(Some(8));
    serde_rec("list-state", "offset4-selected8", &list_state);
    serde_rec("table-state", "default", &TableState::default());
    let mut table_state = TableState::default();
    *table_state.offset_mut() = 4;
    table_state.select(Some(8));
    table_state.select_column(Some(0));
    serde_rec(
        "table-state",
        "offset4-selected8-column0",
        &table_state,
    );
    let mut table_state2 = TableState::default();
    table_state2.select(Some(1));
    serde_rec("table-state", "selected1-no-column", &table_state2);
    serde_rec("scrollbar-state", "new-10", &ScrollbarState::new(10));
    serde_rec(
        "scrollbar-state",
        "content10-pos8-viewport0",
        &ScrollbarState::new(10).position(8),
    );
    serde_rec(
        "scrollbar-state",
        "content100-pos50-viewport10",
        &ScrollbarState::new(100)
            .viewport_content_length(10)
            .position(50),
    );
}

// `serde-check` mode: read SERDE records from stdin,
// deserialize each JSON payload into its family type,
// re-serialize, and print the record again. Any
// malformed line or deserialize failure exits nonzero
// with a message on stderr.
fn serde_roundtrip<T>(json: &str) -> Result<String, String>
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    let value: T =
        serde_json::from_str(json).map_err(|e| format!("deserialize: {e}"))?;
    serde_json::to_string(&value).map_err(|e| format!("serialize: {e}"))
}

fn serde_check() -> i32 {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    for (lineno, line) in stdin.lock().lines().enumerate() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("serde-check: read error: {e}");
                return 1;
            }
        };
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(4, ' ');
        let (Some(tag), Some(family), Some(name), Some(json)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            eprintln!("serde-check: line {}: malformed record: {line}", lineno + 1);
            return 1;
        };
        if tag != "SERDE" {
            eprintln!("serde-check: line {}: bad tag: {line}", lineno + 1);
            return 1;
        }
        let roundtripped = match family {
            "color" => serde_roundtrip::<Color>(json),
            "modifier" => serde_roundtrip::<Modifier>(json),
            "borders" => serde_roundtrip::<Borders>(json),
            "style" => serde_roundtrip::<Style>(json),
            "rect" => serde_roundtrip::<Rect>(json),
            "position" => serde_roundtrip::<Position>(json),
            "size" => serde_roundtrip::<Size>(json),
            "margin" => serde_roundtrip::<Margin>(json),
            "offset" => serde_roundtrip::<Offset>(json),
            "padding" => serde_roundtrip::<Padding>(json),
            "constraint" => serde_roundtrip::<Constraint>(json),
            "spacing" => serde_roundtrip::<Spacing>(json),
            "direction" => serde_roundtrip::<Direction>(json),
            "alignment" => serde_roundtrip::<Alignment>(json),
            "vertical-alignment" => serde_roundtrip::<VerticalAlignment>(json),
            "flex" => serde_roundtrip::<Flex>(json),
            "border-type" => serde_roundtrip::<BorderType>(json),
            "highlight-spacing" => serde_roundtrip::<HighlightSpacing>(json),
            "list-direction" => serde_roundtrip::<ListDirection>(json),
            "render-direction" => serde_roundtrip::<RenderDirection>(json),
            "scrollbar-orientation" => {
                serde_roundtrip::<ScrollbarOrientation>(json)
            }
            "scroll-direction" => serde_roundtrip::<ScrollDirection>(json),
            "layout" => serde_roundtrip::<Layout>(json),
            "cell" => serde_roundtrip::<BufferCell>(json),
            "buffer" => serde_roundtrip::<Buffer>(json),
            "list-state" => serde_roundtrip::<ListState>(json),
            "table-state" => serde_roundtrip::<TableState>(json),
            "scrollbar-state" => serde_roundtrip::<ScrollbarState>(json),
            other => Err(format!("unknown family: {other}")),
        };
        match roundtripped {
            Ok(json) => println!("SERDE {family} {name} {json}"),
            Err(e) => {
                eprintln!(
                    "serde-check: line {}: {family} {name}: {e}",
                    lineno + 1
                );
                return 1;
            }
        }
    }
    0
}

fn main() {
    // Step 11 serde modes; no argument keeps the
    // original scene/byte/layout output byte-identical.
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {}
        Some("serde") if args.len() == 1 => {
            serde_records();
            return;
        }
        Some("serde-check") if args.len() == 1 => {
            std::process::exit(serde_check());
        }
        _ => {
            eprintln!("usage: ratatui-oracle [serde|serde-check]");
            std::process::exit(2);
        }
    }
    scene_plain_title();
    scene_rounded_centered();
    scene_double_borders();
    scene_thick_padding();
    scene_wrap_trim();
    scene_nowrap_right();
    scene_layout_vertical();
    scene_layout_horizontal();
    scene_styled_spans();
    scene_wide_cjk();
    scene_clear_area();
    scene_paragraph_scroll();
    scene_list_plain();
    scene_list_selected();
    scene_list_scrolled();
    scene_list_bottom_to_top();
    scene_table_header_rows();
    scene_table_selected();
    scene_table_footer();
    scene_table_scrolled();
    scene_tabs_selected();
    scene_tabs_divider();
    scene_scrollbar_vertical();
    scene_scrollbar_horizontal();
    scene_scrollbar_vertical_end();
    scene_gauge_empty();
    scene_gauge_partial();
    scene_gauge_full();
    scene_gauge_block();
    scene_line_gauge();
    scene_line_gauge_label();
    scene_sparkline_levels();
    scene_sparkline_rtl();
    scene_sparkline_max_clamp();
    scene_sparkline_block();
    scene_barchart_vertical();
    scene_barchart_groups();
    scene_barchart_horizontal();
    scene_barchart_labels();
    scene_canvas_points_braille();
    scene_canvas_line();
    scene_canvas_rectangle();
    scene_canvas_circle();
    scene_canvas_labels();
    scene_canvas_halfblock();
    scene_canvas_map_low();
    scene_chart_line();
    scene_chart_scatter();
    scene_chart_legend();
    scene_chart_two_datasets();
    scene_chart_bar();
    scene_fill_basic();
    scene_fill_symbol();
    scene_logo_tiny();
    scene_logo_small();
    scene_logo_clipped();
    scene_mascot();
    scene_mascot_clipped();
    scene_calendar_dec_2026();
    scene_calendar_feb_2024();
    scene_calendar_feb_2015();
    scene_buffer_filled_merge();
    scene_buffer_resize_flat();
    scene_buffer_merge_offset();
    scene_masked_shade();
    scene_block_bottom_title();
    scene_block_multi_titles();
    scene_block_titles_truncated();
    scene_block_custom_border();
    scene_paragraph_hscroll();
    scene_paragraph_hscroll_wrap();
    scene_tabs_styled_divider();
    scene_list_styled_highlight();
    scene_barchart_styled_labels();
    scene_barchart_custom_barset();
    scene_table_widths_bulk();
    scene_sparkline_bars();
    scene_macro_span_raw();
    scene_macro_span_styled();
    scene_macro_span_format_num();
    scene_macro_line_mixed();
    scene_macro_line_repeat();
    scene_macro_text_lines();
    scene_macro_text_repeat();
    scene_macro_row_table();
    scene_macro_row_repeat();
    scene_macro_vertical_layout();
    scene_macro_horizontal_layout();
    scene_macro_constraints_mixed();
    scene_symbols_sets();
    scene_symbols_merge();
    bytes_plain();
    bytes_fg();
    bytes_mods();
    bytes_gap();
    bytes_wide();
    bytes_clear_cursor();
    bytes_underline();
    bytes_mouse_capture();
    bytes_viewport_fixed();
    bytes_underline_widgets();
    bytes_sub_modifier();
    bytes_termion_plain();
    bytes_termion_fg();
    bytes_termion_colors();
    bytes_termion_mods();
    bytes_termion_gap();
    bytes_termion_wide();
    bytes_termion_underline();
    bytes_termion_clear_cursor();
    bytes_termion_viewport_fixed();
    bytes_termina_plain();
    bytes_termina_fg();
    bytes_termina_colors();
    bytes_termina_mods();
    bytes_termina_gap();
    bytes_termina_wide();
    bytes_termina_underline();
    bytes_termina_clear_cursor();
    bytes_termina_viewport_fixed();
    bytes_termwiz_plain();
    bytes_termwiz_fg();
    bytes_termwiz_colors();
    bytes_termwiz_mods();
    bytes_termwiz_gap();
    bytes_termwiz_wide();
    bytes_termwiz_underline();
    bytes_termwiz_clear_cursor();
    bytes_termwiz_viewport_fixed();
    bytes_termwiz_seq();
    layout_matrix();
}
// Byte scenes for tools/oracle/src/main.rs (real
// ratatui 0.30.2, CrosstermBackend over Vec<u8>).
// Coordinator:
//   1. Extend the existing imports:
//        use ratatui::backend::{Backend, CrosstermBackend, TermionBackend};
//        use ratatui::layout::Position;
//      (extend the existing ratatui::layout use line with
//      Position; Backend must be in scope for draw /
//      clear / hide_cursor / show_cursor /
//      set_cursor_position. ratatui::backend::
//      CrosstermBackend exists in 0.30.2 via the default
//      crossterm feature: ratatui/src/lib.rs re-exports
//      ratatui_crossterm::CrosstermBackend. No new
//      dependency: tools/oracle/Cargo.toml already has
//      ratatui = "=0.30.2" with default features, which
//      select crossterm_0_29 + underline-color.)
//   2. Insert the fns below before main().
//   3. Append the six calls at the END of main(), after
//      scene_chart_bar(), in this order, matching
//      tools/scenes:
//        bytes_plain();
//        bytes_fg();
//        bytes_mods();
//        bytes_gap();
//        bytes_wide();
//        bytes_clear_cursor();
//      Byte scenes come after all 51 buffer scenes so
//      the existing SCENE order is untouched.
//
// Format per scene:
//   BYTESCENE <name>
//   <escaped bytes, one line>
//   END
// Escape rules (identical on the Pirbaba side):
//   ESC (0x1b) -> \e        backslash -> \\
//   LF -> \n   CR -> \r   TAB -> \t
//   printable 0x20..=0x7e raw, bytes >= 0x80 raw
//   (UTF-8 passes through, CJK stays readable),
//   any other byte -> \xNN (lowercase hex).
//
// The writer is &mut Vec<u8>: CrosstermBackend::writer()
// is behind the unstable "backend-writer" feature in
// 0.30.2, so do not use it; &mut Vec<u8> implements
// Write and the backend is dropped before reading out.
//
// prev is always an empty buffer of the same size, so
// draw receives prev.diff(&cur): exactly the cells a
// Terminal would send for the first frame.
//
// WARNING, environment: crossterm honors NO_COLOR. With
// NO_COLOR set (non-empty), every color command degrades
// to ESC[m and these scenes stop matching the Pirbaba
// side. CI must run the compare with NO_COLOR unset
// (see ci_fragment.yml.txt).

fn escape_bytes(bytes: &[u8]) -> String {
    // Accumulate bytes, not chars: pushing a byte >= 0x80
    // as a char would re-encode it as two UTF-8 bytes.
    // The result is valid UTF-8 because the input is
    // (terminal output) and every escape added is ASCII.
    let mut out: Vec<u8> = Vec::new();
    for &b in bytes {
        match b {
            0x1b => out.extend_from_slice(b"\\e"),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x20..=0x7e => out.push(b),
            0x80..=0xff => out.push(b),
            _ => out.extend_from_slice(format!("\\x{b:02x}").as_bytes()),
        }
    }
    String::from_utf8(out).unwrap()
}

fn print_bytescene(name: &str, bytes: &[u8]) {
    println!("BYTESCENE {name}");
    println!("{}", escape_bytes(bytes));
    println!("END");
}

/// Draw `cur` against an empty previous buffer through a
/// CrosstermBackend writing into a Vec, return the bytes.
fn draw_bytes(cur: &Buffer) -> Vec<u8> {
    let prev = Buffer::empty(cur.area);
    let updates = prev.diff(cur);
    let mut out: Vec<u8> = Vec::new();
    {
        let mut backend = CrosstermBackend::new(&mut out);
        backend.draw(updates.into_iter()).unwrap();
    }
    out
}

fn bytes_plain() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "hello", Style::new());
    buf.set_string(0, 1, "world", Style::new());
    print_bytescene("bytes-plain", &draw_bytes(&buf));
}

fn bytes_fg() {
    let area = Rect::new(0, 0, 12, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "red", Style::new().fg(Color::Red));
    buf.set_string(
        3,
        0,
        "green",
        Style::new().fg(Color::Green).bg(Color::Blue),
    );
    buf.set_string(8, 0, "!", Style::new());
    print_bytescene("bytes-fg", &draw_bytes(&buf));
}

fn bytes_mods() {
    let area = Rect::new(0, 0, 12, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(
        0,
        0,
        "bold",
        Style::new().add_modifier(Modifier::BOLD),
    );
    buf.set_string(4, 0, "plain", Style::new());
    buf.set_string(
        9,
        0,
        "rev",
        Style::new().add_modifier(Modifier::REVERSED | Modifier::ITALIC),
    );
    print_bytescene("bytes-mods", &draw_bytes(&buf));
}

fn bytes_gap() {
    let area = Rect::new(0, 0, 12, 3);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new());
    buf.set_string(5, 0, "b", Style::new());
    buf.set_string(2, 2, "c", Style::new());
    buf.set_string(11, 2, "d", Style::new());
    print_bytescene("bytes-gap", &draw_bytes(&buf));
}

fn bytes_wide() {
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a\u{4e16}\u{754c}b", Style::new());
    print_bytescene("bytes-wide", &draw_bytes(&buf));
}

fn bytes_clear_cursor() {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut backend = CrosstermBackend::new(&mut out);
        backend.clear().unwrap();
        backend.set_cursor_position(Position::new(3, 4)).unwrap();
        backend.hide_cursor().unwrap();
        backend.show_cursor().unwrap();
    }
    print_bytescene("bytes-clear-cursor", &out);
}

// Step 8 byte scenes: underline colour (SGR 58),
// mouse capture enable/disable order (incl. 1015),
// Fixed viewport draw + cursor. Under NO_COLOR=1 the
// whole byte-scene set is compared again by
// scene_compare.sh (crossterm degrades colour commands
// to ESC[m / ESC[;m; the Pirbaba backend probes the
// same env at construction).
fn bytes_underline() {
    let area = Rect::new(0, 0, 14, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(
        0,
        0,
        "red",
        Style::new()
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Red),
    );
    buf.set_string(
        3,
        0,
        "rgb",
        Style::new()
            .fg(Color::Green)
            .underline_color(Color::Rgb(10, 20, 30)),
    );
    buf.set_string(
        6,
        0,
        "idx",
        Style::new().underline_color(Color::Indexed(200)),
    );
    buf.set_string(9, 0, "plain", Style::new());
    print_bytescene("bytes-underline", &draw_bytes(&buf));
}

fn bytes_mouse_capture() {
    let mut out: Vec<u8> = Vec::new();
    crossterm::queue!(
        out,
        crossterm::event::EnableMouseCapture,
        crossterm::event::DisableMouseCapture
    )
    .unwrap();
    print_bytescene("bytes-mouse-capture", &out);
}

fn bytes_viewport_fixed() {
    let mut out: Vec<u8> = Vec::new();
    {
        let backend = CrosstermBackend::new(&mut out);
        let mut terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fixed(Rect::new(2, 1, 10, 2)),
            },
        )
        .unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                frame
                    .buffer_mut()
                    .set_string(area.x, area.y, "hi", Style::new().fg(Color::Red));
                frame.set_cursor_position(Position::new(4, 2));
            })
            .unwrap();
        // avoid Terminal drop side effects in the scene
        std::mem::forget(terminal);
    }
    print_bytescene("bytes-viewport-fixed", &out);
}

// Step 10 byte scenes: underline colour stored on
// widgets (named / RGB / indexed) and remove_modifier
// stored on widgets over a bold+underlined buffer.
fn bytes_underline_widgets() {
    let area = Rect::new(0, 0, 20, 6);
    let mut buf = Buffer::empty(area);
    Block::bordered()
        .style(
            Style::new()
                .add_modifier(Modifier::UNDERLINED)
                .underline_color(Color::Red),
        )
        .render(Rect::new(0, 0, 20, 3), &mut buf);
    Paragraph::new("para")
        .style(
            Style::new()
                .add_modifier(Modifier::UNDERLINED)
                .underline_color(Color::Rgb(10, 20, 30)),
        )
        .render(Rect::new(0, 3, 20, 1), &mut buf);
    Widget::render(
        List::new(["one", "two"]).style(
            Style::new()
                .add_modifier(Modifier::UNDERLINED)
                .underline_color(Color::Indexed(200)),
        ),
        Rect::new(0, 4, 20, 2),
        &mut buf,
    );
    print_bytescene("bytes-underline-widgets", &draw_bytes(&buf));
}

fn bytes_sub_modifier() {
    let area = Rect::new(0, 0, 20, 4);
    let mut buf = Buffer::empty(area);
    buf.set_style(
        area,
        Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    );
    let sub = Style::new().remove_modifier(Modifier::BOLD);
    Paragraph::new("para")
        .style(sub)
        .render(Rect::new(0, 0, 20, 1), &mut buf);
    Widget::render(
        List::new(["one", "two"]).style(sub),
        Rect::new(0, 1, 20, 2),
        &mut buf,
    );
    Widget::render(
        Table::new(
            [Row::new(["aa", "bb"])],
            [Constraint::Length(5), Constraint::Length(5)],
        )
        .style(sub),
        Rect::new(0, 3, 20, 1),
        &mut buf,
    );
    print_bytescene("bytes-sub-modifier", &draw_bytes(&buf));
}


// Step 13 termion byte scenes: real ratatui-termion
// 0.1.2 TermionBackend over Vec<u8>, same buffers as
// the Pirbaba side. Under NO_COLOR=1 termion
// suppresses every non-Reset fg/bg sequence (Reset
// and style still emit); the Pirbaba backend probes
// the same env at construction.
fn draw_bytes_termion(cur: &Buffer) -> Vec<u8> {
    let prev = Buffer::empty(cur.area);
    let updates = prev.diff(cur);
    let mut out: Vec<u8> = Vec::new();
    {
        let mut backend = TermionBackend::new(&mut out);
        backend.draw(updates.into_iter()).unwrap();
    }
    out
}

fn bytes_termion_plain() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "hello", Style::new());
    buf.set_string(0, 1, "world", Style::new());
    print_bytescene("bytes-termion-plain", &draw_bytes_termion(&buf));
}

fn bytes_termion_fg() {
    let area = Rect::new(0, 0, 12, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "red", Style::new().fg(Color::Red));
    buf.set_string(
        3,
        0,
        "green",
        Style::new().fg(Color::Green).bg(Color::Blue),
    );
    buf.set_string(8, 0, "!", Style::new());
    print_bytescene("bytes-termion-fg", &draw_bytes_termion(&buf));
}

fn bytes_termion_colors() {
    let area = Rect::new(0, 0, 8, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().fg(Color::Gray));
    buf.set_string(1, 0, "b", Style::new().bg(Color::DarkGray));
    buf.set_string(2, 0, "c", Style::new().fg(Color::White));
    buf.set_string(3, 0, "d", Style::new().fg(Color::LightRed));
    buf.set_string(4, 0, "e", Style::new().fg(Color::Indexed(200)));
    buf.set_string(5, 0, "f", Style::new().bg(Color::Rgb(10, 20, 30)));
    buf.set_string(6, 0, "g", Style::new().fg(Color::Reset));
    buf.set_string(7, 0, "h", Style::new());
    print_bytescene("bytes-termion-colors", &draw_bytes_termion(&buf));
}

fn bytes_termion_mods() {
    let area = Rect::new(0, 0, 16, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().add_modifier(Modifier::BOLD));
    buf.set_string(1, 0, "b", Style::new());
    buf.set_string(
        2,
        0,
        "c",
        Style::new().add_modifier(Modifier::REVERSED | Modifier::ITALIC),
    );
    buf.set_string(3, 0, "d", Style::new().add_modifier(Modifier::DIM));
    buf.set_string(
        4,
        0,
        "e",
        Style::new().add_modifier(Modifier::BOLD | Modifier::DIM),
    );
    buf.set_string(5, 0, "f", Style::new());
    buf.set_string(6, 0, "g", Style::new().add_modifier(Modifier::HIDDEN));
    buf.set_string(
        7,
        0,
        "h",
        Style::new().add_modifier(Modifier::UNDERLINED),
    );
    buf.set_string(
        8,
        0,
        "i",
        Style::new().add_modifier(Modifier::CROSSED_OUT),
    );
    buf.set_string(
        9,
        0,
        "j",
        Style::new().add_modifier(Modifier::SLOW_BLINK),
    );
    buf.set_string(
        10,
        0,
        "k",
        Style::new().add_modifier(Modifier::RAPID_BLINK),
    );
    buf.set_string(11, 0, "l", Style::new());
    print_bytescene("bytes-termion-mods", &draw_bytes_termion(&buf));
}

fn bytes_termion_gap() {
    let area = Rect::new(0, 0, 12, 3);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new());
    buf.set_string(5, 0, "b", Style::new());
    buf.set_string(2, 2, "c", Style::new());
    buf.set_string(11, 2, "d", Style::new());
    print_bytescene("bytes-termion-gap", &draw_bytes_termion(&buf));
}

fn bytes_termion_wide() {
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a\u{4e16}\u{754c}b", Style::new());
    print_bytescene("bytes-termion-wide", &draw_bytes_termion(&buf));
}

fn bytes_termion_underline() {
    // termion has no underline colour: the backend
    // never emits SGR 58, only the UNDERLINED bit.
    let area = Rect::new(0, 0, 14, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(
        0,
        0,
        "red",
        Style::new()
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Red),
    );
    buf.set_string(
        3,
        0,
        "rgb",
        Style::new()
            .fg(Color::Green)
            .underline_color(Color::Rgb(10, 20, 30)),
    );
    buf.set_string(6, 0, "plain", Style::new());
    print_bytescene("bytes-termion-underline", &draw_bytes_termion(&buf));
}

fn bytes_termion_clear_cursor() {
    use ratatui::backend::ClearType;
    use std::io::Write as _;
    let mut out: Vec<u8> = Vec::new();
    {
        let mut backend = TermionBackend::new(&mut out);
        backend.clear().unwrap();
        backend.clear_region(ClearType::AfterCursor).unwrap();
        backend.clear_region(ClearType::BeforeCursor).unwrap();
        backend.clear_region(ClearType::CurrentLine).unwrap();
        backend.clear_region(ClearType::UntilNewLine).unwrap();
        backend.append_lines(2).unwrap();
        backend.set_cursor_position(Position::new(3, 4)).unwrap();
        backend.hide_cursor().unwrap();
        backend.show_cursor().unwrap();
        backend.scroll_region_up(1..3, 2).unwrap();
        backend.scroll_region_down(0..2, 1).unwrap();
    }
    {
        // termion wrappers: alternate screen + mouse
        // terminal write on create, reverse on drop.
        use ratatui::termion::screen::IntoAlternateScreen as _;
        let screen = (&mut out).into_alternate_screen().unwrap();
        drop(screen);
        let mouse = ratatui::termion::input::MouseTerminal::from(&mut out);
        drop(mouse);
    }
    out.flush().unwrap();
    print_bytescene("bytes-termion-clear-cursor", &out);
}

fn bytes_termion_viewport_fixed() {
    let mut out: Vec<u8> = Vec::new();
    {
        let backend = TermionBackend::new(&mut out);
        let mut terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fixed(Rect::new(2, 1, 10, 2)),
            },
        )
        .unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                frame
                    .buffer_mut()
                    .set_string(area.x, area.y, "hi", Style::new().fg(Color::Red));
                frame.set_cursor_position(Position::new(4, 2));
            })
            .unwrap();
        std::mem::forget(terminal);
    }
    print_bytescene("bytes-termion-viewport-fixed", &out);
}


// Step 14 termina byte scenes: real ratatui-termina
// 0.1.0 TerminaBackend over a MockTerminal, same
// buffers as the Pirbaba side. The termina backend
// ignores NO_COLOR (only termina's Stylized type
// honours it, never the CSI/SGR backend path), so
// both NO_COLOR modes must emit identical bytes;
// nothing is forced here.
//
// MockTerminal follows the upstream ratatui-termina
// test mock (Write + termina::Terminal: raw/cooked
// no-op, fixed dimensions, event_reader
// unimplemented, poll/read over queued events,
// set_panic_hook no-op), adapted to termina 0.3.3's
// trait. Output is shared through Rc<RefCell<..>>
// because TerminaBackend exposes no accessor for the
// wrapped terminal without its unstable
// backend-writer feature, and the viewport scene
// forgets its Terminal; the shared handle lets the
// scenes read the bytes back either way.
struct MockTerminal {
    output: std::rc::Rc<std::cell::RefCell<Vec<u8>>>,
    size: termina::WindowSize,
    events: Vec<termina::Event>,
}

impl MockTerminal {
    fn new() -> Self {
        Self {
            output: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            size: termina::WindowSize {
                cols: 80,
                rows: 24,
                pixel_width: Some(800),
                pixel_height: Some(480),
            },
            events: Vec::new(),
        }
    }

    fn output_handle(&self) -> std::rc::Rc<std::cell::RefCell<Vec<u8>>> {
        std::rc::Rc::clone(&self.output)
    }

    #[allow(dead_code)]
    fn with_event(mut self, event: termina::Event) -> Self {
        self.events.push(event);
        self
    }
}

impl std::io::Write for MockTerminal {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.output.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl termina::Terminal for MockTerminal {
    fn enter_raw_mode(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    fn enter_cooked_mode(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    fn get_dimensions(&self) -> std::io::Result<termina::WindowSize> {
        Ok(self.size)
    }

    fn event_reader(&self) -> termina::EventReader {
        unimplemented!("oracle scenes do not use event_reader")
    }

    fn poll<F: Fn(&termina::Event) -> bool>(
        &self,
        filter: F,
        _timeout: Option<std::time::Duration>,
    ) -> std::io::Result<bool> {
        Ok(self.events.iter().any(filter))
    }

    fn read<F: Fn(&termina::Event) -> bool>(
        &self,
        filter: F,
    ) -> std::io::Result<termina::Event> {
        self.events
            .iter()
            .find(|event| filter(event))
            .cloned()
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::WouldBlock, "no matching event")
            })
    }

    fn set_panic_hook(
        &mut self,
        _f: impl Fn(&mut termina::PlatformHandle) + Send + Sync + 'static,
    ) {
    }
}

fn draw_bytes_termina(cur: &Buffer) -> Vec<u8> {
    let prev = Buffer::empty(cur.area);
    let updates = prev.diff(cur);
    let mock = MockTerminal::new();
    let out = mock.output_handle();
    {
        let mut backend = ratatui_termina::TerminaBackend::new(mock);
        backend.draw(updates.into_iter()).unwrap();
    }
    let bytes = out.borrow().clone();
    bytes
}

fn bytes_termina_plain() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "hello", Style::new());
    buf.set_string(0, 1, "world", Style::new());
    print_bytescene("bytes-termina-plain", &draw_bytes_termina(&buf));
}

fn bytes_termina_fg() {
    let area = Rect::new(0, 0, 12, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "red", Style::new().fg(Color::Red));
    buf.set_string(
        3,
        0,
        "green",
        Style::new().fg(Color::Green).bg(Color::Blue),
    );
    buf.set_string(8, 0, "!", Style::new());
    print_bytescene("bytes-termina-fg", &draw_bytes_termina(&buf));
}

fn bytes_termina_colors() {
    let area = Rect::new(0, 0, 8, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().fg(Color::Gray));
    buf.set_string(1, 0, "b", Style::new().bg(Color::DarkGray));
    buf.set_string(2, 0, "c", Style::new().fg(Color::White));
    buf.set_string(3, 0, "d", Style::new().fg(Color::LightRed));
    buf.set_string(4, 0, "e", Style::new().fg(Color::Indexed(200)));
    buf.set_string(5, 0, "f", Style::new().bg(Color::Rgb(10, 20, 30)));
    buf.set_string(6, 0, "g", Style::new().fg(Color::Reset));
    buf.set_string(7, 0, "h", Style::new());
    print_bytescene("bytes-termina-colors", &draw_bytes_termina(&buf));
}

fn bytes_termina_mods() {
    let area = Rect::new(0, 0, 16, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().add_modifier(Modifier::BOLD));
    buf.set_string(1, 0, "b", Style::new());
    buf.set_string(
        2,
        0,
        "c",
        Style::new().add_modifier(Modifier::REVERSED | Modifier::ITALIC),
    );
    buf.set_string(3, 0, "d", Style::new().add_modifier(Modifier::DIM));
    buf.set_string(
        4,
        0,
        "e",
        Style::new().add_modifier(Modifier::BOLD | Modifier::DIM),
    );
    buf.set_string(5, 0, "f", Style::new());
    buf.set_string(6, 0, "g", Style::new().add_modifier(Modifier::HIDDEN));
    buf.set_string(
        7,
        0,
        "h",
        Style::new().add_modifier(Modifier::UNDERLINED),
    );
    buf.set_string(
        8,
        0,
        "i",
        Style::new().add_modifier(Modifier::CROSSED_OUT),
    );
    buf.set_string(
        9,
        0,
        "j",
        Style::new().add_modifier(Modifier::SLOW_BLINK),
    );
    buf.set_string(
        10,
        0,
        "k",
        Style::new().add_modifier(Modifier::RAPID_BLINK),
    );
    buf.set_string(11, 0, "l", Style::new());
    print_bytescene("bytes-termina-mods", &draw_bytes_termina(&buf));
}

fn bytes_termina_gap() {
    let area = Rect::new(0, 0, 12, 3);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new());
    buf.set_string(5, 0, "b", Style::new());
    buf.set_string(2, 2, "c", Style::new());
    buf.set_string(11, 2, "d", Style::new());
    print_bytescene("bytes-termina-gap", &draw_bytes_termina(&buf));
}

fn bytes_termina_wide() {
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a\u{4e16}\u{754c}b", Style::new());
    print_bytescene("bytes-termina-wide", &draw_bytes_termina(&buf));
}

fn bytes_termina_underline() {
    // termina emits underline colour grouped with fg
    // and modifiers in one SgrAttributes sequence; the
    // extra x/y cells (termina scene only) force the
    // default parameter chunk budget (10) to split:
    // RGB fg (cost 5) + RGB bg (5) fill chunk one, RGB
    // underline colour (6) + underlined start chunk
    // two, then plain y resets fg/bg/underline colour
    // and the modifier in one grouped sequence.
    let area = Rect::new(0, 0, 14, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(
        0,
        0,
        "red",
        Style::new()
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Red),
    );
    buf.set_string(
        3,
        0,
        "rgb",
        Style::new()
            .fg(Color::Green)
            .underline_color(Color::Rgb(10, 20, 30)),
    );
    buf.set_string(6, 0, "plain", Style::new());
    buf.set_string(
        11,
        0,
        "x",
        Style::new()
            .fg(Color::Rgb(80, 100, 120))
            .bg(Color::Rgb(80, 100, 120))
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Rgb(80, 100, 120)),
    );
    buf.set_string(12, 0, "y", Style::new());
    print_bytescene("bytes-termina-underline", &draw_bytes_termina(&buf));
}

fn bytes_termina_clear_cursor() {
    use ratatui::backend::ClearType;
    use std::io::Write as _;
    use termina::escape::csi::{Csi, DecPrivateMode, DecPrivateModeCode, Mode};
    // Alternate-screen / mouse capture are not backend
    // methods upstream: the caller writes the DEC
    // private modes explicitly. The mode set mirrors
    // the Pirbaba termina wrappers (1000/1002/1006,
    // disable in exact reverse), encoded through
    // termina's own Csi::Mode Display.
    fn dec_mode(code: DecPrivateModeCode, set: bool) -> Csi {
        let mode = DecPrivateMode::Code(code);
        if set {
            Csi::Mode(Mode::SetDecPrivateMode(mode))
        } else {
            Csi::Mode(Mode::ResetDecPrivateMode(mode))
        }
    }
    let mock = MockTerminal::new();
    let out = mock.output_handle();
    {
        let mut backend = ratatui_termina::TerminaBackend::new(mock);
        backend.clear().unwrap();
        backend.clear_region(ClearType::AfterCursor).unwrap();
        backend.clear_region(ClearType::BeforeCursor).unwrap();
        backend.clear_region(ClearType::CurrentLine).unwrap();
        backend.clear_region(ClearType::UntilNewLine).unwrap();
        backend.append_lines(2).unwrap();
        backend.set_cursor_position(Position::new(3, 4)).unwrap();
        backend.hide_cursor().unwrap();
        backend.show_cursor().unwrap();
        backend.scroll_region_up(1..3, 2).unwrap();
        backend.scroll_region_down(0..2, 1).unwrap();
        write!(
            backend,
            "{}{}",
            dec_mode(DecPrivateModeCode::ClearAndEnableAlternateScreen, true),
            dec_mode(DecPrivateModeCode::ClearAndEnableAlternateScreen, false)
        )
        .unwrap();
        write!(
            backend,
            "{}{}{}",
            dec_mode(DecPrivateModeCode::MouseTracking, true),
            dec_mode(DecPrivateModeCode::ButtonEventMouse, true),
            dec_mode(DecPrivateModeCode::SGRMouse, true)
        )
        .unwrap();
        write!(
            backend,
            "{}{}{}",
            dec_mode(DecPrivateModeCode::SGRMouse, false),
            dec_mode(DecPrivateModeCode::ButtonEventMouse, false),
            dec_mode(DecPrivateModeCode::MouseTracking, false)
        )
        .unwrap();
        std::io::Write::flush(&mut backend).unwrap();
    }
    print_bytescene("bytes-termina-clear-cursor", &out.borrow()[..]);
}

fn bytes_termina_viewport_fixed() {
    let mock = MockTerminal::new();
    let out = mock.output_handle();
    {
        let backend = ratatui_termina::TerminaBackend::new(mock);
        let mut terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fixed(Rect::new(2, 1, 10, 2)),
            },
        )
        .unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                frame
                    .buffer_mut()
                    .set_string(area.x, area.y, "hi", Style::new().fg(Color::Red));
                frame.set_cursor_position(Position::new(4, 2));
            })
            .unwrap();
        std::mem::forget(terminal);
    }
    print_bytescene("bytes-termina-viewport-fixed", &out.borrow()[..]);
}

// Step 15 termwiz byte scenes: real ratatui-termwiz
// 0.1.2 TermwizBackend over termwiz 0.23.3. Unlike the
// other backends there is no writer to capture:
// TermwizBackend wraps only a
// BufferedTerminal<SystemTerminal>, so each scene runs
// on its own PTY (posix_openpt route, as in
// tools/pty-harness; no new deps) and the bytes are
// read back from the master. Buffer constructions
// mirror the termina scenes cell-for-cell (underline
// keeps the extra x/y cells: termwiz draw never sets
// an underline colour, and that omission is exactly
// what the scene pins) so byte differences are
// backend-only. The surface is sized to the buffer
// area (clear-cursor 20x6, viewport-fixed 80x24, seq
// 12x2) via TIOCSWINSZ on the slave before
// BufferedTerminal::new reads the screen size.
//
// Capabilities are pinned, not probed from the CI
// environment: TERM xterm-256color, COLORTERM
// truecolor. NO_COLOR is the one env input, read here
// to mirror scene_compare.sh's two runs: set
// non-empty forces ColorLevel::MonoChrome, the same
// rule termwiz's own ProbeHints::new_from_env applies
// and the Pirbaba backend probes at construction.
//
// Two upstream quirks shape the harness:
//   - BufferedTerminal::flush renders the surface
//     changes into the tty write buffer but does NOT
//     flush the tty itself (the terminal.flush() call
//     is commented out upstream), so Backend::flush
//     alone can leave every byte in a 4 KiB buffer.
//     flush_termwiz therefore also flushes the
//     underlying terminal, which writes and tcdrains.
//   - UnixTerminal's Drop renders cursor-visible,
//     resets bracketed paste / mouse / modifyOtherKeys,
//     exits the alternate screen, flushes and restores
//     termios. Every scene forgets its backend (and
//     the viewport scene its Terminal) so no drop
//     bytes reach the master; the leaked dup'd slave
//     fds and SIGWINCH pipes are process-lifetime
//     only. The master is drained by poll until a
//     quiet period, never by EOF (the forgotten
//     backend keeps the slave open).
// The slave's OPOST is cleared before construction so
// the line discipline cannot rewrite output bytes
// (LF -> CRLF); nothing else about termios affects
// slave-to-master bytes, and no input is ever sent.
mod termwiz_pty {
    use std::fs::File;
    use std::os::raw::{c_char, c_int, c_ulong, c_void};
    use std::os::unix::io::FromRawFd;

    use ratatui_termwiz::TermwizBackend;
    use termwiz::caps::{Capabilities, ColorLevel, ProbeHints};
    use termwiz::terminal::buffered::BufferedTerminal;
    use termwiz::terminal::UnixTerminal;

    const O_RDWR: c_int = 2;
    const O_NOCTTY: c_int = 0o400;
    const O_NONBLOCK: c_int = 0o4000;
    const F_GETFL: c_int = 3;
    const F_SETFL: c_int = 4;
    const TIOCSWINSZ: c_ulong = 0x5414;
    const TCSANOW: c_int = 0;
    const OPOST: u32 = 0o1;
    const POLLIN: i16 = 0x1;

    #[repr(C)]
    struct Winsize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }

    /// glibc struct termios (x86_64/aarch64 layout, as
    /// in tools/pty-harness). Only c_oflag is written;
    /// the full layout must be present for tcgetattr /
    /// tcsetattr.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Termios {
        c_iflag: u32,
        c_oflag: u32,
        c_cflag: u32,
        c_lflag: u32,
        c_line: u8,
        c_cc: [u8; 32],
        c_ispeed: u32,
        c_ospeed: u32,
    }

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }

    extern "C" {
        fn posix_openpt(flags: c_int) -> c_int;
        fn grantpt(fd: c_int) -> c_int;
        fn unlockpt(fd: c_int) -> c_int;
        fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: usize) -> c_int;
        fn open(path: *const c_char, flags: c_int, ...) -> c_int;
        fn close(fd: c_int) -> c_int;
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn tcgetattr(fd: c_int, termios: *mut Termios) -> c_int;
        fn tcsetattr(fd: c_int, action: c_int, termios: *const Termios) -> c_int;
        fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    }

    fn expect_ok(what: &str, rc: c_int) {
        assert!(
            rc == 0,
            "termwiz pty: {what} failed: {}",
            std::io::Error::last_os_error()
        );
    }

    pub struct Pty {
        master: c_int,
        // Kept open until finish() so the slave side
        // outlives construction; UnixTerminal dups it
        // for its own read/write handles.
        slave: File,
    }

    impl Pty {
        /// Open a fresh PTY of cols x rows and build a
        /// TermwizBackend whose surface matches it.
        pub fn backend(cols: u16, rows: u16) -> (Self, TermwizBackend) {
            let master = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
            assert!(
                master >= 0,
                "termwiz pty: posix_openpt failed: {}",
                std::io::Error::last_os_error()
            );
            expect_ok("grantpt", unsafe { grantpt(master) });
            expect_ok("unlockpt", unsafe { unlockpt(master) });
            let mut name = [0u8; 128];
            expect_ok("ptsname_r", unsafe {
                ptsname_r(master, name.as_mut_ptr() as *mut c_char, name.len())
            });
            let slave_fd = unsafe { open(name.as_ptr() as *const c_char, O_RDWR | O_NOCTTY) };
            assert!(
                slave_fd >= 0,
                "termwiz pty: open slave failed: {}",
                std::io::Error::last_os_error()
            );
            let winsize = Winsize {
                ws_row: rows,
                ws_col: cols,
                ws_xpixel: 0,
                ws_ypixel: 0,
            };
            expect_ok("ioctl TIOCSWINSZ", unsafe {
                ioctl(slave_fd, TIOCSWINSZ, &winsize as *const Winsize)
            });
            let mut termios = Termios {
                c_iflag: 0,
                c_oflag: 0,
                c_cflag: 0,
                c_lflag: 0,
                c_line: 0,
                c_cc: [0; 32],
                c_ispeed: 0,
                c_ospeed: 0,
            };
            expect_ok("tcgetattr", unsafe { tcgetattr(slave_fd, &mut termios) });
            termios.c_oflag &= !OPOST;
            expect_ok("tcsetattr", unsafe {
                tcsetattr(slave_fd, TCSANOW, &termios)
            });
            let flags = unsafe { fcntl(master, F_GETFL) };
            assert!(
                flags >= 0,
                "termwiz pty: fcntl F_GETFL failed: {}",
                std::io::Error::last_os_error()
            );
            assert!(
                unsafe { fcntl(master, F_SETFL, flags | O_NONBLOCK) } >= 0,
                "termwiz pty: fcntl F_SETFL failed: {}",
                std::io::Error::last_os_error()
            );
            let slave = unsafe { File::from_raw_fd(slave_fd) };
            let hints = ProbeHints::default()
                .term(Some("xterm-256color".to_string()))
                .colorterm(Some("truecolor".to_string()));
            let hints = if std::env::var_os("NO_COLOR")
                .map(|value| !value.is_empty())
                .unwrap_or(false)
            {
                hints.color_level(Some(ColorLevel::MonoChrome))
            } else {
                hints
            };
            let caps = Capabilities::new_with_hints(hints)
                .expect("termwiz pty: Capabilities::new_with_hints");
            let terminal = UnixTerminal::new_with(caps, &slave, &slave)
                .expect("termwiz pty: UnixTerminal::new_with");
            let buffered = BufferedTerminal::new(terminal)
                .expect("termwiz pty: BufferedTerminal::new");
            (
                Self { master, slave },
                TermwizBackend::with_buffered_terminal(buffered),
            )
        }

        /// Drain the master until a 100 ms quiet period
        /// (all scene bytes are written and tcdrained
        /// synchronously before this is called, so one
        /// quiet poll means the stream is complete),
        /// then close the master and drop the slave.
        pub fn finish(self) -> Vec<u8> {
            let mut out: Vec<u8> = Vec::new();
            loop {
                let mut pfd = PollFd {
                    fd: self.master,
                    events: POLLIN,
                    revents: 0,
                };
                let ready = unsafe { poll(&mut pfd, 1, 100) };
                if ready == 0 {
                    break;
                }
                if ready < 0 {
                    // EINTR and friends: retry; a hard
                    // error surfaces as a short read on
                    // the next pass or an empty scene,
                    // which the diff reports honestly.
                    continue;
                }
                let mut buf = [0u8; 8192];
                let n = unsafe {
                    read(self.master, buf.as_mut_ptr() as *mut c_void, buf.len())
                };
                if n > 0 {
                    out.extend_from_slice(&buf[..n as usize]);
                } else if n == 0 {
                    break;
                }
                // n < 0 is WouldBlock on the nonblocking
                // master: loop back to the quiet poll.
            }
            unsafe { close(self.master) };
            drop(self.slave);
            out
        }
    }
}

/// Backend::flush renders the queued surface changes
/// into termwiz's tty write buffer; the tty flush that
/// actually writes and tcdrains is a second call (see
/// the Step 15 header). Both, always, in this order.
fn flush_termwiz(backend: &mut ratatui_termwiz::TermwizBackend) {
    use termwiz::terminal::Terminal as _;
    backend.flush().unwrap();
    backend
        .buffered_terminal_mut()
        .terminal()
        .flush()
        .unwrap();
}

fn draw_bytes_termwiz(cur: &Buffer) -> Vec<u8> {
    let prev = Buffer::empty(cur.area);
    let updates = prev.diff(cur);
    let (pty, mut backend) = termwiz_pty::Pty::backend(cur.area.width, cur.area.height);
    backend.draw(updates.into_iter()).unwrap();
    flush_termwiz(&mut backend);
    std::mem::forget(backend);
    pty.finish()
}

fn bytes_termwiz_plain() {
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "hello", Style::new());
    buf.set_string(0, 1, "world", Style::new());
    print_bytescene("bytes-termwiz-plain", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_fg() {
    let area = Rect::new(0, 0, 12, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "red", Style::new().fg(Color::Red));
    buf.set_string(
        3,
        0,
        "green",
        Style::new().fg(Color::Green).bg(Color::Blue),
    );
    buf.set_string(8, 0, "!", Style::new());
    print_bytescene("bytes-termwiz-fg", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_colors() {
    let area = Rect::new(0, 0, 8, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().fg(Color::Gray));
    buf.set_string(1, 0, "b", Style::new().bg(Color::DarkGray));
    buf.set_string(2, 0, "c", Style::new().fg(Color::White));
    buf.set_string(3, 0, "d", Style::new().fg(Color::LightRed));
    buf.set_string(4, 0, "e", Style::new().fg(Color::Indexed(200)));
    buf.set_string(5, 0, "f", Style::new().bg(Color::Rgb(10, 20, 30)));
    buf.set_string(6, 0, "g", Style::new().fg(Color::Reset));
    buf.set_string(7, 0, "h", Style::new());
    print_bytescene("bytes-termwiz-colors", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_mods() {
    let area = Rect::new(0, 0, 16, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new().add_modifier(Modifier::BOLD));
    buf.set_string(1, 0, "b", Style::new());
    buf.set_string(
        2,
        0,
        "c",
        Style::new().add_modifier(Modifier::REVERSED | Modifier::ITALIC),
    );
    buf.set_string(3, 0, "d", Style::new().add_modifier(Modifier::DIM));
    buf.set_string(
        4,
        0,
        "e",
        Style::new().add_modifier(Modifier::BOLD | Modifier::DIM),
    );
    buf.set_string(5, 0, "f", Style::new());
    buf.set_string(6, 0, "g", Style::new().add_modifier(Modifier::HIDDEN));
    buf.set_string(
        7,
        0,
        "h",
        Style::new().add_modifier(Modifier::UNDERLINED),
    );
    buf.set_string(
        8,
        0,
        "i",
        Style::new().add_modifier(Modifier::CROSSED_OUT),
    );
    buf.set_string(
        9,
        0,
        "j",
        Style::new().add_modifier(Modifier::SLOW_BLINK),
    );
    buf.set_string(
        10,
        0,
        "k",
        Style::new().add_modifier(Modifier::RAPID_BLINK),
    );
    buf.set_string(11, 0, "l", Style::new());
    print_bytescene("bytes-termwiz-mods", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_gap() {
    let area = Rect::new(0, 0, 12, 3);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a", Style::new());
    buf.set_string(5, 0, "b", Style::new());
    buf.set_string(2, 2, "c", Style::new());
    buf.set_string(11, 2, "d", Style::new());
    print_bytescene("bytes-termwiz-gap", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_wide() {
    let area = Rect::new(0, 0, 10, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(0, 0, "a\u{4e16}\u{754c}b", Style::new());
    print_bytescene("bytes-termwiz-wide", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_underline() {
    // Identical buffer to bytes-termina-underline,
    // x/y cells included. ratatui-termwiz draw sets
    // fg/bg/intensity/italic/underline/reverse/
    // invisible/strikethrough/blink per cell and never
    // an underline colour, so the underline colours
    // below must not reach the byte stream at all.
    let area = Rect::new(0, 0, 14, 1);
    let mut buf = Buffer::empty(area);
    buf.set_string(
        0,
        0,
        "red",
        Style::new()
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Red),
    );
    buf.set_string(
        3,
        0,
        "rgb",
        Style::new()
            .fg(Color::Green)
            .underline_color(Color::Rgb(10, 20, 30)),
    );
    buf.set_string(6, 0, "plain", Style::new());
    buf.set_string(
        11,
        0,
        "x",
        Style::new()
            .fg(Color::Rgb(80, 100, 120))
            .bg(Color::Rgb(80, 100, 120))
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Rgb(80, 100, 120)),
    );
    buf.set_string(12, 0, "y", Style::new());
    print_bytescene("bytes-termwiz-underline", &draw_bytes_termwiz(&buf));
}

fn bytes_termwiz_clear_cursor() {
    use ratatui::backend::ClearType;
    use termwiz::terminal::Terminal as _;
    // 20x6 surface: scroll regions 1..3 / 0..2 and
    // cursor (3, 4) all fit inside it.
    let (pty, mut backend) = termwiz_pty::Pty::backend(20, 6);
    backend.clear().unwrap();
    // Only ClearType::All is supported upstream; the
    // other four are errors and queue nothing. The
    // Pirbaba clear_region_to mirrors that (-1, no
    // bytes), so the errors are ignored here.
    let _ = backend.clear_region(ClearType::AfterCursor);
    let _ = backend.clear_region(ClearType::BeforeCursor);
    let _ = backend.clear_region(ClearType::CurrentLine);
    let _ = backend.clear_region(ClearType::UntilNewLine);
    // Backend::append_lines is the trait default
    // no-op: ratatui-termwiz does not override it.
    backend.append_lines(2).unwrap();
    backend.set_cursor_position(Position::new(3, 4)).unwrap();
    backend.hide_cursor().unwrap();
    backend.show_cursor().unwrap();
    backend.scroll_region_up(1..3, 2).unwrap();
    backend.scroll_region_down(0..2, 1).unwrap();
    // Alternate screen is a Terminal trait method.
    // Mouse capture and bracketed paste have no trait
    // method at all: upstream enables them only inside
    // set_raw_mode (bracketed paste ?2004h, any-event
    // mouse ?1003h, SGR mouse ?1006h, then
    // modifyOtherKeys ESC[>4;2m) and disables them
    // only in Drop (forgotten here, by design), while
    // set_cooked_mode emits just modifyOtherKeys
    // ESC[>4;1m and restores termios. The scene
    // therefore drives raw/cooked, and the Pirbaba
    // side mirrors the exact byte order with its
    // enable_bracketed_paste_to / enable_mouse_capture_to
    // wrappers plus the two modifyOtherKeys sequences
    // appended raw; the disable wrappers are exercised
    // by the cases, not this scene.
    // Ordering note: the backend calls above queue
    // surface changes, while the terminal calls write
    // straight into the tty buffer, so the alt/raw/
    // cooked bytes precede the flushed surface delta
    // in the stream. The Pirbaba side appends in the
    // same order (wrappers append at call time,
    // flush_to emits the queued delta last).
    backend
        .buffered_terminal_mut()
        .terminal()
        .enter_alternate_screen()
        .unwrap();
    backend
        .buffered_terminal_mut()
        .terminal()
        .exit_alternate_screen()
        .unwrap();
    backend
        .buffered_terminal_mut()
        .terminal()
        .set_raw_mode()
        .unwrap();
    backend
        .buffered_terminal_mut()
        .terminal()
        .set_cooked_mode()
        .unwrap();
    flush_termwiz(&mut backend);
    std::mem::forget(backend);
    print_bytescene("bytes-termwiz-clear-cursor", &pty.finish());
}

fn bytes_termwiz_viewport_fixed() {
    use termwiz::terminal::Terminal as _;
    let (pty, backend) = termwiz_pty::Pty::backend(80, 24);
    let mut terminal = Terminal::with_options(
        backend,
        TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(2, 1, 10, 2)),
        },
    )
    .unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            frame
                .buffer_mut()
                .set_string(area.x, area.y, "hi", Style::new().fg(Color::Red));
            frame.set_cursor_position(Position::new(4, 2));
        })
        .unwrap();
    // Terminal::draw flushed the backend (surface ->
    // tty buffer); push the tty buffer itself out
    // before forgetting, or the bytes never leave.
    terminal
        .backend_mut()
        .buffered_terminal_mut()
        .terminal()
        .flush()
        .unwrap();
    std::mem::forget(terminal);
    print_bytescene("bytes-termwiz-viewport-fixed", &pty.finish());
}

fn bytes_termwiz_seq() {
    // Two frames on one 12x2 backend: frame A plain,
    // frame B recolours hello, extends world to
    // world! and hides the cursor. The second draw is
    // the A->B diff, so the scene pins the surface
    // delta path, not just first-frame repaint.
    let area = Rect::new(0, 0, 12, 2);
    let mut buf_a = Buffer::empty(area);
    buf_a.set_string(0, 0, "hello", Style::new());
    buf_a.set_string(0, 1, "world", Style::new());
    let mut buf_b = Buffer::empty(area);
    buf_b.set_string(0, 0, "hello", Style::new().fg(Color::Red));
    buf_b.set_string(0, 1, "world!", Style::new());
    let (pty, mut backend) = termwiz_pty::Pty::backend(12, 2);
    let prev = Buffer::empty(area);
    backend.draw(prev.diff(&buf_a).into_iter()).unwrap();
    flush_termwiz(&mut backend);
    backend.draw(buf_a.diff(&buf_b).into_iter()).unwrap();
    backend.hide_cursor().unwrap();
    flush_termwiz(&mut backend);
    std::mem::forget(backend);
    print_bytescene("bytes-termwiz-seq", &pty.finish());
}

// ---- Step 7: layout Flex matrix differential ----
// After the buffer and byte scenes, both binaries emit
// single-line LAYOUT records for an identical
// deterministic enumeration (tools/scenes encodes the
// same table packed; keep the two in sync):
//   LAYOUT <class> <seq> <rects> / <spacers>
// rects/spacers are x,y,w,h joined by ';'. Class is
// f<flex>-fam<family> for part A, f<flex>-spc<family>
// for part B, so mismatches group by flex+family.
// seq is a global counter; direction alternates by seq
// parity (even horizontal Rect(0,0,extent,3), odd
// vertical Rect(0,0,3,extent)) so the cross axis is
// verified too.
//   A) flex 0..6 x 40 families x extents {1,10,21,100},
//      spacing 0            = 7*40*4   = 1120
//   B) flex 0..6 x first 10 families x spacings
//      {-2,-1,1,3,25} x extents {10,40}
//                           = 7*10*5*2 =  700
//   total 1820 records. Negative spacing is overlap
//   (Spacing::Overlap via From<i16>).

/// Constraint families as (kind, value, den) triples.
/// Kind: 0 Length, 1 Min, 2 Max, 3 Percentage,
/// 4 Ratio(value, den), 5 Fill. Singles 0..12,
/// pairs 13..29, triples/quads 30..39.
const LAYOUT_FAMILIES: &[&[(u8, u16, u16)]] = &[
    &[(0, 0, 0)], // 0: Length(0)
    &[(0, 1, 0)], // 1: Length(1)
    &[(0, 10, 0)], // 2: Length(10)
    &[(1, 0, 0)], // 3: Min(0)
    &[(1, 10, 0)], // 4: Min(10)
    &[(2, 0, 0)], // 5: Max(0)
    &[(2, 10, 0)], // 6: Max(10)
    &[(3, 0, 0)], // 7: Percentage(0)
    &[(3, 50, 0)], // 8: Percentage(50)
    &[(3, 100, 0)], // 9: Percentage(100)
    &[(4, 1, 3)], // 10: Ratio(1,3)
    &[(5, 0, 0)], // 11: Fill(0)
    &[(5, 1, 0)], // 12: Fill(1)
    &[(0, 10, 0), (0, 10, 0)], // 13: Length(10)+Length(10)
    &[(0, 25, 0), (0, 25, 0)], // 14: Length(25)+Length(25)
    &[(1, 10, 0), (0, 10, 0)], // 15: Min(10)+Length(10)
    &[(0, 10, 0), (1, 10, 0)], // 16: Length(10)+Min(10)
    &[(2, 10, 0), (0, 10, 0)], // 17: Max(10)+Length(10)
    &[(1, 25, 0), (2, 25, 0)], // 18: Min(25)+Max(25)
    &[(3, 50, 0), (3, 50, 0)], // 19: Percentage(50)+Percentage(50)
    &[(3, 30, 0), (3, 70, 0)], // 20: Percentage(30)+Percentage(70)
    &[(4, 1, 3), (4, 2, 3)], // 21: Ratio(1,3)+Ratio(2,3)
    &[(5, 1, 0), (5, 1, 0)], // 22: Fill(1)+Fill(1)
    &[(5, 1, 0), (5, 2, 0)], // 23: Fill(1)+Fill(2)
    &[(5, 0, 0), (5, 0, 0)], // 24: Fill(0)+Fill(0)
    &[(5, 0, 0), (0, 10, 0)], // 25: Fill(0)+Length(10)
    &[(1, 10, 0), (5, 1, 0)], // 26: Min(10)+Fill(1)
    &[(2, 10, 0), (5, 1, 0)], // 27: Max(10)+Fill(1)
    &[(3, 25, 0), (0, 25, 0)], // 28: Percentage(25)+Length(25)
    &[(4, 1, 4), (5, 1, 0)], // 29: Ratio(1,4)+Fill(1)
    &[(0, 10, 0), (0, 10, 0), (0, 10, 0)], // 30: Length(10)+Length(10)+Length(10)
    &[(5, 1, 0), (0, 10, 0), (5, 1, 0)], // 31: Fill(1)+Length(10)+Fill(1)
    &[(1, 10, 0), (0, 10, 0), (2, 10, 0)], // 32: Min(10)+Length(10)+Max(10)
    &[(3, 50, 0), (3, 50, 0), (1, 0, 0)], // 33: Percentage(50)+Percentage(50)+Min(0)
    &[(0, 3, 0), (1, 4, 0), (0, 1, 0), (1, 4, 0)], // 34: Length(3)+Min(4)+Length(1)+Min(4)
    &[(5, 1, 0), (5, 1, 0), (5, 1, 0)], // 35: Fill(1)+Fill(1)+Fill(1)
    &[(1, 5, 0), (1, 5, 0), (1, 5, 0)], // 36: Min(5)+Min(5)+Min(5)
    &[(2, 5, 0), (2, 5, 0), (2, 5, 0)], // 37: Max(5)+Max(5)+Max(5)
    &[(5, 1, 0), (5, 2, 0), (5, 3, 0), (5, 4, 0)], // 38: Fill(1)+Fill(2)+Fill(3)+Fill(4)
    &[(0, 100, 0), (0, 1, 0), (1, 20, 0)], // 39: Length(100)+Length(1)+Min(20)
];

fn layout_flex(mode: u8) -> Flex {
    // Same numbering as RAT_FLEX_* on the Pirbaba side.
    match mode {
        1 => Flex::Start,
        2 => Flex::End,
        3 => Flex::Center,
        4 => Flex::SpaceBetween,
        5 => Flex::SpaceEvenly,
        6 => Flex::SpaceAround,
        _ => Flex::Legacy,
    }
}

fn layout_constraint(kind: u8, value: u16, den: u16) -> Constraint {
    match kind {
        1 => Constraint::Min(value),
        2 => Constraint::Max(value),
        3 => Constraint::Percentage(value),
        4 => Constraint::Ratio(u32::from(value), u32::from(den)),
        5 => Constraint::Fill(value),
        _ => Constraint::Length(value),
    }
}

fn fmt_rects(rects: &[Rect]) -> String {
    rects
        .iter()
        .map(|r| format!("{},{},{},{}", r.x, r.y, r.width, r.height))
        .collect::<Vec<_>>()
        .join(";")
}

fn layout_case(seq: u32, class: &str, flex: u8, fam: usize, spacing: i16, extent: u16) {
    let (direction, area) = if seq % 2 == 0 {
        (Direction::Horizontal, Rect::new(0, 0, extent, 3))
    } else {
        (Direction::Vertical, Rect::new(0, 0, 3, extent))
    };
    let constraints: Vec<Constraint> = LAYOUT_FAMILIES[fam]
        .iter()
        .map(|&(kind, value, den)| layout_constraint(kind, value, den))
        .collect();
    let layout = Layout::default()
        .direction(direction)
        .constraints(constraints)
        .flex(layout_flex(flex))
        .spacing(spacing);
    let (rects, spacers) = layout.split_with_spacers(area);
    println!(
        "LAYOUT {} {} {} / {}",
        class,
        seq,
        fmt_rects(&rects),
        fmt_rects(&spacers)
    );
}

fn layout_matrix() {
    let mut seq: u32 = 0;
    // Part A: spacing 0, all 40 families.
    for flex in 0..7u8 {
        for fam in 0..LAYOUT_FAMILIES.len() {
            for extent in [1u16, 10, 21, 100] {
                layout_case(seq, &format!("f{flex}-fam{fam}"), flex, fam, 0, extent);
                seq += 1;
            }
        }
    }
    // Part B: spacing sweep (incl. overlap) over the
    // first 10 families.
    for flex in 0..7u8 {
        for fam in 0..10 {
            for spacing in [-2i16, -1, 1, 3, 25] {
                for extent in [10u16, 40] {
                    layout_case(seq, &format!("f{flex}-spc{fam}"), flex, fam, spacing, extent);
                    seq += 1;
                }
            }
        }
    }
}

// Step 16 symbols scenes.
fn scene_symbols_sets() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 16, 4));
    for x in 0..16u16 {
        let glyph = symbols::braille::BRAILLE[usize::from(x) * 17].to_string();
        buf.set_string(x, 0, glyph, Style::default());
    }
    for x in 0..16u16 {
        let glyph = symbols::pixel::QUADRANTS[usize::from(x)].to_string();
        buf.set_string(x, 1, glyph, Style::default());
    }
    for x in 0..8u16 {
        let glyph = symbols::pixel::SEXTANTS[usize::from(x) * 9].to_string();
        buf.set_string(x, 2, glyph, Style::default());
    }
    for x in 0..8u16 {
        let glyph = symbols::pixel::OCTANTS[usize::from(x) * 36].to_string();
        buf.set_string(8 + x, 2, glyph, Style::default());
    }
    buf.set_string(0, 3, symbols::half_block::UPPER.to_string(), Style::default());
    buf.set_string(1, 3, symbols::half_block::LOWER.to_string(), Style::default());
    buf.set_string(2, 3, symbols::half_block::FULL.to_string(), Style::default());
    print_scene("symbols-sets", &buf);
}

fn scene_symbols_merge() {
    use symbols::merge::MergeStrategy::{Exact, Fuzzy, Replace};
    let mut buf = Buffer::empty(Rect::new(0, 0, 12, 3));
    let rows: [[&str; 4]; 3] = [
        [
            Exact.merge("│", "─"),
            Exact.merge("│", "━"),
            Exact.merge("┘", "╔"),
            Exact.merge("┌", "┘"),
        ],
        [
            Fuzzy.merge("┘", "╔"),
            Fuzzy.merge("╎", "╍"),
            Fuzzy.merge("┃", "═"),
            Fuzzy.merge("═", "┃"),
        ],
        [Replace.merge("│", "━"), Exact.merge("a", "╭"), Exact.merge("┌", "a"), " "],
    ];
    for (y, row) in rows.iter().enumerate() {
        for (x, glyph) in row.iter().enumerate() {
            if *glyph != " " {
                buf.set_string(x as u16, y as u16, *glyph, Style::default());
            }
        }
    }
    print_scene("symbols-merge", &buf);
}
