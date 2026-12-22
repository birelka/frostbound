//! Игра по локальной сети до четырёх человек: хост считает город, трое гостей строят в нём же.
//! Хост рассылает снимки и курсоры, гости шлют команды. Только std::net, без внешних крейтов.
use bevy::prelude::*;
use frostbound::i18n::{tr, trf};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PORT: u16 = 7878;
/// Мест за одним городом: хост плюс три гостя.
pub const SLOTS: usize = 4;
/// Гостей помещается на одно меньше, чем мест: нулевой слот всегда у хоста.
const GUESTS: usize = SLOTS - 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Off,
    Host,
    Client,
}

/// Курсор одного участника: участок под стрелкой и выбранное здание (0..5 — здания, 6 — часовня).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Mark {
    pub plot: Option<usize>,
    pub kind: Option<usize>,
    /// Участник в игре: по этому флагу считается число игроков и рисуются кольца.
    pub on: bool,
}

enum Ev {
    Connected(usize, TcpStream),
    Line(usize, String),
    Closed(usize),
    Failed(String),
}

#[derive(Default)]
pub struct Polled {
    /// Строки для игры: команды гостей и снимки хоста. Служебные (`J`, `X`, `M`) съедает Net.
    pub lines: Vec<String>,
    pub connected: bool,
    pub joined: Option<usize>,
    pub left: Option<usize>,
    /// Наше соединение умерло: хост таких новостей не даёт, у него остаются другие игроки.
    pub closed: bool,
}

#[derive(Resource)]
pub struct Net {
    pub role: Role,
    /// Наш слот: 0 у хоста, 1..=3 у гостя — приходит в `J` при подключении.
    pub slot: usize,
    /// Порт лобби: `PORT` по умолчанию, в тестах у каждого лобби свой.
    pub port: u16,
    pub connected: bool,
    pub status: String,
    pub local_ip: String,
    /// Курсоры всех участников, по слотам.
    pub mark: [Mark; SLOTS],
    pub timer: f32,
    pub sent_cursor: (Option<usize>, Option<usize>),
    rx: Option<Mutex<Receiver<Ev>>>,
    /// Слот -> сокет для записи. У гостя единственный сокет — хост, тег 0.
    socks: Vec<(usize, TcpStream)>,
    /// занятые места, биты 1..=3: их ставит и снимает поток принятия, чтобы не раздать один слот двоим
    busy: Arc<Mutex<u8>>,
    stop: Arc<AtomicBool>,
}

fn marks() -> [Mark; SLOTS] {
    std::array::from_fn(|_| Mark::default())
}

