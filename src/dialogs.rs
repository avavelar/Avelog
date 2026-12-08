//! Modais do Avelog: host, conexão rápida, confirmação, senha, chave de host,
//! chaves SSH, snippets e grupos — os mesmos campos e medidas da versão anterior.

use crate::app::{Root, StatefulExt};
use crate::icons as ic;
use crate::icons::icon;
use crate::input::TextInput;
use crate::net;
use crate::store::{self, Group, Host, Snippet, SshKeyInfo};
use crate::theme::{self, Theme};
use gpui::prelude::*;
use gpui::*;

pub enum Dialog {
    Host(Box<HostForm>),
    Quick(QuickForm),
    Keys,
    KeyForm(KeyForm),
    Snippets,
    SnippetForm(SnippetForm),
    Group(GroupForm),
    Confirm(ConfirmState),
    Password(PasswordForm),
    HostKey(HostKeyForm),
    /// Seletor de cor de Configurações e do editor de host.
    Color(ColorForm),
}

/// De quem é a cor que o seletor está escolhendo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ColorTarget {
    /// Cor de destaque do app (Configurações).
    Accent,
    /// Cor do terminal em Configurações (`TERM_COLOR_KEYS`).
    Setting(usize),
    /// Cor do terminal do host em edição (`HostForm::term_colors`).
    Host(usize),
}

pub struct ColorForm {
    pub target: ColorTarget,
    pub title: &'static str,
    pub current: String,
    pub input: Entity<TextInput>,
    /// Diálogo que volta ao aplicar (o editor de host); `None` deixa as
    /// Configurações, que continuam abertas embaixo.
    pub return_to: Option<Box<Dialog>>,
    pub error: Option<String>,
}

pub struct HostForm {
    pub edit_id: Option<String>,
    pub label: Entity<TextInput>,
    pub address: Entity<TextInput>,
    pub port: Entity<TextInput>,
    pub username: Entity<TextInput>,
    pub password: Entity<TextInput>,
    pub protocol: String,
    pub auth: String,
    pub group_id: Option<String>,
    pub color: String,
    pub favorite: bool,
    /// Cores próprias do terminal: fundo, texto, seleção e texto selecionado.
    pub term_colors: [Option<String>; 4],
    pub error: Option<String>,
}

pub struct QuickForm {
    pub address: Entity<TextInput>,
    pub username: Entity<TextInput>,
    pub password: Entity<TextInput>,
    pub protocol: String,
    pub error: Option<String>,
}

pub struct KeyForm {
    pub name: Entity<TextInput>,
    pub private_key: Entity<TextInput>,
    pub passphrase: Entity<TextInput>,
    pub error: Option<String>,
}

pub struct SnippetForm {
    pub edit_id: Option<String>,
    pub name: Entity<TextInput>,
    pub command: Entity<TextInput>,
}

pub struct GroupForm {
    pub edit_id: Option<String>,
    pub name: Entity<TextInput>,
    pub color: String,
}

pub type ConfirmAction = Box<dyn FnOnce(&mut Root)>;

pub struct ConfirmState {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: Option<ConfirmAction>,
}

pub struct PasswordForm {
    pub host_id: String,
    pub label: String,
    pub address: String,
    pub input: Entity<TextInput>,
    pub error: Option<String>,
}

pub struct HostKeyForm {
    pub host: String,
    pub port: u16,
    pub algorithm: String,
    pub fingerprint: String,
    pub changed: bool,
    pub previous: Option<String>,
    pub host_id: Option<String>,
    pub respond: Option<std::sync::mpsc::Sender<bool>>,
}

pub const HOST_COLORS: [&str; 8] = [
    "#8b7cff", "#4f8cff", "#2dd4bf", "#3ddc97", "#ffa94d", "#ff6b8a", "#c792ea", "#8d97ab",
];

/// Chaves de `set_terminal_color` e os rótulos das quatro cores.
pub const TERM_COLOR_KEYS: [&str; 4] = ["term-bg", "term-fg", "term-sel", "term-seltext"];

/// Título e dica de cada cor do terminal (`TERMINAL_COLOR_ROWS` no original).
pub const TERM_COLOR_ROWS: [(&str, &str); 4] = [
    ("Fundo do terminal", "Fundo das sessões"),
    ("Cor do texto", "Cor padrão da fonte"),
    ("Fundo da seleção", "Destaque do texto selecionado"),
    ("Texto selecionado", "Cor da fonte dentro da seleção"),
];

