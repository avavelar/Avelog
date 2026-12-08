//! Cofre local: hosts, grupos, chaves, snippets e configurações.
//!
//! O Avelog 1.x (Electron) grava `avelog-data.json` com os segredos cifrados
//! em AES-256-GCM; a chave AES fica no `Local State`, protegida por DPAPI. O
//! porte 2.x grava `state.json` (sem segredos) e `secrets.enc` (AES-256-GCM),
//! ambos ao lado de `vault.key`. A migração é feita uma única vez, com backup
//! datado e sem alterar os arquivos originais.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fs;
#[cfg(unix)]
use std::io::Write as _;
use std::path::{Path, PathBuf};

const STATE_VERSION: u32 = 1;
const HEX: &[u8; 16] = b"0123456789abcdef";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub id: String,
    pub label: String,
    pub address: String,
    pub port: u16,
    #[serde(default = "ssh_protocol")]
    pub protocol: String,
    #[serde(default)]
    pub username: String,
    #[serde(default = "auto_auth")]
    pub auth_method: String,
    #[serde(default)]
    pub group_id: Option<String>,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub has_password: bool,
    /// Cores do terminal próprias do host (`null` = usa a cor global).
    #[serde(default)]
    pub terminal_background: Option<String>,
    #[serde(default)]
    pub terminal_foreground: Option<String>,
    #[serde(default)]
    pub terminal_selection: Option<String>,
    #[serde(default)]
    pub terminal_selection_text: Option<String>,
    #[serde(default)]
    pub key_id: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub last_connected_at: Option<u64>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

fn ssh_protocol() -> String {
    "ssh".into()
}
fn auto_auth() -> String {
    "auto".into()
}
fn password_auth() -> String {
    "password".into()
}
fn default_color() -> String {
    "#8b7cff".into()
}

impl Host {
    pub fn new(address: &str) -> Host {
        let now = now_ms();
        Host {
            id: new_id(),
            label: address.to_string(),
            address: address.to_string(),
            port: if address.starts_with("telnet://") {
                23
            } else {
                22
            },
            protocol: "ssh".into(),
            username: String::new(),
            auth_method: "auto".into(),
            group_id: None,
            color: default_color(),
            tags: Vec::new(),
            favorite: false,
            has_password: false,
            terminal_background: None,
            terminal_foreground: None,
            terminal_selection: None,
            terminal_selection_text: None,
            key_id: None,
            fingerprint: None,
            last_connected_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn address_text(&self) -> String {
        let user = if self.username.is_empty() {
            String::new()
        } else {
            format!("{}@", self.username)
        };
        let port = if self.port == if self.protocol == "telnet" { 23 } else { 22 } {
            String::new()
        } else {
            format!(":{}", self.port)
        };
        format!("{user}{}{port}", self.address)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SshKeyInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "type", default)]
    pub key_type: String,
    #[serde(default)]
    pub has_passphrase: bool,
    /// SHA-256 do conteúdo da chave, como no Electron. Serve para não
    /// reimportar uma chave que o usuário já removeu.
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub id: String,
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub created_at: u64,
}

fn default_font() -> String {
    "Cascadia Mono".into()
}
fn default_font_size() -> f32 {
    14.0
}
fn default_cursor() -> String {
    "bar".into()
}
fn default_scrollback() -> usize {
    5000
}
fn default_theme() -> String {
    "dark".into()
}
fn default_accent() -> String {
    "#8b7cff".into()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_font")]
    pub font_family: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default = "default_cursor")]
    pub cursor_style: String,
    #[serde(default = "default_scrollback")]
    pub scrollback: usize,
    #[serde(default)]
    pub copy_on_select: bool,
    #[serde(default)]
    pub terminal_background: Option<String>,
    #[serde(default)]
    pub terminal_foreground: Option<String>,
    #[serde(default)]
    pub terminal_selection: Option<String>,
    #[serde(default)]
    pub terminal_selection_text: Option<String>,
    #[serde(default)]
    pub default_log_dir: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: default_theme(),
            accent: default_accent(),
            font_family: default_font(),
            font_size: default_font_size(),
            cursor_style: default_cursor(),
            scrollback: default_scrollback(),
            copy_on_select: false,
            terminal_background: None,
            terminal_foreground: None,
            terminal_selection: None,
            terminal_selection_text: None,
            default_log_dir: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub hosts: Vec<Host>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub keys: Vec<SshKeyInfo>,
    #[serde(default)]
    pub snippets: Vec<Snippet>,
    #[serde(default)]
    pub settings: Settings,
    /// Hashes das chaves importadas automaticamente de `~/.ssh`. Uma chave
    /// removida pelo usuário não é recriada na próxima inicialização.
    #[serde(default)]
    pub auto_imported_keys: Vec<String>,
}

fn default_version() -> u32 {
    STATE_VERSION
}

