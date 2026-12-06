//! Tokens de cor do Avelog, traduzidos do `styles.css` da versão anterior.
//! Cada tema define a mesma paleta escura/clara e o destaque é livre.

use gpui::{Hsla, Rgba};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeName {
    Dark,
    Midnight,
    Graphite,
    GraphiteLight,
    Ocean,
    Forest,
    Nebula,
    Sunset,
    Rose,
    Coffee,
    Light,
    Paper,
}

impl ThemeName {
    pub const ALL: [ThemeName; 12] = [
        ThemeName::Dark,
        ThemeName::Midnight,
        ThemeName::Graphite,
        ThemeName::GraphiteLight,
        ThemeName::Ocean,
        ThemeName::Forest,
        ThemeName::Nebula,
        ThemeName::Sunset,
        ThemeName::Rose,
        ThemeName::Coffee,
        ThemeName::Light,
        ThemeName::Paper,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ThemeName::Dark => "dark",
            ThemeName::Midnight => "midnight",
            ThemeName::Graphite => "graphite",
            ThemeName::GraphiteLight => "graphite-light",
            ThemeName::Ocean => "ocean",
            ThemeName::Forest => "forest",
            ThemeName::Nebula => "nebula",
            ThemeName::Sunset => "sunset",
            ThemeName::Rose => "rose",
            ThemeName::Coffee => "coffee",
            ThemeName::Light => "light",
            ThemeName::Paper => "paper",
        }
    }

    /// `arctic` é o antigo nome do Grafite claro; o original migra ao ler.
    pub fn from_id(id: &str) -> ThemeName {
        match id {
            "midnight" => ThemeName::Midnight,
            "graphite" => ThemeName::Graphite,
            "graphite-light" | "arctic" => ThemeName::GraphiteLight,
            "ocean" => ThemeName::Ocean,
            "forest" => ThemeName::Forest,
            "nebula" => ThemeName::Nebula,
            "sunset" => ThemeName::Sunset,
            "rose" => ThemeName::Rose,
            "coffee" => ThemeName::Coffee,
            "light" => ThemeName::Light,
            "paper" => ThemeName::Paper,
            _ => ThemeName::Dark,
        }
    }

    /// `isLightTheme()` do original: Claro e Papel.
    pub fn is_light(self) -> bool {
        matches!(self, ThemeName::Light | ThemeName::Paper)
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Dark => "Escuro",
            ThemeName::Midnight => "Meia-noite",
            ThemeName::Graphite => "Grafite",
            ThemeName::GraphiteLight => "Grafite claro",
            ThemeName::Ocean => "Oceano",
            ThemeName::Forest => "Floresta",
            ThemeName::Nebula => "Nebulosa",
            ThemeName::Sunset => "Pôr do sol",
            ThemeName::Rose => "Rosé",
            ThemeName::Coffee => "Café",
            ThemeName::Light => "Claro",
            ThemeName::Paper => "Papel",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemeName::Dark => "Padrão do Avelog",
            ThemeName::Midnight => "Preto profundo",
            ThemeName::Graphite => "Cinza escuro neutro",
            ThemeName::GraphiteLight => "Cinza grafite mais claro",
            ThemeName::Ocean => "Azul profundo",
            ThemeName::Forest => "Verde profundo",
            ThemeName::Nebula => "Roxo cósmico",
            ThemeName::Sunset => "Âmbar e terracota",
            ThemeName::Rose => "Vinho e magenta",
            ThemeName::Coffee => "Marrom aconchegante",
            ThemeName::Light => "Para ambientes claros",
            ThemeName::Paper => "Claro e aconchegante",
        }
    }

    /// Duas cores da prévia do cartão de tema (`preview` no original).
    pub fn preview(self) -> [Hsla; 2] {
        match self {
            ThemeName::Dark => [hex(0x0b0e14), hex(0x151b25)],
            ThemeName::Midnight => [hex(0x05070c), hex(0x10141c)],
            ThemeName::Graphite => [hex(0x060606), hex(0x121212)],
            ThemeName::GraphiteLight => [hex(0x111111), hex(0x1d1d1d)],
            ThemeName::Ocean => [hex(0x061018), hex(0x0d2030)],
            ThemeName::Forest => [hex(0x071009), hex(0x0f2114)],
            ThemeName::Nebula => [hex(0x0b0815), hex(0x181127)],
            ThemeName::Sunset => [hex(0x140b09), hex(0x241610)],
            ThemeName::Rose => [hex(0x12080d), hex(0x21101a)],
            ThemeName::Coffee => [hex(0x100d0a), hex(0x1f1914)],
            ThemeName::Light => [hex(0xeef1f7), hex(0xffffff)],
            ThemeName::Paper => [hex(0xf4f0e8), hex(0xfffdf9)],
        }
    }
}

