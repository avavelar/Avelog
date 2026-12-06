//! Gravação de sessão em `.txt`, como `src/main/logger.ts`: remove sequências ANSI
//! para o arquivo ficar legível no Bloco de Notas e escreve cabeçalho e rodapé.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq)]
enum State {
    Text,
    Esc,
    Charset,
    Csi,
    Osc,
    OscEsc,
    Str,
    StrEsc,
}

/// Filtro de bytes com estado: sobrevive a sequências partidas entre pacotes.
struct TextFilter {
    state: State,
    pending_cr: bool,
    output: Vec<u8>,
}

impl TextFilter {
    fn new() -> TextFilter {
        TextFilter {
            state: State::Text,
            pending_cr: false,
            output: Vec::new(),
        }
    }

    /// Filtra o pacote para o próprio buffer: o chamador lê `output` sem que
    /// uma cópia nova seja alocada a cada pacote da sessão.
    fn push(&mut self, input: &[u8]) {
        self.output.clear();
        for &byte in input {
            self.consume(byte);
        }
    }

    fn text_byte(&mut self, byte: u8) {
        if self.pending_cr {
            self.pending_cr = false;
            self.output.extend_from_slice(&[13, 10]);
            if byte == 10 {
                return;
            }
        }
        match byte {
            13 => self.pending_cr = true,
            10 => self.output.extend_from_slice(&[13, 10]),
            9 => self.output.push(9),
            b if b < 32 || b == 127 => {}
            b => self.output.push(b),
        }
    }

    fn consume(&mut self, byte: u8) {
        self.state = match self.state {
            State::Text => {
                if byte == 0x1b {
                    State::Esc
                } else {
                    self.text_byte(byte);
                    State::Text
                }
            }
            State::Esc => match byte {
                0x5b => State::Csi,
                0x5d => State::Osc,
                0x50 | 0x58 | 0x5e | 0x5f => State::Str,
                0x20..=0x2f => State::Charset,
                0x1b => State::Esc,
                _ => State::Text,
            },
            State::Charset => match byte {
                0x30..=0x7e => State::Text,
                0x1b => State::Esc,
                _ => State::Charset,
            },
            State::Csi => match byte {
                0x40..=0x7e => State::Text,
                0x1b => State::Esc,
                _ => State::Csi,
            },
            State::Osc => match byte {
                0x07 => State::Text,
                0x1b => State::OscEsc,
                _ => State::Osc,
            },
            State::OscEsc => match byte {
                0x5c => State::Text,
                0x1b => State::OscEsc,
                _ => State::Osc,
            },
            State::Str => {
                if byte == 0x1b {
                    State::StrEsc
                } else {
                    State::Str
                }
            }
            State::StrEsc => match byte {
                0x5c => State::Text,
                0x1b => State::StrEsc,
                _ => State::Str,
            },
        };
    }
}

pub struct SessionLog {
    pub path: PathBuf,
    pub started: u64,
    pub bytes: u64,
    writer: BufWriter<File>,
    filter: TextFilter,
    stopped: bool,
}

pub struct LogMeta {
    pub label: String,
    pub address: String,
    pub port: u16,
    pub protocol: String,
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Data no formato `aaaa-mm-dd_hh-mm-ss` (UTC), usada no nome sugerido do arquivo.
pub fn format_local(secs: u64) -> String {
    let (y, m, d) = civil(secs / 86_400);
    let rem = secs % 86_400;
    format!(
        "{}-{:02}-{:02}_{:02}-{:02}-{:02}",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Dias desde 1970-01-01 para (ano, mês, dia), algoritmo de Howard Hinnant.
fn civil(days: u64) -> (i64, u64, u64) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u64, d as u64)
}

/// Data e hora no formato `dd/mm/aaaa hh:mm:ss` (UTC) do cabeçalho do registro.
fn format_stamp(secs: u64) -> String {
    let (y, m, d) = civil(secs / 86_400);
    let rem = secs % 86_400;
    format!(
        "{:02}/{:02}/{} {:02}:{:02}:{:02}",
        d,
        m,
        y,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn format_duration(secs: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

impl SessionLog {
    pub fn start(path: &Path, meta: &LogMeta) -> std::io::Result<SessionLog> {
        let file = File::create(path)?;
        let started = now_secs();
        let mut log = SessionLog {
            path: path.to_path_buf(),
            started,
            bytes: 0,
            writer: BufWriter::new(file),
            filter: TextFilter::new(),
            stopped: false,
        };
        let header = format!(
            "================================================================\r\n Avelog - Registro de sessão\r\n Host: {} ({}:{})\r\n Protocolo: {}\r\n Início: {}\r\n================================================================\r\n\r\n",
            meta.label,
            meta.address,
            meta.port,
            meta.protocol.to_uppercase(),
            format_stamp(started),
        );
        log.write_raw(header.as_bytes());
        Ok(log)
    }

    fn write_raw(&mut self, data: &[u8]) {
        if self.stopped {
            return;
        }
        self.bytes += data.len() as u64;
        let _ = self.writer.write_all(data);
    }

    pub fn write(&mut self, data: &[u8]) {
        if self.stopped {
            return;
        }
        self.filter.push(data);
        if self.filter.output.is_empty() {
            return;
        }
        self.bytes += self.filter.output.len() as u64;
        let _ = self.writer.write_all(&self.filter.output);
    }

    /// Encerra o registro com o rodapé; `reason` é o motivo exibido no arquivo.
    pub fn stop(&mut self, reason: &str) -> (PathBuf, u64) {
        if !self.stopped {
            let end = now_secs();
            let footer = format!(
                "\r\n\r\n================================================================\r\n Sessão encerrada: {}\r\n Duração: {}\r\n Tamanho do registro: {:.1} KB\r\n Motivo: {}\r\n================================================================\r\n",
                format_stamp(end),
                format_duration(end.saturating_sub(self.started)),
                self.bytes as f64 / 1024.0,
                match reason {
                    "closed" => "conexão encerrada",
                    "error" => "erro na gravação",
                    _ => "gravação interrompida pelo usuário",
                },
            );
            self.write_raw(footer.as_bytes());
            let _ = self.writer.flush();
            self.stopped = true;
        }
        (self.path.clone(), self.bytes)
    }
}
