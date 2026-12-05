use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, actions, point, px,
    size,
};

#[cfg(target_os = "macos")]
use gpui::{KeyBinding, Menu, MenuItem};

mod anim;
mod app;
mod dialogs;
mod flags;
mod icons;
mod input;
mod layout;
mod logger;
mod mem;
mod net;
mod store;
mod term;
mod theme;
mod ui;

use app::{Launch, Root};

// Ações do menu do macOS: ⌘Q encerra o app e ⌘W fecha a janela.
actions!(avelog, [Quit, CloseWindow]);

/// Uso: `avelog [usuario@]host[:porta] [--telnet]`, com `AVELOG_PASSWORD` opcional.
fn parse_launch() -> Option<Launch> {
    let mut protocol = "ssh".to_string();
    let mut target = None;
    for argument in std::env::args().skip(1) {
        if argument == "--telnet" {
            protocol = "telnet".to_string();
        } else if !argument.starts_with('-') {
            target = Some(argument);
        }
    }
    let target = target?;
    let (user, rest) = match target.split_once('@') {
        Some((user, rest)) => (user.to_string(), rest.to_string()),
        None => (String::new(), target),
    };
    let (address, port) = match rest.rsplit_once(':') {
        Some((address, port)) => (address.to_string(), port.parse::<u16>().unwrap_or(22)),
        None => (rest, 22),
    };
    let port = if protocol == "telnet" && port == 22 {
        23
    } else {
        port
    };
    Some(Launch {
        protocol,
        address,
        port,
        username: user,
        password: std::env::var("AVELOG_PASSWORD").ok(),
    })
}

fn open_window(launch: Option<Launch>, cx: &mut App) {
    let store = store::Store::load();
    let theme = theme::Theme::from_settings(&store.state.settings);
    let bounds = Bounds::centered(None, size(px(1180.0), px(720.0)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(900.0), px(560.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("Avelog".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(13.0), px(14.0))),
        }),
        ..Default::default()
    };
    if flags::debug() {
        eprintln!(
            "[avelog] store {:?} launch={:?}",
            store.dir,
            launch.as_ref().map(|l| l.address.clone())
        );
    }
    let root = cx.new(|cx| Root::new(store, theme, launch, cx));
    if flags::debug() {
        eprintln!("[avelog] opening window");
    }
    if cx.open_window(options, move |_window, _cx| root).is_err() {
        cx.quit();
    }
}

fn main() {
    crate::mem::watch();
    let application = Application::new().with_assets(icons::Assets);
    // No macOS, fechar a janela deixa o app aberto; o ícone do Dock reabre.
    application.on_reopen(|cx| {
        if cx.windows().is_empty() {
            open_window(None, cx);
        }
    });
    application.run(|cx: &mut App| {
        #[cfg(target_os = "macos")]
        {
            // No macOS os atalhos e o menu são do sistema; nos outros sistemas o
            // app não tem barra de menus (no Windows, Alt+F4 fecha a janela).
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-w", CloseWindow, None),
            ]);
            cx.set_menus(vec![
                Menu {
                    name: "Avelog".into(),
                    items: vec![MenuItem::action("Sair do Avelog", Quit)],
                },
                Menu {
                    name: "Arquivo".into(),
                    items: vec![MenuItem::action("Fechar janela", CloseWindow)],
                },
            ]);
        }

        cx.on_action(|_: &Quit, cx: &mut App| cx.quit());
        // Sem janela, encerra onde fechar a última janela encerra o app.
        cx.on_window_closed(|cx| {
            if !cfg!(target_os = "macos") && cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        open_window(parse_launch(), cx);
        cx.activate(true);
    });
}