impl Net {
    pub fn new() -> Self {
        Net {
            role: Role::Off,
            slot: 0,
            port: PORT,
            connected: false,
            status: String::new(),
            local_ip: local_ip(),
            mark: marks(),
            timer: 0.0,
            sent_cursor: (None, None),
            rx: None,
            socks: Vec::new(),
            busy: Arc::new(Mutex::new(0)),
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn active(&self) -> bool {
        self.role != Role::Off
    }

    /// Сколько человек сейчас в этом городе, вместе с нами.
    pub fn players(&self) -> usize {
        self.mark.iter().filter(|m| m.on).count()
    }

    /// У участника этого слота есть курсор в нашем городе (и это не мы).
    pub fn shows(&self, slot: usize) -> bool {
        slot != self.slot && self.mark.get(slot).is_some_and(|m| m.on)
    }

    pub fn peer(&self, slot: usize) -> Mark {
        self.mark.get(slot).copied().unwrap_or_default()
    }

    /// Мы сменили курсор: запоминаем и рассылаем остальным.
    pub fn set_cursor(&mut self, plot: Option<usize>, kind: Option<usize>) {
        if !self.connected || self.slot >= SLOTS {
            return;
        }
        if let Some(m) = self.mark.get_mut(self.slot) {
            m.plot = plot;
            m.kind = kind;
            m.on = true;
        }
        self.send(&cursor(self.slot, plot, kind));
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        for (_, s) in self.socks.drain(..) {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
        if let Ok(mut b) = self.busy.lock() {
            *b = 0;
        }
        self.rx = None;
        self.role = Role::Off;
        self.slot = 0;
        self.connected = false;
        self.mark = marks();
    }

    /// Ждём до трёх гостей на стандартном порту.
    pub fn host(&mut self) {
        self.host_on(PORT);
    }

    /// Ждём до трёх гостей; места раздаются по мере подключения.
    pub fn host_on(&mut self, port: u16) {
        self.stop();
        self.port = port;
        self.stop = Arc::new(AtomicBool::new(false));
        if let Ok(mut b) = self.busy.lock() {
            *b = 1; // нулевой слот занят хостом
        }
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));
        self.role = Role::Host;
        self.slot = 0;
        self.mark[0].on = true;
        self.status = self.waiting();
        let stop = self.stop.clone();
        let busy = self.busy.clone();
        std::thread::spawn(move || {
            let listener = match TcpListener::bind(("0.0.0.0", port)) {
                Ok(l) => l,
                Err(e) => {
                    let _ = tx.send(Ev::Failed(trf(
                        "Не удалось открыть порт {0}: {1}",
                        &[port.to_string(), e.to_string()],
                    )));
                    return;
                }
            };
            let _ = listener.set_nonblocking(true);
            while !stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => match take(&busy) {
                        Some(slot) => {
                            let _ = stream.set_nodelay(true);
                            serve(slot, stream, tx.clone(), busy.clone(), stop.clone());
                        }
                        None => decline(stream),
                    },
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(100))
                    }
                    Err(e) => {
                        let _ = tx.send(Ev::Failed(trf("Ошибка сети: {0}", &[e.to_string()])));
                        return;
                    }
                }
            }
        });
    }

    /// Подключиться к хосту по адресу «192.168.1.5» или «192.168.1.5:7878».
    pub fn join(&mut self, addr: &str) {
        self.stop();
        self.stop = Arc::new(AtomicBool::new(false));
        let addr = addr.trim();
        let full = if addr.contains(':') {
            addr.to_string()
        } else {
            format!("{addr}:{PORT}")
        };
        let (tx, rx) = channel();
        self.rx = Some(Mutex::new(rx));
        self.role = Role::Client;
        self.status = trf("Подключаемся к {0}…", &[full.clone()]);
        let stop = self.stop.clone();
        let busy = self.busy.clone();
        std::thread::spawn(move || {
            let target = full.to_socket_addrs().ok().and_then(|mut a| a.next());
            let Some(target) = target else {
                let _ = tx.send(Ev::Failed(tr("Неверный адрес. Пример: 192.168.1.5").into()));
                return;
            };
            match TcpStream::connect_timeout(&target, Duration::from_secs(5)) {
                // тег 0: у гостя один канал, и тот ведёт к хосту
                Ok(stream) => {
                    let _ = stream.set_nodelay(true);
                    serve(0, stream, tx, busy, stop);
                }
                Err(e) => {
                    let _ = tx.send(Ev::Failed(trf(
                        "Не удалось подключиться: {0}",
                        &[e.to_string()],
                    )));
                }
            }
        });
    }

    /// Отправить строку всем, кто подключён (гостям или хосту).
    pub fn send(&mut self, line: &str) {
        self.put(|_| true, line);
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
                Ev::Connected(tag, s) => {
                    let _ = s.set_write_timeout(Some(Duration::from_millis(150)));
                    self.socks.push((tag, s));
                    self.connected = true;
                    out.connected = true;
                    match self.role {
                        Role::Host => {
                            self.mark[tag].on = true;
                            out.joined = Some(tag);
                            // сначала место в лобби, потом чужие курсоры — иначе гость себя не узнает
                            self.put(|t| t == tag, &format!("J {tag}"));
                            self.push_roster(tag);
                            self.status = self.waiting();
                        }
                        Role::Client => self.status = tr("Подключено").into(),
                        Role::Off => {}
                    }
                }
                Ev::Line(tag, line) => self.route(tag, &line, &mut out),
                Ev::Closed(tag) => self.leave(tag, &mut out),
                Ev::Failed(m) => {
                    self.socks.clear();
                    self.connected = false;
                    self.status = m;
                    out.closed = true;
                }
            }
        }
        out
    }

    fn waiting(&self) -> String {
        if self.players() > 1 {
            trf(
                "В игре {0}. Кто-то ещё может подключиться. Ваш адрес: {1}:{2}",
                &[
                    self.players().to_string(),
                    self.local_ip.clone(),
                    self.port.to_string(),
                ],
            )
        } else {
            trf(
                "Ожидаем друзей… Ваш адрес: {0}:{1}",
                &[self.local_ip.clone(), self.port.to_string()],
            )
        }
    }

    /// Гость вышел: освобождаем его место, хост продолжает играть с остальными.
    fn leave(&mut self, tag: usize, out: &mut Polled) {
        self.socks.retain(|(t, _)| *t != tag);
        out.left = Some(tag);
        match self.role {
            Role::Host => {
                if tag < SLOTS {
                    self.mark[tag] = Mark::default();
                }
                self.connected = !self.socks.is_empty();
                self.status = self.waiting();
                out.closed = !self.connected;
            }
            _ => {
                self.socks.clear();
                self.connected = false;
                self.mark = marks();
                self.status = tr("Соединение разорвано").into();
                out.closed = true;
            }
        }
    }

    /// Разбор служебных строк: слоты и курсоры остаются в Net, игре достаются команды и снимки.
    fn route(&mut self, tag: usize, line: &str, out: &mut Polled) {
        if let Some(rest) = line.strip_prefix("J ") {
            if let Some(s) = rest.trim().parse::<usize>().ok().filter(|&s| s < SLOTS) {
                self.slot = s;
                self.mark[s].on = true;
                out.joined = Some(s);
            }
            return;
        }
        if let Some(rest) = line.strip_prefix("X ") {
            self.status = rest.trim().to_string();
            out.closed = true;
            return;
        }
        if let Some(rest) = line.strip_prefix("M ") {
            let v: Vec<i32> = rest.split(' ').filter_map(|x| x.parse().ok()).collect();
            // хосту важнее, из какого сокета строка, чем то, что в ней написал гость
            let slot = if self.role == Role::Host {
                tag as i32
            } else {
                v.first().copied().unwrap_or(-1)
            };
            if slot < 0 || slot as usize >= SLOTS {
                return;
            }
            let at = slot as usize;
            if let Some(m) = self.mark.get_mut(at) {
                m.plot = v.get(1).filter(|&&x| x >= 0).map(|&x| x as usize);
                m.kind = v.get(2).filter(|&&x| x >= 0).map(|&x| x as usize);
                m.on = true;
            }
            if self.role == Role::Host {
                self.put(|t| t != tag, line); // курсор одного гостя видят остальные
            }
            return;
        }
        out.lines.push(line.to_string());
    }

    /// Новичок получает известное о каждом: чужие курсоры ещё не двигались, а показать их надо.
    fn push_roster(&mut self, slot: usize) {
        for s in 0..SLOTS {
            if s == slot || !self.mark[s].on {
                continue;
            }
            let line = cursor(s, self.mark[s].plot, self.mark[s].kind);
            self.put(|t| t == slot, &line);
        }
    }

    /// Пишем в те сокеты, которые пропускает `want`; мёртвые отбрасываем сразу.
    fn put(&mut self, want: impl Fn(usize) -> bool, line: &str) {
        if line.len() > 8192 || line.contains('\n') {
            return;
        }
        let mut dead = Vec::new();
        for (tag, s) in self.socks.iter_mut() {
            if !want(*tag) {
                continue;
            }
            let mut buf = Vec::with_capacity(line.len() + 1);
            buf.extend_from_slice(line.as_bytes());
            buf.push(b'\n');
            if s.write_all(&buf).is_err() {
                dead.push(*tag);
            }
        }
        for tag in dead {
            self.socks.retain(|(t, _)| *t != tag);
            if tag < SLOTS {
                self.mark[tag].on = false;
            }
            self.connected = !self.socks.is_empty();
            self.status = tr("Соединение потеряно").into();
        }
    }
}