impl Default for State {
    fn default() -> Self {
        State {
            version: STATE_VERSION,
            hosts: Vec::new(),
            groups: Vec::new(),
            keys: Vec::new(),
            snippets: Vec::new(),
            settings: Settings::default(),
            auto_imported_keys: Vec::new(),
        }
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 9];
    rand::rng().fill(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// A trilha 2.x é experimental e não pode abrir o cofre de produção do 1.x.
pub fn is_prerelease() -> bool {
    env!("CARGO_PKG_VERSION").contains('-')
}

fn data_folder_name() -> &'static str {
    if is_prerelease() {
        "AvelogData-beta"
    } else {
        "AvelogData"
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Portátil: `AvelogData` (ou `AvelogData-beta`) ao lado do executável.
/// Desenvolvimento: `.dev-data`. macOS: Application Support. AppImage: ao lado
/// do `.AppImage`; demais binários Linux: `~/.local/share`.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("AVELOG_DATA") {
        return guard_production_path(PathBuf::from(dir));
    }
    if cfg!(debug_assertions) {
        return PathBuf::from(".dev-data");
    }
    let folder = data_folder_name();

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = home_dir() {
            return home
                .join("Library")
                .join("Application Support")
                .join(folder);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(appimage) = std::env::var_os("APPIMAGE") {
            if let Some(parent) = Path::new(&appimage).parent() {
                return parent.join(folder);
            }
        }
        if let Some(home) = home_dir() {
            return home.join(".local").join("share").join(folder);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            return parent.join(folder);
        }
    }
    PathBuf::from(folder)
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Na beta, um `AVELOG_DATA` apontando para o cofre de produção exige
/// `AVELOG_ALLOW_PRODUCTION=1`. Sem a confirmação, usa o diretório `-beta`.
fn guard_production_path(dir: PathBuf) -> PathBuf {
    if !is_prerelease() || std::env::var("AVELOG_ALLOW_PRODUCTION").as_deref() == Ok("1") {
        return dir;
    }
    let named_production = dir
        .file_name()
        .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("AvelogData"));
    let beta_folder = dir.file_name().is_some_and(|name| {
        name.to_string_lossy()
            .eq_ignore_ascii_case("AvelogData-beta")
    });
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("AvelogData")))
        .is_some_and(|production| same_path(&production, &dir));
    // Em macOS/Linux o Electron usa o `userData` do sistema (por exemplo,
    // `~/.config/Avelog`), cujo nome não é `AvelogData`. O arquivo do 1.x
    // identifica o cofre de produção mesmo nesse caso.
    let electron_vault = !beta_folder && dir.join("avelog-data.json").is_file();
    if named_production || beside_exe || electron_vault {
        let fallback = dir.with_file_name("AvelogData-beta");
        eprintln!(
            "[avelog] AVELOG_DATA aponta para o cofre de produção ({}); \
             use AVELOG_ALLOW_PRODUCTION=1 para confirmar. Usando {}.",
            dir.display(),
            fallback.display()
        );
        return fallback;
    }
    dir
}

pub struct Store {
    pub dir: PathBuf,
    pub state: State,
    read_only: Option<String>,
    backup: Option<PathBuf>,
    secrets: BTreeMap<String, String>,
    key: [u8; 32],
}

impl Store {
    pub fn load() -> Store {
        Store::load_from(data_dir())
    }

    fn load_from(dir: PathBuf) -> Store {
        let _ = fs::create_dir_all(&dir);
        let mut store = Store {
            dir,
            state: State::default(),
            read_only: None,
            backup: None,
            secrets: BTreeMap::new(),
            key: [0u8; 32],
        };

        let state_path = store.dir.join("state.json");
        let electron_path = store.dir.join("avelog-data.json");

        if state_path.is_file() {
            match fs::read(&state_path)
                .map_err(|error| error.to_string())
                .and_then(|bytes| {
                    serde_json::from_slice::<State>(&bytes).map_err(|error| error.to_string())
                }) {
                Ok(state) => {
                    store.state = state;
                    store.key = load_key(&store.dir);
                    match load_secrets(&store.dir, &store.key) {
                        Ok(secrets) => {
                            store.secrets = secrets;
                            if let Some(reason) =
                                missing_secret_reason(&store.state, &store.secrets)
                            {
                                store.read_only = Some(reason);
                            }
                        }
                        Err(error) => {
                            store.read_only = Some(format!(
                                "{error} O cofre não será alterado para não perder os segredos."
                            ));
                        }
                    }
                }
                Err(error) => {
                    let backup = corrupt_backup(&state_path);
                    store.key = load_key(&store.dir);
                    store.read_only = Some(format!(
                        "O state.json está corrompido ({error}). Backup em {}.",
                        backup.display()
                    ));
                }
            }
        } else if electron_path.is_file() {
            match migrate_electron(&store.dir) {
                Ok(migration) => match backup_electron_files(&store.dir) {
                    Ok(backup) => {
                        store.backup = Some(backup);
                        store.key = load_key(&store.dir);
                        store.state = migration.state;
                        store.secrets = migration.secrets;
                        // Grava o schema já normalizado; a segunda passada no
                        // fim de `load_from` é idempotente.
                        store.normalize();
                        if let Err(error) = store.persist() {
                            store.read_only = Some(format!(
                                "Os dados do Avelog 1.x foram migrados em memória, mas não foi \
                                 possível gravar os arquivos novos: {error}"
                            ));
                        }
                    }
                    Err(error) => {
                        store.state = migration.state;
                        store.secrets = migration.secrets;
                        store.read_only = Some(format!(
                            "Não foi possível criar o backup antes da migração: {error}"
                        ));
                    }
                },
                Err(error) => {
                    store.read_only = Some(error);
                }
            }
        } else {
            store.key = load_key(&store.dir);
        }

        store.normalize();
        if let Some(reason) = &store.read_only {
            eprintln!("[avelog] modo somente leitura: {reason}");
        }
        store
    }

    pub fn read_only_reason(&self) -> Option<&str> {
        self.read_only.as_deref()
    }

    pub fn migration_backup(&self) -> Option<&Path> {
        self.backup.as_deref()
    }