/// Uma linha "Cores do terminal" (`.host-color-row`): rótulo com a dica do
/// original, campo de cor e botão de voltar à cor global.
#[allow(clippy::too_many_arguments)]
pub(crate) fn color_row(
    root: &Root,
    theme: &Theme,
    cx: &mut Context<Root>,
    index: usize,
    current: Hsla,
    custom: Option<&String>,
    target: ColorTarget,
    settings: bool,
) -> Div {
    let custom_value = custom.cloned();
    let (title, base_hint) = TERM_COLOR_ROWS[index];
    let hint = if settings || custom_value.is_some() {
        base_hint.to_string()
    } else {
        format!("Usando a cor global ({}).", theme::to_hex(current))
    };
    let reset_key = format!("color-reset:{index}");
    let t = root.hover.value(&reset_key);
    let hover = root.hover.clone();
    let swatch_bg = custom_value
        .as_deref()
        .and_then(theme::parse_hex)
        .unwrap_or(current);
    let pick = format!("#{}", theme::to_hex(current).trim_start_matches('#'));
    let enabled = custom_value.is_some();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .min_h(px(38.0))
        .child(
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
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(theme.muted_2)
                        .child(hint),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_none()
                .child(
                    div()
                        .w(px(46.0))
                        .h(px(30.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .bg(theme.panel_2)
                        .border_1()
                        .border_color(theme.border)
                        .state(ElementId::Name(format!("color-input:{index}").into()))
                        .child(
                            div()
                                .w(px(30.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .bg(swatch_bg)
                                .border_1()
                                .border_color(theme.border_strong),
                        )
                        .on_click(cx.listener(move |root, _event, _window, cx| {
                            root.open_color(target, index, pick.clone(), cx);
                        })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(30.0))
                        .h(px(30.0))
                        .rounded(px(7.0))
                        .bg(theme::alpha(theme.panel_2, t))
                        .child(icon(
                            ic::ROTATE_CCW,
                            14.0,
                            if enabled {
                                theme.text_soft
                            } else {
                                theme::alpha(theme.muted_2, 0.5)
                            },
                        ))
                        .state(ElementId::Name(reset_key.clone().into()))
                        .on_hover(move |on: &bool, _window, _cx| hover.set(reset_key.clone(), *on))
                        .on_click(cx.listener(move |root, _event, _window, cx| {
                            root.clear_color(target, index);
                            cx.notify();
                        })),
                ),
        )
}

fn text(
    cx: &mut Context<Root>,
    theme: &Theme,
    placeholder: &str,
    value: &str,
) -> Entity<TextInput> {
    let theme = theme.clone();
    let value = value.to_string();
    let placeholder = placeholder.to_string();
    cx.new(move |cx| {
        let mut input = TextInput::new(cx, &theme, &placeholder);
        input.set_text(value);
        input
    })
}

fn secret(
    cx: &mut Context<Root>,
    theme: &Theme,
    placeholder: &str,
    value: &str,
) -> Entity<TextInput> {
    let theme = theme.clone();
    let value = value.to_string();
    let placeholder = placeholder.to_string();
    cx.new(move |cx| {
        let mut input = TextInput::new(cx, &theme, &placeholder).password();
        input.set_text(value);
        input
    })
}

fn mono_input(
    cx: &mut Context<Root>,
    theme: &Theme,
    placeholder: &str,
    value: &str,
) -> Entity<TextInput> {
    let theme = theme.clone();
    let value = value.to_string();
    let placeholder = placeholder.to_string();
    cx.new(move |cx| {
        let mut input = TextInput::new(cx, &theme, &placeholder).mono();
        input.set_text(value);
        input
    })
}

pub(crate) fn button(
    theme: &Theme,
    key: &'static str,
    hover: crate::anim::Hover,
    label: &str,
    primary: bool,
    danger: bool,
) -> Stateful<Div> {
    let t = hover.value(key);
    let hover2 = hover.clone();
    let (bg, hot, color) = if danger && primary {
        (
            theme.danger,
            theme::mix(theme.danger, theme::hex(0xffffff), 0.12),
            theme::hex(0xffffff),
        )
    } else if danger {
        (
            theme::alpha(theme.danger, 0.1),
            theme.danger_soft,
            theme.danger,
        )
    } else if primary {
        (
            theme.accent,
            theme::mix(theme.accent, theme::hex(0xffffff), 0.08),
            theme.accent_contrast,
        )
    } else {
        (theme.panel_2, theme.panel_3, theme.text_soft)
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .h(px(34.0))
        .px(px(14.0))
        .rounded(px(7.0))
        .bg(crate::anim::lerp_color(bg, hot, t))
        .border_1()
        .border_color(if primary {
            crate::anim::lerp_color(theme.accent_border, theme.accent, t)
        } else {
            theme.border
        })
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(label.to_string())
        .state(ElementId::Name(key.into()))
        .on_hover(move |on: &bool, _window, _cx| hover2.set(key, *on))
}

fn close_button(theme: &Theme, root: &Root) -> Stateful<Div> {
    let t = root.hover.value("dialog-close");
    let hover = root.hover.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(30.0))
        .h(px(30.0))
        .rounded(px(7.0))
        .bg(theme::alpha(theme.panel_2, t))
        .child(icon(ic::X, 16.0, theme.muted))
        .state("dialog-close")
        .on_hover(move |on: &bool, _window, _cx| hover.set("dialog-close", *on))
}

fn field_el(theme: &Theme, label: &str, element: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .min_w_0()
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_soft)
                .child(label.to_string()),
        )
        .child(element)
}

fn field(theme: &Theme, label: &str, input: Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .min_w_0()
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_soft)
                .child(label.to_string()),
        )
        .child(input)
}

fn block(children: impl IntoElement) -> Stateful<Div> {
    div()
        .id("dialog-body")
        .flex()
        .flex_col()
        .gap(px(13.0))
        .px(px(18.0))
        .pb(px(17.0))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(children)
}

fn hint(theme: &Theme, text: &str) -> Div {
    div()
        .text_size(px(9.5))
        .text_color(theme.muted_2)
        .child(text.to_string())
}

fn error_box(theme: &Theme, error: Option<String>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(13.0))
        .when_some(error, |element, error| {
            element.child(
                div()
                    .p(px(8.0))
                    .px(px(10.0))
                    .rounded(px(6.0))
                    .bg(theme.danger_soft)
                    .border_1()
                    .border_color(theme::alpha(theme.danger, 0.35))
                    .text_size(px(10.5))
                    .text_color(theme.danger)
                    .child(error),
            )
        })
}

impl Root {
    pub fn close_dialog(&mut self) {
        self.dialog_target = 0.0;
    }

    /// Motivo para bloquear uma gravação no cofre. Em modo somente leitura,
    /// nada é persistido: os modais precisam avisar em vez de dizer "salvo".
    pub(crate) fn read_only_block(&self) -> Option<String> {
        self.store
            .read_only_reason()
            .map(|reason| format!("O cofre está em modo somente leitura. {reason}"))
    }

    pub fn open_host_form(&mut self, host: Option<&Host>, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let host = host.cloned();
        let value = |text: Option<String>| text.unwrap_or_default();
        let form = HostForm {
            edit_id: host.as_ref().map(|host| host.id.clone()),
            label: text(
                cx,
                &theme,
                "Meu servidor",
                &value(host.as_ref().map(|host| host.label.clone())),
            ),
            address: text(
                cx,
                &theme,
                "192.168.0.10",
                &value(host.as_ref().map(|host| host.address.clone())),
            ),
            port: text(
                cx,
                &theme,
                "22",
                &host
                    .as_ref()
                    .map(|host| host.port.to_string())
                    .unwrap_or_else(|| "22".into()),
            ),
            username: text(
                cx,
                &theme,
                "root",
                &value(host.as_ref().map(|host| host.username.clone())),
            ),
            password: secret(
                cx,
                &theme,
                "Deixe vazio para pedir ao conectar",
                &host
                    .as_ref()
                    .and_then(|host| store::host_password(&self.store, &host.id))
                    .unwrap_or_default(),
            ),
            protocol: host
                .as_ref()
                .map(|host| host.protocol.clone())
                .unwrap_or_else(|| "ssh".into()),
            auth: host
                .as_ref()
                .map(|host| host.auth_method.clone())
                .unwrap_or_else(|| "auto".into()),
            group_id: host.as_ref().and_then(|host| host.group_id.clone()),
            color: host
                .as_ref()
                .map(|host| host.color.clone())
                .unwrap_or_else(|| HOST_COLORS[0].to_string()),
            favorite: host.as_ref().map(|host| host.favorite).unwrap_or(false),
            term_colors: [
                host.as_ref()
                    .and_then(|host| host.terminal_background.clone()),
                host.as_ref()
                    .and_then(|host| host.terminal_foreground.clone()),
                host.as_ref()
                    .and_then(|host| host.terminal_selection.clone()),
                host.as_ref()
                    .and_then(|host| host.terminal_selection_text.clone()),
            ],
            error: None,
        };
        self.dialog = Some(Dialog::Host(Box::new(form)));
        self.dialog_target = 1.0;
        cx.notify();
    }