#[derive(Clone)]
pub struct Theme {
    pub bg: Hsla,
    pub bg_soft: Hsla,
    pub bg_elevated: Hsla,
    pub panel: Hsla,
    pub panel_2: Hsla,
    pub panel_3: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text_soft: Hsla,
    pub muted: Hsla,
    pub muted_2: Hsla,
    pub accent: Hsla,
    pub accent_2: Hsla,
    pub accent_contrast: Hsla,
    pub accent_text: Hsla,
    pub accent_soft: Hsla,
    pub accent_border: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub success: Hsla,
    pub moss: Hsla,
    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub terminal_bg: Hsla,
    /// Cor padrão do texto no terminal para o tema (`TERMINAL_COLORS`).
    pub terminal_fg: Hsla,
    /// Cores das abas: `--tab-bg`, `-hover`, `-active` e `-border-active`.
    pub tab_bg: Hsla,
    pub tab_bg_hover: Hsla,
    pub tab_bg_active: Hsla,
    pub tab_border_active: Hsla,
    /// Cores do terminal definidas em Configurações (`null` = cor do tema).
    pub terminal_fg_override: Option<Hsla>,
    pub terminal_selection_override: Option<Hsla>,
    pub terminal_selection_text_override: Option<Hsla>,
    pub is_light: bool,
}

pub const ACCENT_COLORS: [(&str, u32); 22] = [
    ("violet", 0x8b7cff),
    ("blue", 0x4f8cff),
    ("sky", 0x38bdf8),
    ("cyan", 0x22d3ee),
    ("teal", 0x2dd4bf),
    ("green", 0x3ddc97),
    ("lime", 0xa3e635),
    ("yellow", 0xfacc15),
    ("orange", 0xffa94d),
    ("red", 0xff6b6b),
    ("rose", 0xff6b8a),
    ("pink", 0xff6bb5),
    ("indigo", 0x6366f1),
    ("navy", 0x3b5bdb),
    ("emerald", 0x0e8a63),
    ("forest", 0x2f855a),
    ("olive", 0x6b7f2a),
    ("bronze", 0xa86a1f),
    ("maroon", 0x9b2c2c),
    ("burgundy", 0x9d174d),
    ("plum", 0x7c3aed),
    ("slate", 0x64748b),
];

pub const DEFAULT_ACCENT: &str = "#8b7cff";

/// Família de UI resolvida pelo GPUI como a fonte do sistema (`--font-ui`).
pub const UI_FONT: &str = ".SystemUIFont";

/// `fontStack()` do original: a primeira família instalada da pilha.
/// No macOS o CSS cai em Menlo (a `monospace` do sistema), no Windows em
/// Cascadia Mono/Consolas e no Linux em DejaVu Sans Mono.
pub fn mono_font(family: &str) -> &'static str {
    match family {
        "Cascadia Mono" | "Cascadia Code" => {
            if cfg!(target_os = "macos") {
                "Menlo"
            } else {
                "Cascadia Mono"
            }
        }
        "Consolas" => {
            if cfg!(target_os = "macos") {
                "Menlo"
            } else {
                "Consolas"
            }
        }
        "JetBrains Mono" => "JetBrains Mono",
        "Fira Code" => "Fira Code",
        "Lucida Console" => {
            if cfg!(target_os = "macos") {
                "Menlo"
            } else {
                "Lucida Console"
            }
        }
        "Courier New" => "Courier New",
        _ => {
            if cfg!(target_os = "macos") {
                "Menlo"
            } else if cfg!(target_os = "windows") {
                "Consolas"
            } else {
                "DejaVu Sans Mono"
            }
        }
    }
}