    /// `normalizeSettings` do original, aplicado também aos dados migrados.
    fn normalize(&mut self) {
        if self.state.version > STATE_VERSION {
            self.read_only = Some(format!(
                "O state.json usa o schema {} e esta versão só entende o schema {STATE_VERSION}.",
                self.state.version
            ));
        } else {
            self.state.version = STATE_VERSION;
        }

        let theme = self.state.settings.theme.trim().to_lowercase();
        let theme = if theme == "arctic" {
            "graphite-light".to_string()
        } else {
            theme
        };
        let known = [
            "dark",
            "midnight",
            "graphite",
            "graphite-light",
            "ocean",
            "forest",
            "nebula",
            "sunset",
            "rose",
            "coffee",
            "light",
            "paper",
        ];
        self.state.settings.theme = if known.contains(&theme.as_str()) {
            theme
        } else {
            default_theme()
        };

        self.state.settings.accent = normalize_accent(&self.state.settings.accent);
        let font = self.state.settings.font_family.trim();
        self.state.settings.font_family = if font.is_empty() {
            default_font()
        } else {
            font.chars().take(80).collect()
        };
        if !self.state.settings.font_size.is_finite() {
            self.state.settings.font_size = default_font_size();
        } else {
            self.state.settings.font_size = self.state.settings.font_size.clamp(10.0, 28.0).round();
        }
        if !["block", "bar", "underline"].contains(&self.state.settings.cursor_style.as_str()) {
            self.state.settings.cursor_style = default_cursor();
        }
        self.state.settings.scrollback = self.state.settings.scrollback.clamp(500, 50_000);
        self.state.settings.terminal_background =
            clean_color(self.state.settings.terminal_background.as_deref());
        self.state.settings.terminal_foreground =
            clean_color(self.state.settings.terminal_foreground.as_deref());
        self.state.settings.terminal_selection =
            clean_color(self.state.settings.terminal_selection.as_deref());
        self.state.settings.terminal_selection_text =
            clean_color(self.state.settings.terminal_selection_text.as_deref());
        if let Some(dir) = self.state.settings.default_log_dir.take() {
            let dir = dir.trim().to_string();
            if !dir.is_empty() {
                self.state.settings.default_log_dir = Some(dir);
            }
        }

        let secrets = &self.secrets;
        for host in &mut self.state.hosts {
            host.has_password = secrets.contains_key(&format!("host:{}", host.id));
            host.terminal_background = clean_color(host.terminal_background.as_deref());
            host.terminal_foreground = clean_color(host.terminal_foreground.as_deref());
            host.terminal_selection = clean_color(host.terminal_selection.as_deref());
            host.terminal_selection_text = clean_color(host.terminal_selection_text.as_deref());
        }
        for key in &mut self.state.keys {
            key.has_passphrase = secrets.contains_key(&format!("key-pass:{}", key.id));
        }
    }

    fn persist(&self) -> Result<(), String> {
        if let Some(reason) = &self.read_only {
            return Err(reason.clone());
        }
        fs::create_dir_all(&self.dir).map_err(|error| error.to_string())?;
        // Os segredos vão primeiro: se a gravação falhar no meio, o próximo
        // início ainda vê apenas o `avelog-data.json` original e repete a
        // migração, em vez de abrir um `state.json` sem os segredos migrados.
        save_secrets(&self.dir, &self.key, &self.secrets)?;
        let state = serde_json::to_vec_pretty(&self.state).map_err(|error| error.to_string())?;
        write_atomic(&self.dir.join("state.json"), &state).map_err(|error| error.to_string())
    }

    /// Nunca sobrescreve dados de uma migração que falhou. Se o cofre estiver
    /// em modo somente leitura, as alterações ficam apenas em memória.
    pub fn save(&self) {
        if let Err(error) = self.persist() {
            eprintln!("[avelog] não foi possível salvar os dados: {error}");
        }
    }

    pub fn secret(&self, key: &str) -> Option<String> {
        self.secrets.get(key).cloned()
    }

    pub fn set_secret(&mut self, key: &str, value: Option<String>) {
        match value {
            Some(value) => {
                self.secrets.insert(key.to_string(), value);
            }
            None => {
                self.secrets.remove(key);
            }
        }
        if self.read_only.is_none() {
            if let Err(error) = save_secrets(&self.dir, &self.key, &self.secrets) {
                eprintln!("[avelog] não foi possível salvar os segredos: {error}");
            }
        }
    }

    pub fn host(&self, id: &str) -> Option<&Host> {
        self.state.hosts.iter().find(|host| host.id == id)
    }

    pub fn upsert_host(&mut self, host: Host) {
        match self.state.hosts.iter_mut().find(|item| item.id == host.id) {
            Some(existing) => *existing = host,
            None => self.state.hosts.push(host),
        }
        self.save();
    }

    pub fn touch_host(&mut self, id: &str) {
        if let Some(host) = self.state.hosts.iter_mut().find(|item| item.id == id) {
            host.last_connected_at = Some(now_ms());
            self.save();
        }
    }

    pub fn remove_host(&mut self, id: &str) {
        self.state.hosts.retain(|host| host.id != id);
        // Comita primeiro o estado sem o host; o segredo órfão é removido
        // depois, para uma falha no meio não deixar o state apontando para um
        // segredo que já não existe.
        self.save();
        self.set_secret(&format!("host:{id}"), None);
    }

    pub fn toggle_favorite(&mut self, id: &str) {
        if let Some(host) = self.state.hosts.iter_mut().find(|item| item.id == id) {
            host.favorite = !host.favorite;
            self.save();
        }
    }

    pub fn save_group(&mut self, group: Group) {
        match self
            .state
            .groups
            .iter_mut()
            .find(|item| item.id == group.id)
        {
            Some(existing) => *existing = group,
            None => self.state.groups.push(group),
        }
        self.save();
    }

