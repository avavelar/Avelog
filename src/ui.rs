//! Tela do Avelog: barra superior, abas, cofre lateral, painéis e status.
//! Cada cor/tamanho segue o `styles.css` da versão anterior.

use crate::CloseWindow;
use crate::app::{DragGhost, Modal, Pane, PaneDrag, Root, StatefulExt, Tab, TabDrag};
use crate::icons as ic;
use crate::icons::icon;
use crate::store::Host;
use crate::term;
use crate::theme::{self, Theme, ThemeName};
use gpui::prelude::*;
use gpui::*;

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.booting {
            // Tela de boot: o cofre local é lido antes da primeira pintura; aqui o
            // carregamento aparece com o logo, o anel girando e o texto do original.
            self.tick = self.tick.wrapping_add(1);
            self.booting = self.tick < 3;
            let entity = cx.entity();
            window.on_next_frame(move |_window, cx| {
                cx.notify(entity.entity_id());
            });
            return self.render_boot(cx).into_any_element();
        }
        if crate::flags::test_ui() {
            // banco de testes: abre e fecha modais/toasts para exercitar as animações
            match self.tick {
                2 => {
                    self.open_modal(Modal::Settings);
                    self.toast("success", "Cofre pronto", Some("chaves importadas".into()));
                }
                30 => self.open_modal(Modal::Picker),
                60 => {
                    self.close_modal();
                    self.open_host_form(None, cx);
                }
                90 => {
                    self.close_dialog();
                    self.open_keys();
                }
                120 => {
                    self.close_dialog();
                    self.open_snippets();
                }
                150 => {
                    self.close_dialog();
                    self.open_group_form(None, cx);
                }
                180 => {
                    self.close_dialog();
                    self.open_quick(cx);
                }
                210 => {
                    self.close_dialog();
                    let id = self.store.state.hosts.first().map(|host| host.id.clone());
                    if let Some(id) = id {
                        self.open_password(&id, cx);
                    }
                }
                240 => self.close_dialog(),
                270 => self.open_modal(Modal::Settings),
                280 => {
                    let current = theme::to_hex(self.theme.accent);
                    self.open_color(crate::dialogs::ColorTarget::Accent, 0, current, cx);
                }
                290 => self.apply_color("#4f8cff".into(), cx),
                300 => {
                    let current = theme::to_hex(self.theme.terminal_bg);
                    self.open_color(crate::dialogs::ColorTarget::Setting(0), 0, current, cx);
                }
                310 => self.apply_color("#10b981".into(), cx),
                320 => {
                    self.close_modal();
                    self.open_host_form(None, cx);
                }
                330 => {
                    let current = theme::to_hex(self.theme.terminal_bg);
                    self.open_color(crate::dialogs::ColorTarget::Host(0), 0, current, cx);
                }
                340 => self.apply_color("#3b82f6".into(), cx),
                350 => self.close_dialog(),
                _ => {}
            }
        }
        let now = std::time::Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.05);
        self.last_frame = now;
        self.hover.step(dt);
        self.step_animations(dt);
        self.tick = self.tick.wrapping_add(1);
        if crate::flags::mem() {
            crate::mem::frame();
        }
        self.fit_panes(window);
        self.poll_events();
        if let Some(launch) = self.pending.take() {
            self.open_launch(launch, cx);
        }
        let entity = cx.entity();
        window.on_next_frame(move |_window, cx| {
            cx.notify(entity.entity_id());
        });

        let theme = self.theme.clone();
        let body = if self.tabs.is_empty() {
            self.render_empty(&theme, cx).into_any_element()
        } else {
            self.render_workspace(&theme, cx).into_any_element()
        };
        let sidebar = if self.sidebar_anim > 0.002 {
            self.render_sidebar(&theme, cx).into_any_element()
        } else {
            div().into_any_element()
        };
        let modal_limit = f32::from(window.viewport_size().height) - 44.0;
        let modal = self.render_modal(&theme, cx, modal_limit);
        let dialog = self.render_dialog(&theme, cx, modal_limit);
        let toasts = self.render_toasts(&theme);

        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family(theme::UI_FONT)
            .text_size(px(13.0))
            .text_color(theme.text)
            .bg(linear_gradient(
                225.0,
                linear_color_stop(theme::mix(theme.accent, theme.bg, 0.08), 0.0),
                linear_color_stop(theme.bg, 0.55),
            ))
            .track_focus(&self.focus)
            .on_action(cx.listener(|root, _: &CloseWindow, window, _cx| {
                root.disconnect_all();
                window.remove_window();
            }))
            .on_key_down(cx.listener(move |root, event: &KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                let modifiers = keystroke.modifiers;
                let key = keystroke.key.as_str();
                let copy = (modifiers.control && modifiers.shift && key == "c")
                    || (modifiers.platform && key == "c");
                let paste = (modifiers.control && modifiers.shift && key == "v")
                    || (modifiers.platform && key == "v");
                if copy {
                    if let Some(pane) = root.active_pane() {
                        if let Some(text) = pane.term.selection_text() {
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                        }
                    }
                    return;
                }
                if paste {
                    if let Some(item) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        root.write_active(item.into_bytes());
                    }
                    return;
                }
                if root.dialog.is_some() || root.modal.is_some() {
                    if key == "escape" {
                        // No seletor de cor, Esc volta só para o diálogo de origem.
                        if matches!(root.dialog, Some(crate::dialogs::Dialog::Color(_))) {
                            root.cancel_color(cx);
                        } else {
                            root.close_dialog();
                            root.close_modal();
                        }
                        cx.notify();
                    }
                    return;
                }
                if let Some(pane) = root.active_pane_mut() {
                    if pane.search_open {
                        if key == "escape" {
                            pane.search_open = false;
                            cx.notify();
                            return;
                        }
                        if let Some(search) = pane.search.clone() {
                            if search.update(cx, |input, cx| input.handle_key(event, cx)) {
                                cx.notify();
                                return;
                            }
                        }
                    }
                }
                if root.handle_shortcut(keystroke, cx) {
                    return;
                }
                if key == "escape" {
                    return;
                }
                if let Some(pane) = root.active_pane() {
                    if !pane.focus.is_focused(window) {
                        return;
                    }
                }
                if let Some(bytes) = Root::key_to_bytes(keystroke) {
                    root.write_active(bytes);
                }
                let _ = window;
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|root, event: &MouseMoveEvent, _window, cx| {
                root.drag_split_to(event.position);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|root, _event: &MouseUpEvent, _window, cx| {
                    root.dragging_split = None;
                    cx.notify();
                }),
            )
            .child(self.render_titlebar(&theme, cx))
            .child(
                div().flex_1().min_h_0().flex().child(sidebar).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(body)
                        .child(self.render_statusbar(&theme)),
                ),
            )
            .children(modal)
            .children(dialog)
            .child(toasts)
            .children(self.render_terminal_menu(&theme, cx))
            .into_any_element()
    }
}

fn icon_button(
    root: &Root,
    theme: &Theme,
    key: &'static str,
    path: &'static str,
    size: f32,
    active: bool,
) -> Stateful<Div> {
    let t = root.hover.value(key);
    let hover = root.hover.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(30.0))
        .h(px(30.0))
        .rounded(px(7.0))
        .bg(theme::alpha(theme.panel_2, if active { 1.0 } else { t }))
        .state(ElementId::Name(key.into()))
        .on_hover(move |on: &bool, _window, _cx| hover.set(key, *on))
        .child(icon(
            path,
            size,
            if active {
                theme.text
            } else {
                crate::anim::lerp_color(theme.muted, theme.text, t)
            },
        ))
}

fn row_action(
    root: &Root,
    theme: &Theme,
    key: impl Into<SharedString>,
    path: &'static str,
    size: f32,
    color: Hsla,
) -> Stateful<Div> {
    let key = key.into();
    let t = root.hover.value(&key);
    let hover = root.hover.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(23.0))
        .h(px(23.0))
        .rounded(px(5.0))
        .bg(theme::alpha(theme.panel_3, t))
        .state(ElementId::Name(key.clone()))
        .on_hover({
            let key = key.clone();
            move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
        })
        .child(icon(
            path,
            size,
            crate::anim::lerp_color(color, theme.text, t * 0.5),
        ))
}

#[derive(Clone, Copy)]
pub enum SearchStep {
    Prev,
    Next,
    Close,
}

/// Botão de navegação da busca do terminal (`.search-nav`, 23 px).
fn search_nav(
    theme: &Theme,
    path: &'static str,
    cx: &mut Context<Root>,
    pane_id: u64,
    step: SearchStep,
) -> Stateful<Div> {
    let key = format!("search-nav:{}:{}", pane_id, path);
    div()
        .id(ElementId::Name(key.into()))
        .flex()
        .items_center()
        .justify_center()
        .w(px(23.0))
        .h(px(23.0))
        .rounded(px(4.0))
        .text_color(theme.muted)
        .hover(|style| style.bg(theme.panel_3).text_color(theme.text))
        .on_click(cx.listener(move |root, _event, _window, cx| {
            root.search_step(pane_id, step, cx);
            cx.notify();
        }))
        .child(icon(path, 14.0, theme.muted))
}

/// Retângulo e zona de uma solta sobre a área dos painéis: o painel sob o
/// cursor e a borda mais próxima (ou o centro, acima de 28% do painel), como `zoneFor`.
pub(crate) fn drop_target(
    rects: &[(u64, crate::layout::Rect)],
    bounds: &std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    position: Point<Pixels>,
) -> Option<(u64, DropZoneOf)> {
    let area = bounds.get()?;
    let width = f32::from(area.size.width).max(1.0);
    let height = f32::from(area.size.height).max(1.0);
    let x = (f32::from(position.x) - f32::from(area.origin.x)) / width;
    let y = (f32::from(position.y) - f32::from(area.origin.y)) / height;
    let (pane_id, rect) = rects.iter().find(|(_, rect)| {
        x >= rect.x && x <= rect.x + rect.width && y >= rect.y && y <= rect.y + rect.height
    })?;
    let px_x = (x - rect.x) / rect.width.max(0.0001);
    let px_y = (y - rect.y) / rect.height.max(0.0001);
    let distances = [
        (crate::layout::DropZone::Left, px_x),
        (crate::layout::DropZone::Right, 1.0 - px_x),
        (crate::layout::DropZone::Top, px_y),
        (crate::layout::DropZone::Bottom, 1.0 - px_y),
    ];
    let (mut zone, mut value) = distances[0];
    for (candidate, distance) in distances.iter().skip(1) {
        if *distance < value {
            zone = *candidate;
            value = *distance;
        }
    }
    if value > 0.28 {
        zone = crate::layout::DropZone::Center;
    }
    Some((*pane_id, DropZoneOf(zone)))
}

#[derive(Clone, Copy)]
pub(crate) struct DropZoneOf(pub crate::layout::DropZone);

/// Indicador da zona de solta (`.split-preview`): metade do painel, ou o painel
/// inteiro no centro (em aviso). Tem o rótulo de ação, como na versão anterior.
fn split_preview(theme: &Theme, rect: crate::layout::Rect, zone: crate::layout::DropZone) -> Div {
    use crate::layout::DropZone;
    let (x, y, w, h) = match zone {
        DropZone::Left => (rect.x, rect.y, rect.width / 2.0, rect.height),
        DropZone::Right => (
            rect.x + rect.width / 2.0,
            rect.y,
            rect.width / 2.0,
            rect.height,
        ),
        DropZone::Top => (rect.x, rect.y, rect.width, rect.height / 2.0),
        DropZone::Bottom => (
            rect.x,
            rect.y + rect.height / 2.0,
            rect.width,
            rect.height / 2.0,
        ),
        DropZone::Center => (rect.x, rect.y, rect.width, rect.height),
    };
    let center = zone == DropZone::Center;
    let (border, fill, label) = if center {
        (
            theme.warning,
            theme::alpha(theme.warning, 0.14),
            "Juntar painéis",
        )
    } else {
        (
            theme.accent,
            theme::alpha(theme.accent, 0.18),
            if matches!(zone, DropZone::Left | DropZone::Right) {
                "Dividir lado a lado"
            } else {
                "Dividir empilhado"
            },
        )
    };
    div()
        .absolute()
        .left(relative(x))
        .top(relative(y))
        .w(relative(w))
        .h(relative(h))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .border_1()
        .border_color(border)
        .bg(fill)
        .child(
            div()
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .bg(theme.panel)
                .text_color(theme.text)
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .whitespace_nowrap()
                .child(label),
        )
}