/// `accentColor()` do original: aceita hexadecimal ou o nome antigo salvo no cofre.
pub fn accent_color(value: &str) -> Hsla {
    let value = value.trim().to_lowercase();
    if let Some(rgb) = parse_hex(&value) {
        return rgb;
    }
    let found = ACCENT_COLORS
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, rgb)| *rgb)
        .unwrap_or(0x8b7cff);
    hex(found)
}

pub fn hex(value: u32) -> Hsla {
    let rgba = Rgba {
        r: ((value >> 16) & 0xff) as f32 / 255.0,
        g: ((value >> 8) & 0xff) as f32 / 255.0,
        b: (value & 0xff) as f32 / 255.0,
        a: 1.0,
    };
    Hsla::from(rgba)
}

pub fn alpha(color: Hsla, a: f32) -> Hsla {
    Hsla { a, ..color }
}

/// `color-mix(in srgb, first weight%, second)`
pub fn mix(first: Hsla, second: Hsla, weight: f32) -> Hsla {
    let w = weight.clamp(0.0, 1.0);
    let to_rgba = |c: Hsla| Rgba::from(c);
    let a = to_rgba(first);
    let b = to_rgba(second);
    Hsla::from(Rgba {
        r: a.r * w + b.r * (1.0 - w),
        g: a.g * w + b.g * (1.0 - w),
        b: a.b * w + b.b * (1.0 - w),
        a: a.a * w + b.a * (1.0 - w),
    })
}

pub fn shade(value: Hsla, amount: f32) -> Hsla {
    let rgba = Rgba::from(value);
    let target = if amount < 0.0 { 0.0 } else { 1.0 };
    let ratio = amount.abs().min(1.0);
    Hsla::from(Rgba {
        r: rgba.r + (target - rgba.r) * ratio,
        g: rgba.g + (target - rgba.g) * ratio,
        b: rgba.b + (target - rgba.b) * ratio,
        a: rgba.a,
    })
}

pub fn luminance(value: Hsla) -> f32 {
    let rgba = Rgba::from(value);
    let channel = |c: f32| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgba.r) + 0.7152 * channel(rgba.g) + 0.0722 * channel(rgba.b)
}

/// `contrastColor()`: texto com maior contraste sobre o destaque.
pub fn contrast_color(value: Hsla) -> Hsla {
    let light = luminance(value);
    let dark = luminance(hex(0x0b1220));
    let white_contrast = 1.05 / (light + 0.05);
    let dark_contrast = (light + 0.05) / (dark + 0.05);
    if dark_contrast > white_contrast {
        hex(0x0b1220)
    } else {
        hex(0xffffff)
    }
}

/// `accentText`: variante legível do destaque sobre o fundo do app.
pub fn accent_text(name: ThemeName, accent: Hsla) -> Hsla {
    match name {
        ThemeName::Light => mix(accent, hex(0x0b1220), 0.45),
        ThemeName::Paper => mix(accent, hex(0x2b2418), 0.45),
        _ => {
            if luminance(accent) < 0.2 {
                mix(accent, hex(0xffffff), 0.68)
            } else {
                accent
            }
        }
    }
}

/// Cor a partir de matiz (0–360), saturação e luminosidade (0–1).
/// Usada pelas amostras do seletor de cor (o `<input type="color">` do original).
pub fn hsl(hue: f32, saturation: f32, lightness: f32) -> Hsla {
    let h = hue.rem_euclid(360.0) / 60.0;
    let s = saturation.clamp(0.0, 1.0);
    let l = lightness.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Hsla::from(Rgba {
        r: r + m,
        g: g + m,
        b: b + m,
        a: 1.0,
    })
}