    pub fn save_snippet(&mut self, snippet: Snippet) {
        match self
            .state
            .snippets
            .iter_mut()
            .find(|item| item.id == snippet.id)
        {
            Some(existing) => *existing = snippet,
            None => self.state.snippets.push(snippet),
        }
        self.save();
    }

    pub fn remove_snippet(&mut self, id: &str) {
        self.state.snippets.retain(|snippet| snippet.id != id);
        self.save();
    }

    pub fn remove_key(&mut self, id: &str) {
        self.state.keys.retain(|key| key.id != id);
        for host in &mut self.state.hosts {
            if host.key_id.as_deref() == Some(id) {
                host.key_id = None;
                if host.auth_method == "key" {
                    host.auth_method = if self.secrets.contains_key(&format!("host:{}", host.id)) {
                        "password".to_string()
                    } else {
                        "agent".to_string()
                    };
                }
            }
        }
        // Mesmo cuidado do `remove_host`: o estado é o marcador de commit.
        self.save();
        self.set_secret(&format!("key:{id}"), None);
        self.set_secret(&format!("key-pass:{id}"), None);
    }
}

fn normalize_accent(raw: &str) -> String {
    let value = raw.trim().to_lowercase();
    if is_hex_color(&value) {
        return value;
    }
    let color = match value.as_str() {
        "violet" => "#8b7cff",
        "blue" => "#4f8cff",
        "sky" => "#38bdf8",
        "cyan" => "#22d3ee",
        "teal" => "#2dd4bf",
        "green" => "#3ddc97",
        "lime" => "#a3e635",
        "yellow" => "#facc15",
        "orange" => "#ffa94d",
        "red" => "#ff6b6b",
        "rose" => "#ff6b8a",
        "pink" => "#ff6bb5",
        "indigo" => "#6366f1",
        "navy" => "#3b5bdb",
        "emerald" => "#0e8a63",
        "forest" => "#2f855a",
        "olive" => "#6b7f2a",
        "bronze" => "#a86a1f",
        "maroon" => "#9b2c2c",
        "burgundy" => "#9d174d",
        "plum" => "#7c3aed",
        "slate" => "#64748b",
        _ => "#8b7cff",
    };
    color.to_string()
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn clean_color(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_lowercase();
    if is_hex_color(&value) {
        Some(value)
    } else {
        None
    }
}

fn load_key(dir: &Path) -> [u8; 32] {
    let path = dir.join("vault.key");
    if let Ok(bytes) = fs::read(&path) {
        if bytes.len() == 32 {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            return key;
        }
        let backup = path.with_file_name(format!("vault.key.invalido-{}", backup_stamp()));
        let _ = fs::rename(&path, &backup);
        eprintln!(
            "[avelog] vault.key inválido movido para {}; um novo cofre será criado.",
            backup.display()
        );
    }
    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    let _ = fs::create_dir_all(dir);
    if let Err(error) = write_private(&path, &key) {
        eprintln!("[avelog] não foi possível criar o vault.key: {error}");
    }
    key
}

fn cipher(key: &[u8; 32]) -> Aes256Gcm {
    Aes256Gcm::new_from_slice(key).expect("chave de 32 bytes")
}

fn load_secrets(dir: &Path, key: &[u8; 32]) -> Result<BTreeMap<String, String>, String> {
    let path = dir.join("secrets.enc");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeMap::new());
        }
        Err(error) => return Err(format!("não foi possível ler secrets.enc: {error}.")),
    };
    if bytes.len() < 12 {
        return Err("secrets.enc está truncado.".to_string());
    }
    let (nonce, body) = bytes.split_at(12);
    let nonce =
        Nonce::try_from(nonce).map_err(|_| "secrets.enc tem um nonce inválido.".to_string())?;
    let plain = cipher(key).decrypt(&nonce, body).map_err(|_| {
        "secrets.enc não pôde ser descriptografado com o vault.key atual.".to_string()
    })?;
    serde_json::from_slice(&plain)
        .map_err(|error| format!("secrets.enc tem um conteúdo inválido: {error}."))
}

/// Confere se todo segredo referenciado pelo `state.json` existe no cofre. Se
/// faltar algum, gravar por cima apagaria senhas/chaves de forma definitiva.
fn missing_secret_reason(state: &State, secrets: &BTreeMap<String, String>) -> Option<String> {
    for key in &state.keys {
        if !secrets.contains_key(&format!("key:{}", key.id)) {
            return Some(format!(
                "O state.json lista a chave \"{}\", mas o conteúdo dela não está em \
                 secrets.enc. O cofre não será alterado.",
                key.name
            ));
        }
    }
    for host in &state.hosts {
        if host.has_password && !secrets.contains_key(&format!("host:{}", host.id)) {
            return Some(format!(
                "O host \"{}\" tem senha salva, mas ela não está em secrets.enc. \
                 O cofre não será alterado.",
                host.label
            ));
        }
    }
    None
}

fn save_secrets(
    dir: &Path,
    key: &[u8; 32],
    secrets: &BTreeMap<String, String>,
) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let plain = serde_json::to_vec(secrets).map_err(|error| error.to_string())?;
    let mut nonce = [0u8; 12];
    rand::rng().fill(&mut nonce);
    let nonce = Nonce::from(nonce);
    let encrypted = cipher(key)
        .encrypt(&nonce, plain.as_slice())
        .map_err(|_| "falha ao criptografar os segredos".to_string())?;
    let mut body = nonce.to_vec();
    body.extend_from_slice(&encrypted);
    write_private(&dir.join("secrets.enc"), &body).map_err(|error| error.to_string())
}