/// Retângulo (0 a 1) do nó apontado por `path`, para o arrasto dos divisores.
pub(crate) fn split_rect_of(root: &crate::layout::Node, path: &[u8]) -> crate::layout::Rect {
    split_rect(root, path)
}

/// Retângulo (0 a 1) do nó apontado por `path`, usado para posicionar seu divisor.
fn split_rect(root: &crate::layout::Node, path: &[u8]) -> crate::layout::Rect {
    let mut rect = crate::layout::Rect {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    };
    let mut node = root;
    for &step in path {
        let crate::layout::Node::Split {
            direction,
            ratio,
            first,
            second,
        } = node
        else {
            break;
        };
        let ratio = ratio.clamp(0.05, 0.95);
        let go_first = step == 0;
        rect = match (direction, go_first) {
            (crate::layout::Direction::Row, true) => crate::layout::Rect {
                width: rect.width * ratio,
                ..rect
            },
            (crate::layout::Direction::Row, false) => crate::layout::Rect {
                x: rect.x + rect.width * ratio,
                width: rect.width * (1.0 - ratio),
                ..rect
            },
            (crate::layout::Direction::Column, true) => crate::layout::Rect {
                height: rect.height * ratio,
                ..rect
            },
            (crate::layout::Direction::Column, false) => crate::layout::Rect {
                y: rect.y + rect.height * ratio,
                height: rect.height * (1.0 - ratio),
                ..rect
            },
        };
        node = if go_first { first } else { second };
    }
    rect
}

fn kbd_chip(theme: &Theme, label: &str, small: bool) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(if small { 16.0 } else { 18.0 }))
        .px(px(5.0))
        .rounded(px(4.0))
        .bg(theme.panel_2)
        .border_1()
        .border_color(theme.border)
        .text_size(px(if small { 8.0 } else { 9.5 }))
        .text_color(theme.muted)
        .child(label.to_string())
}

fn protocol_head(protocol: &str) -> &'static str {
    if protocol == "telnet" {
        "Telnet"
    } else {
        "SSH"
    }
}

fn status_color(theme: &Theme, status: &str) -> Hsla {
    match status {
        "connected" => theme.success,
        "connecting" => theme.warning,
        "error" => theme.danger,
        _ => theme.muted_2,
    }
}

fn pulse_opacity(start: std::time::Instant, status: &str) -> f32 {
    if status == "connecting" {
        crate::anim::pulse(start)
    } else {
        1.0
    }
}

fn status_dot(theme: &Theme, status: &str) -> Div {
    div()
        .w(px(7.0))
        .h(px(7.0))
        .flex_none()
        .rounded(px(4.0))
        .bg(status_color(theme, status))
}

/// `formatDuration()` do original: `m:ss`, ou `h:mm:ss` a partir de uma hora.
fn format_duration(ms: u64) -> String {
    let total = ms / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn format_relative(timestamp: Option<u64>) -> String {
    let Some(timestamp) = timestamp else {
        return "nunca".into();
    };
    let diff = crate::store::now_ms().saturating_sub(timestamp);
    if diff < 60_000 {
        "agora".into()
    } else if diff < 3_600_000 {
        format!("há {} min", diff / 60_000)
    } else if diff < 86_400_000 {
        format!("há {} h", diff / 3_600_000)
    } else if diff < 172_800_000 {
        "ontem".into()
    } else {
        format!("há {} d", diff / 86_400_000)
    }
}

fn feature_card(
    theme: &Theme,
    glyph: &'static str,
    title: &'static str,
    description: &'static str,
) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(9.0))
        .p(px(12.0))
        .flex_1()
        .rounded(px(9.0))
        .bg(theme::mix(theme.panel, theme.bg, 0.7))
        .border_1()
        .border_color(theme.border)
        .child(icon(glyph, 18.0, theme.accent_text))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_soft)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(theme.muted_2)
                        .child(description),
                ),
        )
}

