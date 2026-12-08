use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

#[path = "../flags.rs"]
#[allow(dead_code)]
mod flags;
#[path = "../net.rs"]
#[allow(dead_code)]
mod net;
#[path = "../store.rs"]
#[allow(dead_code)]
mod store;

use net::{Command, ConnectRequest, Event};

fn run(protocol: &str, port: u16, username: &str, password: Option<&str>) -> String {
    let (events_tx, events_rx) = channel();
    let request = ConnectRequest {
        protocol: protocol.into(),
        address: "127.0.0.1".into(),
        port,
        username: username.into(),
        auth_method: "auto".into(),
        password: password.map(|value| value.to_string()),
        key: None,
        key_passphrase: None,
        auto_keys: Vec::new(),
        use_agent: false,
        known_fingerprint: None,
        host_id: None,
    };
    let commands = net::spawn(request, events_tx);
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut log = String::new();
    let mut seen_data = false;
    while Instant::now() < deadline {
        match events_rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::Status(status, message)) => {
                log.push_str(&format!("[{protocol}] status={status} {message:?}\n"));
                if status == "connected" {
                    let _ = commands.send(Command::Write(b"echo avelog-ok\r".to_vec()));
                }
            }
            Ok(Event::Fingerprint(value)) => {
                log.push_str(&format!("[{protocol}] fingerprint={value}\n"))
            }
            Ok(Event::HostKey(_)) => break,
            Ok(Event::Data(bytes)) => {
                let text = String::from_utf8_lossy(&bytes);
                if text.contains("avelog-ok") || text.contains("demo") || !text.trim().is_empty() {
                    seen_data = true;
                    log.push_str(&format!(
                        "[{protocol}] data={:?}\n",
                        text.chars().take(160).collect::<String>()
                    ));
                }
            }
            Ok(Event::Exit(message)) => {
                log.push_str(&format!("[{protocol}] exit {message}\n"));
                break;
            }
            Err(_) => {}
        }
        if seen_data && log.matches("data=").count() > 3 {
            break;
        }
    }
    log
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("store") {
        let store = store::Store::load();
        println!("dir={:?}", store.dir);
        for host in &store.state.hosts {
            println!(
                "host {} | {} | {}:{} | pwd={} key={:?}",
                host.label,
                host.protocol,
                host.address,
                host.port,
                store::host_password(&store, &host.id).is_some(),
                host.key_id
            );
        }
        println!(
            "settings theme={} font={} size={}",
            store.state.settings.theme,
            store.state.settings.font_family,
            store.state.settings.font_size
        );
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("seed") {
        let mut store = store::Store::load();
        let mut host = store::Host::new("127.0.0.1");
        host.label = "Demo SSH".into();
        host.port = 2222;
        host.protocol = "ssh".into();
        host.username = "demo".into();
        host.has_password = true;
        host.favorite = true;
        let id = host.id.clone();
        let label = host.label.clone();
        store.upsert_host(host);
        store.set_secret(&format!("host:{id}"), Some("demo123".into()));
        let mut telnet = store::Host::new("127.0.0.1");
        telnet.label = "Demo Telnet".into();
        telnet.port = 2323;
        telnet.protocol = "telnet".into();
        let telnet_id = telnet.id.clone();
        store.upsert_host(telnet);
        store.set_secret(&format!("host:{telnet_id}"), None);
        store.save();
        println!("seeded {label} and Demo Telnet in {:?}", store.dir);
        return;
    }
    let mut out = String::new();
    out.push_str(&run("ssh", 2222, "demo", Some("demo123")));
    out.push_str(&run("telnet", 2323, "", None));
    println!("{out}");
}