fn write_atomic(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, contents)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn write_private(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(contents)?;
        file.sync_all()?;
    }
    #[cfg(not(unix))]
    {
        fs::write(&tmp, contents)?;
    }
    fs::rename(&tmp, path)?;
    restrict(path);
    Ok(())
}

fn restrict(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let user = std::env::var("USERNAME").unwrap_or_default();
        if user.is_empty() {
            return;
        }
        let domain = std::env::var("USERDOMAIN").unwrap_or_default();
        let account = if domain.is_empty() || domain.eq_ignore_ascii_case("WORKGROUP") {
            user
        } else {
            format!("{domain}\\{user}")
        };
        let grant = format!("{account}:F");
        let _ = std::process::Command::new("icacls")
            .arg(path)
            .args(["/inheritance:r", "/grant:r", &grant])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
}

pub fn key_hash(contents: &str) -> String {
    let digest = Sha256::digest(contents.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn backup_stamp() -> String {
    let seconds = now_ms() / 1000;
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}-{:02}{:02}{:02}",
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60
    )
}

/// Data civil (UTC) a partir de dias desde 1970-01-01, algoritmo de
/// Howard Hinnant. Evita uma dependência só para carimbar o backup.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn corrupt_backup(path: &Path) -> PathBuf {
    let backup = path.with_file_name(format!("state.json.corrompido-{}", backup_stamp()));
    let _ = fs::copy(path, &backup);
    backup
}

fn backup_electron_files(dir: &Path) -> Result<PathBuf, String> {
    let stamp = backup_stamp();
    let mut target = dir.join(format!("migration-backup-{stamp}"));
    let mut suffix = 1;
    while target.exists() {
        target = dir.join(format!("migration-backup-{stamp}-{suffix}"));
        suffix += 1;
    }
    fs::create_dir_all(&target).map_err(|error| error.to_string())?;
    for name in [
        "avelog-data.json",
        "Local State",
        "state.json",
        "secrets.enc",
        "vault.key",
    ] {
        let source = dir.join(name);
        if source.is_file() {
            fs::copy(&source, target.join(name)).map_err(|error| {
                format!(
                    "falha ao copiar {} para o backup: {error}",
                    source.display()
                )
            })?;
        }
    }
    Ok(target)
}

#[cfg(windows)]
#[derive(Deserialize)]
struct LocalState {
    /// O Electron grava `os_crypt` em snake_case no `Local State`.
    os_crypt: OsCrypt,
}