impl Root {
    fn render_titlebar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let toggle = icon_button(
            self,
            theme,
            "icon:toggle-sidebar",
            if self.sidebar {
                ic::PANEL_LEFT_CLOSE
            } else {
                ic::PANEL_LEFT
            },
            16.0,
            false,
        )
        .on_click(cx.listener(|root, _event, _window, cx| {
            root.sidebar = !root.sidebar;
            cx.notify();
        }));
        let brand = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .flex_none()
            .pr(px(2.0))
            .child(svg().path("logo.svg").w(px(22.0)).h(px(22.0)))
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text)
                    .whitespace_nowrap()
                    .child("Avelog"),
            );
        let settings = icon_button(self, theme, "icon:settings-top", ic::SETTINGS, 17.0, false)
            .on_click(cx.listener(|root, _event, _window, cx| {
                root.open_modal(Modal::Settings);
                cx.notify();
            }));
        div()
            .h(px(42.0))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(px(84.0))
            .pr(px(10.0))
            .bg(theme.bg_elevated)
            .border_b_1()
            .border_color(theme.border)
            .child(toggle)
            .child(brand)
            .child(self.render_tabbar(theme, cx))
            .child(settings)
    }

    fn render_tabbar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mut tabs = div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .gap(px(4.0))
            .overflow_hidden();
        for (index, tab) in self.tabs.iter().enumerate() {
            let pane = tab.panes.get(tab.active);
            let title = pane.map(|pane| pane.label.clone()).unwrap_or_default();
            let protocol = pane
                .map(|pane| protocol_head(&pane.protocol))
                .unwrap_or("SSH");
            let status = pane.map(|pane| pane.status).unwrap_or("disconnected");
            let active = index == self.active_tab;
            let anim = tab.anim;
            let hover_key = format!("tab:{}", tab.id);
            let hovered = self.hover.value(&hover_key);
            let count = tab.panes.len();
            let tab_id = tab.id;
            let label = div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .h(px(30.0))
                .px(px(9.0))
                .flex_none()
                .rounded(px(7.0))
                .bg(crate::anim::lerp_color(
                    crate::anim::lerp_color(theme.tab_bg, theme.tab_bg_hover, hovered),
                    theme.tab_bg_active,
                    anim,
                ))
                .border_1()
                .border_color(crate::anim::lerp_color(
                    crate::anim::lerp_color(theme.border, theme.border_strong, hovered),
                    theme.tab_border_active,
                    anim,
                ))
                .text_size(px(11.5))
                .text_color(crate::anim::lerp_color(
                    theme.muted,
                    theme.text,
                    anim.max(hovered * 0.6),
                ))
                .child(
                    div()
                        .opacity(pulse_opacity(self.started, status))
                        .child(status_dot(theme, status)),
                )
                .child(
                    div()
                        .text_size(px(8.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if active {
                            theme.accent_text
                        } else {
                            crate::anim::lerp_color(theme.muted_2, theme.accent_text, anim)
                        })
                        .child(protocol),
                )
                .child(
                    div()
                        .max_w(px(150.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(11.5))
                        .font_weight(if anim > 0.5 {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .child(title),
                )
                .when(count > 1, |element| {
                    element.child(
                        div()
                            .px(px(4.0))
                            .rounded(px(6.0))
                            .bg(theme.accent_soft)
                            .text_size(px(8.5))
                            .text_color(theme.accent_text)
                            .child(format!("{count}")),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(22.0))
                        .h(px(22.0))
                        .rounded(px(5.0))
                        .bg(theme::alpha(theme.panel_3, hovered))
                        .opacity(anim.max(hovered))
                        .child(icon(ic::X, 15.0, theme.muted_2))
                        .state(ElementId::Name(format!("tab-close-{}", tab_id).into()))
                        .on_click(cx.listener(move |root, _event, _window, cx| {
                            root.close_tab(index);
                            cx.notify();
                        })),
                );

            let drag_label = tab
                .panes
                .get(tab.active)
                .map(|pane| pane.label.clone())
                .unwrap_or_default();
            let tab_drop = cx.entity();
            let tab_drop_ref = tab_drop.clone();
            let tab_drop_pane = tab_drop.clone();
            tabs = tabs.child(
                label
                    .state(ElementId::Name(format!("tab-{}", tab_id).into()))
                    .on_hover({
                        let hover = self.hover.clone();
                        let key = hover_key.clone();
                        move |on: &bool, _window, _cx: &mut App| hover.set(key.clone(), *on)
                    })
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        root.active_tab = index;
                        cx.notify();
                    }))
                    .on_drag(
                        TabDrag { tab: tab_id },
                        move |_value, _offset, _window, cx| {
                            cx.new(|_| DragGhost {
                                label: drag_label.clone(),
                            })
                        },
                    )
                    .on_drop::<TabDrag>(move |drag, _window, cx| {
                        let source = drag.tab;
                        tab_drop_ref.update(cx, |root, cx| {
                            root.move_tab(source, tab_id, true);
                            cx.notify();
                        });
                    })
                    .on_drop::<PaneDrag>(move |drag, _window, cx| {
                        let (tab_source, pane) = (drag.tab, drag.pane);
                        tab_drop_pane.update(cx, |root, cx| {
                            root.detach_pane(tab_source, pane);
                            cx.notify();
                        });
                    }),
            );
        }
        let plus_t = self.hover.value("icon:new-tab");
        let plus = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w(px(29.0))
            .h(px(29.0))
            .rounded(px(6.0))
            .bg(theme::alpha(theme.panel_2, plus_t))
            .child(icon(ic::PLUS, 16.0, theme.muted))
            .state("icon:new-tab")
            .on_hover({
                let hover = self.hover.clone();
                move |on: &bool, _window, _cx| hover.set("icon:new-tab", *on)
            })
            .on_click(cx.listener(|root, _event, _window, cx| {
                root.open_modal(Modal::Picker);
                cx.notify();
            }));
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(tabs.child(plus))
    }

    fn render_sidebar(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let settings = &self.store.state.settings;
        let mono = theme::mono_font(&settings.font_family);
        let mut content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .px(px(7.0))
            .pt(px(4.0))
            .pb(px(14.0));

        let query = self.search.read(cx).text().trim().to_lowercase();
        let hosts: Vec<Host> = {
            let mut list: Vec<Host> = self
                .store
                .state
                .hosts
                .iter()
                .filter(|host| {
                    query.is_empty()
                        || format!(
                            "{} {} {} {} {}",
                            host.label,
                            host.address,
                            host.username,
                            host.protocol,
                            host.tags.join(" ")
                        )
                        .to_lowercase()
                        .contains(&query)
                })
                .cloned()
                .collect();
            list.sort_by_key(|host| (!host.favorite, host.label.to_lowercase()));
            if self.sidebar_snippets {
                list.clear();
            }
            list
        };

        if self.sidebar_snippets {
            let mut rows = div().flex().flex_col().gap(px(1.0)).mt(px(4.0));
            for snippet in self.store.state.snippets.iter() {
                let id = snippet.id.clone();
                let id_edit = snippet.id.clone();
                let command = snippet.command.clone();
                rows = rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .p(px(7.0))
                        .rounded(px(8.0))
                        .child(
                            div()
                                .w(px(27.0))
                                .h(px(27.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .bg(theme.accent_soft)
                                .child(icon(ic::BRACES, 14.0, theme.accent_text)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme.text_soft)
                                        .child(snippet.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(mono)
                                        .text_size(px(9.5))
                                        .text_color(theme.muted_2)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(snippet.command.clone()),
                                ),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("side-snippet-run-{id}"),
                                ic::PLAY_FILLED,
                                13.0,
                                theme.accent_text,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    root.send_snippet(&command);
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("side-snippet-edit-{id_edit}"),
                                ic::PENCIL,
                                13.0,
                                theme.muted,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    let snippet = root
                                        .store
                                        .state
                                        .snippets
                                        .iter()
                                        .find(|item| item.id == id_edit)
                                        .cloned();
                                    if let Some(snippet) = snippet {
                                        root.open_snippet_form(Some(&snippet), cx);
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("side-snippet-del-{id}"),
                                ic::TRASH_2,
                                13.0,
                                theme.danger,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    if let Some(message) = root.read_only_block() {
                                        root.toast(
                                            "error",
                                            "Cofre em modo somente leitura",
                                            Some(message),
                                        );
                                        cx.notify();
                                        return;
                                    }
                                    root.store.remove_snippet(&id);
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
            if self.store.state.snippets.is_empty() {
                rows = rows.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(7.0))
                        .px(px(18.0))
                        .py(px(30.0))
                        .child(icon(ic::BRACES, 26.0, theme.muted_2))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme.text_soft)
                                .child("Nenhum snippet"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(theme.muted_2)
                                .text_center()
                                .child("Salve comandos frequentes e envie com um clique."),
                        ),
                );
            }
            content = content.child(rows);
        } else if hosts.is_empty() {
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.0))
                    .px(px(18.0))
                    .py(px(30.0))
                    .child(icon(ic::SERVER, 26.0, theme.muted_2))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.text_soft)
                            .child("Nenhum host ainda"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.muted_2)
                            .text_center()
                            .child("Cadastre um servidor SSH ou Telnet para começar."),
                    ),
            );
        } else {
            let favorites: Vec<Host> = hosts.iter().filter(|host| host.favorite).cloned().collect();
            if !favorites.is_empty() {
                let mut section = div().flex().flex_col().mt(px(4.0)).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(7.0))
                        .pt(px(9.0))
                        .pb(px(5.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .text_size(px(9.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.muted_2)
                                .child(icon(ic::STAR_FILLED, 12.0, theme.muted_2))
                                .child("FAVORITOS"),
                        )
                        .child(
                            div()
                                .px(px(4.0))
                                .rounded(px(7.0))
                                .bg(theme.panel_2)
                                .text_size(px(8.5))
                                .text_color(theme.muted)
                                .child(format!("{}", favorites.len())),
                        ),
                );
                for host in &favorites {
                    section = section.child(self.render_host_row(host, theme, mono, cx));
                }
                content = content.child(section);
            }

            let mut section = div().flex().flex_col().mt(px(4.0)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(7.0))
                    .pt(px(9.0))
                    .pb(px(5.0))
                    .text_size(px(9.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.muted_2)
                    .child(div().child("GRUPOS E HOSTS"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.0))
                            .child(
                                row_action(
                                    self,
                                    theme,
                                    "icon:new-group",
                                    ic::FOLDER_PLUS,
                                    14.0,
                                    theme.muted,
                                )
                                .on_click(cx.listener(
                                    |root, _event, _window, cx| {
                                        root.open_group_form(None, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                row_action(
                                    self,
                                    theme,
                                    "icon:new-host",
                                    ic::SERVER_PLUS,
                                    14.0,
                                    theme.muted,
                                )
                                .on_click(cx.listener(
                                    |root, _event, _window, cx| {
                                        root.open_host_form(None, cx);
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            );

            for group in &self.store.state.groups {
                let group_hosts: Vec<Host> = hosts
                    .iter()
                    .filter(|host| host.group_id.as_deref() == Some(group.id.as_str()))
                    .cloned()
                    .collect();
                let hover_key = format!("group:{}", group.id);
                let hovered = self.hover.value(&hover_key);
                let hover = self.hover.clone();
                let group_id = group.id.clone();
                let header = div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(27.0))
                    .px(px(5.0))
                    .rounded(px(6.0))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(theme::alpha(theme.panel_2, hovered))
                    .text_color(crate::anim::lerp_color(
                        theme.muted,
                        theme.text_soft,
                        hovered,
                    ))
                    .child(icon(ic::CHEVRON_DOWN, 13.0, theme.muted_2))
                    .child(icon(
                        ic::FOLDER,
                        14.0,
                        theme::parse_hex(&group.color).unwrap_or(theme.accent),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(group.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(9.0))
                            .text_color(theme.muted_2)
                            .child(format!("{}", group_hosts.len())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.0))
                            .opacity(hovered)
                            .child(row_action(
                                self,
                                theme,
                                format!("group-plus:{}", group.id),
                                ic::PLUS,
                                13.0,
                                theme.muted,
                            ))
                            .child(row_action(
                                self,
                                theme,
                                format!("group-menu:{}", group.id),
                                ic::MORE_HORIZONTAL,
                                14.0,
                                theme.muted,
                            )),
                    )
                    .state(ElementId::Name(format!("group-{}", group_id).into()))
                    .on_hover({
                        let key = hover_key.clone();
                        move |on: &bool, _window, _cx: &mut App| hover.set(key.clone(), *on)
                    });
                let mut hosts_column = div()
                    .flex()
                    .flex_col()
                    .ml(px(13.0))
                    .pl(px(4.0))
                    .border_l_1()
                    .border_color(theme.border);
                for host in &group_hosts {
                    hosts_column = hosts_column.child(self.render_host_row(host, theme, mono, cx));
                }
                section = section.child(
                    div()
                        .flex()
                        .flex_col()
                        .mt(px(1.0))
                        .child(header)
                        .child(hosts_column),
                );
            }

            let ungrouped: Vec<Host> = hosts
                .iter()
                .filter(|host| host.group_id.is_none())
                .cloned()
                .collect();
            if !ungrouped.is_empty() {
                let mut column = div()
                    .flex()
                    .flex_col()
                    .ml(px(13.0))
                    .pl(px(4.0))
                    .border_l_1()
                    .border_color(theme.border);
                for host in &ungrouped {
                    column = column.child(self.render_host_row(host, theme, mono, cx));
                }
                section = section.child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .mt(px(3.0))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .h(px(27.0))
                                .px(px(5.0))
                                .rounded(px(6.0))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(crate::anim::lerp_color(
                                    theme.muted,
                                    theme.text_soft,
                                    self.hover.value("icon:geral"),
                                ))
                                .bg(theme::alpha(theme.panel_2, self.hover.value("icon:geral")))
                                .state("icon:geral")
                                .on_hover({
                                    let hover = self.hover.clone();
                                    move |on: &bool, _window, _cx| hover.set("icon:geral", *on)
                                })
                                .child(icon(ic::CHEVRON_DOWN, 13.0, theme.muted_2))
                                .child(icon(ic::FOLDER, 14.0, theme.muted_2))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child("Geral"),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.0))
                                        .text_color(theme.muted_2)
                                        .child(format!("{}", ungrouped.len())),
                                ),
                        )
                        .child(column),
                );
            }
            content = content.child(section);
        }

        let footer = {
            let keys_t = self.hover.value("icon:footer-keys");
            let settings_t = self.hover.value("icon:footer-settings");
            let hover = self.hover.clone();
            let keys_count = format!("{}", self.store.state.keys.len());
            div()
                .flex()
                .gap(px(4.0))
                .p(px(7.0))
                .px(px(9.0))
                .border_t_1()
                .border_color(theme.border)
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(30.0))
                        .px(px(7.0))
                        .rounded(px(6.0))
                        .bg(theme::alpha(theme.panel_2, keys_t))
                        .text_size(px(10.5))
                        .text_color(crate::anim::lerp_color(
                            theme.muted,
                            theme.text_soft,
                            keys_t,
                        ))
                        .child(icon(ic::KEY_ROUND, 15.0, theme.muted))
                        .child("Chaves SSH")
                        .child(
                            div()
                                .ml(px(2.0))
                                .px(px(4.0))
                                .rounded(px(7.0))
                                .bg(theme.panel_2)
                                .text_size(px(8.5))
                                .text_color(theme.muted_2)
                                .child(keys_count),
                        )
                        .state("icon:footer-keys")
                        .on_hover({
                            let hover = hover.clone();
                            move |on: &bool, _window, _cx| hover.set("icon:footer-keys", *on)
                        })
                        .on_click(cx.listener(|root, _event, _window, cx| {
                            root.open_keys();
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(30.0))
                        .px(px(7.0))
                        .rounded(px(6.0))
                        .bg(theme::alpha(theme.panel_2, settings_t))
                        .text_size(px(10.5))
                        .text_color(crate::anim::lerp_color(
                            theme.muted,
                            theme.text_soft,
                            settings_t,
                        ))
                        .child(icon(ic::SETTINGS, 15.0, theme.muted))
                        .child("Configurações")
                        .state("icon:footer-settings")
                        .on_hover({
                            let hover = hover.clone();
                            move |on: &bool, _window, _cx| hover.set("icon:footer-settings", *on)
                        })
                        .on_click(cx.listener(|root, _event, _window, cx| {
                            root.open_modal(Modal::Settings);
                            cx.notify();
                        })),
                )
        };

        div()
            .w(px(290.0 * crate::anim::ease(self.sidebar_anim)))
            .overflow_hidden()
            .flex_none()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(linear_gradient(
                180.0,
                linear_color_stop(theme.bg_elevated, 0.0),
                linear_color_stop(theme.bg_soft, 1.0),
            ))
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .px(px(10.0))
                    .pt(px(10.0))
                    .pb(px(9.0))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .flex()
                            .gap(px(2.0))
                            .p(px(3.0))
                            .rounded(px(8.0))
                            .bg(theme.panel)
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .h(px(27.0))
                                    .rounded(px(6.0))
                                    .bg(theme.panel_3)
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(icon(ic::SERVER, 14.0, theme.text))
                                    .child("Hosts")
                                    .child(
                                        div()
                                            .px(px(4.0))
                                            .rounded(px(8.0))
                                            .bg(theme::mix(theme.text, theme.bg, 0.07))
                                            .text_size(px(8.5))
                                            .text_color(theme.muted)
                                            .child(format!("{}", self.store.state.hosts.len())),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .h(px(27.0))
                                    .rounded(px(6.0))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(crate::anim::lerp_color(
                                        theme.muted,
                                        theme.text_soft,
                                        self.hover.value("icon:side-snippets"),
                                    ))
                                    .bg(theme::alpha(
                                        theme.panel_3,
                                        self.hover.value("icon:side-snippets"),
                                    ))
                                    .child(icon(ic::BRACES, 14.0, theme.muted))
                                    .child("Snippets")
                                    .state("sidebar-tab-snippets")
                                    .on_click(cx.listener(|root, _event, _window, cx| {
                                        root.sidebar_snippets = true;
                                        cx.notify();
                                    }))
                                    .on_hover({
                                        let hover = self.hover.clone();
                                        move |on: &bool, _window, _cx| {
                                            hover.set("icon:side-snippets", *on)
                                        }
                                    })
                                    .child(
                                        div()
                                            .px(px(4.0))
                                            .rounded(px(8.0))
                                            .bg(theme::mix(theme.text, theme.bg, 0.07))
                                            .text_size(px(8.5))
                                            .child(format!("{}", self.store.state.snippets.len())),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .h(px(32.0))
                            .px(px(8.0))
                            .rounded(px(7.0))
                            .bg(theme.panel)
                            .border_1()
                            .border_color(theme.border)
                            .child(icon(ic::SEARCH, 14.0, theme.muted))
                            .child(div().flex_1().min_w_0().child(self.search.clone()))
                            .child(kbd_chip(theme, "Ctrl K", true)),
                    )
                    .child({
                        let t = self.hover.value("icon:sidebar-new");
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(7.0))
                            .h(px(33.0))
                            .rounded(px(7.0))
                            .bg(crate::anim::lerp_color(theme.accent, theme.accent_2, t))
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.accent_contrast)
                            .child(icon(ic::PLUS, 15.0, theme.accent_contrast))
                            .child("Nova conexão")
                            .state("icon:sidebar-new")
                            .on_hover({
                                let hover = self.hover.clone();
                                move |on: &bool, _window, _cx| hover.set("icon:sidebar-new", *on)
                            })
                            .on_click(cx.listener(|root, _event, _window, cx| {
                                if root.sidebar_snippets {
                                    root.open_snippet_form(None, cx);
                                } else {
                                    root.open_modal(Modal::Picker);
                                }
                                cx.notify();
                            }))
                    }),
            )
            .child(content)
            .child(footer)
    }

    fn render_host_row(
        &self,
        host: &Host,
        theme: &Theme,
        mono: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let connected = self
            .tabs
            .iter()
            .flat_map(|tab| tab.panes.iter())
            .any(|pane| {
                pane.status == "connected" && pane.host_id.as_deref() == Some(host.id.as_str())
            });
        let active = self
            .active_pane()
            .map(|pane| pane.host_id.as_deref() == Some(host.id.as_str()))
            .unwrap_or(false);
        let hover_key = format!("host:{}", host.id);
        let active_key = format!("host-active:{}", host.id);
        self.hover.set(active_key.clone(), active);
        let hovered = self.hover.value(&hover_key);
        let active_t = self.hover.value(&active_key);
        let hover = self.hover.clone();
        let color = theme::parse_hex(&host.color).unwrap_or(theme.accent);
        let row_id = host.id.clone();

        let badge = div()
            .relative()
            .w(px(28.0))
            .h(px(28.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.0))
            .bg(theme::mix(color, theme.bg, 0.15))
            .child(icon(
                if host.protocol == "telnet" {
                    ic::NETWORK
                } else {
                    ic::TERMINAL
                },
                14.0,
                color,
            ))
            .when(connected, |element| {
                element.child(
                    div()
                        .absolute()
                        .right(px(-2.0))
                        .bottom(px(-2.0))
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded(px(4.0))
                        .bg(theme.success)
                        .border_2()
                        .border_color(theme.bg_elevated),
                )
            });

        let info = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(1.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if active { theme.text } else { theme.text_soft })
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(host.label.clone())
                    .when(host.favorite, |element| {
                        element.child(icon(ic::STAR_FILLED, 10.0, theme.warning))
                    }),
            )
            .child(
                div()
                    .font_family(mono)
                    .text_size(px(9.5))
                    .text_color(theme.muted_2)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(host.address_text()),
            );

        let favorite = host.favorite;
        let actions = div()
            .flex()
            .items_center()
            .gap(px(1.0))
            .opacity(hovered)
            .child(
                row_action(
                    self,
                    theme,
                    format!("fav:{}", host.id),
                    if favorite { ic::STAR_FILLED } else { ic::STAR },
                    13.0,
                    if favorite { theme.warning } else { theme.muted },
                )
                .on_click(cx.listener({
                    let id = host.id.clone();
                    move |root, _event, _window, cx| {
                        root.store.toggle_favorite(&id);
                        cx.notify();
                    }
                })),
            )
            .child(
                row_action(
                    self,
                    theme,
                    format!("edit:{}", host.id),
                    ic::PENCIL,
                    13.0,
                    theme.muted,
                )
                .on_click(cx.listener({
                    let id = host.id.clone();
                    move |root, _event, _window, cx| {
                        let host = root.store.host(&id).cloned();
                        if let Some(host) = host {
                            root.open_host_form(Some(&host), cx);
                        }
                        cx.notify();
                    }
                })),
            )
            .child(
                row_action(
                    self,
                    theme,
                    format!("play:{}", host.id),
                    ic::PLAY_FILLED,
                    13.0,
                    theme.accent_text,
                )
                .on_click(cx.listener({
                    let id = host.id.clone();
                    move |root, _event, _window, cx| {
                        if let Some(host) = root.store.host(&id).cloned() {
                            root.open_host(&host, cx);
                        }
                    }
                })),
            );

        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .h(px(44.0))
            .px(px(6.0))
            .py(px(5.0))
            .rounded(px(8.0))
            .border_1()
            .bg(crate::anim::lerp_color(
                crate::anim::lerp_color(theme.bg, theme.panel_2, hovered),
                theme.accent_soft,
                active_t,
            ))
            .border_color(crate::anim::lerp_color(
                crate::anim::lerp_color(theme.panel_2, theme.border, hovered),
                theme.accent_border,
                active_t,
            ))
            .child(badge)
            .child(info)
            .child(actions)
            .state(ElementId::Name(format!("host-{}", row_id).into()))
            .on_hover({
                let key = hover_key.clone();
                move |on: &bool, _window, _cx: &mut App| hover.set(key.clone(), *on)
            })
            .on_click(cx.listener({
                let id = row_id.clone();
                move |root, _event, _window, cx| {
                    if let Some(host) = root.store.host(&id).cloned() {
                        root.open_host(&host, cx);
                    }
                }
            }))
    }

    fn render_terminal_menu(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let position = self.terminal_menu?;
        let anim = crate::anim::ease_out(self.menu_anim);
        let has_selection = self
            .active_pane()
            .map(|pane| pane.term.has_selection())
            .unwrap_or(false);
        let item = |id: &'static str,
                    label: &'static str,
                    path: &'static str,
                    enabled: bool,
                    action: u8| {
            let hover_key = format!("menu:{id}");
            let t = self.hover.value(&hover_key);
            let hover = self.hover.clone();
            let mut row = div()
                .id(ElementId::Name(id.into()))
                .flex()
                .items_center()
                .gap(px(9.0))
                .w_full()
                .h(px(29.0))
                .px(px(9.0))
                .rounded(px(5.0))
                .text_size(px(11.5))
                .text_color(if enabled {
                    theme.text_soft
                } else {
                    theme.muted_2
                })
                .bg(theme::alpha(
                    theme.accent_soft,
                    if enabled { t } else { 0.0 },
                ))
                .opacity(if enabled { 1.0 } else { 0.5 })
                .child(icon(path, 13.0, theme.muted))
                .child(label);
            if enabled {
                row = row
                    .on_hover(move |on: &bool, _window, _cx| hover.set(hover_key.clone(), *on))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        root.run_terminal_action(action, cx);
                        cx.notify();
                    }));
            }
            row
        };
        let menu = div()
            .absolute()
            .left(px(f32::from(position.x).max(0.0)))
            .top(px(f32::from(position.y).max(0.0)))
            .min_w(px(208.0))
            .p(px(5.0))
            .rounded(px(9.0))
            .border_1()
            .border_color(theme.border_strong)
            .bg(theme.panel_2)
            .opacity(anim)
            .mt(px(-3.0 * (1.0 - anim)))
            .child(item("menu-copy", "Copiar", ic::COPY, has_selection, 0))
            .child(item("menu-select", "Selecionar tudo", ic::SQUARE, true, 1))
            .child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(theme.border))
            .child(item("menu-clear", "Limpar terminal", ic::ERASER, true, 2));
        Some(
            div()
                .absolute()
                .inset_0()
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .id("terminal-menu-backdrop")
                        .on_click(cx.listener(|root, _event, _window, cx| {
                            root.close_terminal_menu();
                            cx.notify();
                        })),
                )
                .child(menu),
        )
    }

    /// Ação do menu do terminal: 0 copiar, 1 selecionar tudo, 2 limpar.
    fn run_terminal_action(&mut self, action: u8, cx: &mut Context<Self>) {
        self.close_terminal_menu();
        match action {
            0 => self.copy_active(cx),
            1 => {
                if let Some(pane) = self.active_pane_mut() {
                    pane.term.select_all();
                }
            }
            _ => {
                if let Some(pane) = self.active_pane_mut() {
                    pane.term.clear();
                }
            }
        }
    }

    /// `terminal-banner`: título, mensagem e ações (Reconectar, Informar senha, Editar, fechar).
    fn render_banner(&self, theme: &Theme, pane: &Pane, cx: &mut Context<Self>) -> Div {
        let pane_id = pane.id;
        let failed = pane.status == "error";
        let host = pane
            .host_id
            .as_ref()
            .and_then(|id| self.store.host(id))
            .cloned();
        let ask_password = host
            .as_ref()
            .map(|host| {
                pane.protocol == "ssh"
                    && (host.auth_method == "auto" || host.auth_method == "password")
            })
            .unwrap_or(false);
        let host_id = pane.host_id.clone();
        let message = pane.message.clone().unwrap_or_default();
        let border_left = if failed { theme.danger } else { theme.muted_2 };
        let action =
            |id: &'static str, path: &'static str, label: &'static str, secondary: bool| {
                let key = format!("banner:{pane_id}:{id}");
                let t = self.hover.value(&key);
                let hover = self.hover.clone();
                div()
                    .id(ElementId::Name(key.clone().into()))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .h(px(26.0))
                    .px(px(9.0))
                    .rounded(px(6.0))
                    .text_size(px(10.5))
                    .border_1()
                    .border_color(if secondary {
                        theme.border
                    } else {
                        crate::anim::lerp_color(theme::alpha(theme.border, 0.0), theme.border, t)
                    })
                    .bg(if secondary {
                        theme::alpha(theme.panel_2, 1.0)
                    } else {
                        theme::alpha(theme.panel_2, t)
                    })
                    .text_color(if secondary {
                        theme.text_soft
                    } else {
                        crate::anim::lerp_color(theme.muted, theme.text, t)
                    })
                    .on_hover(move |on: &bool, _window, _cx| hover.set(key.clone(), *on))
                    .child(icon(path, 12.0, theme.muted))
                    .child(label)
            };
        // o filete de status de 3 px à esquerda é um filho, como `border-left: 3px`
        let mut row = div()
            .absolute()
            .left(px(9.0))
            .right(px(9.0))
            .bottom(px(9.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(px(11.0))
            .pr(px(8.0))
            .py(px(7.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.border_strong)
            .bg(theme::alpha(theme.panel_2, 0.94))
            .child(
                div()
                    .absolute()
                    .left(px(-1.0))
                    .top(px(-1.0))
                    .bottom(px(-1.0))
                    .w(px(3.0))
                    .rounded_l(px(8.0))
                    .bg(border_left),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.text_soft)
                            .font_weight(FontWeight::BOLD)
                            .child(if failed {
                                "Falha na conexão"
                            } else {
                                "Sessão encerrada"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(theme.muted)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(message),
                    ),
            )
            .child(
                action("reconnect", ic::REFRESH_CW, "Reconectar", true).on_click(cx.listener(
                    move |root, _event, _window, cx| {
                        root.reconnect_pane(pane_id, cx);
                        cx.notify();
                    },
                )),
            );
        if ask_password {
            if let Some(id) = host_id.clone() {
                row = row.child(
                    action("password", ic::KEY_ROUND, "Informar senha", false).on_click(
                        cx.listener(move |root, _event, _window, cx| {
                            root.open_password(&id, cx);
                            cx.notify();
                        }),
                    ),
                );
            }
        }
        if let Some(id) = host_id {
            row = row.child(
                action("edit", ic::PENCIL, "Editar", false).on_click(cx.listener(
                    move |root, _event, _window, cx| {
                        if let Some(host) = root.store.host(&id).cloned() {
                            root.open_host_form(Some(&host), cx);
                        }
                        cx.notify();
                    },
                )),
            );
        }
        row.child(
            div()
                .id(ElementId::Name(format!("banner-close:{pane_id}").into()))
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .h(px(24.0))
                .rounded(px(5.0))
                .child(icon(ic::X, 13.0, theme.muted))
                .on_click(cx.listener(move |root, _event, _window, cx| {
                    root.dismiss_banner(pane_id);
                    cx.notify();
                })),
        )
    }

    /// `boot-screen`: logo, anel girando e "Carregando cofre local…".
    fn render_boot(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let _ = cx;
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .font_family(theme::UI_FONT)
            .text_color(theme.muted)
            .bg(linear_gradient(
                225.0,
                linear_color_stop(theme::mix(theme.accent, theme.bg, 0.10), 0.0),
                linear_color_stop(theme.bg, 0.65),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(15.0))
                    .text_size(px(11.0))
                    .child(icon(ic::TERMINAL, 54.0, theme.accent))
                    .child(crate::icons::spinner(self.started, &theme, 20.0))
                    .child("Carregando cofre local…"),
            )
    }

    fn render_empty(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let mono = theme::mono_font(&self.store.state.settings.font_family);
        let life = crate::anim::ease_out(crate::anim::progress(self.started, 220.0));
        let primary_t = self.hover.value("icon:empty-new");
        let secondary_t = self.hover.value("icon:empty-host");
        let hover = self.hover.clone();
        let mut recent_block = div().flex().flex_col().w_full().mt(px(36.0));
        let hosts: Vec<Host> = self
            .store
            .state
            .hosts
            .iter()
            .filter(|host| host.last_connected_at.is_some())
            .cloned()
            .collect();
        if !hosts.is_empty() {
            recent_block = recent_block.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .mb(px(8.0))
                    .text_size(px(9.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.muted_2)
                    .child("CONTINUAR DE ONDE PAROU")
                    .child(
                        div()
                            .px(px(5.0))
                            .rounded(px(6.0))
                            .bg(theme.panel_2)
                            .child(format!("{}", hosts.len())),
                    ),
            );
            let mut grid = div().flex().flex_col().gap(px(7.0));
            for host in hosts.iter().take(4) {
                let clipboard = host.clone();
                let color = theme::parse_hex(&host.color).unwrap_or(theme.accent);
                let key = format!("recent:{}", host.id);
                let t = self.hover.value(&key);
                grid = grid.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .p(px(10.0))
                        .rounded(px(9.0))
                        .relative()
                        .top(px(-1.0 * t))
                        .bg(crate::anim::lerp_color(theme.panel, theme.panel_2, t))
                        .border_1()
                        .border_color(crate::anim::lerp_color(
                            theme.border,
                            theme.accent_border,
                            t,
                        ))
                        .state(ElementId::Name(format!("recent-card-{}", host.id).into()))
                        .on_hover({
                            let hover = self.hover.clone();
                            let key = key.clone();
                            move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
                        })
                        .child(
                            div()
                                .w(px(31.0))
                                .h(px(31.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(7.0))
                                .bg(theme::mix(color, theme.bg, 0.13))
                                .child(icon(ic::TERMINAL, 17.0, color)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme.text_soft)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(host.label.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(mono)
                                        .text_size(px(9.0))
                                        .text_color(theme.muted_2)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(host.address_text()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .gap(px(3.0))
                                .text_size(px(8.5))
                                .text_color(theme.muted_2)
                                .child(
                                    div()
                                        .text_size(px(8.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.accent_text)
                                        .child(protocol_head(&host.protocol)),
                                )
                                .child(format_relative(host.last_connected_at)),
                        )
                        .on_click(cx.listener(move |root, _event, _window, cx| {
                            if let Some(host) = root.store.host(&clipboard.id).cloned() {
                                root.open_host(&host, cx);
                            }
                        })),
                );
            }
            recent_block = recent_block.child(grid);
        }

        // `.empty-content { margin: auto }`: com margens automáticas a tela fica
        // centralizada na área principal e, quando não couber, rola em vez de cortar.
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .id("empty-state")
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .w_full()
                    .max_w(px(820.0))
                    .my_auto()
                    .px(px(36.0))
                    .opacity(life)
                    .top(px(8.0 * (1.0 - life)))
                    .child(
                        div()
                            .mb(px(18.0))
                            .child(svg().path("logo.svg").w(px(72.0)).h(px(72.0))),
                    )
                    .child(
                        div()
                            .text_size(px(27.0))
                            .font_weight(FontWeight::BOLD)
                            .child("Avelog"),
                    )
                    .child(
                        div()
                            .mt(px(10.0))
                            .max_w(px(560.0))
                            .text_center()
                            .text_size(px(12.5))
                            .text_color(theme.muted)
                            .child("SSH e Telnet em um só lugar, com cofre local criptografado, abas, painéis divididos e gravação de sessão em arquivo .txt."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .mt(px(22.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .h(px(34.0))
                                    .px(px(14.0))
                                    .rounded(px(7.0))
                                    .bg(crate::anim::lerp_color(theme.accent, theme.accent_2, primary_t))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.accent_contrast)
                                    .child(icon(ic::PLUS, 16.0, theme.accent_contrast))
                                    .child("Nova conexão")
                                    .state("icon:empty-new")
                                    .on_hover({
                                        let hover = hover.clone();
                                        move |on: &bool, _window, _cx| hover.set("icon:empty-new", *on)
                                    })
                                    .on_click(cx.listener(|root, _event, _window, cx| {
                                        root.open_modal(Modal::Picker);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .h(px(34.0))
                                    .px(px(14.0))
                                    .rounded(px(7.0))
                                    .bg(crate::anim::lerp_color(theme.panel_2, theme.panel_3, secondary_t))
                                    .border_1()
                                    .border_color(crate::anim::lerp_color(
                                        theme.border,
                                        theme.border_strong,
                                        secondary_t,
                                    ))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_soft)
                                    .child(icon(ic::SERVER, 16.0, theme.text_soft))
                                    .child("Cadastrar host")
                                    .state("icon:empty-host")
                                    .on_hover({
                                        let hover = hover.clone();
                                        move |on: &bool, _window, _cx| hover.set("icon:empty-host", *on)
                                    })
                                    .on_click(cx.listener(|root, _event, _window, cx| {
                                        root.open_host_form(None, cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(recent_block)
                    .child(
                        div()
                            .flex()
                            .gap(px(7.0))
                            .mt(px(26.0))
                            .w_full()
                            .child(feature_card(
                                theme,
                                ic::SHIELD_CHECK,
                                "Credenciais protegidas",
                                "Senhas e chaves cifradas no cofre local.",
                            ))
                            .child(feature_card(
                                theme,
                                ic::COMMAND,
                                "Abas e painéis",
                                "Divida a tela em quantos painéis precisar.",
                            ))
                            .child(feature_card(
                                theme,
                                ic::FILE_TEXT,
                                "Gravação de sessão",
                                "Um clique grava toda a saída em .txt.",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(16.0))
                            .mt(px(30.0))
                            .text_size(px(9.5))
                            .text_color(theme.muted_2)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(kbd_chip(theme, "Ctrl T", false))
                                    .child("nova conexão"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(kbd_chip(theme, "Ctrl Shift L", false))
                                    .child("gravar sessão"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(kbd_chip(theme, "Ctrl ,", false))
                                    .child("configurações"),
                            ),
                    ),
            )
    }

    fn render_workspace(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return div();
        };
        let settings = self.store.state.settings.clone();
        let mono = theme::mono_font(&settings.font_family);
        let font_size = settings.font_size;
        let cell_w = font_size * 0.6018;
        let line_h = font_size * 1.15;
        let blink_on = (self.tick / 30) % 2 == 0;
        let mut panes = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p(px(3.5))
            .child({
                // Medição da área dos painéis, usada pelo arrasto dos divisores.
                let bounds = self.workspace_bounds.clone();
                canvas(
                    move |bounds_now, _window, _cx| bounds.set(Some(bounds_now)),
                    |_bounds, _state, _window, _cx| {},
                )
                .absolute()
                .size_full()
            });
        let rects = crate::layout::rects(&tab.layout);

        for (index, pane) in tab.panes.iter().enumerate() {
            let Some(rect) = rects
                .iter()
                .find(|(id, _)| *id == pane.id)
                .map(|(_, rect)| *rect)
            else {
                continue;
            };
            let active = index == tab.active;
            // `hostTerminalTheme`: as cores do host vencem as de Configurações.
            let pane_theme =
                theme.with_host(pane.host_id.as_deref().and_then(|id| self.store.host(id)));
            let life = crate::anim::ease_out(crate::anim::progress(pane.born, 180.0));
            let active_key = format!("pane-active:{}", pane.id);
            self.hover.set(active_key.clone(), active);
            let active_t = self.hover.value(&active_key);
            let pulse = pulse_opacity(self.started, pane.status);
            let pane_drag = PaneDrag {
                tab: self
                    .tabs
                    .get(self.active_tab)
                    .map(|tab| tab.id)
                    .unwrap_or(0),
                pane: pane.id,
            };
            let ghost_label = pane.label.clone();
            let header_pane_id = pane.id;
            // `.rec-chip`: gravação em andamento com a duração ao lado.
            let rec_chip = pane.log.as_ref().map(|log| {
                let elapsed = crate::store::now_ms().saturating_sub(log.started);
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(19.0))
                    .px(px(7.0))
                    .mr(px(2.0))
                    .rounded(px(6.0))
                    .bg(theme.panel_2)
                    .border_1()
                    .border_color(theme.border)
                    .text_size(px(8.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.danger)
                    .child(
                        div()
                            .w(px(5.0))
                            .h(px(5.0))
                            .rounded(px(3.0))
                            .bg(theme.danger)
                            .opacity(pulse),
                    )
                    .child(format_duration(elapsed))
                    .state(ElementId::Name(format!("rec-chip-{}", pane.id).into()))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        root.toggle_log(cx);
                        cx.notify();
                    }))
            });
            let header = div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .h(px(33.0))
                .flex_none()
                .px(px(9.0))
                .bg(theme.panel)
                .border_b_1()
                .border_color(theme.border)
                .child(icon(
                    ic::GRIP_VERTICAL,
                    14.0,
                    theme::alpha(theme.muted_2, 0.55),
                ))
                .child(
                    div()
                        .text_size(px(8.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.accent_text)
                        .child(protocol_head(&pane.protocol)),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(if pane.status == "connected" {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(if pane.status == "connected" {
                            theme.moss
                        } else {
                            theme.text_soft
                        })
                        .max_w(px(190.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(pane.label.clone()),
                )
                .child(
                    div()
                        .font_family(mono)
                        .text_size(px(9.0))
                        .text_color(theme.muted_2)
                        .max_w(px(220.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(format!("{}:{}", pane.address, pane.port)),
                )
                .child(
                    div()
                        .text_size(px(8.5))
                        .text_color(status_color(theme, pane.status))
                        .opacity(pulse)
                        .child(match pane.status {
                            "connected" => "conectado",
                            "connecting" => "conectando",
                            "error" => "erro",
                            _ => "desconectado",
                        }),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(1.0))
                        .children(rec_chip)
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("rec:{}", pane.id),
                                ic::SQUARE,
                                12.0,
                                if pane.log.is_some() {
                                    theme.success
                                } else {
                                    theme.danger
                                },
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    root.toggle_log(cx);
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("find:{}", pane.id),
                                ic::SEARCH,
                                12.0,
                                if pane.search_open {
                                    theme.accent_text
                                } else {
                                    theme.muted_2
                                },
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    root.toggle_search(cx);
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("clear:{}", pane.id),
                                ic::ERASER,
                                12.0,
                                theme.muted_2,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    let active_tab = root.active_tab;
                                    if let Some(tab) = root.tabs.get_mut(active_tab) {
                                        tab.active = index;
                                    }
                                    if let Some(pane) = root.active_pane_mut() {
                                        pane.term.clear();
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("split-right:{}", pane.id),
                                ic::COLUMNS_2,
                                12.0,
                                theme.muted_2,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    let active_tab = root.active_tab;
                                    if let Some(tab) = root.tabs.get_mut(active_tab) {
                                        tab.active = index;
                                    }
                                    root.split_active(crate::layout::SplitZone::Right, cx);
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("split-bottom:{}", pane.id),
                                ic::ROWS_2,
                                12.0,
                                theme.muted_2,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    let active_tab = root.active_tab;
                                    if let Some(tab) = root.tabs.get_mut(active_tab) {
                                        tab.active = index;
                                    }
                                    root.split_active(crate::layout::SplitZone::Bottom, cx);
                                    cx.notify();
                                },
                            )),
                        )
                        .when(matches!(pane.status, "error" | "disconnected"), |element| {
                            element.child(
                                row_action(
                                    self,
                                    theme,
                                    format!("reconnect:{}", pane.id),
                                    ic::REFRESH_CW,
                                    12.0,
                                    theme.muted_2,
                                )
                                .on_click(cx.listener(
                                    move |root, _event, _window, cx| {
                                        root.reconnect_pane(header_pane_id, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                        })
                        .child(
                            row_action(
                                self,
                                theme,
                                format!("close:{}", pane.id),
                                ic::X,
                                12.0,
                                theme.muted_2,
                            )
                            .on_click(cx.listener(
                                move |root, _event, _window, cx| {
                                    root.close_active_pane();
                                    cx.notify();
                                },
                            )),
                        ),
                );

            let snapshot = pane.term.snapshot(&pane_theme);
            let mut screen = div()
                .relative()
                .size_full()
                .overflow_hidden()
                .font_family(mono);
            for (row, start_col, end_col) in &snapshot.selection {
                screen = screen.child(
                    div()
                        .absolute()
                        .left(px(*start_col as f32 * cell_w))
                        .top(px(*row as f32 * line_h))
                        .w(px((end_col - start_col + 1) as f32 * cell_w))
                        .h(px(line_h))
                        .bg(pane_theme.terminal_selection_override.unwrap_or(
                            if pane_theme.is_light {
                                theme::alpha(theme.accent, 0.24)
                            } else {
                                theme::alpha(theme.accent, 0.32)
                            },
                        )),
                );
            }
            for (row_index, row) in snapshot.rows.iter().enumerate() {
                let mut column = 0usize;
                for run in &row.runs {
                    let chars = run.text.chars().count();
                    if run.text.trim().is_empty() {
                        column += chars;
                        continue;
                    }
                    screen = screen.child(
                        div()
                            .absolute()
                            .left(px(column as f32 * cell_w))
                            .top(px(row_index as f32 * line_h))
                            .h(px(line_h))
                            .text_size(px(font_size))
                            .text_color(run.fg)
                            .whitespace_nowrap()
                            .child(run.text.clone()),
                    );
                    column += chars;
                }
            }
            if active && blink_on {
                if let Some((row, column, kind)) = snapshot.cursor {
                    if row < snapshot.rows.len() {
                        let (width, height) = match kind {
                            term::CursorKind::Block => (cell_w, line_h),
                            term::CursorKind::Bar => (2.0, line_h),
                            term::CursorKind::Underline => (cell_w, 2.0),
                        };
                        screen = screen.child(
                            div()
                                .absolute()
                                .left(px(column as f32 * cell_w))
                                .top(px(row as f32 * line_h + (line_h - height)))
                                .w(px(width))
                                .h(px(height))
                                .bg(theme.accent),
                        );
                    }
                }
            }

            let metrics = (cell_w, line_h);
            let pane_id = pane.id;
            // Aviso de encerramento/erro (`terminal-banner`): só aparece quando a
            // sessão caiu com mensagem e o usuário ainda não o fechou.
            let banner = if !pane.banner_dismissed
                && matches!(pane.status, "error" | "disconnected")
                && pane.message.is_some()
            {
                Some(self.render_banner(theme, pane, cx))
            } else {
                None
            };
            let search_bar = if pane.search_open {
                pane.search.clone().map(|search| {
                    div()
                        .absolute()
                        .top(px(39.0))
                        .right(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .h(px(32.0))
                        .pl(px(8.0))
                        .pr(px(4.0))
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(theme.border_strong)
                        .bg(theme.panel_2)
                        .child(icon(ic::SEARCH, 13.0, theme.muted))
                        .child(div().w(px(180.0)).child(search))
                        .child(search_nav(
                            theme,
                            ic::CHEVRON_UP,
                            cx,
                            pane_id,
                            SearchStep::Prev,
                        ))
                        .child(search_nav(
                            theme,
                            ic::CHEVRON_DOWN,
                            cx,
                            pane_id,
                            SearchStep::Next,
                        ))
                        .child(search_nav(theme, ic::X, cx, pane_id, SearchStep::Close))
                })
            } else {
                None
            };
            let body = div()
                .flex_1()
                .min_h_0()
                .relative()
                .flex()
                .flex_col()
                .bg(pane_theme.terminal_bg)
                .px(px(8.0))
                .py(px(5.0))
                .child(div().relative().flex_1().min_h_0().child(screen))
                .children(search_bar)
                .children(banner)
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |root, event: &MouseDownEvent, _window, cx| {
                        // Clique direito cola; Shift/Ctrl + clique direito abre o menu.
                        if event.modifiers.shift || event.modifiers.control {
                            root.open_terminal_menu(event.position, cx);
                        } else if let Some(item) =
                            cx.read_from_clipboard().and_then(|item| item.text())
                        {
                            root.write_active(item.into_bytes());
                        }
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |root, event: &MouseDownEvent, _window, cx| {
                        root.close_terminal_menu();
                        let col =
                            (f32::from(event.position.x) / metrics.0).floor().max(0.0) as usize;
                        let row =
                            (f32::from(event.position.y) / metrics.1).floor().max(0.0) as usize;
                        if let Some(pane) = root.active_pane_mut() {
                            pane.term.start_selection(row, col);
                        }
                        cx.notify();
                    }),
                )
                .on_mouse_move(
                    cx.listener(move |root, event: &MouseMoveEvent, _window, cx| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            return;
                        }
                        let col =
                            (f32::from(event.position.x) / metrics.0).floor().max(0.0) as usize;
                        let row =
                            (f32::from(event.position.y) / metrics.1).floor().max(0.0) as usize;
                        if let Some(pane) = root.active_pane_mut() {
                            pane.term.update_selection(row, col);
                        }
                        cx.notify();
                    }),
                );

            let pane_id = pane.id;
            let focus = pane.focus.clone();
            let tab_index = self.active_tab;
            let pane_index = index;
            let pane_view = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .rounded(px(9.0))
                .overflow_hidden()
                .bg(pane_theme.terminal_bg)
                .border_1()
                .border_color(crate::anim::lerp_color(
                    theme.border,
                    theme.accent_border,
                    active_t,
                ))
                .opacity(life)
                .child(
                    header
                        .id(ElementId::Name(format!("pane-header-{}", pane_id).into()))
                        .on_drag(pane_drag.clone(), move |_value, _offset, _window, cx| {
                            cx.new(|_| DragGhost {
                                label: ghost_label.clone(),
                            })
                        }),
                )
                .child(body)
                .track_focus(&focus)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |root, _event, window, cx| {
                        if let Some(tab) = root.tabs.get_mut(tab_index) {
                            tab.active = pane_index;
                        }
                        window.focus(&focus);
                        cx.notify();
                    }),
                )
                .state(ElementId::Name(format!("pane-{}", pane_id).into()));
            panes = panes.child(
                div()
                    .absolute()
                    .left(relative(rect.x))
                    .top(relative(rect.y))
                    .w(relative(rect.width))
                    .h(relative(rect.height))
                    .p(px(3.5))
                    .flex()
                    .child(pane_view),
            );
        }
        panes = panes.children(self.render_dividers(tab, cx));
        if let Some((pane_id, zone)) = self.dragging_pane_preview {
            if let Some((_, rect)) = rects.iter().find(|(id, _)| *id == pane_id) {
                panes = panes.child(split_preview(theme, *rect, zone));
            }
        }
        // Soltar painéis ou abas sobre a área: zona pela borda mais próxima (ou centro).
        let tab_id = tab.id;
        let rects_for_drop = rects.clone();
        let bounds = self.workspace_bounds.clone();
        let bounds_tab = self.workspace_bounds.clone();
        let entity = cx.entity();
        let entity_pane = entity.clone();
        let entity_move = entity.clone();
        let rects_move = rects_for_drop.clone();
        let bounds_move = self.workspace_bounds.clone();
        panes = panes
            .on_drag_move::<PaneDrag>(move |event, _window, cx| {
                let target = drop_target(&rects_move, &bounds_move, event.event.position);
                entity_move.update(cx, |root, cx| {
                    let next = target.map(|(id, zone)| (id, zone.0));
                    if root.dragging_pane_preview != next {
                        root.dragging_pane_preview = next;
                        cx.notify();
                    }
                });
            })
            .on_drop::<PaneDrag>(move |drag, window, cx| {
                let target = drop_target(&rects_for_drop, &bounds, window.mouse_position());
                let Some((pane_id, zone)) = target else {
                    return;
                };
                let drag = drag.clone();
                entity_pane.update(cx, |root, cx| {
                    root.move_pane(drag.tab, drag.pane, tab_id, zone.0, Some(pane_id), cx);
                    root.dragging_pane_preview = None;
                    cx.notify();
                });
            })
            .on_drop::<TabDrag>(move |drag, window, cx| {
                let target = drop_target(&rects, &bounds_tab, window.mouse_position());
                let Some((_, zone)) = target else { return };
                let source = drag.tab;
                entity.update(cx, |root, cx| {
                    root.move_tab_into(source, tab_id, zone.0.split());
                    cx.notify();
                });
            });
        panes
    }

    /// Divisores entre irmãos: arrastar ajusta o `ratio` da divisão (como `ResizeHandle`).
    fn render_dividers(&self, tab: &Tab, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let mut dividers = Vec::new();
        for (path, direction) in crate::layout::splits(&tab.layout) {
            let Some(ratio) = crate::layout::ratio_at(&tab.layout, &path) else {
                continue;
            };
            let ratio = ratio.clamp(0.05, 0.95);
            let key = path.iter().map(|b| b.to_string()).collect::<String>();
            let id = ElementId::Name(format!("split:{}:{}", tab.id, key).into());
            let row = direction == crate::layout::Direction::Row;
            // Posição do divisor: a fronteira da divisão no retângulo do seu nó.
            let rect = split_rect(&tab.layout, &path);
            let (left, top, width, height) = if row {
                (rect.x + rect.width * ratio, rect.y, 0.0, rect.height)
            } else {
                (rect.x, rect.y + rect.height * ratio, rect.width, 0.0)
            };
            let tab_id = tab.id;
            let grab = px(7.0);
            let handle = div()
                .id(id)
                .absolute()
                .left(relative(left))
                .top(relative(top))
                .cursor(if row {
                    CursorStyle::ResizeLeftRight
                } else {
                    CursorStyle::ResizeUpDown
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |root, _event: &MouseDownEvent, _window, cx| {
                        root.dragging_split = Some((tab_id, path.clone(), direction));
                        cx.notify();
                    }),
                );
            // Divisor de 7 px no vão entre os painéis, centralizado sobre a fronteira.
            let handle = if row {
                handle.w(grab).h(relative(height)).ml(-grab / 2.0)
            } else {
                handle.h(grab).w(relative(width)).mt(-grab / 2.0)
            };
            dividers.push(handle);
        }
        dividers
    }

    fn render_statusbar(&self, theme: &Theme) -> Div {
        let mono = theme::mono_font(&self.store.state.settings.font_family);
        let connected = self
            .tabs
            .iter()
            .flat_map(|tab| tab.panes.iter())
            .filter(|pane| pane.status == "connected")
            .count();
        let pane = self.active_pane();
        let center = match pane {
            Some(pane) => div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(8.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.accent_text)
                        .child(protocol_head(&pane.protocol)),
                )
                .child(div().text_color(theme.border_strong).child("•"))
                .child(
                    div()
                        .font_family(mono)
                        .text_size(px(9.5))
                        .text_color(theme.muted)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(format!(
                            "{}{}:{}",
                            if pane.username.is_empty() {
                                String::new()
                            } else {
                                format!("{}@", pane.username)
                            },
                            pane.address,
                            pane.port
                        )),
                )
                .child(div().text_color(theme.border_strong).child("•"))
                .child(match pane.status {
                    "connected" => "conectado",
                    "connecting" => "conectando",
                    _ => "inativo",
                }),
            None => div()
                .text_size(px(9.5))
                .text_color(theme.muted_2)
                .child("Nenhuma sessão aberta"),
        };
        div()
            .h(px(26.0))
            .flex_none()
            .flex()
            .items_center()
            .px(px(12.0))
            .bg(theme.bg_elevated)
            .border_t_1()
            .border_color(theme.border)
            .text_size(px(9.5))
            .text_color(theme.muted_2)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(6.0))
                    .child(status_dot(
                        theme,
                        if connected > 0 { "connected" } else { "idle" },
                    ))
                    .child(if connected > 0 {
                        format!(
                            "{connected} {}",
                            if connected == 1 {
                                "sessão ativa"
                            } else {
                                "sessões ativas"
                            }
                        )
                    } else {
                        "Pronto".to_string()
                    }),
            )
            .child(div().flex_none().child(center))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_end()
                    .gap(px(6.0))
                    .child("by Avelar")
                    .child(div().text_color(theme.border_strong).child("•"))
                    .child(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .child(icon(ic::CIRCLE, 5.0, theme.muted_2)),
            )
    }

    fn render_toasts(&self, theme: &Theme) -> Div {
        let mut list = div()
            .absolute()
            .bottom(px(36.0))
            .right(px(14.0))
            .w(px(355.0))
            .flex()
            .flex_col()
            .gap(px(7.0));
        for (toast_index, toast) in self.toasts.iter().enumerate() {
            let anim = crate::anim::ease_out(crate::anim::progress(toast.created, 180.0));
            let life = 1.0 - crate::anim::progress(toast.created, toast.duration_ms);
            let close_key = format!("toast-close:{}", toast_index);
            let close_t = self.hover.value(&close_key);
            let (accent, glyph) = match toast.kind {
                "success" => (theme.success, ic::CHECK_CIRCLE),
                "error" => (theme.danger, ic::ALERT_CIRCLE),
                "warning" => (theme.warning, ic::ALERT_TRIANGLE),
                _ => (theme.accent_text, ic::INFO),
            };
            list = list.child(
                div()
                    .relative()
                    .flex()
                    .items_start()
                    .gap(px(9.0))
                    .opacity(anim)
                    .right(px(18.0 * (1.0 - anim)))
                    .pt(px(10.0))
                    .pb(px(10.0))
                    .pl(px(11.0))
                    .pr(px(30.0))
                    .rounded(px(9.0))
                    .bg(theme.panel_2)
                    .border_1()
                    .border_color(theme.border_strong)
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(3.0))
                            .bg(accent),
                    )
                    .child(icon(glyph, 17.0, accent))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(toast.title.clone()),
                            )
                            .when(toast.message.is_some(), |element| {
                                element.child(
                                    div()
                                        .text_size(px(9.5))
                                        .text_color(theme.muted)
                                        .child(toast.message.clone().unwrap_or_default()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(7.0))
                            .top(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .bg(theme::alpha(theme.panel_3, close_t))
                            .state(ElementId::Name(SharedString::from(close_key.clone())))
                            .on_hover({
                                let hover = self.hover.clone();
                                let key = close_key.clone();
                                move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
                            })
                            .child(icon(ic::X, 13.0, theme.muted_2)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .bottom(px(0.0))
                            .h(px(2.0))
                            .w(px(355.0 * life))
                            .bg(accent)
                            .opacity(0.35),
                    ),
            );
        }
        list
    }

    fn render_modal(&self, theme: &Theme, cx: &mut Context<Self>, max_height: f32) -> Option<Div> {
        if self.modal_anim <= 0.002 {
            return None;
        }
        let anim = crate::anim::ease_out(self.modal_anim);
        let modal = self.modal.as_ref()?;
        let content = match modal {
            Modal::Picker => self.render_picker(theme, cx),
            Modal::Settings => self.render_settings(theme, cx),
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .p(px(22.0))
                .bg(theme::alpha(
                    theme.bg,
                    (if theme.is_light { 0.35 } else { 0.62 }) * self.modal_anim,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_h_0()
                        .w_full()
                        .max_w(px(580.0))
                        .max_h(px(max_height.max(240.0)))
                        .rounded(px(13.0))
                        .bg(theme.panel)
                        .border_1()
                        .border_color(theme.border_strong)
                        .opacity(self.modal_anim)
                        .top(px(8.0 * (1.0 - anim)))
                        .child(content),
                ),
        )
    }

    fn modal_header(
        &self,
        theme: &Theme,
        glyph: &'static str,
        title: &str,
        subtitle: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .items_start()
            .gap(px(11.0))
            .px(px(18.0))
            .pt(px(17.0))
            .pb(px(12.0))
            .child(
                div()
                    .w(px(34.0))
                    .h(px(34.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.0))
                    .bg(theme.accent_soft)
                    .border_1()
                    .border_color(theme.accent_border)
                    .child(icon(glyph, 18.0, theme.accent_text)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(FontWeight::BOLD)
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme.muted)
                            .child(subtitle.to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded(px(7.0))
                    .bg(theme::alpha(
                        theme.panel_2,
                        self.hover.value("icon:modal-close"),
                    ))
                    .state("icon:modal-close")
                    .on_hover({
                        let hover = self.hover.clone();
                        move |on: &bool, _window, _cx| hover.set("icon:modal-close", *on)
                    })
                    .child(icon(ic::X, 16.0, theme.muted))
                    .on_click(cx.listener(|root, _event, _window, cx| {
                        root.close_modal();
                        cx.notify();
                    })),
            )
    }

    fn render_picker(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font(&self.store.state.settings.font_family);
        let header = self.modal_header(
            theme,
            ic::SERVER,
            "Nova conexão",
            "Escolha um host salvo para conectar na hora.",
            cx,
        );
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .max_h(px(380.0))
            .overflow_hidden()
            .px(px(18.0))
            .pb(px(17.0));
        if self.store.state.hosts.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(7.0))
                    .min_h(px(220.0))
                    .rounded(px(9.0))
                    .border_1()
                    .border_color(theme.border)
                    .text_size(px(10.5))
                    .text_color(theme.muted_2)
                    .child(icon(ic::SERVER, 26.0, theme.muted_2))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme.text_soft)
                            .child("Nenhum host salvo"),
                    )
                    .child("Cadastre um servidor no cofre para conectá-lo aqui."),
            );
        }
        for host in self.store.state.hosts.iter() {
            let host = host.clone();
            let color = theme::parse_hex(&host.color).unwrap_or(theme.accent);
            let connected = self
                .tabs
                .iter()
                .flat_map(|tab| tab.panes.iter())
                .any(|pane| {
                    pane.status == "connected" && pane.host_id.as_deref() == Some(host.id.as_str())
                });
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .p(px(8.0))
                    .pl(px(9.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(crate::anim::lerp_color(
                        theme.panel,
                        theme.border,
                        self.hover.value(&format!("picker:{}", host.id)),
                    ))
                    .bg(crate::anim::lerp_color(
                        theme.panel,
                        theme.panel_2,
                        self.hover.value(&format!("picker:{}", host.id)),
                    ))
                    .state(ElementId::Name(format!("picker-row-{}", host.id).into()))
                    .on_hover({
                        let hover = self.hover.clone();
                        let key = format!("picker:{}", host.id);
                        move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
                    })
                    .child(
                        div()
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .bg(theme::mix(color, theme.bg, 0.15))
                            .child(icon(
                                if host.protocol == "telnet" {
                                    ic::NETWORK
                                } else {
                                    ic::TERMINAL
                                },
                                15.0,
                                color,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(host.label.clone())
                                    .when(host.favorite, |element| {
                                        element.child(icon(ic::STAR_FILLED, 10.0, theme.warning))
                                    }),
                            )
                            .child(
                                div()
                                    .font_family(mono)
                                    .text_size(px(10.0))
                                    .text_color(theme.muted)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(host.address_text()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(9.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.accent_text)
                                    .child(protocol_head(&host.protocol)),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(theme.muted_2)
                                    .child(format_relative(host.last_connected_at)),
                            ),
                    )
                    .child(icon(
                        ic::PLAY_FILLED,
                        14.0,
                        if connected {
                            theme.success
                        } else {
                            theme.muted_2
                        },
                    ))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        if let Some(host) = root.store.host(&host.id).cloned() {
                            root.open_host(&host, cx);
                        }
                    })),
            );
        }
        let footer = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .px(px(18.0))
            .pb(px(17.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(30.0))
                    .px(px(11.0))
                    .rounded(px(6.0))
                    .bg(theme.panel_2)
                    .border_1()
                    .border_color(theme.border)
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_soft)
                    .hover(move |style| style.bg(theme.panel_3))
                    .child(icon(ic::SERVER, 14.0, theme.text_soft))
                    .child("Cadastrar novo host")
                    .state("picker-new-host")
                    .on_click(cx.listener(|root, _event, _window, cx| {
                        root.open_host_form(None, cx);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(30.0))
                    .px(px(11.0))
                    .rounded(px(6.0))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.accent_text)
                    .child(icon(ic::ZAP, 14.0, theme.accent_text))
                    .child("Conexão rápida")
                    .state("picker-quick")
                    .on_click(cx.listener(|root, _event, _window, cx| {
                        root.open_quick(cx);
                        cx.notify();
                    })),
            );
        div()
            .flex()
            .flex_col()
            .child(header)
            .child(list)
            .child(footer)
    }

    fn render_settings(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font(&self.store.state.settings.font_family);
        let header = self.modal_header(
            theme,
            ic::PALETTE,
            "Configurações",
            "Aparência, terminal e cofre local.",
            cx,
        );
        // `.theme-grid`: três colunas (quatro linhas com os doze temas); a
        // amostra de destaque usa a cor escolhida, como no original.
        let accent = theme.accent;
        let mut cards = div().flex().flex_col().gap(px(7.0)).w_full();
        for chunk in ThemeName::ALL.chunks(3) {
            let mut row = div().flex().gap(px(7.0)).w_full();
            for name in chunk {
                let name = *name;
                let preview = name.preview();
                let active = self.store.state.settings.theme == name.id();
                let hover_key = format!("theme-card:{}", name.id());
                let hovered = self.hover.value(&hover_key);
                let preview_bar = div()
                    .relative()
                    .h(px(54.0))
                    .w_full()
                    .mb(px(4.0))
                    .rounded(px(5.0))
                    .overflow_hidden()
                    .border_1()
                    .border_color(theme::alpha(theme::hex(0xffffff), 0.06))
                    .bg(preview[0])
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(67.0))
                            .opacity(0.9)
                            .bg(preview[1]),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(9.0))
                            .top(px(9.0))
                            .w(px(12.0))
                            .h(px(12.0))
                            .rounded(px(3.0))
                            .bg(accent),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(85.0))
                            .top(px(15.0))
                            .w(px(76.0))
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .bg(theme::mix(accent, preview[0], 0.65)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(85.0))
                            .top(px(26.0))
                            .w(px(49.0))
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .bg(theme::mix(theme.text, preview[0], 0.18)),
                    );
                let card = div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .p(px(7.0))
                    .flex_1()
                    .rounded(px(8.0))
                    .bg(crate::anim::lerp_color(
                        theme.panel_2,
                        theme.panel_3,
                        hovered,
                    ))
                    .border_1()
                    .border_color(crate::anim::lerp_color(
                        if active { theme.accent } else { theme.border },
                        if active {
                            theme.accent
                        } else {
                            theme.border_strong
                        },
                        hovered,
                    ))
                    .when(active, |element| element.border_2())
                    .state(ElementId::Name(format!("theme-card-{}", name.id()).into()))
                    .on_hover({
                        let hover = self.hover.clone();
                        let key = hover_key.clone();
                        move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
                    })
                    .child(preview_bar)
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_soft)
                            .child(name.label()),
                    )
                    .child(
                        div()
                            .text_size(px(8.5))
                            .text_color(theme.muted_2)
                            .child(name.description()),
                    );
                let id = name.id().to_string();
                row = row.child(card.on_click(cx.listener(move |root, _event, _window, cx| {
                    root.store.state.settings.theme = id.clone();
                    root.store.save();
                    root.apply_settings();
                    cx.notify();
                })));
            }
            cards = cards.child(row);
        }
        // `.accent-picker`: as 22 predefinições, o código atual e a cor
        // personalizada (o seletor de cor do sistema).
        let default_accent = theme::parse_hex(theme::DEFAULT_ACCENT).unwrap_or(accent);
        let mut swatches = div().flex().flex_col().gap(px(6.0));
        let all: Vec<usize> = (0..theme::ACCENT_COLORS.len()).collect();
        for chunk in all.chunks(11) {
            let mut row = div().flex().gap(px(6.0));
            for index in chunk {
                let (name, value) = theme::ACCENT_COLORS[*index];
                let color = theme::hex(value);
                let selected = theme::to_hex(color) == theme::to_hex(accent);
                let key = format!("accent:{name}");
                let t = self.hover.value(&key);
                let hover = self.hover.clone();
                let pick = theme::to_hex(color);
                let mut swatch = div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_none()
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded(px(7.0))
                    .bg(color)
                    .border_1()
                    .border_color(theme::alpha(theme.text, 0.12))
                    .top(px(-1.0 * t))
                    .state(ElementId::Name(key.clone().into()))
                    .on_hover(move |on: &bool, _window, _cx| hover.set(key.clone(), *on))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        root.store.state.settings.accent = pick.clone();
                        root.store.save();
                        root.apply_settings();
                        cx.notify();
                    }));
                if selected {
                    swatch = swatch.child(
                        div()
                            .w(px(5.0))
                            .h(px(5.0))
                            .rounded(px(3.0))
                            .bg(theme::hex(0xffffff)),
                    );
                }
                row = row.child(swatch);
            }
            swatches = swatches.child(row);
        }

        let accent_swatch = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(46.0))
            .h(px(30.0))
            .rounded(px(6.0))
            .bg(theme.panel_2)
            .border_1()
            .border_color(theme.border)
            .state("accent-input")
            .child(
                div()
                    .w(px(30.0))
                    .h(px(18.0))
                    .rounded(px(4.0))
                    .bg(accent)
                    .border_1()
                    .border_color(theme.border_strong),
            )
            .on_click(cx.listener(|root, _event, _window, cx| {
                let current = theme::to_hex(root.theme.accent);
                root.open_color(crate::dialogs::ColorTarget::Accent, 0, current, cx);
            }));
        let default_ready = theme::to_hex(accent) != theme::to_hex(default_accent);
        let accent_picker = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(10.0))
            .px(px(11.0))
            .rounded(px(9.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.panel_2)
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(14.0))
                    .child(label_column(
                        theme,
                        "Cor de destaque",
                        "Botões, seleção e detalhes. Escolha uma predefinição ou use a cor personalizada.",
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .flex_none()
                            .px(px(7.0))
                            .py(px(4.0))
                            .rounded(px(999.0))
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.panel)
                            .font_family(mono)
                            .text_size(px(8.5))
                            .text_color(theme.muted)
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded(px(5.0))
                                    .bg(accent),
                            )
                            .child(theme::to_hex(accent).to_uppercase()),
                    ),
            )
            .child(swatches)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .pt(px(9.0))
                    .border_t_1()
                    .border_color(theme.border)
                    .child(label_column(
                        theme,
                        "Cor personalizada",
                        "Use o seletor para escolher qualquer cor.",
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(accent_swatch)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(px(7.0))
                                    .bg(theme.panel)
                                    .border_1()
                                    .border_color(theme.border)
                                    .opacity(if default_ready { 1.0 } else { 0.45 })
                                    .child(icon(
                                        ic::ROTATE_CCW,
                                        14.0,
                                        if default_ready {
                                            theme.text_soft
                                        } else {
                                            theme.muted_2
                                        },
                                    ))
                                    .state("accent-reset")
                                    .on_click(cx.listener(|root, _event, _window, cx| {
                                        root.store.state.settings.accent =
                                            theme::DEFAULT_ACCENT.to_string();
                                        root.store.save();
                                        root.apply_settings();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );

        let size_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .min_h(px(38.0))
            .child(label_column(
                theme,
                "Tamanho da fonte",
                "Altura de linha 1.15, como no original.",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(6.0))
                            .bg(crate::anim::lerp_color(
                                theme.panel_3,
                                theme.border,
                                self.hover.value("icon:font-smaller"),
                            ))
                            .text_color(theme.text)
                            .child("−")
                            .state("icon:font-smaller")
                            .on_hover({
                                let hover = self.hover.clone();
                                move |on: &bool, _window, _cx| hover.set("icon:font-smaller", *on)
                            })
                            .on_click(cx.listener(|root, _event, _window, cx| {
                                let size = (root.store.state.settings.font_size - 1.0).max(9.0);
                                root.store.state.settings.font_size = size;
                                root.store.save();
                                root.apply_settings();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(44.0))
                            .h(px(28.0))
                            .rounded(px(6.0))
                            .bg(theme.panel_2)
                            .font_family(mono)
                            .text_size(px(10.5))
                            .child(format!("{:.0}px", self.store.state.settings.font_size)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(6.0))
                            .bg(crate::anim::lerp_color(
                                theme.panel_3,
                                theme.border,
                                self.hover.value("icon:font-larger"),
                            ))
                            .text_color(theme.text)
                            .child("+")
                            .state("icon:font-larger")
                            .on_hover({
                                let hover = self.hover.clone();
                                move |on: &bool, _window, _cx| hover.set("icon:font-larger", *on)
                            })
                            .on_click(cx.listener(|root, _event, _window, cx| {
                                let size = (root.store.state.settings.font_size + 1.0).min(24.0);
                                root.store.state.settings.font_size = size;
                                root.store.save();
                                root.apply_settings();
                                cx.notify();
                            })),
                    ),
            );

        let cursor_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .min_h(px(38.0))
            .child(label_column(theme, "Cursor", "Barra, bloco ou sublinhado."))
            .child(
                div()
                    .flex()
                    .gap(px(2.0))
                    .p(px(3.0))
                    .rounded(px(7.0))
                    .bg(theme.panel_2)
                    .border_1()
                    .border_color(theme.border)
                    .child(segment(
                        self,
                        theme,
                        "Barra",
                        self.store.state.settings.cursor_style == "bar",
                        "cursor-bar",
                        cx,
                    ))
                    .child(segment(
                        self,
                        theme,
                        "Bloco",
                        self.store.state.settings.cursor_style == "block",
                        "cursor-block",
                        cx,
                    ))
                    .child(segment(
                        self,
                        theme,
                        "Sublinhado",
                        self.store.state.settings.cursor_style == "underline",
                        "cursor-underline",
                        cx,
                    )),
            );

        let data_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .p(px(9.0))
            .px(px(10.0))
            .rounded(px(7.0))
            .bg(theme.panel_2)
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(8.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.muted_2)
                            .child("PASTA DE DADOS"),
                    )
                    .child(
                        div()
                            .font_family(mono)
                            .text_size(px(9.0))
                            .text_color(theme.muted)
                            .child(self.store.dir.to_string_lossy().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .text_size(px(10.0))
                    .text_color(theme.muted_2)
                    .child(icon(ic::LOCK, 13.0, theme.success))
                    .child("Cofre criptografado"),
            );

        // `.modal`: cabeçalho fixo e corpo com `overflow-y: auto`/`min-height: 0`,
        // para a janela baixa rolar as configurações em vez de cortá-las.
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .w_full()
            .max_w(px(720.0))
            .child(div().flex_none().child(header))
            .child(
                div()
                    .id("settings-scroll")
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .px(px(18.0))
                    .pb(px(17.0))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .pb(px(17.0))
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap(px(9.0))
                                    .child(icon(ic::PALETTE, 15.0, theme.accent_text))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .child("Aparência"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(9.5))
                                                    .text_color(theme.muted_2)
                                                    .child(format!(
                                                        "{} temas e {} cores de destaque — {} combinações.",
                                                        ThemeName::ALL.len(),
                                                        theme::ACCENT_COLORS.len(),
                                                        ThemeName::ALL.len()
                                                            * theme::ACCENT_COLORS.len()
                                                    )),
                                            ),
                                    ),
                            )
                            .child(cards)
                            .child(accent_picker)
                            .child(size_row)
                            .child(cursor_row)
                            .child(self.render_terminal_colors(theme, cx))
                            .child(data_row),
                    ),
            )
    }
}