    /// Cores do terminal em vigor (as globais), na ordem das linhas.
    fn terminal_colors(&self) -> [Hsla; 4] {
        let accent = self.theme.accent;
        [
            self.theme.terminal_bg,
            self.theme.terminal_foreground(),
            self.theme
                .terminal_selection_override
                .unwrap_or(theme::alpha(
                    accent,
                    if self.theme.is_light { 0.24 } else { 0.32 },
                )),
            self.theme
                .terminal_selection_text_override
                .unwrap_or(self.theme.terminal_fg),
        ]
    }

    /// Abre o seletor de cor (`<input type="color">` do original). No editor de
    /// host ele guarda o formulário para voltar; em Configurações o modal fica
    /// aberto atrás.
    pub fn open_color(
        &mut self,
        target: ColorTarget,
        index: usize,
        current: String,
        cx: &mut Context<Self>,
    ) {
        let theme = self.theme.clone();
        let (title, return_to) = match target {
            ColorTarget::Host(_) => (TERM_COLOR_ROWS[index].0, self.dialog.take().map(Box::new)),
            ColorTarget::Setting(_) => (TERM_COLOR_ROWS[index].0, None),
            ColorTarget::Accent => ("Cor de destaque", None),
        };
        let input = mono_input(cx, &theme, "#8b7cff", &current);
        self.dialog = Some(Dialog::Color(ColorForm {
            target,
            title,
            current,
            input,
            return_to,
            error: None,
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    /// Aplica a cor escolhida e volta ao diálogo anterior.
    pub fn apply_color(&mut self, color: String, cx: &mut Context<Self>) {
        let Some(Dialog::Color(form)) = self.dialog.take() else {
            return;
        };
        match form.target {
            ColorTarget::Accent => {
                self.store.state.settings.accent = color;
                self.store.save();
                self.apply_settings();
            }
            ColorTarget::Setting(index) => {
                let key = TERM_COLOR_KEYS[index];
                self.set_terminal_color(key, Some(color));
            }
            ColorTarget::Host(index) => {
                self.dialog = form.return_to.map(|dialog| *dialog);
                if let Some(Dialog::Host(host)) = &mut self.dialog {
                    host.term_colors[index] = Some(color);
                }
                self.dialog_target = 1.0;
                cx.notify();
                return;
            }
        }
        self.dialog = None;
        self.dialog_target = 0.0;
        cx.notify();
    }

    /// "Aplicar" do seletor: usa o hexadecimal digitado.
    pub fn apply_color_input(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Color(form)) = &self.dialog else {
            return;
        };
        let text = form.input.read(cx).text().trim().to_string();
        match theme::parse_hex(&text) {
            Some(color) => self.apply_color(theme::to_hex(color), cx),
            None => {
                if let Some(Dialog::Color(form)) = &mut self.dialog {
                    form.error = Some("Informe a cor em hexadecimal, como #8b7cff.".into());
                }
                cx.notify();
            }
        }
    }

    pub fn cancel_color(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Color(form)) = self.dialog.take() else {
            return;
        };
        match form.return_to {
            Some(dialog) => {
                self.dialog = Some(*dialog);
                self.dialog_target = 1.0;
            }
            None => self.dialog_target = 0.0,
        }
        cx.notify();
    }

    /// Limpa a personalização: destaque padrão em Configurações ou cor global
    /// no host (salva junto com o formulário).
    pub fn clear_color(&mut self, target: ColorTarget, _index: usize) {
        match target {
            ColorTarget::Accent => {
                self.store.state.settings.accent = theme::DEFAULT_ACCENT.to_string();
                self.store.save();
                self.apply_settings();
            }
            ColorTarget::Setting(index) => {
                let key = TERM_COLOR_KEYS[index];
                self.set_terminal_color(key, None);
            }
            ColorTarget::Host(index) => {
                if let Some(Dialog::Host(form)) = &mut self.dialog {
                    form.term_colors[index] = None;
                }
            }
        }
    }

    fn render_color_form(&self, theme: &Theme, form: &ColorForm, cx: &mut Context<Self>) -> Div {
        let typed = form.input.read(cx).text().trim().to_string();
        let value = theme::parse_hex(&typed)
            .or_else(|| theme::parse_hex(&form.current))
            .unwrap_or(theme.accent);
        let value_hex = theme::to_hex(value);
        let mut grid = div().flex().flex_col().gap(px(4.0));
        for shade in 0..6u32 {
            let mut row = div().flex().gap(px(4.0));
            for hue in 0..12u32 {
                let color = theme::hsl(hue as f32 * 30.0, 0.62, 0.2 + shade as f32 * 0.14);
                let hex = theme::to_hex(color);
                let selected = hex == value_hex;
                let key = format!("pick:{hue}:{shade}");
                let t = self.hover.value(&key);
                let hover = self.hover.clone();
                let pick = hex.clone();
                row = row.child(
                    div()
                        .w(px(22.0))
                        .h(px(22.0))
                        .rounded(px(5.0))
                        .bg(color)
                        .border_1()
                        .border_color(if selected {
                            theme.text
                        } else {
                            theme::alpha(theme.text, 0.12)
                        })
                        .when(selected, |element| element.border_2())
                        .top(px(-t))
                        .state(ElementId::Name(key.clone().into()))
                        .on_hover(move |on: &bool, _window, _cx| hover.set(key.clone(), *on))
                        .on_click(cx.listener(move |root, _event, _window, cx| {
                            root.apply_color(pick.clone(), cx);
                        })),
                );
            }
            grid = grid.child(row);
        }

        let preview = div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(54.0))
            .w_full()
            .rounded(px(7.0))
            .border_1()
            .border_color(theme.border)
            .bg(value)
            .font_family(theme::mono_font(&self.store.state.settings.font_family))
            .text_size(px(12.0))
            .font_weight(FontWeight::BOLD)
            .text_color(theme::contrast_color(value))
            .child(value_hex.to_uppercase());

        let body = block(
            error_box(theme, form.error.clone())
                .child(grid)
                .child(preview)
                .child(field(theme, "Hexadecimal", form.input.clone()))
                .child(hint(
                    theme,
                    "Clique numa amostra ou digite o código para escolher qualquer cor.",
                )),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "color-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| root.cancel_color(cx))),
            )
            .child(
                button(
                    theme,
                    "color-apply",
                    self.hover.clone(),
                    "Aplicar",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| root.apply_color_input(cx))),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(theme, ic::PALETTE, "Escolher cor", form.title, cx))
            .child(body)
            .child(self.foot(theme, actions))
    }

