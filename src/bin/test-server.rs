//! Servidores de teste das conexões: SSH em `127.0.0.1:2222` (`demo` /
//! `demo123`, ou qualquer chave do usuário `demo`) e Telnet em
//! `127.0.0.1:2323`.
//!
//! Rode com `cargo run --bin test-server` e conecte o app (ou o `smoke`) nos
//! dois endereços. O SSH e o Telnet devolvem o que foi digitado e encerram com
//! `exit`, como os servidores de teste da versão anterior (em Node).

use std::sync::Arc;

use russh::server::{self, Auth, Msg, Server as _, Session};
use russh::{Channel, ChannelId};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const SSH_PORT: u16 = 2222;
const TELNET_PORT: u16 = 2323;

const SSH_BANNER: &str = "\x1b[1;32mSSH de teste do Avelog\x1b[0m\r\n\
Usuário autenticado. Digite \"exit\" para encerrar.\r\n\
\x1b[36m$ \x1b[0m";
const SSH_PROMPT: &str = "\x1b[36m$ \x1b[0m";

const TELNET_BANNER: &str = "\x1b[1;35mTelnet de teste do Avelog\x1b[0m\r\n\
Digite qualquer coisa. \"exit\" encerra.\r\nlogin: ";

struct SshServer;

impl server::Server for SshServer {
    type Handler = SshSession;

    fn new_client(&mut self, _: Option<std::net::SocketAddr>) -> SshSession {
        SshSession
    }

    fn handle_session_error(&mut self, error: <SshSession as server::Handler>::Error) {
        eprintln!("[test-server] sessão SSH encerrada: {error}");
    }
}

struct SshSession;

impl server::Handler for SshSession {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        if user == "demo" && password == "demo123" {
            Ok(Auth::Accept)
        } else {
            Ok(Auth::reject())
        }
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        _key: server::VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        if user == "demo" {
            Ok(Auth::Accept)
        } else {
            Ok(Auth::reject())
        }
    }

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(russh::Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        Ok(())
    }

    async fn window_change_request(
        &mut self,
        channel: ChannelId,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        Ok(())
    }

    async fn env_request(
        &mut self,
        channel: ChannelId,
        _name: &str,
        _value: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        session.data(channel, SSH_BANNER.as_bytes().to_vec())?;
        Ok(())
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.data(channel, data.to_vec())?;
        let text = String::from_utf8_lossy(data);
        if text.contains("exit") {
            session.data(channel, b"\r\nTchau!\r\n".to_vec())?;
            session.exit_status_request(channel, 0)?;
            session.eof(channel)?;
            session.close(channel)?;
        } else if text.contains('\r') || text.contains('\n') {
            session.data(channel, SSH_PROMPT.as_bytes().to_vec())?;
        }
        Ok(())
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let host_key =
        russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519)
            .expect("não foi possível gerar a chave de host");
    let config = Arc::new(server::Config {
        auth_rejection_time: std::time::Duration::from_secs(1),
        auth_rejection_time_initial: Some(std::time::Duration::from_secs(0)),
        keys: vec![host_key],
        ..Default::default()
    });
    let listener = TcpListener::bind(("127.0.0.1", SSH_PORT))
        .await
        .unwrap_or_else(|error| panic!("SSH em 127.0.0.1:{SSH_PORT}: {error}"));
    println!("SSH de teste em 127.0.0.1:{SSH_PORT} (demo / demo123)");
    tokio::spawn(telnet());
    let mut cli = SshServer;
    let server = cli.run_on_socket(config, &listener);
    if let Err(error) = server.await {
        eprintln!("[test-server] SSH encerrado: {error}");
    }
}

async fn telnet() {
    let listener = match TcpListener::bind(("127.0.0.1", TELNET_PORT)).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("[test-server] Telnet em 127.0.0.1:{TELNET_PORT}: {error}");
            return;
        }
    };
    println!("Telnet de teste em 127.0.0.1:{TELNET_PORT}");
    loop {
        match listener.accept().await {
            Ok((mut stream, _)) => {
                tokio::spawn(async move { telnet_session(&mut stream).await });
            }
            Err(error) => eprintln!("[test-server] Telnet: {error}"),
        }
    }
}

async fn telnet_session(stream: &mut TcpStream) {
    let _ = stream.write_all(TELNET_BANNER.as_bytes()).await;
    let mut line = String::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(read) => read,
        };
        for byte in strip_telnet(&chunk[..read]) {
            match byte {
                b'\r' => {}
                b'\n' => {
                    if line.trim() == "exit" {
                        let _ = stream.write_all(b"\r\nTchau!\r\n").await;
                        return;
                    }
                    let answer = format!("recebido: {line}\r\nlogin: ");
                    if stream.write_all(answer.as_bytes()).await.is_err() {
                        return;
                    }
                    line.clear();
                }
                _ => {
                    line.push(byte as char);
                    if stream.write_all(&[byte]).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

/// Tira a negociação IAC do Telnet, como no servidor de teste anterior.
fn strip_telnet(chunk: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(chunk.len());
    let mut state = 0u8;
    for &byte in chunk {
        match state {
            0 if byte == 255 => state = 1,
            0 => output.push(byte),
            1 if byte == 255 => {
                output.push(255);
                state = 0;
            }
            1 if (251..=254).contains(&byte) => state = 2,
            _ => state = 0,
        }
    }
    output
}
