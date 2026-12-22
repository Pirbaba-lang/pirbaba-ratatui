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
use ratatui::widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Widget, Wrap};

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
}
