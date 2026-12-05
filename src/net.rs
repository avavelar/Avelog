//! Transportes nativos: SSH (russh) e Telnet, cada conexão numa thread própria.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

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
    pub password: Option<String>,
    pub key: Option<String>,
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

    let mut authenticated = false;
    if let Some(password) = &request.password {
        match session
            .authenticate_password(user.clone(), password.clone())
            .await
        {
            Ok(result) => authenticated = result.success(),
            Err(error) => {
                let _ = events.send(Event::Status("error", Some(format!("{error}"))));
            }
        }
    }
    if !authenticated {
        if let Some(contents) = &request.key {
            if let Ok(key) = russh::keys::PrivateKey::from_openssh(contents) {
                let key = russh::keys::PrivateKeyWithHashAlg::new(
                    std::sync::Arc::new(key),
                    Some(russh::keys::HashAlg::Sha256),
                );
                if let Ok(result) = session.authenticate_publickey(user.clone(), key).await {
                    authenticated = result.success();
                }
            }
        }
    }
    if !authenticated {
        let _ = events.send(Event::Status(
            "error",
            Some("Não foi possível autenticar. Confira o usuário, a senha ou a chave.".into()),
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
