//! Transportes nativos: SSH (russh) e Telnet, cada conexão numa thread própria.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use russh::client::KeyboardInteractiveAuthResponse;
use russh::keys::HashAlg;
use russh::keys::PrivateKeyWithHashAlg;
use russh::keys::agent::AgentIdentity;
use russh::keys::agent::client::{AgentClient, AgentStream};

#[derive(Debug)]
pub enum Command {
    Write(Vec<u8>),
    Resize(u16, u16),
    Disconnect,
}

#[derive(Debug)]
pub struct HostKeyEvent {
    pub host: String,
    pub port: u16,
    pub algorithm: String,
    pub fingerprint: String,
    pub changed: bool,
    pub previous: Option<String>,
    pub host_id: Option<String>,
    pub respond: std::sync::mpsc::Sender<bool>,
}

#[derive(Debug)]
pub enum Event {
    Data(Vec<u8>),
    Status(&'static str, Option<String>),
    Fingerprint(String),
    HostKey(HostKeyEvent),
    Exit(String),
}

#[derive(Clone)]
pub struct ConnectRequest {
    pub protocol: String,
    pub address: String,
    pub port: u16,
    pub username: String,
    pub auth_method: String,
    pub password: Option<String>,
    pub key: Option<String>,
    pub key_passphrase: Option<String>,
    /// Todas as chaves salvas, tentadas em sequência quando o método é
    /// `auto` (ou `password` sem senha), como no app original.
    pub auto_keys: Vec<(String, Option<String>)>,
    pub use_agent: bool,
    pub known_fingerprint: Option<String>,
    pub host_id: Option<String>,
}

pub fn spawn(request: ConnectRequest, events: Sender<Event>) -> Sender<Command> {
    let (commands_tx, commands_rx) = mpsc::channel();
    if request.protocol == "telnet" {
        std::thread::spawn(move || telnet(request, events, commands_rx));
    } else {
        std::thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = events.send(Event::Status("error", Some(error.to_string())));
                    return;
                }
            };
            runtime.block_on(ssh(request, events, commands_rx));
        });
    }
    commands_tx
}

struct Handler {
    events: Sender<Event>,
    known: Option<String>,
    host: String,
    port: u16,
    host_id: Option<String>,
    algorithm: String,
}

impl russh::client::Handler for Handler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        use russh::keys::HashAlg;
        self.algorithm = match key {
            russh::keys::PublicKeyOrCertificate::PublicKey { key, .. } => {
                key.algorithm().to_string()
            }
            russh::keys::PublicKeyOrCertificate::Certificate(cert) => {
                cert.public_key().algorithm().to_string()
            }
        };
        let fingerprint = match key {
            russh::keys::PublicKeyOrCertificate::PublicKey { key, .. } => {
                format!("{}", key.fingerprint(HashAlg::Sha256))
            }
            russh::keys::PublicKeyOrCertificate::Certificate(cert) => {
                format!("{}", cert.public_key().fingerprint(HashAlg::Sha256))
            }
        };
        let _ = self.events.send(Event::Fingerprint(fingerprint.clone()));
        let accepted = match &self.known {
            Some(known) => known == &fingerprint,
            None => true,
        };
        if accepted {
            return Ok(true);
        }
        let (respond, answer) = std::sync::mpsc::channel();
        let _ = self.events.send(Event::HostKey(HostKeyEvent {
            host: self.host.clone(),
            port: self.port,
            algorithm: self.algorithm.clone(),
            fingerprint: fingerprint.clone(),
            changed: self.known.is_some(),
            previous: self.known.clone(),
            host_id: self.host_id.clone(),
            respond,
        }));
        let accepted = tokio::task::spawn_blocking(move || answer.recv().unwrap_or(false))
            .await
            .unwrap_or(false);
        Ok(accepted)
    }
}