#[cfg(windows)]
#[derive(Deserialize)]
struct OsCrypt {
    encrypted_key: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ElectronData {
    #[serde(default)]
    hosts: Vec<ElectronHost>,
    #[serde(default)]
    groups: Vec<Group>,
    #[serde(default)]
    keys: Vec<ElectronKey>,
    #[serde(default)]
    snippets: Vec<Snippet>,
    #[serde(default)]
    settings: Option<Settings>,
    #[serde(default)]
    auto_imported_keys: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ElectronHost {
    id: String,
    label: String,
    address: String,
    port: u16,
    #[serde(default = "ssh_protocol")]
    protocol: String,
    #[serde(default)]
    username: String,
    #[serde(default = "password_auth")]
    auth_method: String,
    #[serde(default)]
    group_id: Option<String>,
    #[serde(default = "default_color")]
    color: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    favorite: bool,
    #[serde(default)]
    key_id: Option<String>,
    #[serde(default)]
    fingerprint: Option<String>,
    #[serde(default)]
    last_connected_at: Option<u64>,
    #[serde(default)]
    created_at: u64,
    #[serde(default)]
    updated_at: u64,
    #[serde(default)]
    password_enc: Option<String>,
    #[serde(default)]
    terminal_background: Option<String>,
    #[serde(default)]
    terminal_foreground: Option<String>,
    #[serde(default)]
    terminal_selection: Option<String>,
    #[serde(default)]
    terminal_selection_text: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ElectronKey {
    id: String,
    name: String,
    #[serde(rename = "type", default)]
    key_type: String,
    private_key_enc: String,
    #[serde(default)]
    passphrase_enc: Option<String>,
    #[serde(default)]
    hash: Option<String>,
    #[serde(default)]
    created_at: u64,
}

struct Migration {
    state: State,
    secrets: BTreeMap<String, String>,
}

fn migrate_electron(dir: &Path) -> Result<Migration, String> {
    let data_path = dir.join("avelog-data.json");
    let bytes = fs::read(&data_path)
        .map_err(|error| format!("não foi possível ler {}: {error}", data_path.display()))?;
    let data: ElectronData = serde_json::from_slice(&bytes)
        .map_err(|error| format!("avelog-data.json inválido: {error}"))?;
    let key = electron_crypt_key(dir)?;
    migrate_electron_data(data, &key)
}

fn migrate_electron_data(data: ElectronData, secret_key: &[u8; 32]) -> Result<Migration, String> {
    let mut secrets = BTreeMap::new();
    let mut hosts = Vec::with_capacity(data.hosts.len());

    for host in data.hosts {
        if let Some(encoded) = host.password_enc.as_deref() {
            let password = decrypt_electron_secret(encoded, secret_key)?;
            secrets.insert(format!("host:{}", host.id), password);
        }
        hosts.push(Host {
            id: host.id,
            label: host.label,
            address: host.address,
            port: host.port,
            protocol: host.protocol,
            username: host.username,
            auth_method: host.auth_method,
            group_id: host.group_id,
            color: host.color,
            tags: host.tags,
            favorite: host.favorite,
            has_password: host.password_enc.is_some(),
            terminal_background: host.terminal_background,
            terminal_foreground: host.terminal_foreground,
            terminal_selection: host.terminal_selection,
            terminal_selection_text: host.terminal_selection_text,
            key_id: host.key_id,
            fingerprint: host.fingerprint,
            last_connected_at: host.last_connected_at,
            created_at: host.created_at,
            updated_at: host.updated_at,
        });
    }

    let mut keys = Vec::with_capacity(data.keys.len());
    for key in data.keys {
        let private_key = decrypt_electron_secret(&key.private_key_enc, secret_key)?;
        // O Electron calcula o hash sobre o conteúdo da chave. Dados antigos
        // podem não ter o campo; nesse caso, derive-o agora para que a
        // importação de `~/.ssh` continue deduplicando corretamente.
        let hash = match key.hash {
            Some(hash) if !hash.trim().is_empty() => Some(hash),
            _ => Some(key_hash(&private_key)),
        };
        secrets.insert(format!("key:{}", key.id), private_key);
        let passphrase = match key.passphrase_enc.as_deref() {
            Some(encoded) => Some(decrypt_electron_secret(encoded, secret_key)?),
            None => None,
        };
        if let Some(passphrase) = &passphrase {
            secrets.insert(format!("key-pass:{}", key.id), passphrase.clone());
        }
        keys.push(SshKeyInfo {
            id: key.id,
            name: key.name,
            key_type: key.key_type,
            has_passphrase: passphrase.is_some(),
            hash,
            created_at: key.created_at,
        });
    }

    Ok(Migration {
        state: State {
            version: STATE_VERSION,
            hosts,
            groups: data.groups,
            keys,
            snippets: data.snippets,
            settings: data.settings.unwrap_or_default(),
            auto_imported_keys: data.auto_imported_keys,
        },
        secrets,
    })
}

#[cfg(windows)]
fn electron_crypt_key(dir: &Path) -> Result<[u8; 32], String> {
    let path = dir.join("Local State");
    let bytes = fs::read(&path)
        .map_err(|error| format!("não foi possível ler {}: {error}", path.display()))?;
    let local: LocalState =
        serde_json::from_slice(&bytes).map_err(|error| format!("Local State inválido: {error}"))?;
    let encoded = base64::engine::general_purpose::STANDARD
        .decode(local.os_crypt.encrypted_key.trim())
        .map_err(|error| format!("chave do Local State inválida: {error}"))?;
    let wrapped = encoded
        .strip_prefix(b"DPAPI")
        .ok_or_else(|| "a chave do Local State não usa DPAPI".to_string())?;
    let raw = dpapi_unprotect(wrapped).ok_or_else(|| {
        "não foi possível desproteger a chave do Local State com DPAPI \
         (o arquivo pode ter sido criado por outro usuário ou em outra máquina)"
            .to_string()
    })?;
    if raw.len() != 32 {
        return Err(format!(
            "a chave DPAPI tem {} bytes; esperados 32",
            raw.len()
        ));
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&raw);
    Ok(key)
}

#[cfg(not(windows))]
fn electron_crypt_key(_dir: &Path) -> Result<[u8; 32], String> {
    Err(
        "a migração automática do Avelog 1.x está disponível apenas no Windows \
         (os segredos do Electron usam DPAPI). Exporte ou recadastre os dados neste sistema."
            .to_string(),
    )
}

fn decrypt_electron_secret(encoded: &str, key: &[u8; 32]) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|error| format!("segredo do Electron inválido: {error}"))?;
    let plain = if let Some(body) = bytes.strip_prefix(b"v10") {
        decrypt_v10(body, key)?
    } else {
        // Versões antigas do Electron usavam o blob DPAPI diretamente.
        dpapi_unprotect(&bytes).ok_or_else(|| {
            "não foi possível descriptografar um segredo do Avelog 1.x".to_string()
        })?
    };
    String::from_utf8(plain).map_err(|error| format!("segredo não é UTF-8: {error}"))
}

fn decrypt_v10(body: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    if body.len() < 12 {
        return Err("segredo v10 truncado".to_string());
    }
    let (nonce, ciphertext) = body.split_at(12);
    let nonce = Nonce::try_from(nonce).map_err(|_| "nonce v10 inválido".to_string())?;
    cipher(key)
        .decrypt(&nonce, ciphertext)
        .map_err(|_| "falha ao descriptografar o segredo v10".to_string())
}

#[cfg(windows)]
fn dpapi_unprotect(data: &[u8]) -> Option<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptUnprotectData};

    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut output,
        )
    };
    if ok == 0 {
        return None;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(output.pbData as *mut core::ffi::c_void);
    }
    Some(bytes)
}