pub fn parse_hex(value: &str) -> Option<Hsla> {
    let value = value.trim().trim_start_matches('#');
    if value.len() != 6 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(value, 16).ok().map(hex)
}

pub fn to_hex(value: Hsla) -> String {
    let rgba = Rgba::from(value);
    format!(
        "#{:02x}{:02x}{:02x}",
        (rgba.r * 255.0).round() as u8,
        (rgba.g * 255.0).round() as u8,
        (rgba.b * 255.0).round() as u8
    )
}

struct Palette {
    bg: u32,
    bg_soft: u32,
    bg_elevated: u32,
    panel: u32,
    panel_2: u32,
    panel_3: u32,
    border: u32,
    border_strong: u32,
    text: u32,
    text_soft: u32,
    muted: u32,
    muted_2: u32,
    terminal_bg: u32,
    terminal_fg: u32,
}

impl Theme {
    pub fn new(name: ThemeName, accent_value: &str) -> Theme {
        let palette = match name {
            ThemeName::Dark => Palette {
                bg: 0x0b0e14,
                bg_soft: 0x0d1118,
                bg_elevated: 0x10151d,
                panel: 0x0f141c,
                panel_2: 0x151b25,
                panel_3: 0x1b2230,
                border: 0x1f2734,
                border_strong: 0x2b3547,
                text: 0xe7eaf1,
                text_soft: 0xc6ccd8,
                muted: 0x8d97ab,
                muted_2: 0x667085,
                terminal_bg: 0x080b10,
                terminal_fg: 0xd7dce6,
            },
            ThemeName::Midnight => Palette {
                bg: 0x05070c,
                bg_soft: 0x070a10,
                bg_elevated: 0x090d14,
                panel: 0x080c12,
                panel_2: 0x0e131c,
                panel_3: 0x151b26,
                border: 0x18202c,
                border_strong: 0x253042,
                text: 0xe4e8f0,
                text_soft: 0xbcc4d2,
                muted: 0x7f8a9e,
                muted_2: 0x596477,
                terminal_bg: 0x030509,
                terminal_fg: 0xd7dce6,
            },
            ThemeName::Graphite => Palette {
                bg: 0x060606,
                bg_soft: 0x090909,
                bg_elevated: 0x0c0c0c,
                panel: 0x0a0a0a,
                panel_2: 0x121212,
                panel_3: 0x1a1a1a,
                border: 0x232323,
                border_strong: 0x323232,
                text: 0xececec,
                text_soft: 0xc9c9c9,
                muted: 0x909090,
                muted_2: 0x686868,
                terminal_bg: 0x020202,
                terminal_fg: 0xdedede,
            },
            ThemeName::GraphiteLight => Palette {
                bg: 0x111111,
                bg_soft: 0x141414,
                bg_elevated: 0x181818,
                panel: 0x151515,
                panel_2: 0x1d1d1d,
                panel_3: 0x262626,
                border: 0x323232,
                border_strong: 0x454545,
                text: 0xf1f1f1,
                text_soft: 0xd3d3d3,
                muted: 0x9d9d9d,
                muted_2: 0x757575,
                terminal_bg: 0x0c0c0c,
                terminal_fg: 0xd9d9d9,
            },
            ThemeName::Ocean => Palette {
                bg: 0x061018,
                bg_soft: 0x07141d,
                bg_elevated: 0x091925,
                panel: 0x081620,
                panel_2: 0x0d2030,
                panel_3: 0x132a3d,
                border: 0x193548,
                border_strong: 0x244860,
                text: 0xe2edf5,
                text_soft: 0xbcd1e0,
                muted: 0x8199ab,
                muted_2: 0x5d7487,
                terminal_bg: 0x030b12,
                terminal_fg: 0xd6e4ef,
            },
            ThemeName::Forest => Palette {
                bg: 0x071009,
                bg_soft: 0x09150c,
                bg_elevated: 0x0b1a0f,
                panel: 0x09160d,
                panel_2: 0x0f2114,
                panel_3: 0x152c1b,
                border: 0x1b3723,
                border_strong: 0x274c32,
                text: 0xe3efe6,
                text_soft: 0xbfd4c5,
                muted: 0x829a89,
                muted_2: 0x5e7665,
                terminal_bg: 0x030a05,
                terminal_fg: 0xd8e6dc,
            },
            ThemeName::Nebula => Palette {
                bg: 0x0b0815,
                bg_soft: 0x0e0a1a,
                bg_elevated: 0x120d21,
                panel: 0x100b1d,
                panel_2: 0x181127,
                panel_3: 0x211733,
                border: 0x2b1f42,
                border_strong: 0x3d2d5c,
                text: 0xece7f7,
                text_soft: 0xd0c6e8,
                muted: 0x9b8fb8,
                muted_2: 0x74688f,
                terminal_bg: 0x07050f,
                terminal_fg: 0xded6ee,
            },
            ThemeName::Sunset => Palette {
                bg: 0x140b09,
                bg_soft: 0x180e0b,
                bg_elevated: 0x1d120e,
                panel: 0x1a0f0b,
                panel_2: 0x241610,
                panel_3: 0x2f1d15,
                border: 0x40281d,
                border_strong: 0x5a3828,
                text: 0xf5e7de,
                text_soft: 0xdfc8b9,
                muted: 0xb0917f,
                muted_2: 0x876b5a,
                terminal_bg: 0x0d0604,
                terminal_fg: 0xf0d9cc,
            },
            ThemeName::Rose => Palette {
                bg: 0x12080d,
                bg_soft: 0x160a11,
                bg_elevated: 0x1b0d15,
                panel: 0x170a11,
                panel_2: 0x21101a,
                panel_3: 0x2c1623,
                border: 0x3b1d2e,
                border_strong: 0x552b42,
                text: 0xf4e6ed,
                text_soft: 0xddc4d0,
                muted: 0xad8b9b,
                muted_2: 0x856576,
                terminal_bg: 0x0b0408,
                terminal_fg: 0xf1d7e2,
            },
            ThemeName::Coffee => Palette {
                bg: 0x100d0a,
                bg_soft: 0x14100c,
                bg_elevated: 0x19140f,
                panel: 0x16110d,
                panel_2: 0x1f1914,
                panel_3: 0x2a211a,
                border: 0x382c23,
                border_strong: 0x4e3d30,
                text: 0xf0e8df,
                text_soft: 0xd7cab9,
                muted: 0xa89986,
                muted_2: 0x80725f,
                terminal_bg: 0x0a0705,
                terminal_fg: 0xeadccb,
            },
            ThemeName::Light => Palette {
                bg: 0xeef1f7,
                bg_soft: 0xf3f5fa,
                bg_elevated: 0xf8f9fc,
                panel: 0xffffff,
                panel_2: 0xf2f4f9,
                panel_3: 0xe8ecf4,
                border: 0xdde2ec,
                border_strong: 0xc9d1df,
                text: 0x1b2232,
                text_soft: 0x344055,
                muted: 0x5e6a80,
                muted_2: 0x7c879a,
                terminal_bg: 0xfbfcfe,
                terminal_fg: 0x24292f,
            },
            ThemeName::Paper => Palette {
                bg: 0xf4f0e8,
                bg_soft: 0xf8f5ef,
                bg_elevated: 0xfcfaf6,
                panel: 0xfffdf9,
                panel_2: 0xf4efe6,
                panel_3: 0xeae3d7,
                border: 0xded5c6,
                border_strong: 0xcbbfa9,
                text: 0x2b2418,
                text_soft: 0x473d2d,
                muted: 0x716451,
                muted_2: 0x8d7f6b,
                terminal_bg: 0xfdfaf4,
                terminal_fg: 0x332b1f,
            },
        };
        let light = name.is_light();
        let accent = accent_color(accent_value);
        // Papel e Claro têm os mesmos semânticos claros do CSS; o Papel usa a
        // paleta terrosa própria do tema.
        let (danger, success, moss, warning) = match name {
            ThemeName::Paper => (hex(0xb3261e), hex(0x4e6b2f), hex(0x66704f), hex(0x8a5a00)),
            ThemeName::Light => (hex(0xd92d3f), hex(0x168a5b), hex(0x5f7d5a), hex(0xa76a00)),
            _ => (hex(0xff6b6b), hex(0x3ddc97), hex(0x9db38f), hex(0xffb454)),
        };
        let background = hex(palette.bg);
        Theme {
            bg: background,
            bg_soft: hex(palette.bg_soft),
            bg_elevated: hex(palette.bg_elevated),
            panel: hex(palette.panel),
            panel_2: hex(palette.panel_2),
            panel_3: hex(palette.panel_3),
            border: hex(palette.border),
            border_strong: hex(palette.border_strong),
            text: hex(palette.text),
            text_soft: hex(palette.text_soft),
            muted: hex(palette.muted),
            muted_2: hex(palette.muted_2),
            accent,
            accent_2: shade(accent, -0.16),
            accent_contrast: contrast_color(accent),
            accent_text: accent_text(name, accent),
            accent_soft: mix(accent, background, 0.14),
            accent_border: mix(accent, background, 0.38),
            danger,
            danger_soft: alpha(danger, if light { 0.09 } else { 0.12 }),
            success,
            moss,
            warning,
            warning_soft: alpha(warning, if light { 0.10 } else { 0.12 }),
            terminal_bg: hex(palette.terminal_bg),
            terminal_fg: hex(palette.terminal_fg),
            // `--tab-bg` desce abaixo do fundo no escuro; `--tab-bg-active`
            // sobe um pouco acima do painel. Nos temas claros os tokens usam
            // direto as camadas do painel.
            tab_bg: if light {
                hex(palette.panel_3)
            } else {
                mix(hex(palette.bg), hex(0x000000), 0.86)
            },
            tab_bg_hover: hex(palette.panel_2),
            tab_bg_active: if light {
                hex(palette.panel)
            } else {
                mix(hex(palette.panel_3), hex(0xffffff), 0.92)
            },
            tab_border_active: mix(accent, hex(palette.border_strong), 0.52),
            terminal_fg_override: None,
            terminal_selection_override: None,
            terminal_selection_text_override: None,
            is_light: light,
        }
    }