async fn ssh(request: ConnectRequest, events: Sender<Event>, commands: Receiver<Command>) {
    let config = std::sync::Arc::new(russh::client::Config {
        inactivity_timeout: None,
        ..Default::default()
    });
    let handler = Handler {
        events: events.clone(),
        known: request.known_fingerprint.clone(),
        host: request.address.clone(),
        port: request.port,
        host_id: request.host_id.clone(),
        algorithm: String::new(),
    };
    let address = format!("{}:{}", request.address, request.port);
    let mut session = match tokio::time::timeout(
        Duration::from_secs(20),
        russh::client::connect(config, address, handler),
    )
    .await
    {
        Ok(Ok(session)) => session,
        Ok(Err(error)) => {
            let _ = events.send(Event::Status("error", Some(format!("{error}"))));
            return;
        }
        Err(_) => {
            let _ = events.send(Event::Status(
                "error",
                Some("Tempo esgotado ao conectar.".into()),
            ));
            return;
        }
    };

    let user = if request.username.is_empty() {
        "root".to_string()
    } else {
        request.username.clone()
    };

    let automatic = match request.auth_method.as_str() {
        "password" => request.password.is_none(),
        "key" | "agent" => false,
        _ => true,
    };

    let mut authenticated = false;
    if automatic {
        // Mesma ordem do app 1.x: `none`, senha, keyboard-interactive, todas
        // as chaves salvas e, por fim, o agente SSH.
        authenticated = try_none(&mut session, &user).await;
        if !authenticated && let Some(password) = request.password.as_deref() {
            authenticated = try_password(&mut session, &user, password).await;
            if !authenticated {
                authenticated = try_keyboard_interactive(&mut session, &user, password).await;
            }
        }
        if !authenticated {
            let hash_alg = rsa_hash(&session).await;
            for (contents, passphrase) in &request.auto_keys {
                if try_key(
                    &mut session,
                    &user,
                    contents,
                    passphrase.as_deref(),
                    hash_alg,
                )
                .await
                {
                    authenticated = true;
                    break;
                }
            }
        }
        if !authenticated && request.use_agent {
            let hash_alg = rsa_hash(&session).await;
            authenticated = try_agent(&mut session, &user, hash_alg).await;
        }
    } else if request.auth_method == "password" {
        if let Some(password) = request.password.as_deref() {
            authenticated = try_password(&mut session, &user, password).await;
            if !authenticated {
                authenticated = try_keyboard_interactive(&mut session, &user, password).await;
            }
        }
    } else if request.auth_method == "key" {
        if let Some(contents) = request.key.as_deref() {
            let hash_alg = rsa_hash(&session).await;
            authenticated = try_key(
                &mut session,
                &user,
                contents,
                request.key_passphrase.as_deref(),
                hash_alg,
            )
            .await;
        }
    } else if request.auth_method == "agent" {
        let hash_alg = rsa_hash(&session).await;
        authenticated = try_agent(&mut session, &user, hash_alg).await;
    }

    if !authenticated {
        let _ = events.send(Event::Status(
            "error",
            Some(
                "Não foi possível autenticar. Confira o usuário, a senha, a chave ou o agente SSH."
                    .into(),
            ),
        ));
        return;
    }

    let mut channel = match session.channel_open_session().await {
        Ok(channel) => channel,
        Err(error) => {
            let _ = events.send(Event::Status("error", Some(format!("{error}"))));
            return;
        }
    };
    let pty = channel
        .request_pty(true, "xterm-256color", 80, 24, 0, 0, &[])
        .await;
    let shell = channel.request_shell(true).await;
    if crate::flags::debug_ssh() {
        eprintln!("[ssh] pty={pty:?} shell={shell:?}");
    }
    let _ = events.send(Event::Status("connected", None));

    loop {
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::Write(data) => {
                    let _ = channel.data(data.as_slice()).await;
                }
                Command::Resize(cols, rows) => {
                    let _ = channel.window_change(cols as u32, rows as u32, 0, 0).await;
                }
                Command::Disconnect => {
                    let _ = channel.eof().await;
                    let _ = events.send(Event::Exit("Desconectado".into()));
                    return;
                }
            }
        }
        match tokio::time::timeout(Duration::from_millis(8), channel.wait()).await {
            Ok(Some(russh::ChannelMsg::Data { data })) => {
                let _ = events.send(Event::Data(data.to_vec()));
            }
            Ok(Some(russh::ChannelMsg::Eof)) => {}
            Ok(Some(russh::ChannelMsg::ExitStatus { .. })) => {
                let _ = events.send(Event::Exit("Sessão encerrada".into()));
                return;
            }
            Ok(Some(russh::ChannelMsg::Close)) | Ok(None) => {
                let _ = events.send(Event::Exit("Conexão encerrada".into()));
                return;
            }
            Ok(Some(other)) => {
                if crate::flags::debug_ssh() {
                    eprintln!("[ssh] msg {other:?}");
                }
            }
            Err(_) => {}
        }
    }
}

async fn try_none(session: &mut russh::client::Handle<Handler>, user: &str) -> bool {
    matches!(
        session.authenticate_none(user.to_string()).await,
        Ok(result) if result.success()
    )
}

/// Consulta o melhor hash RSA do servidor, como o ssh2 faz ao negociar.
/// A consulta espera no máximo 1s pela extensão `server-sig-algs`; por isso
/// só é feita quando há chave/agente para tentar.
async fn rsa_hash(session: &russh::client::Handle<Handler>) -> Option<HashAlg> {
    match session.best_supported_rsa_hash().await {
        Ok(Some(hash)) => hash,
        _ => Some(HashAlg::Sha256),
    }
}

async fn try_password(
    session: &mut russh::client::Handle<Handler>,
    user: &str,
    password: &str,
) -> bool {
    matches!(
        session
            .authenticate_password(user.to_string(), password.to_string())
            .await,
        Ok(result) if result.success()
    )
}