#[cfg(not(windows))]
fn dpapi_unprotect(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

/// Importa as chaves privadas sem passphrase de `~/.ssh`, como o app original.
/// Percorre todos os arquivos (não só os nomes conhecidos) e respeita
/// `autoImportedKeys`, para não recriar uma chave que o usuário removeu.
pub fn import_ssh_keys(store: &mut Store) {
    if store.read_only.is_some() {
        return;
    }
    let Some(home) = home_dir() else {
        return;
    };
    import_ssh_keys_from(store, &home.join(".ssh"));
}

fn import_ssh_keys_from(store: &mut Store, ssh_dir: &Path) {
    let Ok(entries) = fs::read_dir(ssh_dir) else {
        return;
    };
    let ignored = [
        "config",
        "known_hosts",
        "known_hosts.old",
        "authorized_keys",
        "authorized_keys2",
        "environment",
    ];
    let mut changed = false;
    let mut known: HashSet<String> = store.state.auto_imported_keys.iter().cloned().collect();

    for key in &mut store.state.keys {
        if let Some(hash) = &key.hash {
            known.insert(hash.clone());
        } else if let Some(contents) = store.secrets.get(&format!("key:{}", key.id)) {
            let hash = key_hash(contents);
            key.hash = Some(hash.clone());
            known.insert(hash);
            changed = true;
        }
    }

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().to_string();
        let lower = file_name.to_lowercase();
        if lower.starts_with('.') || lower.ends_with(".pub") {
            continue;
        }
        if ignored.contains(&lower.as_str()) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.len() == 0 || metadata.len() > 2_000_000 {
            continue;
        }
        let Ok(contents) = fs::read_to_string(entry.path()) else {
            continue;
        };
        if !contents.contains("PRIVATE KEY") {
            continue;
        }
        let hash = key_hash(&contents);
        if known.contains(&hash) {
            continue;
        }
        let Ok(key) = russh::keys::decode_secret_key(&contents, None) else {
            continue;
        };
        let name = entry
            .path()
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or(&file_name)
            .to_string();
        let id = new_id();
        store.state.keys.push(SshKeyInfo {
            id: id.clone(),
            name,
            key_type: key.algorithm().to_string(),
            has_passphrase: false,
            hash: Some(hash.clone()),
            created_at: now_ms(),
        });
        store.secrets.insert(format!("key:{id}"), contents);
        store.state.auto_imported_keys.push(hash.clone());
        known.insert(hash);
        changed = true;
    }

    if changed {
        store.save();
    }
}

pub fn key_contents(store: &Store, key_id: &str) -> Option<String> {
    store.secret(&format!("key:{key_id}"))
}

pub fn key_passphrase(store: &Store, key_id: &str) -> Option<String> {
    store.secret(&format!("key-pass:{key_id}"))
}

pub fn key_credentials(store: &Store, key_id: &str) -> Option<(String, Option<String>)> {
    let contents = key_contents(store, key_id)?;
    Some((contents, key_passphrase(store, key_id)))
}

pub fn all_key_credentials(store: &Store) -> Vec<(String, Option<String>)> {
    store
        .state
        .keys
        .iter()
        .filter_map(|key| key_credentials(store, &key.id))
        .collect()
}