    /// Tema com as cores personalizadas do terminal aplicadas (fundo, texto, seleção).
    pub fn from_settings(settings: &crate::store::Settings) -> Theme {
        let mut theme = Theme::new(ThemeName::from_id(&settings.theme), &settings.accent);
        if let Some(bg) = settings.terminal_background.as_deref().and_then(parse_hex) {
            theme.terminal_bg = bg;
        }
        theme.terminal_fg_override = settings.terminal_foreground.as_deref().and_then(parse_hex);
        theme.terminal_selection_override =
            settings.terminal_selection.as_deref().and_then(parse_hex);
        theme.terminal_selection_text_override = settings
            .terminal_selection_text
            .as_deref()
            .and_then(parse_hex);
        theme
    }

    /// `hostTerminalTheme()`: as cores do host vencem as globais; sem host nas
    /// cores do próprio campo, vale a configuração de Configurações.
    pub fn with_host(&self, host: Option<&crate::store::Host>) -> Theme {
        let Some(host) = host else {
            return self.clone();
        };
        let mut theme = self.clone();
        if let Some(bg) = host.terminal_background.as_deref().and_then(parse_hex) {
            theme.terminal_bg = bg;
        }
        if let Some(fg) = host.terminal_foreground.as_deref().and_then(parse_hex) {
            theme.terminal_fg_override = Some(fg);
        }
        if let Some(selection) = host.terminal_selection.as_deref().and_then(parse_hex) {
            theme.terminal_selection_override = Some(selection);
        }
        if let Some(text) = host.terminal_selection_text.as_deref().and_then(parse_hex) {
            theme.terminal_selection_text_override = Some(text);
        }
        theme
    }

    /// Cor padrão do texto no terminal, já com as personalizações.
    pub fn terminal_foreground(&self) -> Hsla {
        self.terminal_fg_override.unwrap_or(self.terminal_fg)
    }
}