    pub fn open_quick(&mut self, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let address = text(cx, &theme, "usuario@host:porta", "");
        let username = text(cx, &theme, "root", "");
        let password = secret(cx, &theme, "Senha", "");
        self.dialog = Some(Dialog::Quick(QuickForm {
            address,
            username,
            password,
            protocol: "ssh".into(),
            error: None,
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn open_confirm(
        &mut self,
        title: &str,
        message: &str,
        confirm_label: &str,
        danger: bool,
        action: impl FnOnce(&mut Root) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.dialog = Some(Dialog::Confirm(ConfirmState {
            title: title.to_string(),
            message: message.to_string(),
            confirm_label: confirm_label.to_string(),
            danger,
            action: Some(Box::new(action)),
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn open_password(&mut self, host_id: &str, cx: &mut Context<Self>) {
        let Some(host) = self.store.host(host_id).cloned() else {
            return;
        };
        let theme = self.theme.clone();
        let input = secret(cx, &theme, "Senha do host", "");
        self.dialog = Some(Dialog::Password(PasswordForm {
            host_id: host_id.to_string(),
            label: host.label.clone(),
            address: host.address_text(),
            input,
            error: None,
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn open_host_key(&mut self, event: net::HostKeyEvent) {
        self.dialog = Some(Dialog::HostKey(HostKeyForm {
            host: event.host,
            port: event.port,
            algorithm: event.algorithm,
            fingerprint: event.fingerprint,
            changed: event.changed,
            previous: event.previous,
            host_id: event.host_id,
            respond: Some(event.respond),
        }));
        self.dialog_target = 1.0;
    }

    pub fn open_keys(&mut self) {
        self.dialog = Some(Dialog::Keys);
        self.dialog_target = 1.0;
    }

    pub fn open_key_form(&mut self, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let name = text(cx, &theme, "Minha chave", "");
        let private_key = mono_input(cx, &theme, "-----BEGIN OPENSSH PRIVATE KEY-----", "");
        let passphrase = secret(cx, &theme, "Passphrase (opcional)", "");
        self.dialog = Some(Dialog::KeyForm(KeyForm {
            name,
            private_key,
            passphrase,
            error: None,
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn open_snippets(&mut self) {
        self.dialog = Some(Dialog::Snippets);
        self.dialog_target = 1.0;
    }

    pub fn open_snippet_form(&mut self, edit: Option<&Snippet>, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let name = text(
            cx,
            &theme,
            "Nome do snippet",
            edit.map(|item| item.name.clone())
                .unwrap_or_default()
                .as_str(),
        );
        let command = mono_input(
            cx,
            &theme,
            "comando",
            edit.map(|item| item.command.clone())
                .unwrap_or_default()
                .as_str(),
        );
        self.dialog = Some(Dialog::SnippetForm(SnippetForm {
            edit_id: edit.map(|item| item.id.clone()),
            name,
            command,
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn open_group_form(&mut self, edit: Option<&Group>, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let name = text(
            cx,
            &theme,
            "Servidores da empresa",
            edit.map(|item| item.name.clone())
                .unwrap_or_default()
                .as_str(),
        );
        self.dialog = Some(Dialog::Group(GroupForm {
            edit_id: edit.map(|item| item.id.clone()),
            name,
            color: edit
                .map(|item| item.color.clone())
                .unwrap_or_else(|| HOST_COLORS[0].to_string()),
        }));
        self.dialog_target = 1.0;
        cx.notify();
    }

    pub fn render_dialog(
        &self,
        theme: &Theme,
        cx: &mut Context<Self>,
        max_height: f32,
    ) -> Option<Div> {
        if self.dialog_anim <= 0.002 {
            return None;
        }
        let dialog = self.dialog.as_ref()?;
        let anim = crate::anim::ease_out(self.dialog_anim);
        let content = match dialog {
            Dialog::Host(form) => self.render_host_form(theme, form, cx),
            Dialog::Quick(form) => self.render_quick_form(theme, form, cx),
            Dialog::Keys => self.render_keys(theme, cx),
            Dialog::KeyForm(form) => self.render_key_form(theme, form, cx),
            Dialog::Snippets => self.render_snippets(theme, cx),
            Dialog::SnippetForm(form) => self.render_snippet_form(theme, form, cx),
            Dialog::Group(form) => self.render_group_form(theme, form, cx),
            Dialog::Confirm(state) => self.render_confirm(theme, state, cx),
            Dialog::Password(form) => self.render_password(theme, form, cx),
            Dialog::HostKey(form) => self.render_host_key(theme, form, cx),
            Dialog::Color(form) => self.render_color_form(theme, form, cx),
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
                    (if theme.is_light { 0.35 } else { 0.62 }) * self.dialog_anim,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .min_h_0()
                        .max_w(px(580.0))
                        .max_h(px(max_height.max(240.0)))
                        .rounded(px(13.0))
                        .bg(theme.panel)
                        .border_1()
                        .border_color(theme.border_strong)
                        .opacity(self.dialog_anim)
                        .top(px(8.0 * (1.0 - anim)))
                        .child(content),
                ),
        )
    }

    fn head(
        &self,
        theme: &Theme,
        glyph: &'static str,
        title: &str,
        subtitle: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let close = close_button(theme, self);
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
            .child(close.on_click(cx.listener(|root, _event, _window, cx| {
                root.close_dialog();
                cx.notify();
            })))
    }

    fn foot(&self, theme: &Theme, right: impl IntoElement) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .p(px(12.0))
            .px(px(18.0))
            .border_t_1()
            .border_color(theme.border)
            .bg(theme::mix(theme.panel_2, theme.panel, 0.55))
            .child(div().flex_1())
            .child(right)
    }

    fn render_host_form(&self, theme: &Theme, form: &HostForm, cx: &mut Context<Self>) -> Div {
        let title = if form.edit_id.is_some() {
            "Editar host"
        } else {
            "Novo host"
        };
        let mut chips = div().flex().items_center().gap(px(6.0)).flex_wrap();
        for color in HOST_COLORS {
            let value = color.to_string();
            let active = form.color == value;
            chips = chips.child(
                div()
                    .w(px(18.0))
                    .h(px(18.0))
                    .rounded(px(9.0))
                    .bg(theme::parse_hex(color).unwrap_or(theme.accent))
                    .when(active, |element| {
                        element.border_2().border_color(theme.panel)
                    })
                    .state(ElementId::Name(format!("color-{color}").into()))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        if let Some(Dialog::Host(form)) = &mut root.dialog {
                            form.color = value.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        let mut groups = div().flex().items_center().gap(px(4.0)).flex_wrap().child(
            div()
                .px(px(9.0))
                .h(px(26.0))
                .rounded(px(5.0))
                .when(form.group_id.is_none(), |element| element.bg(theme.panel_3))
                .text_size(px(10.5))
                .text_color(if form.group_id.is_none() {
                    theme.text
                } else {
                    theme.muted
                })
                .child("Sem grupo")
                .state("group-none")
                .on_click(cx.listener(|root, _event, _window, cx| {
                    if let Some(Dialog::Host(form)) = &mut root.dialog {
                        form.group_id = None;
                    }
                    cx.notify();
                })),
        );
        for group in self.store.state.groups.iter() {
            let id = group.id.clone();
            let active = form.group_id.as_deref() == Some(id.as_str());
            groups = groups.child(
                div()
                    .px(px(9.0))
                    .h(px(26.0))
                    .rounded(px(5.0))
                    .when(active, |element| element.bg(theme.panel_3))
                    .text_size(px(10.5))
                    .text_color(if active { theme.text } else { theme.muted })
                    .child(group.name.clone())
                    .state(ElementId::Name(format!("group-{}", group.id).into()))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        if let Some(Dialog::Host(form)) = &mut root.dialog {
                            form.group_id = Some(id.clone());
                        }
                        cx.notify();
                    })),
            );
        }

        // "Cores do terminal": mesmas quatro linhas do editor do original.
        let globals = self.terminal_colors();
        let mut color_section = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .pt(px(13.0))
            .border_t_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .text_size(px(10.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.accent_text)
                    .child(icon(ic::PALETTE, 15.0, theme.accent_text))
                    .child("CORES DO TERMINAL"),
            )
            .child(hint(
                theme,
                "Defina cores próprias para este host. As cores sem personalização continuam vindo da configuração global.",
            ));
        for index in 0..4 {
            color_section = color_section.child(color_row(
                self,
                theme,
                cx,
                index,
                globals[index],
                form.term_colors[index].as_ref(),
                ColorTarget::Host(index),
                false,
            ));
        }

        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(field(theme, "Nome", form.label.clone()))
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .items_start()
                        .child(
                            div()
                                .flex_1()
                                .child(field(theme, "Endereço", form.address.clone())),
                        )
                        .child(div().w(px(92.0)).flex_none().child(field(
                            theme,
                            "Porta",
                            form.port.clone(),
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .items_start()
                        .child(
                            div()
                                .flex_1()
                                .child(field(theme, "Usuário", form.username.clone())),
                        )
                        .child(div().w(px(150.0)).flex_none().child(field_el(
                            theme,
                            "Protocolo",
                            segmented(theme, "proto", &["ssh", "telnet"], &form.protocol, cx),
                        ))),
                )
                .child(field_el(
                    theme,
                    "Autenticação",
                    segmented(
                        theme,
                        "auth",
                        &["auto", "password", "key", "agent"],
                        &form.auth,
                        cx,
                    ),
                ))
                .child(field(theme, "Senha (opcional)", form.password.clone()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_soft)
                                .child("Grupo"),
                        )
                        .child(groups),
                )
                .child(chips)
                .child(color_section),
        );
        let body = block(error_box(theme, form.error.clone()).child(body));

        let mut actions = div().flex().items_center().gap(px(7.0));
        if form.edit_id.is_some() {
            actions = actions.child(
                button(
                    theme,
                    "host-delete",
                    self.hover.clone(),
                    "Excluir",
                    false,
                    true,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    if let Some(message) = root.read_only_block() {
                        root.toast("error", "Cofre em modo somente leitura", Some(message));
                        cx.notify();
                        return;
                    }
                    let Some(Dialog::Host(form)) = root.dialog.take() else {
                        return;
                    };
                    if let Some(id) = form.edit_id {
                        root.store.remove_host(&id);
                    }
                    root.toast(
                        "success",
                        "Host excluído",
                        Some(form.label.read(cx).text().to_string()),
                    );
                    root.close_dialog();
                    cx.notify();
                })),
            );
        }
        let actions = actions
            .child(
                button(
                    theme,
                    "host-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.close_dialog();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "host-save",
                    self.hover.clone(),
                    "Salvar host",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.save_host_form(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::SERVER,
                title,
                "SSH ou Telnet, com chave, agente ou senha.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn save_host_form(&mut self, cx: &mut Context<Self>) {
        if let Some(message) = self.read_only_block() {
            return self.host_error(cx, &message);
        }
        let Some(Dialog::Host(form)) = &self.dialog else {
            return;
        };
        let label = form.label.read(cx).text().trim().to_string();
        let address = form.address.read(cx).text().trim().to_string();
        let port_text = form.port.read(cx).text().trim().to_string();
        let protocol = form.protocol.clone();
        let fallback = if protocol == "telnet" { 23 } else { 22 };
        let port = if port_text.is_empty() {
            fallback
        } else {
            match port_text.parse::<u16>() {
                Ok(port) => port,
                Err(_) => return self.host_error(cx, "Porta inválida."),
            }
        };
        if address.is_empty() {
            return self.host_error(cx, "Informe o endereço do host.");
        }
        let username = form.username.read(cx).text().trim().to_string();
        let password = form.password.read(cx).text().to_string();
        let edit_id = form.edit_id.clone();
        let group_id = form.group_id.clone();
        let color = form.color.clone();
        let favorite = form.favorite;
        let auth = form.auth.clone();
        let term_colors = form.term_colors.clone();
        let mut host = edit_id
            .as_ref()
            .and_then(|id| self.store.host(id).cloned())
            .unwrap_or_else(|| Host::new(&address));
        host.label = if label.is_empty() {
            address.clone()
        } else {
            label
        };
        host.address = address;
        host.port = port;
        host.protocol = protocol;
        host.username = username;
        host.auth_method = auth;
        host.group_id = group_id;
        host.color = color;
        host.favorite = favorite;
        host.terminal_background = term_colors[0].clone();
        host.terminal_foreground = term_colors[1].clone();
        host.terminal_selection = term_colors[2].clone();
        host.terminal_selection_text = term_colors[3].clone();
        host.has_password = !password.is_empty();
        host.updated_at = store::now_ms();
        let id = host.id.clone();
        let name = host.label.clone();
        // O `state.json` é o marcador de commit: ao salvar uma senha, grave
        // primeiro o segredo; ao removê-la, atualize o estado primeiro.
        if password.is_empty() {
            self.store.upsert_host(host);
            self.store.set_secret(&format!("host:{id}"), None);
        } else {
            self.store.set_secret(&format!("host:{id}"), Some(password));
            self.store.upsert_host(host);
        }
        self.dialog = None;
        self.dialog_target = 0.0;
        self.toast(
            "success",
            if edit_id.is_some() {
                "Host atualizado"
            } else {
                "Host salvo"
            },
            Some(name),
        );
        cx.notify();
    }

    fn host_error(&mut self, cx: &mut Context<Self>, message: &str) {
        if let Some(Dialog::Host(form)) = &mut self.dialog {
            form.error = Some(message.to_string());
        }
        cx.notify();
    }

    fn render_quick_form(&self, theme: &Theme, form: &QuickForm, cx: &mut Context<Self>) -> Div {
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(field(theme, "Host", form.address.clone()))
                .child(hint(
                    theme,
                    "usuario@host:porta — usuário e porta são opcionais.",
                ))
                .child(field(theme, "Usuário", form.username.clone()))
                .child(field(theme, "Senha (opcional)", form.password.clone()))
                .child(segmented(
                    theme,
                    "quick",
                    &["ssh", "telnet"],
                    &form.protocol,
                    cx,
                ))
                .child(error_box(theme, form.error.clone())),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "quick-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.close_dialog();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "quick-connect",
                    self.hover.clone(),
                    "Conectar",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.connect_quick(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(theme, ic::ZAP, "Conexão rápida", "Sem salvar no cofre.", cx))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn connect_quick(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Quick(form)) = &self.dialog else {
            return;
        };
        let target = form.address.read(cx).text().trim().to_string();
        let protocol = form.protocol.clone();
        let user_field = form.username.read(cx).text().trim().to_string();
        let password = form.password.read(cx).text().to_string();
        if target.is_empty() {
            if let Some(Dialog::Quick(form)) = &mut self.dialog {
                form.error = Some("Informe o host.".into());
            }
            return cx.notify();
        }
        let (user, rest) = match target.split_once('@') {
            Some((user, rest)) => (user.to_string(), rest.to_string()),
            None => (String::new(), target),
        };
        let default_port = if protocol == "telnet" { 23 } else { 22 };
        let (address, port) = match rest.rsplit_once(':') {
            Some((address, port)) => (address.to_string(), port.parse().unwrap_or(default_port)),
            None => (rest, default_port),
        };
        let launch = crate::app::Launch {
            protocol,
            address,
            port,
            username: if user.is_empty() { user_field } else { user },
            password: if password.is_empty() {
                None
            } else {
                Some(password)
            },
        };
        self.dialog = None;
        self.dialog_target = 0.0;
        self.open_launch(launch, cx);
        cx.notify();
    }

    fn render_confirm(&self, theme: &Theme, state: &ConfirmState, cx: &mut Context<Self>) -> Div {
        let body = block(
            div()
                .text_size(px(12.0))
                .text_color(theme.muted)
                .child(state.message.clone()),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "confirm-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.close_dialog();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "confirm-ok",
                    self.hover.clone(),
                    &state.confirm_label,
                    true,
                    state.danger,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    if let Some(Dialog::Confirm(mut state)) = root.dialog.take() {
                        root.dialog_target = 0.0;
                        if let Some(action) = state.action.take() {
                            action(root);
                        }
                        cx.notify();
                    }
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::ALERT_TRIANGLE,
                &state.title,
                "Esta ação não pode ser desfeita.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn render_password(&self, theme: &Theme, form: &PasswordForm, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font("Cascadia Mono");
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_soft)
                                .child(form.label.clone()),
                        )
                        .child(
                            div()
                                .font_family(mono)
                                .text_size(px(9.5))
                                .text_color(theme.muted_2)
                                .child(form.address.clone()),
                        ),
                )
                .child(field(theme, "Senha", form.input.clone()))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .text_size(px(10.5))
                        .text_color(theme.muted)
                        .child(icon(ic::LOCK, 13.0, theme.success))
                        .child("Fica cifrada no cofre local."),
                )
                .child(error_box(theme, form.error.clone())),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "password-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.close_dialog();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "password-connect",
                    self.hover.clone(),
                    "Conectar",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.connect_with_password(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::KEY_ROUND,
                "Senha do host",
                "A senha não está salva no cofre.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn render_host_key(&self, theme: &Theme, form: &HostKeyForm, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font("Cascadia Mono");
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.muted)
                        .child(if form.changed {
                            "A chave do host mudou desde a última conexão. Confirme o fingerprint antes de aceitar."
                        } else {
                            "Primeira conexão com este host. Confirme o fingerprint antes de aceitar."
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(theme.panel_2)
                        .border_1()
                        .border_color(theme.border)
                        .child(
                            div()
                                .text_size(px(8.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.muted_2)
                                .child(format!("{}:{} · {}", form.host, form.port, form.algorithm)),
                        )
                        .child(
                            div()
                                .font_family(mono)
                                .text_size(px(10.0))
                                .text_color(theme.text_soft)
                                .child(form.fingerprint.clone()),
                        ),
                )
                .when_some(form.previous.clone(), |element, previous| {
                    element.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .p(px(8.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(theme.danger_soft)
                            .child(
                                div()
                                    .text_size(px(8.5))
                                    .text_color(theme.muted)
                                    .child("ANTES"),
                            )
                            .child(
                                div()
                                    .font_family(mono)
                                    .text_size(px(9.0))
                                    .text_color(theme.danger)
                                    .child(previous),
                            ),
                    )
                })
                .when(form.changed, |element| {
                    element.child(
                        div()
                            .p(px(10.0))
                            .px(px(11.0))
                            .rounded(px(7.0))
                            .bg(theme.warning_soft)
                            .border_1()
                            .border_color(theme::alpha(theme.warning, 0.35))
                            .text_size(px(9.5))
                            .text_color(theme.warning)
                            .child("Só aceite se você reconhece esta mudança."),
                    )
                }),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "hostkey-reject",
                    self.hover.clone(),
                    "Rejeitar",
                    false,
                    true,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.respond_host_key(false);
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "hostkey-accept",
                    self.hover.clone(),
                    "Aceitar e salvar",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.respond_host_key(true);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::SHIELD_ALERT,
                "Chave de host",
                "Verificação TOFU com SHA-256.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn respond_host_key(&mut self, accept: bool) {
        if let Some(Dialog::HostKey(form)) = self.dialog.take() {
            if accept
                && let Some(host_id) = form.host_id
                && let Some(mut host) = self.store.host(&host_id).cloned()
            {
                host.fingerprint = Some(form.fingerprint);
                self.store.upsert_host(host);
            }
            if let Some(respond) = form.respond {
                let _ = respond.send(accept);
            }
            if !accept {
                self.toast(
                    "error",
                    "Conexão recusada",
                    Some("A chave do host não foi aceita.".into()),
                );
            }
        }
        self.dialog_target = 0.0;
    }

    fn render_keys(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font("Cascadia Mono");
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .max_h(px(220.0))
            .overflow_hidden();
        if self.store.state.keys.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.0))
                    .p(px(24.0))
                    .text_size(px(10.5))
                    .text_color(theme.muted_2)
                    .child(icon(ic::KEY_ROUND, 22.0, theme.muted_2))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.text_soft)
                            .child("Nenhuma chave salva"),
                    ),
            );
        }
        for key in self.store.state.keys.iter() {
            let id = key.id.clone();
            let name = key.name.clone();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .p(px(8.0))
                    .px(px(9.0))
                    .rounded(px(7.0))
                    .bg(theme.panel_2)
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .w(px(30.0))
                            .h(px(30.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .bg(theme.accent_soft)
                            .child(icon(ic::FILE_KEY_2, 16.0, theme.accent_text)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_soft)
                                    .child(key.name.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .px(px(5.0))
                                            .py(px(1.0))
                                            .rounded(px(4.0))
                                            .bg(theme.panel_3)
                                            .text_size(px(8.5))
                                            .text_color(theme.muted)
                                            .child(key.key_type.clone()),
                                    )
                                    .when(key.has_passphrase, |element| {
                                        element.child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(theme.warning_soft)
                                                .text_size(px(8.5))
                                                .text_color(theme.warning)
                                                .child("com passphrase"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w(px(23.0))
                            .h(px(23.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .child(icon(ic::TRASH_2, 13.0, theme.danger))
                            .state(ElementId::Name(format!("key-del-{id}").into()))
                            .on_click(cx.listener(move |root, _event, _window, cx| {
                                if let Some(message) = root.read_only_block() {
                                    root.toast(
                                        "error",
                                        "Cofre em modo somente leitura",
                                        Some(message),
                                    );
                                    cx.notify();
                                    return;
                                }
                                root.store.remove_key(&id);
                                root.toast("success", "Chave excluída", Some(name.clone()));
                                cx.notify();
                            })),
                    ),
            );
        }
        let actions = div().flex().items_center().gap(px(7.0)).child(
            button(
                theme,
                "key-new",
                self.hover.clone(),
                "Adicionar chave",
                true,
                false,
            )
            .on_click(cx.listener(|root, _event, _window, cx| {
                root.open_key_form(cx);
                cx.notify();
            })),
        );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::KEY_ROUND,
                "Chaves SSH",
                "Cifradas no cofre local; usadas na autenticação.",
                cx,
            ))
            .child(block(list))
            .child(self.foot(theme, actions))
            .child(div().hidden().child(mono))
    }

    fn render_key_form(&self, theme: &Theme, form: &KeyForm, cx: &mut Context<Self>) -> Div {
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(field(theme, "Nome", form.name.clone()))
                .child(field(theme, "Chave privada", form.private_key.clone()))
                .child(field(theme, "Passphrase", form.passphrase.clone()))
                .child(error_box(theme, form.error.clone())),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "keyform-back",
                    self.hover.clone(),
                    "Voltar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.open_keys();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "keyform-save",
                    self.hover.clone(),
                    "Salvar chave",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.save_key_form(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::FILE_KEY_2,
                "Nova chave SSH",
                "Cole a chave privada OpenSSH.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn save_key_form(&mut self, cx: &mut Context<Self>) {
        if let Some(message) = self.read_only_block() {
            return self.key_error(cx, &message);
        }
        let Some(Dialog::KeyForm(form)) = &self.dialog else {
            return;
        };
        let name = form.name.read(cx).text().trim().to_string();
        let contents = form.private_key.read(cx).text().to_string();
        let passphrase = form.passphrase.read(cx).text().to_string();
        if name.is_empty() {
            return self.key_error(cx, "Informe um nome para a chave.");
        }
        let passphrase_opt = if passphrase.is_empty() {
            None
        } else {
            Some(passphrase.as_str())
        };
        let key = match russh::keys::decode_secret_key(&contents, passphrase_opt) {
            Ok(key) => key,
            Err(_) if passphrase.is_empty() => {
                return self.key_error(cx, "Chave privada inválida ou protegida por passphrase.");
            }
            Err(_) => {
                return self.key_error(cx, "Chave privada inválida ou passphrase incorreta.");
            }
        };
        let id = store::new_id();
        let info = SshKeyInfo {
            id: id.clone(),
            name: name.clone(),
            key_type: key.algorithm().to_string(),
            has_passphrase: !passphrase.is_empty(),
            hash: Some(store::key_hash(&contents)),
            created_at: store::now_ms(),
        };
        self.store.state.keys.push(info);
        self.store.set_secret(&format!("key:{id}"), Some(contents));
        self.store.set_secret(
            &format!("key-pass:{id}"),
            if passphrase.is_empty() {
                None
            } else {
                Some(passphrase)
            },
        );
        self.store.save();
        self.open_keys();
        self.toast("success", "Chave salva", Some(name));
        cx.notify();
    }

    fn key_error(&mut self, cx: &mut Context<Self>, message: &str) {
        if let Some(Dialog::KeyForm(form)) = &mut self.dialog {
            form.error = Some(message.to_string());
        }
        cx.notify();
    }

    fn render_snippets(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let mono = theme::mono_font("Cascadia Mono");
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .max_h(px(240.0))
            .overflow_hidden();
        if self.store.state.snippets.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.0))
                    .p(px(24.0))
                    .text_size(px(10.5))
                    .text_color(theme.muted_2)
                    .child(icon(ic::BRACES, 22.0, theme.muted_2))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.text_soft)
                            .child("Nenhum snippet"),
                    )
                    .child("Salve comandos frequentes e envie com um clique."),
            );
        }
        for snippet in self.store.state.snippets.iter() {
            let id = snippet.id.clone();
            let id_del = snippet.id.clone();
            let command = snippet.command.clone();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .p(px(7.0))
                    .rounded(px(8.0))
                    .hover(move |style| style.bg(theme.panel_2))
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
                        div()
                            .w(px(23.0))
                            .h(px(23.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .child(icon(ic::PLAY_FILLED, 13.0, theme.accent_text))
                            .state(ElementId::Name(format!("snippet-run-{id}").into()))
                            .on_click(cx.listener(move |root, _event, _window, cx| {
                                root.send_snippet(&command);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .w(px(23.0))
                            .h(px(23.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .child(icon(ic::PENCIL, 13.0, theme.muted))
                            .state(ElementId::Name(format!("snippet-edit-{id}").into()))
                            .on_click(cx.listener(move |root, _event, _window, cx| {
                                let snippet = root
                                    .store
                                    .state
                                    .snippets
                                    .iter()
                                    .find(|item| item.id == id)
                                    .cloned();
                                if let Some(snippet) = snippet {
                                    root.open_snippet_form(Some(&snippet), cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .w(px(23.0))
                            .h(px(23.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .child(icon(ic::TRASH_2, 13.0, theme.danger))
                            .state(ElementId::Name(format!("snippet-del-{id_del}").into()))
                            .on_click(cx.listener(move |root, _event, _window, cx| {
                                if let Some(message) = root.read_only_block() {
                                    root.toast(
                                        "error",
                                        "Cofre em modo somente leitura",
                                        Some(message),
                                    );
                                    cx.notify();
                                    return;
                                }
                                root.store.remove_snippet(&id_del);
                                cx.notify();
                            })),
                    ),
            );
        }
        let actions = div().flex().items_center().gap(px(7.0)).child(
            button(
                theme,
                "snippet-new",
                self.hover.clone(),
                "Novo snippet",
                true,
                false,
            )
            .on_click(cx.listener(|root, _event, _window, cx| {
                root.open_snippet_form(None, cx);
                cx.notify();
            })),
        );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::BRACES,
                "Snippets",
                "Comandos reutilizáveis no terminal ativo.",
                cx,
            ))
            .child(block(list))
            .child(self.foot(theme, actions))
    }

    fn render_snippet_form(
        &self,
        theme: &Theme,
        form: &SnippetForm,
        cx: &mut Context<Self>,
    ) -> Div {
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(field(theme, "Nome", form.name.clone()))
                .child(field(theme, "Comando", form.command.clone())),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "snippet-back",
                    self.hover.clone(),
                    "Voltar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.open_snippets();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "snippet-save",
                    self.hover.clone(),
                    "Salvar snippet",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.save_snippet_form(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::BRACES,
                "Snippet",
                "Nome e comando enviados ao terminal ativo.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn save_snippet_form(&mut self, cx: &mut Context<Self>) {
        if let Some(message) = self.read_only_block() {
            self.toast("error", "Cofre em modo somente leitura", Some(message));
            cx.notify();
            return;
        }
        let Some(Dialog::SnippetForm(form)) = &self.dialog else {
            return;
        };
        let name = form.name.read(cx).text().trim().to_string();
        let command = form.command.read(cx).text().trim().to_string();
        if name.is_empty() || command.is_empty() {
            return;
        }
        self.store.save_snippet(Snippet {
            id: form.edit_id.clone().unwrap_or_else(store::new_id),
            name: name.clone(),
            command,
            created_at: store::now_ms(),
        });
        self.open_snippets();
        self.toast("success", "Snippet salvo", Some(name));
        cx.notify();
    }

    fn render_group_form(&self, theme: &Theme, form: &GroupForm, cx: &mut Context<Self>) -> Div {
        let mut chips = div().flex().items_center().gap(px(6.0)).flex_wrap();
        for color in HOST_COLORS {
            let value = color.to_string();
            let active = form.color == value;
            chips = chips.child(
                div()
                    .w(px(18.0))
                    .h(px(18.0))
                    .rounded(px(9.0))
                    .bg(theme::parse_hex(color).unwrap_or(theme.accent))
                    .when(active, |element| {
                        element.border_2().border_color(theme.panel)
                    })
                    .state(ElementId::Name(format!("group-color-{color}").into()))
                    .on_click(cx.listener(move |root, _event, _window, cx| {
                        if let Some(Dialog::Group(form)) = &mut root.dialog {
                            form.color = value.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        let body = block(
            div()
                .flex()
                .flex_col()
                .gap(px(13.0))
                .child(field(theme, "Nome", form.name.clone()))
                .child(field_el(theme, "Cor", chips)),
        );
        let actions = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(
                button(
                    theme,
                    "group-cancel",
                    self.hover.clone(),
                    "Cancelar",
                    false,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.close_dialog();
                    cx.notify();
                })),
            )
            .child(
                button(
                    theme,
                    "group-save",
                    self.hover.clone(),
                    "Salvar grupo",
                    true,
                    false,
                )
                .on_click(cx.listener(|root, _event, _window, cx| {
                    root.save_group_form(cx);
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .child(self.head(
                theme,
                ic::FOLDER_PLUS,
                if form.edit_id.is_some() {
                    "Editar grupo"
                } else {
                    "Novo grupo"
                },
                "Organize os hosts em pastas na barra lateral.",
                cx,
            ))
            .child(body)
            .child(self.foot(theme, actions))
    }

    fn save_group_form(&mut self, cx: &mut Context<Self>) {
        if let Some(message) = self.read_only_block() {
            self.toast("error", "Cofre em modo somente leitura", Some(message));
            cx.notify();
            return;
        }
        let Some(Dialog::Group(form)) = &self.dialog else {
            return;
        };
        let name = form.name.read(cx).text().trim().to_string();
        if name.is_empty() {
            return;
        }
        self.store.save_group(Group {
            id: form.edit_id.clone().unwrap_or_else(store::new_id),
            name: name.clone(),
            color: form.color.clone(),
            created_at: store::now_ms(),
        });
        self.dialog = None;
        self.dialog_target = 0.0;
        self.toast("success", "Grupo salvo", Some(name));
        cx.notify();
    }

    pub fn send_snippet(&mut self, command: &str) {
        let mut bytes = command.as_bytes().to_vec();
        bytes.push(b'\r');
        self.write_active(bytes);
    }
}

fn segmented(
    theme: &Theme,
    key: &'static str,
    options: &[&'static str],
    active: &str,
    cx: &mut Context<Root>,
) -> Div {
    let mut row = div()
        .flex()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(px(7.0))
        .bg(theme.panel_2)
        .border_1()
        .border_color(theme.border)
        .flex_wrap();
    for (index, option) in options.iter().enumerate() {
        let value = option.to_string();
        let is_active = *option == active;
        let label = match *option {
            "ssh" => "SSH",
            "telnet" => "Telnet",
            "auto" => "Automática",
            "password" => "Senha",
            "key" => "Chave",
            "agent" => "Agente",
            other => other,
        };
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(26.0))
                .px(px(9.0))
                .rounded(px(5.0))
                .when(is_active, |element| element.bg(theme.panel_3))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if is_active { theme.text } else { theme.muted })
                .child(label.to_string())
                .state(ElementId::Name(format!("{key}-{index}").into()))
                .on_click(cx.listener(move |root, _event, _window, cx| {
                    if let Some(dialog) = &mut root.dialog {
                        match dialog {
                            Dialog::Host(form) => {
                                if key == "proto" {
                                    form.protocol = value.clone();
                                } else if key == "auth" {
                                    form.auth = value.clone();
                                }
                            }
                            Dialog::Quick(form) => form.protocol = value.clone(),
                            _ => {}
                        }
                    }
                    cx.notify();
                })),
        );
    }
    row
}
