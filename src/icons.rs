//! Ícones SVG do lucide e o logo do Avelog.
//! O GPUI rasteriza o SVG e pinta com a cor do texto (`currentColor`).

use gpui::{AssetSource, Result, SharedString, Svg, prelude::*, px, svg};
use std::borrow::Cow;

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        pub const FILES: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../assets/icons/", $name))),)*
        ];
    };
}

icons!(
    "alert-circle.svg",
    "alert-triangle.svg",
    "braces.svg",
    "check-circle-2.svg",
    "chevron-down.svg",
    "chevron-up.svg",
    "circle.svg",
    "columns-2.svg",
    "command.svg",
    "copy.svg",
    "eraser.svg",
    "file-key-2.svg",
    "file-text.svg",
    "folder-plus.svg",
    "folder.svg",
    "grip-vertical.svg",
    "info.svg",
    "key-round.svg",
    "lock.svg",
    "more-horizontal.svg",
    "network.svg",
    "palette.svg",
    "panel-left-close.svg",
    "panel-left.svg",
    "pencil.svg",
    "play-filled.svg",
    "plus.svg",
    "refresh-cw.svg",
    "rotate-ccw.svg",
    "rows-2.svg",
    "search.svg",
    "server-plus.svg",
    "server.svg",
    "settings.svg",
    "shield-alert.svg",
    "shield-check.svg",
    "square.svg",
    "star-filled.svg",
    "star.svg",
    "terminal.svg",
    "trash-2.svg",
    "x.svg",
    "zap.svg",
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "logo.svg" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/logo.svg"))));
        }
        let found = FILES.iter().find(|(name, _)| *name == path);
        if found.is_none() && crate::flags::debug() {
            eprintln!("[icons] faltando: {path}");
        }
        Ok(found.map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

/// Um ícone lucide do tamanho pedido, na cor do texto.
/// Anel de carregamento (`.boot-spinner`): gira 360° a cada 800 ms, como no CSS.
pub fn spinner(start: std::time::Instant, theme: &crate::theme::Theme, size: f32) -> Svg {
    use gpui::Transformation;
    let turns = (start.elapsed().as_secs_f32() % 0.8) / 0.8;
    svg()
        .path(crate::icons::TERMINAL)
        .flex_none()
        .w(px(size))
        .h(px(size))
        .text_color(theme.accent)
        .with_transformation(Transformation::rotate(gpui::Radians(
            turns * std::f32::consts::TAU,
        )))
}

pub fn icon(path: &'static str, size: f32, color: impl Into<gpui::Hsla>) -> Svg {
    svg()
        .path(path)
        .flex_none()
        .w(px(size))
        .h(px(size))
        .text_color(color)
}

pub const PANEL_LEFT: &str = "panel-left.svg";
pub const PANEL_LEFT_CLOSE: &str = "panel-left-close.svg";
pub const SETTINGS: &str = "settings.svg";
pub const PLUS: &str = "plus.svg";
pub const X: &str = "x.svg";
pub const COLUMNS_2: &str = "columns-2.svg";
pub const ROWS_2: &str = "rows-2.svg";
pub const BRACES: &str = "braces.svg";
pub const SERVER: &str = "server.svg";
pub const SERVER_PLUS: &str = "server-plus.svg";
pub const SEARCH: &str = "search.svg";
pub const STAR: &str = "star.svg";
pub const STAR_FILLED: &str = "star-filled.svg";
pub const PLAY_FILLED: &str = "play-filled.svg";
pub const TERMINAL: &str = "terminal.svg";
pub const NETWORK: &str = "network.svg";
pub const FOLDER: &str = "folder.svg";
pub const FOLDER_PLUS: &str = "folder-plus.svg";
pub const CHEVRON_DOWN: &str = "chevron-down.svg";
pub const CHEVRON_UP: &str = "chevron-up.svg";
pub const KEY_ROUND: &str = "key-round.svg";
pub const PENCIL: &str = "pencil.svg";
pub const TRASH_2: &str = "trash-2.svg";
pub const MORE_HORIZONTAL: &str = "more-horizontal.svg";
pub const CIRCLE: &str = "circle.svg";
pub const SHIELD_CHECK: &str = "shield-check.svg";
pub const COMMAND: &str = "command.svg";
pub const FILE_TEXT: &str = "file-text.svg";
pub const CHECK_CIRCLE: &str = "check-circle-2.svg";
pub const ALERT_CIRCLE: &str = "alert-circle.svg";
pub const ALERT_TRIANGLE: &str = "alert-triangle.svg";
pub const INFO: &str = "info.svg";
pub const GRIP_VERTICAL: &str = "grip-vertical.svg";
pub const SQUARE: &str = "square.svg";
pub const ERASER: &str = "eraser.svg";
pub const COPY: &str = "copy.svg";
pub const REFRESH_CW: &str = "refresh-cw.svg";
pub const ROTATE_CCW: &str = "rotate-ccw.svg";
pub const LOCK: &str = "lock.svg";
pub const PALETTE: &str = "palette.svg";
pub const ZAP: &str = "zap.svg";
pub const SHIELD_ALERT: &str = "shield-alert.svg";
pub const FILE_KEY_2: &str = "file-key-2.svg";
