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

use ratatui::buffer::{Buffer, CellWidth};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Cell, Clear, List, ListDirection, ListState, Padding, Paragraph,
    Row, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Table, TableState,
    Tabs, Widget, Wrap,
};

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

fn main() {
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
}
