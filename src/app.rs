//! Interface nativa do Avelog: barra superior, abas, cofre lateral, painéis e status.

use crate::net::{self, Command, ConnectRequest, Event};
use crate::store::{self, Host, Store};
use crate::term::Terminal;
use crate::theme::Theme;
use gpui::ElementId;
use gpui::prelude::*;
use gpui::*;
use std::sync::mpsc::{Receiver, Sender, channel};

pub(crate) trait StatefulExt {
    fn state(self, id: impl Into<ElementId>) -> Stateful<Div>;
}

impl StatefulExt for Div {
    fn state(self, id: impl Into<ElementId>) -> Stateful<Div> {
        self.id(id)
    }
}

/// Remove o painel da árvore, reaproveitando o irmão (`removePaneLayout`).
pub fn prune_layout(layout: crate::layout::Node, pane_id: u64) -> crate::layout::Node {
    crate::layout::remove(layout.clone(), pane_id).unwrap_or(layout)
}

/// Pasta padrão dos logs: Documentos (como o diálogo da versão anterior).
pub fn dirs_documents() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let documents = home.join("Documents");
    if documents.is_dir() { documents } else { home }
}

/// `nome_aaaa-mm-dd_hh-mm-ss.txt`, como o `getSuggestedLogName` do app original.
pub fn suggested_log_name(label: &str) -> String {
    let secs = crate::logger::now_secs();
    let stamp = crate::logger::format_local(secs);
    let mut name: String = label
        .chars()
        .map(|c| {
            if "<>:\"/\\|?*".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    name = name.trim().to_string();
    if name.is_empty() {
        name = "sessao".into();
    }
    format!("{name}_{stamp}.txt")
}

pub struct Pane {
    pub id: u64,
    pub born: std::time::Instant,
    pub host_id: Option<String>,
    pub label: String,
    pub address: String,
    pub port: u16,
    pub protocol: String,
    pub username: String,
    /// Senha digitada no prompt para esta sessão (como o `passwordOverride`
    /// do 1.x). Não é gravada no cofre; é reutilizada ao reconectar/dividir.
    pub password: Option<String>,
    pub status: &'static str,
    pub message: Option<String>,
    pub term: Terminal,
    pub commands: Sender<Command>,
    pub events: Receiver<Event>,
    pub focus: FocusHandle,
    pub fingerprint: Option<String>,
    pub log: Option<crate::logger::SessionLog>,
    /// Gravação pedida, aguardando o diálogo "Salvar como".
    pub log_prompt: Option<Task<()>>,
    pub search_open: bool,
    pub search: Option<gpui::Entity<crate::input::TextInput>>,
    /// Aviso de encerramento/erro fechado pelo usuário (volta ao reconectar).
    pub banner_dismissed: bool,
}

pub struct Tab {
    pub id: u64,
    pub panes: Vec<Pane>,
    pub active: usize,
    /// Disposição visual dos painéis (árvore de divisões, como em `layout.ts`).
    pub layout: crate::layout::Node,
    /// 0 = inativa (30 px), 1 = ativa (42 px), animado como no CSS.
    pub anim: f32,
}

#[derive(Clone)]
pub struct Toast {
    pub kind: &'static str,
    pub title: String,
    pub message: Option<String>,
    pub created: std::time::Instant,
    pub duration_ms: f32,
}

#[derive(PartialEq)]
pub enum Modal {
    Picker,
    Settings,
}

#[derive(Clone)]
pub struct Launch {
    pub protocol: String,
    pub address: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
}

pub struct Root {
    pub search: gpui::Entity<crate::input::TextInput>,
    pub sidebar_snippets: bool,
    pub dialog: Option<crate::dialogs::Dialog>,
    pub dialog_anim: f32,
    pub dialog_target: f32,
    pub hover: crate::anim::Hover,
    pub last_frame: std::time::Instant,
    pub started: std::time::Instant,
    pub sidebar_anim: f32,
    pub modal_anim: f32,
    pub modal_target: f32,
    pub tick: u64,
    /// Área medida dos painéis da aba ativa (para converter o arrasto em fração).
    pub workspace_bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    /// Zona de solta sob o cursor durante o arrasto (preview do destino).
    pub dragging_pane_preview: Option<(u64, crate::layout::DropZone)>,
    /// Divisor sendo arrastado: aba, caminho da divisão e direção.
    pub dragging_split: Option<(u64, Vec<u8>, crate::layout::Direction)>,
    pub pending: Option<Launch>,
    pub store: Store,
    pub theme: Theme,
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub sidebar: bool,
    pub modal: Option<Modal>,
    pub toasts: Vec<Toast>,
    pub focus: FocusHandle,
    next_id: u64,
    /// Mostra a tela de carregamento (`boot-screen`) até a primeira pintura.
    pub booting: bool,
    /// Menu de contexto do terminal (Shift/Ctrl + clique direito): posição e progresso da animação.
    pub terminal_menu: Option<gpui::Point<Pixels>>,
    pub menu_anim: f32,
}

impl Root {
    pub fn new(store: Store, theme: Theme, launch: Option<Launch>, cx: &mut Context<Self>) -> Root {
        let search = cx.new(|cx| {
            crate::input::TextInput::new(cx, &theme, "Buscar hosts, grupos, tags…").bare()
        });
        let mut root = Root {
            search,
            sidebar_snippets: false,
            dialog: None,
            dialog_anim: 0.0,
            dialog_target: 0.0,
            hover: crate::anim::Hover::default(),
            last_frame: std::time::Instant::now(),
            started: std::time::Instant::now(),
            sidebar_anim: 1.0,
            modal_anim: 0.0,
            modal_target: 0.0,
            tick: 0,
            workspace_bounds: std::rc::Rc::new(std::cell::Cell::new(None)),
            dragging_split: None,
            dragging_pane_preview: None,
            pending: launch,
            theme,
            booting: true,
            tabs: Vec::new(),
            active_tab: 0,
            sidebar: true,
            modal: None,
            toasts: Vec::new(),
            focus: cx.focus_handle(),
            next_id: 1,
            terminal_menu: None,
            menu_anim: 0.0,
            store,
        };
        crate::store::import_ssh_keys(&mut root.store);
        if let Some(reason) = root.store.read_only_reason().map(str::to_owned) {
            root.toast("error", "Cofre em modo somente leitura", Some(reason));
        } else if let Some(backup) = root.store.migration_backup() {
            let message = format!("Backup em {}", backup.display());
            root.toast("success", "Dados do Avelog 1.x migrados", Some(message));
        }
        root
    }

    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn toast(&mut self, kind: &'static str, title: impl Into<String>, message: Option<String>) {
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
        self.toasts.push(Toast {
            kind,
            title: title.into(),
            message,
            created: std::time::Instant::now(),
            duration_ms: if kind == "error" { 9000.0 } else { 6000.0 },
        });
    }

    /// Fecha o modal com a animação de saída (`modal-in` ao contrário).
    pub fn close_modal(&mut self) {
        self.modal_target = 0.0;
    }

    pub fn open_modal(&mut self, modal: Modal) {
        self.modal = Some(modal);
        self.modal_target = 1.0;
    }

    /// Avança as animações que não dependem de hover (modais, toasts, barras).
    pub fn step_animations(&mut self, dt: f32) {
        crate::anim::approach(&mut self.dialog_anim, self.dialog_target, dt, 140.0);
        if self.dialog_target == 0.0 && self.dialog_anim <= 0.001 && self.dialog.is_some() {
            self.dialog = None;
        }
        let active = self.active_tab;
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            let target = if index == active { 1.0 } else { 0.0 };
            crate::anim::approach(&mut tab.anim, target, dt, 140.0);
        }
        let target = if self.sidebar { 1.0 } else { 0.0 };
        crate::anim::approach(&mut self.sidebar_anim, target, dt, 180.0);
        crate::anim::approach(&mut self.modal_anim, self.modal_target, dt, 140.0);
        if self.terminal_menu.is_some() {
            crate::anim::approach(&mut self.menu_anim, 1.0, dt, 90.0);
        }
        if self.modal_target == 0.0 && self.modal_anim <= 0.001 && self.modal.is_some() {
            self.modal = None;
        }
        let now = std::time::Instant::now();
        self.toasts.retain(|toast| {
            now.duration_since(toast.created).as_secs_f32() * 1000.0 < toast.duration_ms
        });
    }

    pub fn active_pane(&self) -> Option<&Pane> {
        self.tabs
            .get(self.active_tab)
            .and_then(|tab| tab.panes.get(tab.active))
    }

    pub fn active_pane_mut(&mut self) -> Option<&mut Pane> {
        let index = self.active_tab;
        let active = self.tabs.get(index).map(|tab| tab.active)?;
        self.tabs
            .get_mut(index)
            .and_then(|tab| tab.panes.get_mut(active))
    }

    /// Ajusta as colunas/linhas do terminal ao espaço real do painel.
    pub fn fit_panes(&mut self, window: &mut Window) {
        let size = window.viewport_size();
        let width = f32::from(size.width) - if self.sidebar { 290.0 } else { 0.0 } - 24.0;
        let height = f32::from(size.height) - 42.0 - 26.0 - 33.0 - 19.0;
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        let count = tab.panes.len().max(1) as f32;
        let font_size = self.store.state.settings.font_size;
        let cell_w = font_size * 0.6018;
        let line_h = font_size * 1.15;
        let cols = (((width / count) / cell_w).floor() as usize).max(20);
        let rows = ((height / line_h).floor() as usize).max(4);
        let Some(tab) = self.tabs.get_mut(self.active_tab) else {
            return;
        };
        for pane in tab.panes.iter_mut() {
            if pane.term.cols == cols && pane.term.rows == rows {
                continue;
            }
            pane.term.resize(cols, rows);
            let _ = pane
                .commands
                .send(Command::Resize(cols as u16, rows as u16));
        }
    }

    pub fn poll_events(&mut self) {
        let mut closed = Vec::new();
        let mut host_key: Option<net::HostKeyEvent> = None;
        let mut finished_logs: Vec<(std::path::PathBuf, String)> = Vec::new();
        for (tab_index, tab) in self.tabs.iter_mut().enumerate() {
            for (pane_index, pane) in tab.panes.iter_mut().enumerate() {
                let mut exited = false;
                while let Ok(event) = pane.events.try_recv() {
                    match event {
                        Event::Data(bytes) => {
                            if let Some(log) = pane.log.as_mut() {
                                log.write(&bytes);
                            }
                            pane.term.feed(&bytes)
                        }
                        Event::Status(status, message) => {
                            if crate::flags::debug() {
                                eprintln!("[avelog] {} {} {:?}", pane.label, status, message);
                            }
                            pane.status = status;
                            pane.message = message;
                        }
                        Event::Fingerprint(value) => pane.fingerprint = Some(value),
                        Event::HostKey(event) => host_key = Some(event),
                        Event::Exit(message) => {
                            pane.status = "disconnected";
                            pane.message = Some(message.clone());
                            pane.term
                                .feed(format!("\r\n\x1b[90m[{message}]\x1b[0m\r\n").as_bytes());
                            if let Some(mut log) = pane.log.take() {
                                let (path, _) = log.stop("closed");
                                finished_logs.push((path, pane.label.clone()));
                            }
                            exited = true;
                        }
                    }
                }
                if exited && pane.host_id.is_none() {
                    closed.push((tab_index, pane_index));
                }
            }
        }
        for (path, label) in finished_logs {
            self.toast(
                "success",
                "Gravação salva",
                Some(format!("{label}: {}", path.display())),
            );
        }
        if let Some(event) = host_key {
            self.open_host_key(event);
        }
        for (tab_index, pane_index) in closed.into_iter().rev() {
            if let Some(tab) = self.tabs.get_mut(tab_index) {
                if tab.panes.len() > 1 {
                    let removed = tab.panes.remove(pane_index);
                    tab.layout = prune_layout(tab.layout.clone(), removed.id);
                    tab.active = tab.active.min(tab.panes.len().saturating_sub(1));
                }
            }
        }
    }

    pub fn open_launch(&mut self, launch: Launch, cx: &mut Context<Self>) {
        if crate::flags::debug() {
            eprintln!(
                "[avelog] open_launch {}@{}:{}",
                launch.username, launch.address, launch.port
            );
        }
        let request = ConnectRequest {
            protocol: launch.protocol.clone(),
            address: launch.address.clone(),
            port: launch.port,
            username: launch.username.clone(),
            auth_method: "auto".into(),
            password: launch.password.clone(),
            key: None,
            key_passphrase: None,
            // Conexão rápida usa o modo automático do 1.x: senha (se houver),
            // todas as chaves salvas e o agente SSH.
            auto_keys: if launch.protocol == "ssh" {
                store::all_key_credentials(&self.store)
            } else {
                Vec::new()
            },
            use_agent: launch.protocol == "ssh",
            known_fingerprint: None,
            host_id: None,
        };
        if crate::flags::debug() {
            eprintln!(
                "[avelog] spawning {} {}:{}",
                request.protocol, request.address, request.port
            );
        }
        let (events_tx, events_rx) = channel();
        let commands = net::spawn(request, events_tx);
        let focus = cx.focus_handle();
        let pane = Pane {
            id: self.id(),
            born: std::time::Instant::now(),
            host_id: None,
            label: if launch.username.is_empty() {
                launch.address.clone()
            } else {
                format!("{}@{}", launch.username, launch.address)
            },
            address: launch.address.clone(),
            port: launch.port,
            protocol: launch.protocol.clone(),
            username: launch.username.clone(),
            password: launch.password.clone(),
            status: "connecting",
            message: None,
            term: Terminal::new(120, 32, self.store.state.settings.scrollback),
            commands,
            events: events_rx,
            focus,
            fingerprint: None,
            log: None,
            log_prompt: None,
            search_open: false,
            search: None,
            banner_dismissed: false,
        };
        let id = self.id();
        self.tabs.push(Tab {
            id,
            layout: crate::layout::Node::Pane(pane.id),
            panes: vec![pane],
            active: 0,
            anim: 0.0,
        });
        self.active_tab = self.tabs.len() - 1;
        cx.notify();
    }

    pub fn connect_with_password(&mut self, cx: &mut Context<Self>) {
        let Some(crate::dialogs::Dialog::Password(form)) = &self.dialog else {
            return;
        };
        let host_id = form.host_id.clone();
        let password = form.input.read(cx).text().to_string();
        if password.is_empty() {
            if let Some(crate::dialogs::Dialog::Password(form)) = &mut self.dialog {
                form.error = Some("Informe a senha.".into());
            }
            return;
        }
        if let Some(host) = self.store.host(&host_id).cloned() {
            // Como no 1.x, a senha digitada no prompt vale só para esta
            // conexão; salvar no cofre é uma escolha do cadastro do host.
            self.dialog = None;
            self.dialog_target = 0.0;
            self.open_host_with(&host, Some(password), cx);
        }
    }

    pub fn open_host(&mut self, host: &Host, cx: &mut Context<Self>) {
        self.open_host_with(host, None, cx);
    }

    pub fn open_host_with(
        &mut self,
        host: &Host,
        password: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let override_password = password.filter(|value| !value.is_empty());
        let password = override_password
            .clone()
            .or_else(|| store::host_password(&self.store, &host.id));
        let has_key = host
            .key_id
            .as_ref()
            .and_then(|id| store::key_credentials(&self.store, id))
            .is_some();
        if host.protocol == "ssh" {
            if host.auth_method == "key" && !has_key {
                self.toast(
                    "error",
                    "Chave SSH ausente",
                    Some("Selecione uma chave no host ou escolha outro método.".into()),
                );
                self.open_host_form(Some(host), cx);
                return;
            }
            // Espelha o `needsPassword` do 1.x: no modo automático, só pede
            // senha quando não há nenhuma chave salva; caso contrário, tenta
            // as chaves e o agente antes.
            let needs_password = match host.auth_method.as_str() {
                "password" => password.is_none(),
                "auto" => password.is_none() && self.store.state.keys.is_empty(),
                _ => false,
            };
            if needs_password {
                self.open_password(&host.id, cx);
                return;
            }
        }
        let request = self.connect_request(host, override_password.clone());
        let (events_tx, events_rx) = channel();
        let commands = net::spawn(request, events_tx);
        let focus = cx.focus_handle();
        let pane = Pane {
            id: self.id(),
            born: std::time::Instant::now(),
            host_id: Some(host.id.clone()),
            label: host.label.clone(),
            address: host.address.clone(),
            port: host.port,
            protocol: host.protocol.clone(),
            username: host.username.clone(),
            password: override_password,
            status: "connecting",
            message: None,
            term: Terminal::new(120, 32, self.store.state.settings.scrollback),
            commands,
            events: events_rx,
            focus: focus.clone(),
            fingerprint: host.fingerprint.clone(),
            log: None,
            log_prompt: None,
            search_open: false,
            search: None,
            banner_dismissed: false,
        };
        let id = self.id();
        self.tabs.push(Tab {
            id,
            layout: crate::layout::Node::Pane(pane.id),
            panes: vec![pane],
            active: 0,
            anim: 0.0,
        });
        self.active_tab = self.tabs.len() - 1;
        self.store.touch_host(&host.id);
        self.modal = None;
        cx.notify();
    }

    fn connect_request(&self, host: &Host, password: Option<String>) -> ConnectRequest {
        let password = password
            .filter(|value| !value.is_empty())
            .or_else(|| store::host_password(&self.store, &host.id));
        let credentials = host
            .key_id
            .as_ref()
            .and_then(|id| store::key_credentials(&self.store, id));
        let automatic =
            host.auth_method == "auto" || (host.auth_method == "password" && password.is_none());
        let auto_keys = if host.protocol == "ssh" && automatic {
            store::all_key_credentials(&self.store)
        } else {
            Vec::new()
        };
        ConnectRequest {
            protocol: host.protocol.clone(),
            address: host.address.clone(),
            port: host.port,
            username: host.username.clone(),
            auth_method: host.auth_method.clone(),
            password,
            key: credentials.as_ref().map(|(contents, _)| contents.clone()),
            key_passphrase: credentials.and_then(|(_, passphrase)| passphrase),
            auto_keys,
            use_agent: host.protocol == "ssh" && (automatic || host.auth_method == "agent"),
            known_fingerprint: host.fingerprint.clone(),
            host_id: Some(host.id.clone()),
        }
    }

    fn tab_index(&self, tab_id: u64) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == tab_id)
    }

    /// Reordena uma aba antes ou depois de outra (arrastar na barra de abas).
    pub fn move_tab(&mut self, source_id: u64, target_id: u64, before: bool) {
        if source_id == target_id {
            return;
        }
        let (Some(from), Some(_)) = (self.tab_index(source_id), self.tab_index(target_id)) else {
            return;
        };
        let tab = self.tabs.remove(from);
        let to = self.tab_index(target_id).unwrap_or(0);
        let at = if before { to } else { to + 1 };
        self.tabs.insert(at.min(self.tabs.len()), tab);
        self.active_tab = self.tab_index(source_id).unwrap_or(self.active_tab);
    }

    /// Solta um painel na área de outro painel (ou na raiz da aba) em uma borda.
    /// `center` na mesma aba pede confirmação e encerra o painel alvo.
    pub fn move_pane(
        &mut self,
        source_tab: u64,
        pane_id: u64,
        target_tab: u64,
        zone: crate::layout::DropZone,
        target_pane: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        use crate::layout::DropZone;
        let (Some(src_index), Some(dst_index)) =
            (self.tab_index(source_tab), self.tab_index(target_tab))
        else {
            return;
        };
        if source_tab == target_tab {
            if zone == DropZone::Center {
                let Some(target) = target_pane else { return };
                if target == pane_id {
                    return;
                }
                let target_title = self.tabs[dst_index]
                    .panes
                    .iter()
                    .find(|pane| pane.id == target)
                    .map(|pane| pane.label.clone())
                    .unwrap_or_default();
                let message = format!(
                    "A sessão \"{target_title}\" será encerrada para manter apenas um painel nesta área."
                );
                self.open_confirm(
                    "Juntar painéis",
                    &message,
                    "Juntar e encerrar",
                    true,
                    move |root: &mut Root| root.merge_panes(source_tab, pane_id, target),
                    cx,
                );
                return;
            }
            // mesmo ajuste de posição dentro da árvore
            let tab = &mut self.tabs[src_index];
            if tab.panes.len() <= 1 || target_pane == Some(pane_id) {
                return;
            }
            let Some(layout) = crate::layout::remove(tab.layout.clone(), pane_id) else {
                return;
            };
            let next = match target_pane {
                Some(target) => crate::layout::insert_at(
                    layout,
                    target,
                    crate::layout::Node::Pane(pane_id),
                    zone.split(),
                ),
                None => crate::layout::split_root(
                    layout,
                    crate::layout::Node::Pane(pane_id),
                    zone.split(),
                ),
            };
            tab.layout = next;
            tab.active = tab
                .panes
                .iter()
                .position(|pane| pane.id == pane_id)
                .unwrap_or(tab.active);
            return;
        }

        // outra aba: a sessão sai da origem e entra no destino (mesmo id e sessão)
        let Some(index) = self.tabs[src_index]
            .panes
            .iter()
            .position(|pane| pane.id == pane_id)
        else {
            return;
        };
        let pane = self.tabs[src_index].panes.remove(index);
        let remaining_layout = crate::layout::remove(self.tabs[src_index].layout.clone(), pane_id);
        let source_empty = self.tabs[src_index].panes.is_empty();
        if source_empty {
            self.tabs.remove(src_index);
        } else if let Some(layout) = remaining_layout {
            let tab = &mut self.tabs[src_index];
            tab.layout = layout;
            tab.active = tab.active.min(tab.panes.len().saturating_sub(1));
        }
        let dst = self.tab_index(target_tab).unwrap_or(0);
        let tab = &mut self.tabs[dst];
        let node = crate::layout::Node::Pane(pane_id);
        tab.layout = match (zone, target_pane) {
            (DropZone::Center, Some(target)) => crate::layout::insert_at(
                tab.layout.clone(),
                target,
                node,
                crate::layout::SplitZone::Right,
            ),
            (DropZone::Center, None) => {
                crate::layout::split_root(tab.layout.clone(), node, crate::layout::SplitZone::Right)
            }
            (zone, Some(target)) => {
                crate::layout::insert_at(tab.layout.clone(), target, node, zone.split())
            }
            (zone, None) => crate::layout::split_root(tab.layout.clone(), node, zone.split()),
        };
        tab.panes.push(pane);
        tab.active = tab.panes.len() - 1;
        self.active_tab = self.tab_index(target_tab).unwrap_or(0);
    }

    /// Confirmação de "juntar": encerra o painel alvo e fica só com o arrastado.
    fn merge_panes(&mut self, tab_id: u64, keep: u64, drop_pane: u64) {
        let Some(index) = self.tab_index(tab_id) else {
            return;
        };
        let tab = &mut self.tabs[index];
        let Some(position) = tab.panes.iter().position(|pane| pane.id == drop_pane) else {
            return;
        };
        let removed = tab.panes.remove(position);
        let _ = removed.commands.send(Command::Disconnect);
        if let Some(layout) = crate::layout::remove(tab.layout.clone(), drop_pane) {
            tab.layout = layout;
        }
        tab.active = tab
            .panes
            .iter()
            .position(|pane| pane.id == keep)
            .unwrap_or(0);
    }

    /// Arrasta uma aba inteira para a borda de outra: a aba vira um ramo da árvore.
    pub fn move_tab_into(
        &mut self,
        source_id: u64,
        target_id: u64,
        zone: crate::layout::SplitZone,
    ) {
        if source_id == target_id {
            return;
        }
        let (Some(src), Some(dst)) = (self.tab_index(source_id), self.tab_index(target_id)) else {
            return;
        };
        let source = self.tabs.remove(src);
        let dst = if src < dst { dst - 1 } else { dst };
        let target = &mut self.tabs[dst];
        let mut panes = std::mem::take(&mut target.panes);
        let source_panes = source.panes;
        if zone == crate::layout::SplitZone::Left || zone == crate::layout::SplitZone::Top {
            let mut combined = source_panes;
            combined.append(&mut panes);
            panes = combined;
        } else {
            panes.extend(source_panes);
        }
        target.layout = crate::layout::split_root(target.layout.clone(), source.layout, zone);
        target.panes = panes;
        target.active = target.panes.len().saturating_sub(1);
        self.active_tab = dst;
    }

    /// Solta um painel na barra de abas: vira uma aba própria, logo após a atual.
    pub fn detach_pane(&mut self, tab_id: u64, pane_id: u64) {
        let Some(index) = self.tab_index(tab_id) else {
            return;
        };
        if self.tabs[index].panes.len() <= 1 {
            return;
        }
        let tab = &mut self.tabs[index];
        let Some(position) = tab.panes.iter().position(|pane| pane.id == pane_id) else {
            return;
        };
        let pane = tab.panes.remove(position);
        let Some(layout) = crate::layout::remove(tab.layout.clone(), pane_id) else {
            return;
        };
        tab.layout = layout;
        tab.active = tab.active.min(tab.panes.len().saturating_sub(1));
        let id = self.id();
        let new_tab = Tab {
            id,
            layout: crate::layout::Node::Pane(pane.id),
            panes: vec![pane],
            active: 0,
            anim: 0.0,
        };
        self.tabs.insert(index + 1, new_tab);
        self.active_tab = index + 1;
    }

    pub fn close_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            for pane in &self.tabs[index].panes {
                let _ = pane.commands.send(Command::Disconnect);
            }
            self.tabs.remove(index);
            if self.active_tab >= self.tabs.len() {
                self.active_tab = self.tabs.len().saturating_sub(1);
            }
        }
    }

    /// Encerra as sessões de todos os painéis (ao fechar a janela; no macOS o
    /// app continua aberto e as conexões não devem ficar rodando sem janela).
    pub fn disconnect_all(&mut self) {
        for tab in &self.tabs {
            for pane in &tab.panes {
                let _ = pane.commands.send(Command::Disconnect);
            }
        }
    }

    pub fn close_active_pane(&mut self) {
        let index = self.active_tab;
        let Some(tab) = self.tabs.get_mut(index) else {
            return;
        };
        if tab.panes.len() > 1 {
            let removed = tab.panes.remove(tab.active);
            let _ = removed.commands.send(Command::Disconnect);
            tab.layout = prune_layout(tab.layout.clone(), removed.id);
            tab.active = tab.active.min(tab.panes.len() - 1);
        } else {
            self.close_tab(index);
        }
    }

    pub fn split_active(&mut self, zone: crate::layout::SplitZone, cx: &mut Context<Self>) {
        let Some(pane) = self.active_pane() else {
            return;
        };
        let host_id = pane.host_id.clone();
        let password = pane.password.clone();
        let host = host_id.as_ref().and_then(|id| self.store.host(id)).cloned();
        if let Some(host) = host {
            let request = self.connect_request(&host, password.clone());
            let (events_tx, events_rx) = channel();
            let commands = net::spawn(request, events_tx);
            let focus = cx.focus_handle();
            let pane_id = self.id();
            let new_pane = Pane {
                id: pane_id,
                born: std::time::Instant::now(),
                host_id: Some(host.id.clone()),
                label: host.label.clone(),
                address: host.address.clone(),
                port: host.port,
                protocol: host.protocol.clone(),
                username: host.username.clone(),
                password,
                status: "connecting",
                message: None,
                term: Terminal::new(120, 32, self.store.state.settings.scrollback),
                commands,
                events: events_rx,
                focus,
                fingerprint: host.fingerprint.clone(),
                log: None,
                log_prompt: None,
                search_open: false,
                search: None,
                banner_dismissed: false,
            };
            let new_id = new_pane.id;
            if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                let active_id = tab.panes.get(tab.active).map(|pane| pane.id);
                tab.panes.push(new_pane);
                tab.layout = match active_id {
                    Some(target) => crate::layout::insert_at(
                        tab.layout.clone(),
                        target,
                        crate::layout::Node::Pane(new_id),
                        zone,
                    ),
                    None => crate::layout::Node::Pane(new_id),
                };
                tab.active = tab.panes.len() - 1;
            }
        }
    }

    pub fn write_active(&mut self, bytes: Vec<u8>) {
        if let Some(pane) = self.active_pane_mut() {
            let _ = pane.commands.send(Command::Write(bytes));
        }
    }

    /// Ctrl+Shift+L: inicia (pede o arquivo) ou para a gravação do painel ativo.
    pub fn toggle_log(&mut self, cx: &mut Context<Self>) {
        let Some(pane) = self.active_pane_mut() else {
            return;
        };
        if let Some(mut log) = pane.log.take() {
            let (path, bytes) = log.stop("stopped");
            let message = format!("{} ({:.1} KB)", path.display(), bytes as f64 / 1024.0);
            self.toast("success", "Gravação salva", Some(message));
            cx.notify();
            return;
        }
        if pane.log_prompt.is_some() {
            return;
        }
        let directory = dirs_documents();
        let name = suggested_log_name(&pane.label);
        let meta = crate::logger::LogMeta {
            label: pane.label.clone(),
            address: pane.address.clone(),
            port: pane.port,
            protocol: pane.protocol.clone(),
        };
        let pane_id = pane.id;
        let picked = cx.prompt_for_new_path(&directory, Some(&name));
        let task = cx.spawn(async move |weak, cx| {
            let chosen = match picked.await {
                Ok(Ok(Some(path))) => path,
                Ok(Ok(None)) => {
                    let _ = weak.update(cx, |root, cx| {
                        root.clear_log_prompt(pane_id);
                        cx.notify();
                    });
                    return;
                }
                Ok(Err(error)) => {
                    let message = error.to_string();
                    let _ = weak.update(cx, |root, cx| {
                        root.clear_log_prompt(pane_id);
                        root.toast(
                            "error",
                            "Não foi possível iniciar a gravação",
                            Some(message),
                        );
                        cx.notify();
                    });
                    return;
                }
                Err(_) => {
                    let _ = weak.update(cx, |root, cx| {
                        root.clear_log_prompt(pane_id);
                        cx.notify();
                    });
                    return;
                }
            };
            let _ = weak.update(cx, |root, cx| {
                root.clear_log_prompt(pane_id);
                root.begin_log(pane_id, &chosen, &meta);
                cx.notify();
            });
        });
        if let Some(pane) = self
            .tabs
            .iter_mut()
            .flat_map(|tab| tab.panes.iter_mut())
            .find(|p| p.id == pane_id)
        {
            pane.log_prompt = Some(task);
        }
        cx.notify();
    }

    fn clear_log_prompt(&mut self, pane_id: u64) {
        if let Some(pane) = self
            .tabs
            .iter_mut()
            .flat_map(|tab| tab.panes.iter_mut())
            .find(|p| p.id == pane_id)
        {
            pane.log_prompt = None;
        }
    }

    /// Começa a gravar no arquivo escolhido pelo usuário.
    fn begin_log(&mut self, pane_id: u64, path: &std::path::Path, meta: &crate::logger::LogMeta) {
        let started = crate::logger::SessionLog::start(path, meta);
        let Some(pane) = self
            .tabs
            .iter_mut()
            .flat_map(|tab| tab.panes.iter_mut())
            .find(|p| p.id == pane_id)
        else {
            return;
        };
        match started {
            Ok(log) => {
                pane.log = Some(log);
                self.toast(
                    "success",
                    "Gravação iniciada",
                    Some(path.display().to_string()),
                );
            }
            Err(error) => self.toast(
                "error",
                "Não foi possível iniciar a gravação",
                Some(error.to_string()),
            ),
        }
    }

    /// Ctrl+Shift+F: abre/fecha a busca do terminal do painel ativo.
    pub fn toggle_search(&mut self, cx: &mut Context<Self>) {
        let theme = self.theme.clone();
        let Some(pane) = self.active_pane_mut() else {
            return;
        };
        pane.search_open = !pane.search_open;
        if pane.search_open && pane.search.is_none() {
            let input =
                cx.new(|cx| crate::input::TextInput::new(cx, &theme, "Buscar no terminal").bare());
            pane.search = Some(input);
        }
        cx.notify();
    }

    /// Move o divisor arrastado: converte o ponteiro em fração da área dos painéis.
    pub fn drag_split_to(&mut self, position: gpui::Point<Pixels>) {
        let Some((tab_id, path, direction)) = self.dragging_split.clone() else {
            return;
        };
        let Some(bounds) = self.workspace_bounds.get() else {
            return;
        };
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) else {
            self.dragging_split = None;
            return;
        };
        // a área do divisor é o retângulo do nó que o contém
        let node = crate::ui::split_rect_of(&tab.layout, &path);
        let width = f32::from(bounds.size.width).max(1.0);
        let height = f32::from(bounds.size.height).max(1.0);
        let origin_x = f32::from(bounds.origin.x);
        let origin_y = f32::from(bounds.origin.y);
        let ratio = match direction {
            crate::layout::Direction::Row => {
                let left = origin_x + node.x * width;
                let span = node.width * width;
                (f32::from(position.x) - left) / span.max(1.0)
            }
            crate::layout::Direction::Column => {
                let top = origin_y + node.y * height;
                let span = node.height * height;
                (f32::from(position.y) - top) / span.max(1.0)
            }
        };
        crate::layout::set_ratio_at(&mut tab.layout, &path, ratio.clamp(0.05, 0.95));
    }

    /// Reconectar: fecha a sessão atual e reabre o mesmo host no mesmo painel,
    /// mantendo o id e a posição na árvore (como `startConnection(true)` no original).
    pub fn reconnect_pane(&mut self, pane_id: u64, cx: &mut Context<Self>) {
        let Some((tab_index, pane_index)) = self.find_pane(pane_id) else {
            return;
        };
        let Some(host) = self.tabs[tab_index].panes[pane_index]
            .host_id
            .clone()
            .and_then(|id| self.store.host(&id).cloned())
        else {
            return;
        };
        let _ = self.tabs[tab_index].panes[pane_index]
            .commands
            .send(Command::Disconnect);
        let password = self.tabs[tab_index].panes[pane_index].password.clone();
        let request = self.connect_request(&host, password);
        let (events_tx, events_rx) = channel();
        let commands = net::spawn(request, events_tx);
        let pane = &mut self.tabs[tab_index].panes[pane_index];
        pane.born = std::time::Instant::now();
        pane.status = "connecting";
        pane.message = None;
        pane.banner_dismissed = false;
        pane.term.reset();
        pane.commands = commands;
        pane.events = events_rx;
        cx.notify();
    }

    fn find_pane(&self, pane_id: u64) -> Option<(usize, usize)> {
        for (tab_index, tab) in self.tabs.iter().enumerate() {
            if let Some(pane_index) = tab.panes.iter().position(|pane| pane.id == pane_id) {
                return Some((tab_index, pane_index));
            }
        }
        None
    }

    /// Dispensa o aviso de encerramento do painel.
    pub fn dismiss_banner(&mut self, pane_id: u64) {
        if let Some((tab_index, pane_index)) = self.find_pane(pane_id) {
            self.tabs[tab_index].panes[pane_index].banner_dismissed = true;
        }
    }

    pub fn close_terminal_menu(&mut self) {
        self.terminal_menu = None;
    }

    /// Passo da busca do terminal: anterior, próximo ou fechar.
    pub fn search_step(
        &mut self,
        pane_id: u64,
        step: crate::ui::SearchStep,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self
            .tabs
            .iter_mut()
            .flat_map(|tab| tab.panes.iter_mut())
            .find(|p| p.id == pane_id)
        else {
            return;
        };
        match step {
            crate::ui::SearchStep::Close => {
                pane.search_open = false;
                pane.term.clear_selection();
            }
            crate::ui::SearchStep::Prev | crate::ui::SearchStep::Next => {
                let query = pane
                    .search
                    .as_ref()
                    .map(|search| search.read(cx).text().to_string())
                    .unwrap_or_default();
                let forward = matches!(step, crate::ui::SearchStep::Next);
                pane.term.find(&query, forward);
            }
        }
    }

    /// Abre o menu de copiar/selecionar tudo/limpar na posição do clique.
    pub fn open_terminal_menu(&mut self, position: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        self.terminal_menu = Some(position);
        self.menu_anim = 0.0;
        cx.notify();
    }

    /// Copia o texto selecionado para a área de transferência.
    pub fn copy_active(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self
            .active_pane()
            .and_then(|pane| pane.term.selection_text())
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    /// Define (ou limpa) uma cor personalizada do terminal e reaplica o tema.
    pub fn set_terminal_color(&mut self, key: &str, value: Option<String>) {
        let settings = &mut self.store.state.settings;
        match key {
            "term-bg" => settings.terminal_background = value,
            "term-fg" => settings.terminal_foreground = value,
            "term-sel" => settings.terminal_selection = value,
            "term-seltext" => settings.terminal_selection_text = value,
            _ => {}
        }
        self.store.save();
        self.apply_settings();
    }

    pub fn apply_settings(&mut self) {
        self.theme = Theme::from_settings(&self.store.state.settings);
        let size = self.store.state.settings.font_size as usize;
        for tab in &mut self.tabs {
            for pane in &mut tab.panes {
                pane.term.resize(pane.term.cols, size.max(8));
            }
        }
    }

    pub(crate) fn key_to_bytes(keystroke: &Keystroke) -> Option<Vec<u8>> {
        let modifiers = keystroke.modifiers;
        if modifiers.control {
            return None;
        }
        let key = keystroke.key.as_str();
        let bytes = match key {
            "enter" => b"\r".to_vec(),
            "backspace" => vec![0x7f],
            "tab" => b"\t".to_vec(),
            "escape" => vec![0x1b],
            "up" => b"\x1b[A".to_vec(),
            "down" => b"\x1b[B".to_vec(),
            "right" => b"\x1b[C".to_vec(),
            "left" => b"\x1b[D".to_vec(),
            "home" => b"\x1b[H".to_vec(),
            "end" => b"\x1b[F".to_vec(),
            "delete" => b"\x1b[3~".to_vec(),
            "space" => b" ".to_vec(),
            _ => {
                if modifiers.alt {
                    let mut out = vec![0x1b];
                    out.extend(key.as_bytes());
                    out
                } else {
                    key.as_bytes().to_vec()
                }
            }
        };
        Some(bytes)
    }

    pub(crate) fn handle_shortcut(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let modifiers = keystroke.modifiers;
        let key = keystroke.key.as_str();
        if !modifiers.control || modifiers.alt || modifiers.platform {
            return false;
        }
        match (key, modifiers.shift) {
            ("t", false) => {
                self.modal = Some(Modal::Picker);
                true
            }
            (",", false) => {
                self.modal = Some(Modal::Settings);
                true
            }
            ("b", true) => {
                self.sidebar = !self.sidebar;
                true
            }
            ("l", true) => {
                self.toggle_log(cx);
                true
            }
            ("f", true) => {
                self.toggle_search(cx);
                true
            }
            ("w", true) => {
                self.close_active_pane();
                cx.notify();
                true
            }
            ("k", false) => {
                self.sidebar = true;
                self.sidebar_snippets = false;
                true
            }
            ("n", true) => {
                self.open_host_form(None, cx);
                true
            }
            _ => false,
        }
    }
}

/// Payload de arrasto de um painel (cabeçalho), como o `draggingPane` do app original.
#[derive(Clone)]
pub struct PaneDrag {
    pub tab: u64,
    pub pane: u64,
}

/// Payload de arrasto de uma aba (barra de abas), como `draggingTabId`.
#[derive(Clone)]
pub struct TabDrag {
    pub tab: u64,
}

/// Imagem que acompanha o cursor durante o arrasto (rótulo do painel ou da aba).
pub struct DragGhost {
    pub label: String,
}

impl Render for DragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(9.0))
            .h(px(26.0))
            .flex()
            .items_center()
            .rounded(px(6.0))
            .border_1()
            .border_color(gpui::rgba(0x000000_40))
            .bg(gpui::rgba(0x1b1f27_ee))
            .text_size(px(11.5))
            .text_color(gpui::rgb(0xe6e9ef))
            .child(self.label.clone())
    }
}