impl Root {
    /// Linhas "Cores do terminal" (fundo, texto, seleção e texto selecionado).
    /// O campo abre o seletor de cor; o botão ↺ volta à cor do tema.
    fn render_terminal_colors(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let settings = &self.store.state.settings;
        let globals = [
            theme.terminal_bg,
            theme.terminal_foreground(),
            theme.terminal_selection_override.unwrap_or(theme::alpha(
                theme.accent,
                if theme.is_light { 0.24 } else { 0.32 },
            )),
            theme
                .terminal_selection_text_override
                .unwrap_or(theme.terminal_fg),
        ];
        let custom: [Option<&String>; 4] = [
            settings.terminal_background.as_ref(),
            settings.terminal_foreground.as_ref(),
            settings.terminal_selection.as_ref(),
            settings.terminal_selection_text.as_ref(),
        ];
        let mut section = div().flex().flex_col().gap(px(4.0)).pt(px(6.0)).pb(px(4.0));
        // prévia do terminal com as cores escolhidas
        section = section.child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .px(px(11.0))
                .py(px(8.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(theme.border)
                .bg(theme.terminal_bg)
                .font_family(theme::mono_font(&settings.font_family))
                .text_size(px(11.0))
                .text_color(theme.terminal_foreground())
                .child("demo@avelog:~$ echo \"Avelog\"")
                .child(
                    div()
                        .px(px(3.0))
                        .rounded(px(2.0))
                        .bg(theme.terminal_selection_override.unwrap_or(theme::alpha(
                            theme.accent,
                            if theme.is_light { 0.24 } else { 0.32 },
                        )))
                        .text_color(
                            theme
                                .terminal_selection_text_override
                                .unwrap_or(theme.terminal_fg),
                        )
                        .child("texto selecionado"),
                ),
        );
        for index in 0..4 {
            section = section.child(crate::dialogs::color_row(
                self,
                theme,
                cx,
                index,
                globals[index],
                custom[index],
                crate::dialogs::ColorTarget::Setting(index),
                true,
            ));
        }
        section
    }
}

/// Rótulo + dica de uma linha de Configurações (`.settings-row-label`).
fn label_column(theme: &Theme, label: &str, hint: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .min_w_0()
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_soft)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(9.5))
                .text_color(theme.muted_2)
                .child(hint.to_string()),
        )
}

fn segment(
    root: &Root,
    theme: &Theme,
    label: &str,
    active: bool,
    id: &'static str,
    cx: &mut Context<Root>,
) -> impl IntoElement {
    let value = match id {
        "cursor-bar" => "bar",
        "cursor-block" => "block",
        _ => "underline",
    };
    let key = format!("seg-{id}");
    let t = root.hover.value(&key);
    let hover = root.hover.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.0))
        .px(px(9.0))
        .rounded(px(5.0))
        .bg(if active {
            theme.panel_3
        } else {
            theme::alpha(theme.panel_3, t)
        })
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if active {
            theme.text
        } else {
            crate::anim::lerp_color(theme.muted, theme.text_soft, t)
        })
        .child(label.to_string())
        .state(ElementId::Name(key.clone().into()))
        .on_hover({
            let key = key.clone();
            move |on: &bool, _window, _cx| hover.set(key.clone(), *on)
        })
        .on_click(cx.listener(move |root, _event, _window, cx| {
            root.store.state.settings.cursor_style = value.to_string();
            root.store.save();
            root.apply_settings();
            cx.notify();
        }))
}
