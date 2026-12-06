//! Campo de texto do Avelog: o GPUI não traz um, então este é o mesmo visual
//! de `.field input` (33 px, borda 1 px, foco com anel do destaque) com cursor,
//! seleção, área de transferência e IME (`EntityInputHandler`).

use crate::theme::{self, Theme};
use gpui::prelude::*;
use gpui::*;

pub struct TextInput {
    pub text: String,
    /// Posição do cursor em caracteres (não bytes).
    cursor: usize,
    /// Âncora da seleção, quando houver.
    anchor: Option<usize>,
    focus: FocusHandle,
    theme: Theme,
    pub placeholder: String,
    password: bool,
    mono: bool,
    bare: bool,
    blink_started: std::time::Instant,
    last_paint: std::time::Instant,
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, theme: &Theme, placeholder: &str) -> TextInput {
        TextInput {
            text: String::new(),
            cursor: 0,
            anchor: None,
            focus: cx.focus_handle(),
            theme: theme.clone(),
            placeholder: placeholder.to_string(),
            password: false,
            mono: false,
            bare: false,
            blink_started: std::time::Instant::now(),
            last_paint: std::time::Instant::now(),
        }
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.len();
        self.anchor = None;
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn byte(&self, index: usize) -> usize {
        self.text
            .char_indices()
            .nth(index)
            .map(|(byte, _)| byte)
            .unwrap_or(self.text.len())
    }

    fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        if anchor == self.cursor {
            return None;
        }
        Some((anchor.min(self.cursor), anchor.max(self.cursor)))
    }

    pub fn selection_text(&self) -> Option<String> {
        let (start, end) = self.selection()?;
        Some(self.text[self.byte(start)..self.byte(end)].to_string())
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.len();
    }

    fn insert(&mut self, value: &str) {
        if let Some((start, end)) = self.selection() {
            self.text
                .replace_range(self.byte(start)..self.byte(end), value);
            self.cursor = start;
            self.anchor = None;
        }
        let at = self.byte(self.cursor);
        self.text.insert_str(at, value);
        self.cursor += value.chars().count();
    }

    fn backspace(&mut self) {
        if let Some((start, _)) = self.selection() {
            self.insert("");
            self.cursor = start;
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let from = self.byte(self.cursor - 1);
        let to = self.byte(self.cursor);
        self.text.replace_range(from..to, "");
        self.cursor -= 1;
    }

    fn delete(&mut self) {
        if self.selection().is_some() {
            self.insert("");
            return;
        }
        if self.cursor >= self.len() {
            return;
        }
        let from = self.byte(self.cursor);
        let to = self.byte(self.cursor + 1);
        self.text.replace_range(from..to, "");
    }

    fn left(&mut self, select: bool) {
        if !select {
            if let Some((start, _)) = self.selection() {
                self.cursor = start;
                self.anchor = None;
                return;
            }
        }
        if self.cursor > 0 {
            if select && self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
            self.cursor -= 1;
        }
    }

    fn right(&mut self, select: bool) {
        if !select {
            if let Some((_, end)) = self.selection() {
                self.cursor = end;
                self.anchor = None;
                return;
            }
        }
        if self.cursor < self.len() {
            if select && self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
            self.cursor += 1;
        }
    }

    pub fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let select = modifiers.shift;
        match keystroke.key.as_str() {
            "left" => self.left(select),
            "right" => self.right(select),
            "home" | "up" => {
                self.anchor = if select { Some(self.cursor) } else { None };
                self.cursor = 0;
            }
            "end" | "down" => {
                self.anchor = if select { Some(self.cursor) } else { None };
                self.cursor = self.len();
            }
            "backspace" => self.backspace(),
            "delete" => self.delete(),
            "a" if modifiers.platform || modifiers.control => self.select_all(),
            "c" if modifiers.platform || modifiers.control => {
                if let Some(text) = self.selection_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "v" if modifiers.platform || modifiers.control => {
                if let Some(item) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.insert(&item);
                }
            }
            _ => {
                if let Some(input) = &keystroke.key_char {
                    if !modifiers.platform && !modifiers.control {
                        self.insert(input);
                    }
                }
            }
        }
        cx.notify();
        true
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let focused = self.focus.is_focused(window);
        let size = 11.5;
        let font = if self.mono {
            theme::mono_font("Cascadia Mono")
        } else {
            theme::UI_FONT
        };
        let now = std::time::Instant::now();
        let blink_on = (now.duration_since(self.blink_started).as_millis() / 500) % 2 == 0;
        self.last_paint = now;

        let shown = if self.password {
            "•".repeat(self.text.chars().count())
        } else {
            self.text.clone()
        };
        let (left_text, right_text) = {
            let chars: Vec<char> = shown.chars().collect();
            let cursor = self.cursor.min(chars.len());
            (
                chars[..cursor].iter().collect::<String>(),
                chars[cursor..].iter().collect::<String>(),
            )
        };

        let cursor_element = div().w(px(1.0)).h(px(14.0)).bg(theme.accent);
        let text_line = div()
            .flex()
            .items_center()
            .child(
                div()
                    .text_size(px(size))
                    .text_color(theme.text)
                    .whitespace_nowrap()
                    .child(left_text),
            )
            .child(if focused && blink_on {
                cursor_element
            } else {
                div().w(px(1.0))
            })
            .child(
                div()
                    .text_size(px(size))
                    .text_color(theme.text)
                    .whitespace_nowrap()
                    .child(right_text),
            );

        div()
            .flex()
            .items_center()
            .h(px(33.0))
            .w_full()
            .px(px(10.0))
            .rounded(px(6.0))
            .bg(if focused { theme.panel } else { theme.panel_2 })
            .border_1()
            .border_color(if focused {
                theme.accent_border
            } else {
                theme.border
            })
            .font_family(font)
            .overflow_hidden()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|root, event: &KeyDownEvent, window, cx| {
                if !root.focus.is_focused(window) {
                    return;
                }
                root.handle_key(event, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|root, _event: &MouseDownEvent, window, cx| {
                    let focus = root.focus.clone();
                    window.focus(&focus);
                    cx.notify();
                }),
            )
            .child(if self.text.is_empty() {
                div()
                    .text_size(px(size))
                    .text_color(theme.muted_2)
                    .whitespace_nowrap()
                    .child(self.placeholder.clone())
                    .into_any_element()
            } else {
                text_line.into_any_element()
            })
    }
}