fn cursor(slot: usize, plot: Option<usize>, kind: Option<usize>) -> String {
    format!(
        "M {} {} {}",
        slot,
        plot.map_or(-1, |v| v as i32),
        kind.map_or(-1, |v| v as i32)
    )
}

/// Занять свободное место: биты 1..=3, нулевой — хост.
fn take(busy: &Mutex<u8>) -> Option<usize> {
    let mut b = busy.lock().ok()?;
    for slot in 1..=GUESTS {
        if *b & (1 << slot) == 0 {
            *b |= 1 << slot;
            return Some(slot);
        }
    }
    None
}

fn release(busy: &Mutex<u8>, slot: usize) {
    if slot == 0 {
        return; // слот хоста снимаем только полным стопом
    }
    if let Ok(mut b) = busy.lock() {
        *b &= !(1 << slot);
    }
}

/// Четвёртый лишний: говорим прямо и закрываемся.
fn decline(mut stream: TcpStream) {
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    let _ = stream.write_all("X Мест нет: в этом городе уже четверо\n".as_bytes());
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

/// Поток одного соединения: читает строки с меткой слота и освобождает место при разрыве.
fn serve(
    slot: usize,
    stream: TcpStream,
    tx: Sender<Ev>,
    busy: Arc<Mutex<u8>>,
    stop: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
        let Ok(writer) = stream.try_clone() else {
            release(&busy, slot);
            let _ = tx.send(Ev::Failed(tr("Ошибка сокета").into()));
            return;
        };
        if tx.send(Ev::Connected(slot, writer)).is_err() {
            return;
        }
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if line.ends_with('\n') {
                        let l = line.trim_end().to_string();
                        line.clear();
                        if tx.send(Ev::Line(slot, l)).is_err() {
                            break;
                        }
                    }
                }
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    continue;
                }
                Err(_) => break,
            }
        }
        release(&busy, slot);
        let _ = tx.send(Ev::Closed(slot));
    });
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
    use std::io::Read;

    /// Свой порт у каждого лобби: освобождается слушающий сокет не мгновенно после stop.
    const LOBBY_A: u16 = 7891;
    const LOBBY_B: u16 = 7892;

    fn wait<F: FnMut() -> bool>(mut f: F) -> bool {
        for _ in 0..120 {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    #[test]
    fn lobby_holds_four_players_and_relays_cursors() {
        let mut host = Net::new();
        host.host_on(LOBBY_A);
        std::thread::sleep(Duration::from_millis(250));
        let mut guests: Vec<Net> = (0..GUESTS).map(|_| Net::new()).collect();
        for g in guests.iter_mut() {
            g.join(&format!("127.0.0.1:{LOBBY_A}"));
        }
        let mut slots = vec![None; GUESTS];
        assert!(wait(|| {
            // хост опрашиваем первым: он шлёт `J`, и гости успевают его разобрать в этом же витке
            host.poll();
            for (i, g) in guests.iter_mut().enumerate() {
                g.poll();
                if g.slot > 0 {
                    slots[i] = Some(g.slot);
                }
            }
            slots.iter().all(|s| s.is_some()) && host.players() == SLOTS
        }));
        // каждому досталось своё место
        let mut got: Vec<usize> = slots.into_iter().flatten().collect();
        got.sort();
        assert_eq!(got, vec![1, 2, 3]);
        // курсор второго гостя доходит до хоста и до остальных
        let who = guests.iter().position(|g| g.slot == 2).unwrap();
        guests[who].set_cursor(Some(11), Some(3));
        assert!(wait(|| {
            for (i, g) in guests.iter_mut().enumerate() {
                if i != who {
                    g.poll();
                }
            }
            host.poll();
            host.peer(2).plot == Some(11)
                && guests
                    .iter()
                    .any(|g| g.slot != 2 && g.peer(2).kind == Some(3))
        }));
        // четвёртому лишнему отказывают прямо в сокете
        let mut extra = TcpStream::connect(("127.0.0.1", LOBBY_A)).unwrap();
        extra
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut buf = [0u8; 96];
        let n = extra.read(&mut buf).unwrap_or(0);
        let got = String::from_utf8_lossy(&buf[..n]).to_string();
        assert!(got.starts_with("X "), "ожидали отказ, пришли: {got:?}");
        for g in guests.iter_mut() {
            g.stop();
        }
        host.stop();
    }

    #[test]
    fn host_survives_when_a_guest_leaves() {
        let mut host = Net::new();
        host.host_on(LOBBY_B);
        std::thread::sleep(Duration::from_millis(200));
        let mut a = Net::new();
        let mut b = Net::new();
        a.join(&format!("127.0.0.1:{LOBBY_B}"));
        b.join(&format!("127.0.0.1:{LOBBY_B}"));
        assert!(wait(|| {
            host.poll();
            host.players() == 3
        }));
        a.stop();
        assert!(wait(|| {
            let p = host.poll();
            host.players() == 2 && !p.closed && host.connected
        }));
        b.stop();
        host.stop();
    }
}