pub fn host_password(store: &Store, host_id: &str) -> Option<String> {
    store.secret(&format!("host:{host_id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn encrypted(value: &str, key: &[u8; 32]) -> String {
        let nonce = [7u8; 12];
        let body = cipher(key)
            .encrypt(&Nonce::from(nonce), value.as_bytes())
            .unwrap();
        let mut payload = b"v10".to_vec();
        payload.extend_from_slice(&nonce);
        payload.extend_from_slice(&body);
        base64::engine::general_purpose::STANDARD.encode(payload)
    }

    fn electron_data() -> ElectronData {
        ElectronData {
            hosts: vec![ElectronHost {
                id: "host-1".into(),
                label: "Servidor".into(),
                address: "example.com".into(),
                port: 22,
                protocol: "ssh".into(),
                username: "demo".into(),
                auth_method: "password".into(),
                group_id: Some("group-1".into()),
                color: "#8b7cff".into(),
                tags: vec!["teste".into()],
                favorite: true,
                key_id: Some("key-1".into()),
                fingerprint: Some("SHA256:abc".into()),
                last_connected_at: Some(123),
                created_at: 100,
                updated_at: 200,
                password_enc: Some(encrypted("segredo", &[9u8; 32])),
                terminal_background: Some("#000000".into()),
                terminal_foreground: None,
                terminal_selection: None,
                terminal_selection_text: None,
            }],
            groups: vec![Group {
                id: "group-1".into(),
                name: "Grupo".into(),
                color: "#112233".into(),
                created_at: 1,
            }],
            keys: vec![ElectronKey {
                id: "key-1".into(),
                name: "id_teste".into(),
                key_type: "ssh-ed25519".into(),
                private_key_enc: encrypted("PRIVATE KEY", &[9u8; 32]),
                passphrase_enc: Some(encrypted("senha-da-chave", &[9u8; 32])),
                hash: Some("hash".into()),
                created_at: 2,
            }],
            snippets: vec![Snippet {
                id: "snippet-1".into(),
                name: "Listar".into(),
                command: "ls".into(),
                created_at: 3,
            }],
            settings: Some(Settings {
                theme: "arctic".into(),
                ..Settings::default()
            }),
            auto_imported_keys: vec!["hash".into()],
        }
    }

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            key_hash("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn v10_roundtrip() {
        let key = [3u8; 32];
        let encoded = encrypted("senha", &key);
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .unwrap();
        let body = bytes.strip_prefix(b"v10").unwrap();
        assert_eq!(decrypt_v10(body, &key).unwrap(), b"senha");
    }

    #[test]
    fn migration_maps_hosts_keys_and_secrets() {
        let migration = migrate_electron_data(electron_data(), &[9u8; 32]).unwrap();
        assert_eq!(migration.state.hosts.len(), 1);
        assert!(migration.state.hosts[0].has_password);
        assert_eq!(migration.state.hosts[0].key_id.as_deref(), Some("key-1"));
        assert_eq!(
            migration.secrets.get("host:host-1").map(String::as_str),
            Some("segredo")
        );
        assert_eq!(
            migration.secrets.get("key:key-1").map(String::as_str),
            Some("PRIVATE KEY")
        );
        assert_eq!(
            migration.secrets.get("key-pass:key-1").map(String::as_str),
            Some("senha-da-chave")
        );
        assert!(migration.state.keys[0].has_passphrase);
        assert_eq!(migration.state.auto_imported_keys, vec!["hash"]);
        assert_eq!(migration.state.settings.theme, "arctic");
    }

    #[test]
    fn migration_derives_key_hash_when_electron_omits_it() {
        let mut data = electron_data();
        data.keys[0].hash = None;
        let migration = migrate_electron_data(data, &[9u8; 32]).unwrap();
        assert_eq!(
            migration.state.keys[0].hash.as_deref(),
            Some(key_hash("PRIVATE KEY").as_str())
        );
    }

    #[cfg(windows)]
    #[test]
    fn local_state_uses_snake_case_os_crypt() {
        let local: LocalState = serde_json::from_str(
            r#"{"os_crypt":{"encrypted_key":"DPAPI+abc","audit_enabled":false}}"#,
        )
        .unwrap();
        assert_eq!(local.os_crypt.encrypted_key, "DPAPI+abc");
    }

    #[test]
    fn save_and_load_roundtrip_keeps_secrets() {
        let dir = tempdir().unwrap();
        let mut store = Store::load_from(dir.path().to_path_buf());
        let mut host = Host::new("example.com");
        host.label = "Exemplo".into();
        host.username = "demo".into();
        let host_id = host.id.clone();
        store.upsert_host(host);
        store.set_secret(&format!("host:{host_id}"), Some("segredo".into()));
        store.save();

        let loaded = Store::load_from(dir.path().to_path_buf());
        assert_eq!(loaded.state.hosts.len(), 1);
        assert_eq!(loaded.state.hosts[0].label, "Exemplo");
        assert!(loaded.state.hosts[0].has_password);
        assert_eq!(host_password(&loaded, &host_id).as_deref(), Some("segredo"));
        assert!(loaded.read_only_reason().is_none());
    }

    #[test]
    fn missing_secrets_file_is_read_only_for_saved_keys() {
        let dir = tempdir().unwrap();
        let mut store = Store::load_from(dir.path().to_path_buf());
        store.state.keys.push(SshKeyInfo {
            id: "chave-1".into(),
            name: "id_teste".into(),
            key_type: "ssh-ed25519".into(),
            has_passphrase: false,
            hash: Some("hash".into()),
            created_at: 1,
        });
        store.set_secret("key:chave-1", Some("PRIVATE KEY".into()));
        store.save();
        fs::remove_file(dir.path().join("secrets.enc")).unwrap();
        let state_before = fs::read(dir.path().join("state.json")).unwrap();

        let loaded = Store::load_from(dir.path().to_path_buf());
        assert!(loaded.read_only_reason().is_some());
        assert_eq!(
            fs::read(dir.path().join("state.json")).unwrap(),
            state_before
        );
        assert!(!dir.path().join("secrets.enc").exists());
    }

    #[test]
    fn corrupt_secrets_file_is_read_only_and_kept() {
        let dir = tempdir().unwrap();
        let mut store = Store::load_from(dir.path().to_path_buf());
        store.set_secret("host:qualquer", Some("segredo".into()));
        store.save();
        fs::write(dir.path().join("secrets.enc"), b"curto").unwrap();

        let loaded = Store::load_from(dir.path().to_path_buf());
        assert!(loaded.read_only_reason().is_some());
        assert_eq!(fs::read(dir.path().join("secrets.enc")).unwrap(), b"curto");
    }

    #[test]
    fn failed_migration_is_read_only_and_keeps_original() {
        let dir = tempdir().unwrap();
        let original = br#"{"version":1,"hosts":[],"keys":[],"groups":[],"snippets":[]}"#;
        fs::write(dir.path().join("avelog-data.json"), original).unwrap();
        let store = Store::load_from(dir.path().to_path_buf());
        assert!(store.read_only_reason().is_some());
        assert_eq!(
            fs::read(dir.path().join("avelog-data.json")).unwrap(),
            original
        );
        assert!(!dir.path().join("state.json").exists());
    }

    #[test]
    fn backup_copies_electron_files() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("avelog-data.json"), b"{}").unwrap();
        fs::write(dir.path().join("Local State"), b"{}").unwrap();
        let backup = backup_electron_files(dir.path()).unwrap();
        assert!(backup.join("avelog-data.json").is_file());
        assert!(backup.join("Local State").is_file());
    }

    #[test]
    fn normalization_clamps_settings_and_resolves_accent() {
        let settings = Settings {
            theme: "arctic".into(),
            accent: "blue".into(),
            font_size: 99.0,
            scrollback: 10,
            cursor_style: "nada".into(),
            terminal_background: Some("#ABCDEF".into()),
            ..Settings::default()
        };
        let mut store = Store {
            dir: PathBuf::new(),
            state: State {
                settings,
                ..State::default()
            },
            read_only: None,
            backup: None,
            secrets: BTreeMap::new(),
            key: [0u8; 32],
        };
        store.normalize();
        assert_eq!(store.state.settings.theme, "graphite-light");
        assert_eq!(store.state.settings.accent, "#4f8cff");
        assert_eq!(store.state.settings.font_size, 28.0);
        assert_eq!(store.state.settings.scrollback, 500);
        assert_eq!(store.state.settings.cursor_style, "bar");
        assert_eq!(
            store.state.settings.terminal_background.as_deref(),
            Some("#abcdef")
        );
    }

    #[test]
    fn civil_dates_match_known_values() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }
}
