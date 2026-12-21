//! Игра по локальной сети на двоих: один игрок — хост (считает город), второй подключается по IP.
//! Хост рассылает снимки состояния, гость шлёт команды. Только std::net, без внешних крейтов.
use bevy::prelude::*;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PORT: u16 = 7878;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Off,
    Host,
    Client,
}

enum Ev {
    Connected(TcpStream),
    Line(String),
    Closed,
    Failed(String),
}

#[derive(Default)]
pub struct Polled {
    pub lines: Vec<String>,
    pub connected: bool,
    pub closed: bool,
}

#[derive(Resource)]
pub struct Net {
    pub role: Role,
    pub connected: bool,
    pub status: String,
    pub local_ip: String,
    /// Что делает напарник: участок под курсором и выбранное здание (0..5 — здания, 6 — часовня).
    pub peer_plot: Option<usize>,
    pub peer_kind: Option<usize>,
    pub timer: f32,
    pub sent_cursor: (Option<usize>, Option<usize>),
    rx: Option<Mutex<Receiver<Ev>>>,
    stream: Option<TcpStream>,
    stop: Arc<AtomicBool>,
}

impl Net {
    pub fn new() -> Self {
        Net {
            role: Role::Off,
            connected: false,
            status: String::new(),
            local_ip: local_ip(),
            peer_plot: None,
            peer_kind: None,
            timer: 0.0,
            sent_cursor: (None, None),
            rx: None,
            stream: None,
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn active(&self) -> bool {
        self.role != Role::Off
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(s) = self.stream.take() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
        self.rx = None;
        self.role = Role::Off;
        self.connected = false;
        self.peer_plot = None;
        self.peer_kind = None;
    }

    pub fn host(&mut self) {
        self.stop();
        self.stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));
        self.role = Role::Host;
        self.status = format!("Ожидаем друга… Ваш адрес: {}:{PORT}", self.local_ip);
        let stop = self.stop.clone();
        std::thread::spawn(move || {
            let listener = match TcpListener::bind(("0.0.0.0", PORT)) {
                Ok(l) => l,
                Err(e) => {
                    let _ = tx.send(Ev::Failed(format!("Не удалось открыть порт {PORT}: {e}")));
                    return;
                }
            };
            let _ = listener.set_nonblocking(true);
            while !stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        serve(stream, tx, stop);
                        return;
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
                    Err(e) => {
                        let _ = tx.send(Ev::Failed(format!("Ошибка сети: {e}")));
                        return;
                    }
                }
            }
        });
    }

    pub fn join(&mut self, addr: &str) {
        self.stop();
        self.stop = Arc::new(AtomicBool::new(false));
        let addr = addr.trim();
        let full = if addr.contains(':') { addr.to_string() } else { format!("{addr}:{PORT}") };
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));
        self.role = Role::Client;
        self.status = format!("Подключаемся к {full}…");
        let stop = self.stop.clone();
        std::thread::spawn(move || {
            let target = full.to_socket_addrs().ok().and_then(|mut a| a.next());
            let Some(target) = target else {
                let _ = tx.send(Ev::Failed("Неверный адрес. Пример: 192.168.1.5".into()));
                return;
            };
            match TcpStream::connect_timeout(&target, Duration::from_secs(5)) {
                Ok(stream) => serve(stream, tx, stop),
                Err(e) => {
                    let _ = tx.send(Ev::Failed(format!("Не удалось подключиться: {e}")));
                }
            }
        });
    }

    /// Отправить строку напарнику (молча игнорируется, если соединения нет).
    pub fn send(&mut self, line: &str) {
        let Some(s) = self.stream.as_mut() else { return };
        let mut buf = Vec::with_capacity(line.len() + 1);
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
        if s.write_all(&buf).is_err() {
            self.connected = false;
            self.status = "Соединение потеряно".into();
        }
    }

    pub fn poll(&mut self) -> Polled {
        let mut out = Polled::default();
        let mut evs = Vec::new();
        if let Some(rx) = &self.rx {
            if let Ok(rx) = rx.lock() {
                while let Ok(e) = rx.try_recv() {
                    evs.push(e);
                }
            }
        }
        for e in evs {
            match e {
                Ev::Connected(s) => {
                    let _ = s.set_nodelay(true);
                    let _ = s.set_write_timeout(Some(Duration::from_millis(150)));
                    self.stream = Some(s);
                    self.connected = true;
                    self.status = "Подключено".into();
                    out.connected = true;
                }
                Ev::Line(l) => out.lines.push(l),
                Ev::Closed => {
                    self.stream = None;
                    self.connected = false;
                    self.status = "Соединение разорвано".into();
                    out.closed = true;
                }
                Ev::Failed(m) => {
                    self.stream = None;
                    self.connected = false;
                    self.status = m;
                    out.closed = true;
                }
            }
        }
        if !self.connected && self.stream.is_some() {
            self.stream = None;
            out.closed = true;
        }
        out
    }
}

/// Общий цикл чтения строк из соединения (запускается в потоке).
fn serve(stream: TcpStream, tx: Sender<Ev>, stop: Arc<AtomicBool>) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let Ok(writer) = stream.try_clone() else {
        let _ = tx.send(Ev::Failed("Ошибка сокета".into()));
        return;
    };
    if tx.send(Ev::Connected(writer)).is_err() {
        return;
    }
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        match reader.read_line(&mut line) {
            Ok(0) => {
                let _ = tx.send(Ev::Closed);
                return;
            }
            Ok(_) => {
                if line.ends_with('\n') {
                    let l = line.trim_end().to_string();
                    line.clear();
                    if tx.send(Ev::Line(l)).is_err() {
                        return;
                    }
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => continue,
            Err(_) => {
                let _ = tx.send(Ev::Closed);
                return;
            }
        }
    }
}

/// Адрес этого компьютера в локальной сети (пакеты при этом не отправляются).
pub fn local_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("8.8.8.8:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "неизвестен".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait<F: FnMut() -> bool>(mut f: F) -> bool {
        for _ in 0..80 {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    #[test]
    fn host_and_client_talk_over_loopback() {
        let mut host = Net::new();
        host.host();
        std::thread::sleep(Duration::from_millis(250));
        let mut guest = Net::new();
        guest.join("127.0.0.1");
        let (mut hl, mut gl) = (Vec::new(), Vec::new());
        assert!(wait(|| {
            hl.extend(host.poll().lines);
            gl.extend(guest.poll().lines);
            host.connected && guest.connected
        }));
        host.send("S|...|1|снимок");
        guest.send("C A 1 5");
        assert!(wait(|| {
            hl.extend(host.poll().lines);
            gl.extend(guest.poll().lines);
            !hl.is_empty() && !gl.is_empty()
        }));
        assert_eq!(hl[0], "C A 1 5");
        assert_eq!(gl[0], "S|...|1|снимок");
        guest.stop();
        host.stop();
    }
}