async fn try_keyboard_interactive(
    session: &mut russh::client::Handle<Handler>,
    user: &str,
    password: &str,
) -> bool {
    let mut response = match session
        .authenticate_keyboard_interactive_start(user.to_string(), None)
        .await
    {
        Ok(response) => response,
        Err(_) => return false,
    };
    for _ in 0..3 {
        match response {
            KeyboardInteractiveAuthResponse::Success => return true,
            KeyboardInteractiveAuthResponse::Failure { .. } => return false,
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                let answers = prompts.iter().map(|_| password.to_string()).collect();
                response = match session
                    .authenticate_keyboard_interactive_respond(answers)
                    .await
                {
                    Ok(response) => response,
                    Err(_) => return false,
                };
            }
        }
    }
    false
}

async fn try_key(
    session: &mut russh::client::Handle<Handler>,
    user: &str,
    contents: &str,
    passphrase: Option<&str>,
    hash_alg: Option<HashAlg>,
) -> bool {
    let Ok(key) = russh::keys::decode_secret_key(contents, passphrase) else {
        return false;
    };
    let key = PrivateKeyWithHashAlg::new(std::sync::Arc::new(key), hash_alg);
    matches!(
        session.authenticate_publickey(user.to_string(), key).await,
        Ok(result) if result.success()
    )
}

async fn connect_agent() -> Option<AgentClient<Box<dyn AgentStream + Send + Unpin>>> {
    #[cfg(unix)]
    {
        AgentClient::connect_env()
            .await
            .ok()
            .map(|client| client.dynamic())
    }
    #[cfg(windows)]
    {
        let path = std::env::var("SSH_AUTH_SOCK")
            .unwrap_or_else(|_| r"\\.\pipe\openssh-ssh-agent".to_string());
        AgentClient::connect_named_pipe(path)
            .await
            .ok()
            .map(|client| client.dynamic())
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

async fn try_agent(
    session: &mut russh::client::Handle<Handler>,
    user: &str,
    hash_alg: Option<HashAlg>,
) -> bool {
    let Some(mut agent) = connect_agent().await else {
        return false;
    };
    if let Some(binding) = session.agent_session_binding() {
        let _ = agent.bind_session(binding, false).await;
    }
    let Ok(identities) = agent.request_identities().await else {
        return false;
    };
    for identity in identities {
        let result = match identity {
            AgentIdentity::PublicKey { key, .. } => {
                session
                    .authenticate_publickey_with(user.to_string(), key, hash_alg, &mut agent)
                    .await
            }
            AgentIdentity::Certificate { certificate, .. } => {
                session
                    .authenticate_certificate_with(
                        user.to_string(),
                        certificate,
                        hash_alg,
                        &mut agent,
                    )
                    .await
            }
        };
        match result {
            Ok(result) if result.success() => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

fn telnet(request: ConnectRequest, events: Sender<Event>, commands: Receiver<Command>) {
    let stream = match TcpStream::connect((request.address.as_str(), request.port)) {
        Ok(stream) => stream,
        Err(error) => {
            let _ = events.send(Event::Status("error", Some(error.to_string())));
            return;
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
    let mut reader = match stream.try_clone() {
        Ok(clone) => clone,
        Err(error) => {
            let _ = events.send(Event::Status("error", Some(error.to_string())));
            return;
        }
    };
    let mut writer = stream;
    let _ = events.send(Event::Status("connected", None));
    let mut buffer = [0u8; 8192];
    loop {
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::Write(data) => {
                    let _ = writer.write_all(&data);
                }
                Command::Resize(_, _) => {}
                Command::Disconnect => {
                    let _ = events.send(Event::Exit("Desconectado".into()));
                    return;
                }
            }
        }
        match reader.read(&mut buffer) {
            Ok(0) => {
                let _ = events.send(Event::Exit("Conexão encerrada".into()));
                return;
            }
            Ok(count) => {
                let data = negotiate(&buffer[..count], &mut writer);
                if !data.is_empty() {
                    let _ = events.send(Event::Data(data));
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                std::thread::sleep(Duration::from_millis(6));
            }
            Err(error) => {
                let _ = events.send(Event::Exit(error.to_string()));
                return;
            }
        }
    }
}

const IAC: u8 = 255;
const DO: u8 = 253;
const DONT: u8 = 254;
const WILL: u8 = 251;
const WONT: u8 = 252;
const SB: u8 = 250;
const SE: u8 = 240;

fn negotiate(bytes: &[u8], writer: &mut TcpStream) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != IAC {
            out.push(bytes[index]);
            index += 1;
            continue;
        }
        if index + 1 >= bytes.len() {
            break;
        }
        let command = bytes[index + 1];
        match command {
            WILL | WONT | DO | DONT => {
                if index + 2 >= bytes.len() {
                    break;
                }
                let option = bytes[index + 2];
                let reply = match command {
                    WILL => Some([IAC, if option == 1 { DO } else { DONT }, option]),
                    DO => Some([IAC, WONT, option]),
                    _ => None,
                };
                if let Some(reply) = reply {
                    let _ = writer.write_all(&reply);
                }
                index += 3;
            }
            SB => {
                let mut end = index + 2;
                while end + 1 < bytes.len() {
                    if bytes[end] == IAC && bytes[end + 1] == SE {
                        end += 2;
                        break;
                    }
                    end += 1;
                }
                index = end;
            }
            _ => index += 2,
        }
    }
    out
}
