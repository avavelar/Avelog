//! Cofre local: hosts, grupos, chaves, snippets e configurações.
//! Mesma estrutura do `AvelogData` do app original, gravada em JSON.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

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

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct State {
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
    use base64::Engine as _;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Portátil: `AvelogData` ao lado do executável. Desenvolvimento: `.dev-data`.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("AVELOG_DATA") {
        return PathBuf::from(dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable = dir.join("AvelogData");
            if portable.is_dir() || fs::create_dir_all(&portable).is_ok() {
                return portable;
            }
        }
    }
    PathBuf::from(".dev-data")
}

pub struct Store {
    pub dir: PathBuf,
    pub state: State,
    secrets: BTreeMap<String, String>,
    key: [u8; 32],
}

impl Store {
    pub fn load() -> Store {
        let dir = data_dir();
        let _ = fs::create_dir_all(&dir);
        let state = fs::read(dir.join("state.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
            .unwrap_or_default();
        let key = load_key(&dir);
        let secrets = load_secrets(&dir, &key);
        let mut store = Store {
            dir,
            state,
            secrets,
            key,
        };
        store.migrate();
        store
    }

    /// `normalizeSettings` do original: `arctic` vira Grafite claro e um tema
    /// desconhecido volta ao padrão.
    fn migrate(&mut self) {
        let saved = self.state.settings.theme.trim().to_lowercase();
        let saved = if saved == "arctic" {
            "graphite-light"
        } else {
            saved.as_str()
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
        self.state.settings.theme = if known.contains(&saved) {
            saved.to_string()
        } else {
            "dark".to_string()
        };
    }

    pub fn save(&self) {
        let _ = fs::create_dir_all(&self.dir);
        write_atomic(
            &self.dir.join("state.json"),
            &serde_json::to_vec_pretty(&self.state).unwrap_or_default(),
        );
        save_secrets(&self.dir, &self.key, &self.secrets);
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
        save_secrets(&self.dir, &self.key, &self.secrets);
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
        self.secrets.remove(&format!("host:{id}"));
        self.save();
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
        self.secrets.remove(&format!("key:{id}"));
        self.secrets.remove(&format!("key-pass:{id}"));
        self.save();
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
    }
    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    let _ = fs::create_dir_all(dir);
    if let Ok(mut file) = fs::File::create(&path) {
        let _ = file.write_all(&key);
        restrict(&path);
    }
    key
}

fn cipher(key: &[u8; 32]) -> Aes256Gcm {
    Aes256Gcm::new_from_slice(key).expect("chave de 32 bytes")
}

fn load_secrets(dir: &Path, key: &[u8; 32]) -> BTreeMap<String, String> {
    let Ok(bytes) = fs::read(dir.join("secrets.enc")) else {
        return BTreeMap::new();
    };
    if bytes.len() < 12 {
        return BTreeMap::new();
    }
    let (nonce, body) = bytes.split_at(12);
    let Ok(nonce) = Nonce::try_from(nonce) else {
        return BTreeMap::new();
    };
    let Ok(plain) = cipher(key).decrypt(&nonce, body) else {
        return BTreeMap::new();
    };
    serde_json::from_slice(&plain).unwrap_or_default()
}

fn save_secrets(dir: &Path, key: &[u8; 32], secrets: &BTreeMap<String, String>) {
    let _ = fs::create_dir_all(dir);
    let Ok(plain) = serde_json::to_vec(secrets) else {
        return;
    };
    let mut nonce = [0u8; 12];
    rand::rng().fill(&mut nonce);
    let nonce = Nonce::from(nonce);
    let Ok(encrypted) = cipher(key).encrypt(&nonce, plain.as_slice()) else {
        return;
    };
    let mut body = nonce.to_vec();
    body.extend_from_slice(&encrypted);
    let path = dir.join("secrets.enc");
    write_atomic(&path, &body);
    restrict(&path);
}

fn write_atomic(path: &Path, contents: &[u8]) {
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, contents).is_ok() {
        let _ = fs::rename(&tmp, path);
    }
}

fn restrict(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
}

/// Importa as chaves sem passphrase de `~/.ssh`, como o app original.
pub fn import_ssh_keys(store: &mut Store) {
    let Some(home) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) else {
        return;
    };
    let ssh_dir = PathBuf::from(home).join(".ssh");
    for name in ["id_ed25519", "id_ecdsa", "id_rsa"] {
        let path = ssh_dir.join(name);
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(key) = russh::keys::PrivateKey::from_openssh(&contents) else {
            continue;
        };
        if key.is_encrypted() {
            continue;
        }
        if store.state.keys.iter().any(|item| item.name == name) {
            continue;
        }
        let id = new_id();
        store.state.keys.push(SshKeyInfo {
            id: id.clone(),
            name: name.to_string(),
            key_type: key.algorithm().to_string(),
            has_passphrase: false,
            created_at: now_ms(),
        });
        store.secrets.insert(format!("key:{id}"), contents);
    }
    store.save();
}

pub fn key_contents(store: &Store, key_id: &str) -> Option<String> {
    store.secret(&format!("key:{key_id}"))
}

pub fn host_password(store: &Store, host_id: &str) -> Option<String> {
    store.secret(&format!("host:{host_id}"))
}
