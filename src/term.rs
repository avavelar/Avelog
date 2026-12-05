//! Emulador de terminal (mesmo motor do Alacritty/Zed) e tradução de cores.

use crate::theme::{Theme, hex, mix};
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Side;
use alacritty_terminal::index::{Column, Direction, Line, Point};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor, Processor, Rgb};
use gpui::Hsla;

struct Sink;

impl EventListener for Sink {
    fn send_event(&self, _event: Event) {}
}

struct Dims {
    cols: usize,
    rows: usize,
}

impl alacritty_terminal::grid::Dimensions for Dims {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.cols
    }
}

pub struct Terminal {
    term: Term<Sink>,
    processor: Processor,
    pub cols: usize,
    pub rows: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunText {
    pub text: String,
    pub fg: Hsla,
    pub bold: bool,
}

#[derive(Clone, Debug)]
pub struct RowSnapshot {
    pub runs: Vec<RunText>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorKind {
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub rows: Vec<RowSnapshot>,
    pub cursor: Option<(usize, usize, CursorKind)>,
    /// Faixas selecionadas: (linha, coluna inicial, coluna final inclusiva).
    pub selection: Vec<(usize, usize, usize)>,
}

impl Terminal {
    pub fn new(cols: usize, rows: usize, scrollback: usize) -> Terminal {
        let config = Config {
            scrolling_history: scrollback,
            ..Config::default()
        };
        let dims = Dims { cols, rows };
        Terminal {
            term: Term::new(config, &dims, Sink),
            processor: Processor::new(),
            cols,
            rows,
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.processor.advance(&mut self.term, bytes);
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        self.cols = cols.max(2);
        self.rows = rows.max(1);
        self.term.resize(Dims {
            cols: self.cols,
            rows: self.rows,
        });
    }

    pub fn reset(&mut self) {
        self.feed(b"\x1b[0m\x1b[2J\x1b[3J\x1b[H");
    }

    pub fn start_selection(&mut self, row: usize, col: usize) {
        let point = Point::new(Line(row as i32), Column(col));
        self.term.selection = Some(Selection::new(SelectionType::Simple, point, Side::Left));
    }

    pub fn update_selection(&mut self, row: usize, col: usize) {
        let point = Point::new(Line(row as i32), Column(col));
        if let Some(selection) = self.term.selection.as_mut() {
            selection.update(point, Direction::Right);
        }
    }

    pub fn clear_selection(&mut self) {
        self.term.selection = None;
    }

    pub fn select_all(&mut self) {
        let last_row = self.rows.saturating_sub(1);
        self.term.selection = Some(Selection::new(
            SelectionType::Simple,
            Point::new(Line(0), Column(0)),
            Side::Left,
        ));
        if let Some(selection) = self.term.selection.as_mut() {
            selection.update(
                Point::new(Line(last_row as i32), Column(self.cols)),
                Direction::Right,
            );
        }
    }

    pub fn selection_text(&self) -> Option<String> {
        self.term.selection_to_string()
    }

    pub fn has_selection(&self) -> bool {
        self.term.selection.is_some()
    }

    /// Texto de uma linha do grid (de `-history` até a última linha visível).
    fn line_text(&self, line: i32) -> String {
        let mut text = String::with_capacity(self.cols);
        for column in 0..self.cols {
            let cell = &self.term.grid()[Line(line)][Column(column)];
            text.push(if cell.c == '\0' { ' ' } else { cell.c });
        }
        text
    }

    /// Procura `query` (sem diferenciar maiúsculas) a partir da seleção atual.
    /// `forward` escolhe o próximo ou o anterior. Move a seleção e rola até ela.
    pub fn find(&mut self, query: &str, forward: bool) -> bool {
        use alacritty_terminal::grid::Scroll;
        if query.is_empty() {
            return false;
        }
        let needle = query.to_lowercase();
        let top = -(self.term.grid().history_size() as i32);
        let bottom = self.rows as i32 - 1;
        let lines: Vec<(i32, Vec<char>)> = (top..=bottom)
            .map(|line| (line, self.line_text(line).to_lowercase().chars().collect()))
            .collect();
        let needle_chars: Vec<char> = needle.chars().collect();
        let matches = |line: &[char], start: usize| -> bool {
            start + needle_chars.len() <= line.len()
                && line[start..start + needle_chars.len()] == needle_chars[..]
        };
        // posição atual: início da seleção, ou o fim do grid na busca para trás
        let current = self
            .term
            .selection
            .as_ref()
            .and_then(|selection| selection.to_range(&self.term))
            .map(|range| (range.start.line.0, range.start.column.0));
        let mut found: Option<(i32, usize)> = None;
        if forward {
            let start = current.map(|(l, c)| (l, c + 1)).unwrap_or((top, 0));
            'outer: for (line, chars) in lines.iter().filter(|(l, _)| *l >= start.0) {
                let from = if *line == start.0 { start.1 } else { 0 };
                for col in from..chars.len() {
                    if matches(chars, col) {
                        found = Some((*line, col));
                        break 'outer;
                    }
                }
            }
            if found.is_none() {
                for (line, chars) in &lines {
                    for col in 0..chars.len() {
                        if matches(chars, col) {
                            found = Some((*line, col));
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
            }
        } else {
            let end = current.unwrap_or((bottom, self.cols));
            'outer_back: for (line, chars) in lines.iter().rev().filter(|(l, _)| *l <= end.0) {
                let limit = if *line == end.0 {
                    end.1.min(chars.len())
                } else {
                    chars.len()
                };
                for col in (0..limit).rev() {
                    if matches(chars, col) {
                        found = Some((*line, col));
                        break 'outer_back;
                    }
                }
            }
            if found.is_none() {
                for (line, chars) in lines.iter().rev() {
                    for col in (0..chars.len()).rev() {
                        if matches(chars, col) {
                            found = Some((*line, col));
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
            }
        }
        let Some((line, col)) = found else {
            return false;
        };
        let end_col = col + needle_chars.len() - 1;
        let start = Point::new(Line(line), Column(col));
        let mut selection = Selection::new(SelectionType::Simple, start, Side::Left);
        selection.update(Point::new(Line(line), Column(end_col)), Direction::Right);
        self.term.selection = Some(selection);
        // rola para deixar a linha encontrada visível
        if line < 0 {
            let offset = (-line) as usize;
            self.term
                .scroll_display(Scroll::Delta(offset as i32 - self.rows as i32 / 2));
        } else {
            self.term.scroll_display(Scroll::Bottom);
        }
        true
    }

    pub fn clear(&mut self) {
        self.feed(b"\x1b[3J\x1b[H\x1b[2J");
    }

    pub fn snapshot(&self, theme: &Theme) -> Snapshot {
        let background = theme.terminal_bg;
        let foreground = theme.terminal_foreground();
        let content = self.term.renderable_content();
        let selection = content.selection;
        let mut rows: Vec<RowSnapshot> = (0..self.rows)
            .map(|_| RowSnapshot { runs: Vec::new() })
            .collect();
        for entry in content.display_iter {
            let line = entry.point.line.0;
            if line < 0 || line as usize >= rows.len() {
                continue;
            }
            let cell = entry.cell;
            let mut fg = color_of(cell.fg, theme, foreground);
            if cell.flags.contains(Flags::BOLD) {
                fg = mix(fg, hex(0xffffff), 0.3);
            }
            if cell.flags.contains(Flags::DIM) {
                fg = mix(fg, background, 0.5);
            }
            if selection.is_some_and(|range| range.contains(entry.point)) {
                fg = mix(fg, background, 0.35);
            }
            let mut ch = cell.c;
            if ch == '\0' {
                ch = ' ';
            }
            let bold = cell.flags.contains(Flags::BOLD);
            let row = &mut rows[line as usize];
            match row.runs.last_mut() {
                Some(run) if run.fg == fg && run.bold == bold => run.text.push(ch),
                _ => row.runs.push(RunText {
                    text: ch.to_string(),
                    fg,
                    bold,
                }),
            }
        }
        let cursor_point = content.cursor.point;
        let line = cursor_point.line.0.max(0) as usize;
        let column = cursor_point.column.0;
        let kind = match content.cursor.shape {
            CursorShape::Block | CursorShape::HollowBlock => CursorKind::Block,
            CursorShape::Underline => CursorKind::Underline,
            _ => CursorKind::Bar,
        };
        let mut selection = Vec::new();
        if let Some(range) = content.selection {
            let start = range.start;
            let end = range.end;
            let first = start.line.0.max(0) as usize;
            let last = end.line.0.max(0) as usize;
            for row in first..=last {
                let (from, to) = if first == last {
                    (start.column.0, end.column.0)
                } else if row == first {
                    (start.column.0, self.cols.saturating_sub(1))
                } else if row == last {
                    (0, end.column.0)
                } else {
                    (0, self.cols.saturating_sub(1))
                };
                if row < self.rows && from <= to {
                    selection.push((row, from, to));
                }
            }
        }
        Snapshot {
            rows,
            cursor: Some((line, column, kind)),
            selection,
        }
    }
}

fn color_of(color: Color, theme: &Theme, foreground: Hsla) -> Hsla {
    match color {
        Color::Spec(Rgb { r, g, b }) => Hsla::from(gpui::Rgba {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }),
        Color::Indexed(index) => indexed(index, theme, foreground),
        Color::Named(name) => named(name, theme, foreground),
    }
}

fn named(name: NamedColor, theme: &Theme, foreground: Hsla) -> Hsla {
    use NamedColor::*;
    match name {
        Background => theme.terminal_bg,
        Foreground | BrightForeground => foreground,
        Cursor => theme.accent,
        DimForeground => mix(foreground, theme.terminal_bg, 0.6),
        Black | DimBlack => hex(0x1b2230),
        Red | DimRed => hex(0xff6b6b),
        Green | DimGreen => hex(0x9db38f),
        Yellow | DimYellow => hex(0xffd166),
        Blue | DimBlue => hex(0x5b9dff),
        Magenta | DimMagenta => hex(0xc792ea),
        Cyan | DimCyan => hex(0x4dd0e1),
        White | DimWhite => hex(0xe6e9ef),
        BrightBlack => hex(0x5c667a),
        BrightRed => hex(0xff8a8a),
        BrightGreen => hex(0x9db38f),
        BrightYellow => hex(0xffe08a),
        BrightBlue => hex(0x82b6ff),
        BrightMagenta => hex(0xdbb3ff),
        BrightCyan => hex(0x7be0ec),
        BrightWhite => hex(0xffffff),
    }
}

fn indexed(index: u8, theme: &Theme, foreground: Hsla) -> Hsla {
    match index {
        0..=15 => named(
            match index {
                0 => NamedColor::Black,
                1 => NamedColor::Red,
                2 => NamedColor::Green,
                3 => NamedColor::Yellow,
                4 => NamedColor::Blue,
                5 => NamedColor::Magenta,
                6 => NamedColor::Cyan,
                7 => NamedColor::White,
                8 => NamedColor::BrightBlack,
                9 => NamedColor::BrightRed,
                10 => NamedColor::BrightGreen,
                11 => NamedColor::BrightYellow,
                12 => NamedColor::BrightBlue,
                13 => NamedColor::BrightMagenta,
                14 => NamedColor::BrightCyan,
                _ => NamedColor::BrightWhite,
            },
            theme,
            foreground,
        ),
        16..=231 => {
            let index = index - 16;
            let steps = [0u8, 95, 135, 175, 215, 255];
            let r = steps[(index / 36) as usize];
            let g = steps[((index % 36) / 6) as usize];
            let b = steps[(index % 6) as usize];
            Hsla::from(gpui::Rgba {
                r: r as f32 / 255.0,
                g: g as f32 / 255.0,
                b: b as f32 / 255.0,
                a: 1.0,
            })
        }
        _ => {
            let level = 8 + (index - 232) * 10;
            Hsla::from(gpui::Rgba {
                r: level as f32 / 255.0,
                g: level as f32 / 255.0,
                b: level as f32 / 255.0,
                a: 1.0,
            })
        }
    }
}
