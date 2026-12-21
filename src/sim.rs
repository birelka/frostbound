//! Frostbound: экономика выживания. На скорости ×1 одна реальная секунда = один игровой час.
use std::f64::consts::TAU;

pub const DT: f64 = 0.1; // игровых часов за тик
pub const TICKS_PER_DAY: u64 = 240;
pub const WIN_DAY: f64 = 60.0;
pub const RES: [&str; 4] = ["Уголь", "Дерево", "Еда", "Сталь"];
pub const BLD: [&str; 6] = ["Угольная шахта", "Лесопилка", "Охотники", "Теплица", "Мастерская", "Медпункт"];
pub const BLD_INFO: [&str; 6] = [
    "уголь для генератора",
    "дерево на постройки",
    "еда (в бурю добыча падает)",
    "еда, но жжёт уголь и нужен тёплый город",
    "сталь из угля",
    "лечит больных",
];
pub const CAP: u32 = 5; // рабочих на одно здание
/// Дерево на разжение огня: с этого начинается каждая новая игра.
pub const IGNITE_WOOD: f64 = 30.0;
/// Еда на разведку неизвестного места и на экспедицию к известному.
pub const EXPLORE_FOOD: f64 = 20.0;
pub const EXPED_FOOD: f64 = 25.0;
pub const EXPLORE_HOURS: f64 = 14.0;
/// Предел уровня построек.
pub const MAX_LVL: u32 = 10;
/// Типы мест вокруг города.
pub const LOC_KINDS: [&str; 7] = ["Озеро", "Рудник", "Рыбное место", "Стан", "Бор", "Пещера", "Подземелье"];
pub const DANGER: [&str; 3] = ["спокойно", "опасно", "смертельно"];
pub const LOC_COUNT: usize = 24;
/// Место за кромкой леса: имя, тип, опасность (0..2), км от города, направление и добыча [уголь, дерево, еда, сталь].
pub struct Loc {
    pub name: &'static str,
    pub kind: u8,
    pub danger: u8,
    pub dist: f32,
    pub angle: f32,
    pub loot: [f32; 4],
}
pub const LOCS: [Loc; LOC_COUNT] = [
    Loc { name: "Тихое озеро", kind: 0, danger: 0, dist: 1.4, angle: 0.4, loot: [0.0, 10.0, 40.0, 0.0] },
    Loc { name: "Кривой рудник", kind: 1, danger: 0, dist: 1.9, angle: 1.1, loot: [30.0, 0.0, 0.0, 18.0] },
    Loc { name: "Рыбачья заводь", kind: 2, danger: 0, dist: 2.2, angle: 1.9, loot: [0.0, 0.0, 55.0, 0.0] },
    Loc { name: "Старый стан", kind: 3, danger: 0, dist: 2.6, angle: 2.6, loot: [10.0, 45.0, 10.0, 8.0] },
    Loc { name: "Еловый бор", kind: 4, danger: 0, dist: 1.6, angle: 3.3, loot: [0.0, 55.0, 15.0, 0.0] },
    Loc { name: "Мшистая пещера", kind: 5, danger: 1, dist: 3.1, angle: 3.9, loot: [35.0, 0.0, 0.0, 22.0] },
    Loc { name: "Студёный ключ", kind: 0, danger: 0, dist: 2.8, angle: 4.6, loot: [0.0, 0.0, 45.0, 0.0] },
    Loc { name: "Заброшенная шахта", kind: 1, danger: 1, dist: 3.4, angle: 5.2, loot: [45.0, 0.0, 0.0, 26.0] },
    Loc { name: "Бобровая запруда", kind: 2, danger: 0, dist: 3.0, angle: 5.9, loot: [0.0, 20.0, 60.0, 0.0] },
    Loc { name: "Пепелище", kind: 3, danger: 1, dist: 3.8, angle: 0.9, loot: [20.0, 30.0, 0.0, 15.0] },
    Loc { name: "Горелый лес", kind: 4, danger: 0, dist: 2.4, angle: 2.2, loot: [0.0, 65.0, 0.0, 0.0] },
    Loc { name: "Ледяной грот", kind: 5, danger: 1, dist: 4.2, angle: 4.2, loot: [30.0, 0.0, 0.0, 30.0] },
    Loc { name: "Зеркальное озеро", kind: 0, danger: 1, dist: 4.8, angle: 5.6, loot: [0.0, 0.0, 70.0, 0.0] },
    Loc { name: "Глубокий рудник", kind: 1, danger: 1, dist: 5.1, angle: 0.2, loot: [70.0, 0.0, 0.0, 40.0] },
    Loc { name: "Тихая заводь", kind: 2, danger: 0, dist: 4.4, angle: 1.5, loot: [0.0, 0.0, 65.0, 0.0] },
    Loc { name: "Охотничья стоянка", kind: 3, danger: 0, dist: 5.6, angle: 3.0, loot: [0.0, 40.0, 40.0, 10.0] },
    Loc { name: "Вековой бор", kind: 4, danger: 1, dist: 3.6, angle: 4.9, loot: [0.0, 90.0, 0.0, 0.0] },
    Loc { name: "Сырая пещера", kind: 5, danger: 1, dist: 5.9, angle: 2.7, loot: [40.0, 0.0, 0.0, 35.0] },
    Loc { name: "Тёмное озеро", kind: 0, danger: 1, dist: 6.4, angle: 4.5, loot: [0.0, 0.0, 85.0, 0.0] },
    Loc { name: "Ржавый рудник", kind: 1, danger: 2, dist: 6.8, angle: 5.3, loot: [60.0, 0.0, 0.0, 55.0] },
    Loc { name: "Затопленный склеп", kind: 6, danger: 2, dist: 5.5, angle: 1.0, loot: [80.0, 50.0, 60.0, 50.0] },
    Loc { name: "Каменный лабиринт", kind: 6, danger: 2, dist: 7.2, angle: 3.6, loot: [60.0, 80.0, 40.0, 80.0] },
    Loc { name: "Ледяная крепость", kind: 6, danger: 2, dist: 8.1, angle: 4.8, loot: [70.0, 60.0, 80.0, 90.0] },
    Loc { name: "Провал", kind: 6, danger: 2, dist: 9.0, angle: 2.0, loot: [120.0, 120.0, 120.0, 120.0] },
];

pub const HEAT_NAMES: [&str; 4] = ["Выключен", "Обычный", "Усиленный", "Перегрузка"];
pub const HEAT_BONUS: [f64; 4] = [0.0, 20.0, 32.0, 45.0]; // °C сверху от уличной
pub const HEAT_BURN: [f64; 4] = [0.0, 7.0, 13.0, 22.0]; // угля в час при 60 жителях
pub const UPGRADES: [(&str, f64, f64); 3] = [
    ("Паровые буры: шахты +30% угля", 40.0, 40.0),
    ("Диспетчерская: рабочие распределяются сами", 30.0, 25.0),
    ("Тёплая одежда: на 40% меньше болезней от холода", 50.0, 30.0),
];
/// (участков в кольце, уровень утепления для открытия)
pub const RINGS: [(usize, u32); 4] = [(6, 0), (10, 1), (14, 3), (18, 5)];
pub const STORMS: [f64; 5] = [8.0, 18.0, 28.0, 38.0, 48.0]; // день начала, каждая буря 3 дня

pub struct Spec {
    pub wood: f64,
    pub steel: f64,
    pub growth: f64,
}
pub const SPEC: [Spec; 6] = [
    Spec { wood: 30.0, steel: 0.0, growth: 1.22 },
    Spec { wood: 25.0, steel: 0.0, growth: 1.20 },
    Spec { wood: 25.0, steel: 0.0, growth: 1.20 },
    Spec { wood: 45.0, steel: 12.0, growth: 1.25 },
    Spec { wood: 50.0, steel: 0.0, growth: 1.25 },
    Spec { wood: 35.0, steel: 10.0, growth: 1.30 },
];

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    Play,
    Won,
    Lost(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Assign(usize, i32),
    Build(usize),
    Chapel,
    Heat(usize),
    Ignite,
    /// Разведка: -1 — искать неизвестное место, иначе индекс открытой локации.
    Explore(i32),
    /// Поднять уровень построек типа b (1..=10).
    LevelUp(usize),
    /// Построить оборонительное укрепление.
    Wall,
    Upgrade(usize),
    Insulate,
    Overtime,
    Soup,
    Auto,
}

#[derive(Clone)]
pub struct Game {
    pub ticks: u64,
    pub hour: f64,
    pub res: [f64; 4],
    pub healthy: f64,
    pub sick: f64,
    pub dead: f64,
    pub hope: f64,
    pub disc: f64,
    pub count: [u32; 6],
    pub work: [u32; 6],
    pub chapel: u32,
    pub heat: usize,
    /// Огонь разожжён. До этого генератор холодный и тепло не даёт.
    pub lit: bool,
    pub insul: u32,
    pub up: [bool; 3],
    pub overtime: bool,
    pub soup: bool,
    pub t_out: f64,
    pub t_in: f64,
    pub fuel_ok: bool,
    pub starving: bool,
    /// Битовая маска открытых локаций (24 бита).
    pub known: u64,
    /// Оставшиеся часы похода разведки (0 — разведчики на месте).
    pub exp_t: f64,
    pub exp_dur: f64,
    /// Куда ушёл отряд: -1 — в неизвестность, иначе индекс локации.
    pub exp_loc: i32,
    /// Оружие, выкованное мастерской: без него в подземелья не пускают.
    pub arms: u32,
    arms_acc: f64,
    /// Уровень построек каждого типа, 1..=10: с ростом уровня работают быстрее и выглядят богаче.
    pub lvl: [u32; 6],
    /// Оборонительные укрепления по кругу города.
    pub walls: u32,
    last_raid: f64,
    pub state: State,
    pub log: Vec<String>,
    last_dead: f64,
}

pub fn storm_at(day: f64) -> bool {
    STORMS.iter().any(|&s| day >= s && day < s + 3.0)
}
pub fn storm_ramp(day: f64) -> f64 {
    STORMS
        .iter()
        .filter(|&&s| day >= s && day < s + 3.0)
        .map(|&s| ((day - s) / 0.5).min((s + 3.0 - day) / 0.5).min(1.0))
        .fold(0.0, f64::max)
}
/// Глубина свежего снега в метрах к заданному дню: фоновый снегопад плюс прирост за каждую бурю.
/// Каждая следующая буря оставляет больше предыдущей. Зависит только от времени, поэтому у хоста и
/// гостя по сети одинакова; расчистка и тропы — локальный вид и в симуляцию не входят.
pub fn snow_depth(day: f64) -> f32 {
    let mut d = 0.09 + day as f32 * 0.0035;
    for (k, &s) in STORMS.iter().enumerate() {
        let p = (((day - s) / 3.0) as f32).clamp(0.0, 1.0);
        d += (0.14 + 0.03 * k as f32) * p * p * (3.0 - 2.0 * p);
    }
    d
}
/// Уличная температура: тренд к ухудшению, суточный цикл, бури (плавный вход и выход).
pub fn outdoor(hour: f64) -> f64 {
    let day = hour / 24.0;
    -22.0 - 0.7 * day + 4.0 * (TAU * ((hour % 24.0) - 14.0) / 24.0).cos() - 28.0 * storm_ramp(day)
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        let mut g = Game {
            ticks: 0,
            hour: 0.0,
            res: [0.0, 200.0, 220.0, 0.0],
            healthy: 60.0,
            sick: 0.0,
            dead: 0.0,
            hope: 55.0,
            disc: 8.0,
            count: [0; 6],
            work: [0; 6],
            chapel: 0,
            heat: 0,
            lit: false,
            insul: 0,
            up: [false; 3],
            overtime: false,
            soup: false,
            t_out: outdoor(0.0),
            t_in: 0.0,
            fuel_ok: false,
            starving: false,
            known: 0,
            exp_t: 0.0,
            exp_dur: 0.0,
            exp_loc: -1,
            arms: 0,
            arms_acc: 0.0,
            lvl: [1; 6],
            walls: 0,
            last_raid: 2.0,
            state: State::Play,
            log: vec![],
            last_dead: 0.0,
        };
        g.t_in = g.t_out;
        g.note("Генератор холодный, огонь не разведён. Люди ждут в темноте.".into());
        g.note("Разведите огонь и добудьте уголь, пока мороз не забрал своё.".into());
        g
    }

    /// Хватает ли дерева, чтобы разжечь огонь (пока он ещё не горит).
    pub fn can_ignite(&self) -> bool {
        !self.lit && self.res[1] >= IGNITE_WOOD
    }

    pub fn exploring(&self) -> bool {
        self.exp_t > 0.0
    }
    pub fn loc_known(&self, i: usize) -> bool {
        i < LOC_COUNT && (self.known >> i) & 1 == 1
    }
    pub fn known_count(&self) -> u32 {
        self.known.count_ones()
    }

    /// Отправить разведку: `target < 0` — искать неизвестное место, иначе — к открытой локации.
    fn start_expedition(&mut self, target: i32) {
        if target < 0 {
            if self.known.count_ones() as usize >= LOC_COUNT || self.res[2] < EXPLORE_FOOD {
                return;
            }
            self.res[2] -= EXPLORE_FOOD;
            self.exp_loc = -1;
            self.exp_t = EXPLORE_HOURS;
            self.exp_dur = EXPLORE_HOURS;
            self.note("Разведчики ушли за кромку леса искать новые места.".into());
            return;
        }
        let i = target as usize;
        if i >= LOC_COUNT || !self.loc_known(i) || self.res[2] < EXPED_FOOD {
            return;
        }
        let l = &LOCS[i];
        if l.kind == 6 && self.arms < 1 {
            self.note("В подземелье нужен отряд с оружием: его куёт мастерская.".into());
            return;
        }
        self.res[2] -= EXPED_FOOD;
        let hours = 6.0 + l.dist as f64 * 2.0;
        self.exp_loc = i as i32;
        self.exp_t = hours;
        self.exp_dur = hours;
        self.note(format!("Отряд ушёл к месту «{}».", l.name));
    }

    /// Ещё не открытое место: псевдослучайно, но одинаково у хоста и гостя.
    fn next_unknown(&self) -> Option<usize> {
        let mut x = self.ticks.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0x2545_F491_4F6C_DD1D);
        x ^= x >> 29;
        let start = (x % LOC_COUNT as u64) as usize;
        (0..LOC_COUNT).map(|k| (start + k) % LOC_COUNT).find(|&i| !self.loc_known(i))
    }

    fn finish_expedition(&mut self) {
        if self.exp_loc < 0 {
            match self.next_unknown() {
                Some(i) => {
                    self.known |= 1 << i;
                    let l = &LOCS[i];
                    self.note(format!("Разведка донесла: {} «{}» — {}.", LOC_KINDS[l.kind as usize], l.name, DANGER[l.danger as usize]));
                }
                None => self.note("Разведчики обошли всё вокруг: новых мест не осталось.".into()),
            }
            self.exp_loc = -1;
            return;
        }
        let i = (self.exp_loc as usize).min(LOC_COUNT - 1);
        let l = &LOCS[i];
        for k in 0..4 {
            self.res[k] += l.loot[k] as f64;
        }
        self.note(format!(
            "Экспедиция к месту «{}» вернулась: +{:.0} угля, +{:.0} дерева, +{:.0} еды, +{:.0} стали.",
            l.name, l.loot[0], l.loot[1], l.loot[2], l.loot[3]
        ));
        let risk = match l.danger {
            0 => 0.0,
            1 => 0.22,
            _ => 0.45,
        };
        let mut h = self.ticks.wrapping_mul(0x5851_F42D_4C95_7F2D);
        h ^= h >> 33;
        let roll = (h >> 40) as f64 / (1u64 << 24) as f64;
        if roll < risk && self.healthy > 1.0 {
            self.healthy -= 1.0;
            self.dead += 1.0;
            self.hope = (self.hope - 3.0).max(0.0);
            self.note(format!("Экспедиция к месту «{}» потеряла человека.", l.name));
        }
        self.exp_loc = -1;
    }

    pub fn note(&mut self, s: String) {
        let t = format!("[день {} {:02}:00] {s}", self.day(), (self.hour % 24.0) as u32);
        self.log.push(t);
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }
    pub fn day(&self) -> u32 {
        (self.hour / 24.0) as u32 + 1
    }
    pub fn capacity(&self) -> usize {
        RINGS.iter().filter(|(_, need)| self.insul >= *need).map(|(n, _)| *n).sum()
    }
    pub fn used(&self) -> usize {
        (self.count.iter().sum::<u32>() + self.chapel) as usize
    }
    pub fn total(&self) -> f64 {
        self.healthy + self.sick
    }
    pub fn workforce(&self) -> u32 {
        (self.healthy * 0.7).floor() as u32
    }
    pub fn assigned(&self) -> u32 {
        self.work.iter().sum()
    }
    pub fn idle(&self) -> u32 {
        self.workforce().saturating_sub(self.assigned())
    }
    pub fn burn_per_hour(&self) -> f64 {
        HEAT_BURN[self.heat] * (0.5 + self.total() / 90.0)
    }
    pub fn food_per_hour(&self) -> f64 {
        self.total() * 0.075 * if self.soup { 0.6 } else { 1.0 }
    }
    /// (идёт ли буря, дней до её конца или до следующей)
    pub fn storm_info(&self) -> (bool, f64) {
        let d = self.hour / 24.0;
        if let Some(s) = STORMS.iter().find(|&&s| d >= s && d < s + 3.0) {
            (true, s + 3.0 - d)
        } else {
            (false, STORMS.iter().find(|&&s| s > d).map(|s| s - d).unwrap_or(f64::INFINITY))
        }
    }
    pub fn cold_level(&self) -> usize {
        if self.t_in >= -10.0 {
            0
        } else if self.t_in >= -25.0 {
            1
        } else {
            2
        }
    }
    /// Выработка одного рабочего в час (для лечения в Медпункте — больных в час).
    pub fn per_worker(&self, b: usize) -> f64 {
        let ot = if self.overtime { 1.25 } else { 1.0 };
        let lv = 1.0 + 0.10 * (self.lvl[b.min(5)] as f64 - 1.0);
        ot * lv * match b {
            0 => 1.1 * if self.up[0] { 1.3 } else { 1.0 },
            1 => 0.8,
            2 => {
                if storm_at(self.hour / 24.0) {
                    0.3
                } else {
                    0.85
                }
            }
            3 => 1.8,
            4 => 0.35,
            _ => 0.25,
        }
    }
    pub fn build_cost(&self, b: usize) -> (f64, f64) {
        let k = SPEC[b].growth.powi(self.count[b] as i32);
        (SPEC[b].wood * k, SPEC[b].steel * k)
    }
    pub fn chapel_cost(&self) -> (f64, f64) {
        let k = 1.5f64.powi(self.chapel as i32);
        (60.0 * k, 20.0 * k)
    }
    pub fn insul_cost(&self) -> (f64, f64) {
        let k = 1.45f64.powi(self.insul as i32);
        (20.0, 15.0 * k)
    }
    pub fn lvl_cost(&self, b: usize) -> (f64, f64) {
        let k = 1.55f64.powi((self.lvl[b] - 1) as i32);
        (25.0 * k, 8.0 * k)
    }
    pub fn wall_cost(&self) -> (f64, f64) {
        (20.0 + 4.0 * self.walls as f64, 6.0 + 2.0 * self.walls as f64)
    }
    /// Защита города от налётов: укрепления и оружие.
    pub fn defense(&self) -> f64 {
        self.walls as f64 * 2.0 + self.arms as f64
    }
    /// Сила следующего налёта.
    pub fn next_raid_force(&self) -> f64 {
        let day = self.last_raid + 7.0;
        4.0 + day * 0.45
    }
    fn pay(&mut self, (wood, steel): (f64, f64)) -> bool {
        if self.res[1] >= wood && self.res[3] >= steel {
            self.res[1] -= wood;
            self.res[3] -= steel;
            true
        } else {
            false
        }
    }

    pub fn apply(&mut self, c: Cmd) {
        if self.state != State::Play {
            return;
        }
        match c {
            Cmd::Assign(b, d) if b < 6 => {
                let cap = CAP * self.count[b];
                if d > 0 {
                    let n = (d as u32).min(self.idle()).min(cap - self.work[b].min(cap));
                    self.work[b] += n;
                } else {
                    self.work[b] = self.work[b].saturating_sub(d.unsigned_abs());
                }
            }
            Cmd::Build(b) if b < 6 => {
                if self.used() < self.capacity() && self.pay(self.build_cost(b)) {
                    self.count[b] += 1;
                }
            }
            Cmd::Chapel if self.chapel < 3 => {
                if self.used() < self.capacity() && self.pay(self.chapel_cost()) {
                    self.chapel += 1;
                    self.note("Построена часовня: люди чуть увереннее смотрят вперёд.".into());
                }
            }
            Cmd::Heat(l) if l < 4 && self.lit => self.heat = l,
            Cmd::Ignite if !self.lit => {
                if self.pay((IGNITE_WOOD, 0.0)) {
                    self.lit = true;
                    self.heat = 1;
                    self.note("Огонь разожжён: генератор гудит, в город вернулось тепло.".into());
                }
            }
            Cmd::Explore(i) if self.exp_t <= 0.0 => self.start_expedition(i),
            Cmd::LevelUp(b) if b < 6 && self.lvl[b] < MAX_LVL && self.count[b] > 0 => {
                let c = self.lvl_cost(b);
                if self.pay(c) {
                    self.lvl[b] += 1;
                    self.note(format!("{}: уровень {} — работа быстрее, здание краше.", BLD[b], self.lvl[b]));
                }
            }
            Cmd::Wall if self.walls < 16 => {
                if self.pay(self.wall_cost()) {
                    self.walls += 1;
                    self.note(format!("Построено укрепление: защита города {} из 16.", self.walls));
                }
            }
            Cmd::Upgrade(i) if i < 3 && !self.up[i] => {
                if self.pay((UPGRADES[i].1, UPGRADES[i].2)) {
                    self.up[i] = true;
                }
            }
            Cmd::Insulate if self.insul < 8 => {
                if self.pay(self.insul_cost()) {
                    self.insul += 1;
                }
            }
            Cmd::Overtime => self.overtime = !self.overtime,
            Cmd::Soup => self.soup = !self.soup,
            Cmd::Auto => self.auto_assign(),
            _ => {}
        }
    }

    /// Налёт на город: укрепления и оружие против силы налёта.
    fn raid(&mut self) {
        let day = self.hour / 24.0;
        let force = 4.0 + day * 0.45;
        let defense = self.defense();
        if defense >= force {
            self.hope = (self.hope + 4.0).min(100.0);
            self.disc = (self.disc - 3.0).max(0.0);
            self.note(format!("Налёт отбит: защита {:.0} против {:.0}.", defense, force));
        } else {
            let breach = force - defense;
            let lost_food = (self.res[2] * 0.15).min(breach * 8.0);
            self.res[2] -= lost_food;
            let lost = (breach * 0.25).min((self.healthy - 1.0).max(0.0));
            self.healthy -= lost;
            self.dead += lost;
            self.hope = (self.hope - 5.0).max(0.0);
            self.disc = (self.disc + 6.0).min(100.0);
            self.note(format!("Налёт прорвался ({:.0} против {:.0}): погибло {:.0}, унесено {:.0} еды.", force, defense, lost, lost_food));
        }
    }

    /// Диспетчер: сначала лечение, затем уголь и еда с запасом 30%, потом сталь и дерево.
    pub fn auto_assign(&mut self) {
        fn need(g: &Game, b: usize, rate: f64) -> u32 {
            ((rate / g.per_worker(b)).ceil() as u32).min(CAP * g.count[b])
        }
        let mut left = self.workforce();
        let mut w = [0u32; 6];
        let mut give = |b: usize, n: u32, left: &mut u32| {
            let n = n.min(*left);
            w[b] = n;
            *left -= n;
        };
        give(5, ((self.sick / 6.0).ceil() as u32).min(CAP * self.count[5]), &mut left);
        let coal_rate = self.burn_per_hour().max(HEAT_BURN[1] * (0.5 + self.total() / 90.0)) * 1.3;
        give(0, need(self, 0, coal_rate), &mut left);
        let mut food = self.food_per_hour() * 1.3;
        if self.fuel_ok && self.count[3] > 0 {
            let n = need(self, 3, food).min(left);
            food -= n as f64 * self.per_worker(3);
            give(3, n, &mut left);
        }
        if food > 0.0 {
            give(2, need(self, 2, food), &mut left);
        }
        if self.res[0] > 80.0 || (self.count[4] > 0 && self.res[3] < 30.0 && self.res[0] > 40.0) {
            give(4, CAP * self.count[4], &mut left);
        }
        give(1, CAP * self.count[1], &mut left);
        self.work = w;
    }

    pub fn tick(&mut self) {
        if self.state != State::Play {
            return;
        }
        let prev_day = self.hour / 24.0;
        self.ticks += 1;
        self.hour = self.ticks as f64 * DT;
        let day = self.hour / 24.0;
        self.t_out = outdoor(self.hour);
        if storm_at(day) && !storm_at(prev_day) {
            self.note("Началась буря! Топите сильнее и берегите людей.".into());
        } else if !storm_at(day) && storm_at(prev_day) {
            self.note("Буря утихла.".into());
        }
        let storm = storm_at(day);
        let total = self.total();

        // генератор
        let burn = self.burn_per_hour() * DT;
        self.fuel_ok = self.lit && self.heat > 0 && self.res[0] >= burn;
        if self.fuel_ok {
            self.res[0] -= burn;
        } else if self.heat > 0 {
            self.res[0] = 0.0;
        }
        let bonus = if self.fuel_ok { HEAT_BONUS[self.heat] } else { 0.0 };
        self.t_in = self.t_out + bonus + 4.0 * self.insul as f64;

        // производство
        for b in 0..5 {
            let w = self.work[b] as f64;
            if w == 0.0 {
                continue;
            }
            let amt = w * self.per_worker(b) * DT;
            match b {
                0 => self.res[0] += amt,
                1 => self.res[1] += amt,
                2 => self.res[2] += amt,
                3 => {
                    let c = 0.3 * w * DT;
                    if self.fuel_ok && self.res[0] >= c {
                        self.res[0] -= c;
                        self.res[2] += amt;
                    }
                }
                _ => {
                    let c = 0.25 * w * DT;
                    if self.res[0] >= c {
                        self.res[0] -= c;
                        self.res[3] += amt;
                    }
                }
            }
        }

        // мастерская куёт снаряжение для дальних походов
        if self.work[4] > 0 {
            self.arms_acc += self.work[4] as f64 * 0.25 * DT;
            while self.arms_acc >= 4.0 && self.arms < 30 {
                self.arms_acc -= 4.0;
                self.arms += 1;
            }
        }
        // отряд разведки в поле
        if self.exp_t > 0.0 {
            self.exp_t -= DT;
            if self.exp_t <= 0.0 {
                self.exp_t = 0.0;
                self.finish_expedition();
            }
        }

        // налёты: раз в семь дней, начиная с девятого дня
        if day >= 9.0 && day - self.last_raid >= 7.0 {
            self.last_raid = day;
            self.raid();
        }

        // еда
        let need = self.food_per_hour() * DT;
        self.starving = self.res[2] < need;
        self.res[2] = if self.starving { 0.0 } else { self.res[2] - need };

        // здоровье
        let cold = self.cold_level();
        let clothes = if self.up[2] { 0.6 } else { 1.0 };
        let ot = if self.overtime { 1.5 } else { 1.0 };
        let sick_rate = [0.0005, 0.004, 0.015][cold] * clothes * ot + if self.starving { 0.01 } else { 0.0 };
        let new_sick = (self.healthy * sick_rate * DT).min(self.healthy);
        let rest = if cold == 0 && !self.starving { 0.003 } else { 0.0 };
        let medics = if cold < 2 { self.work[5] as f64 * 0.25 } else { 0.0 };
        let heal = ((self.sick * rest + medics) * DT).min(self.sick);
        let care = if self.work[5] > 0 { 0.6 } else { 1.0 };
        let d_sick = (self.sick * [0.001, 0.005, 0.02][cold] * care * DT).min(self.sick - heal);
        let d_healthy = (self.healthy * ([0.0, 0.0, 0.002][cold] + if self.starving { 0.006 } else { 0.0 }) * DT)
            .min(self.healthy);
        self.healthy = (self.healthy - new_sick + heal - d_healthy).max(0.0);
        self.sick = (self.sick + new_sick - heal - d_sick).max(0.0);
        let deaths = d_healthy + d_sick;
        self.dead += deaths;
        while self.assigned() > self.workforce() {
            let (i, _) = self.work.iter().enumerate().max_by_key(|(_, w)| **w).unwrap();
            self.work[i] -= 1;
        }

        // настроение
        let sick_frac = self.sick / total.max(1.0);
        let comfy = cold == 0 && !self.starving;
        let mut dd = [0.0, 0.2, 0.7][cold]
            + if self.starving { 0.8 } else { 0.0 }
            + sick_frac * 0.8
            + if self.overtime { 0.15 } else { 0.0 }
            + if self.soup { 0.1 } else { 0.0 };
        if comfy {
            dd -= 0.25;
        }
        self.disc = (self.disc + dd * DT + deaths * 1.5).clamp(0.0, 100.0);
        let dh = self.chapel as f64 * 0.1 + if comfy { 0.03 } else { -0.12 } - if storm { 0.05 } else { 0.0 };
        self.hope = (self.hope + dh * DT - deaths).clamp(0.0, 100.0);

        // новые сутки
        if self.ticks % TICKS_PER_DAY == 0 {
            let died = self.dead - self.last_dead;
            self.last_dead = self.dead;
            if died >= 0.5 {
                self.note(format!("За сутки умерло: {:.0}.", died));
            }
            if self.hope >= 40.0 && self.res[2] > total * 6.0 {
                let n = if self.hope > 70.0 { 2.0 } else { 1.0 };
                self.healthy += n;
                self.note(format!("К городу вышли выжившие: +{n:.0}."));
            }
        }

        if self.disc >= 100.0 {
            self.state = State::Lost("Вас свергли: недовольство дошло до предела.".into());
        } else if self.hope <= 0.0 {
            self.state = State::Lost("Надежда угасла: люди ушли в метель.".into());
        } else if self.total() < 1.0 {
            self.state = State::Lost("Город вымер.".into());
        } else if day >= WIN_DAY {
            self.state = State::Won;
        }
    }
}

/// Автоигрок: используется в тестах и в демо-режиме (FB_AUTOPLAY=1).
pub fn bot_step(g: &mut Game) {
    if g.ticks % 10 != 0 {
        return;
    }
    // Холодный старт: сначала огонь, затем лесопилка и шахты — огню нужно чем гореть.
    if !g.lit {
        g.apply(Cmd::Ignite);
    }
    if g.count[1] == 0 {
        g.apply(Cmd::Build(1));
    }
    if g.lit && g.count[0] < 2 {
        g.apply(Cmd::Build(0));
    }
    let want = (1..4)
        .find(|&l| outdoor(g.hour + 4.0) + HEAT_BONUS[l] + 4.0 * g.insul as f64 >= -10.0)
        .unwrap_or(3);
    let want = if g.res[0] < 15.0 { want.min(1) } else { want };
    g.apply(Cmd::Heat(want));
    g.apply(Cmd::Insulate);
    for i in 0..3 {
        g.apply(Cmd::Upgrade(i));
    }
    const TIERS: [(usize, u32); 16] = [
        (0, 2), (1, 2), (2, 1), (4, 1), (2, 2), (5, 1), (0, 3), (2, 3),
        (4, 2), (3, 1), (0, 4), (1, 3), (2, 4), (0, 5), (5, 2), (0, 6),
    ];
    for &(b, n) in &TIERS {
        if g.count[b] < n {
            g.apply(Cmd::Build(b));
            break;
        }
    }
    if g.count[0] >= 3 {
        g.apply(Cmd::Chapel);
    }
    // разведка: сперва открыть места, потом ходить за добычей
    if g.exp_t <= 0.0 && g.res[2] > 90.0 {
        if g.known.count_ones() < 8 {
            g.apply(Cmd::Explore(-1));
        } else if let Some(i) = (0..LOC_COUNT).find(|&i| g.loc_known(i) && LOCS[i].kind != 6 && LOCS[i].danger == 0) {
            g.apply(Cmd::Explore(i as i32));
        }
    }
    g.apply(Cmd::Auto);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(use_bot: bool) -> Game {
        let mut g = Game::new();
        while g.state == State::Play {
            if use_bot {
                bot_step(&mut g);
            }
            g.tick();
        }
        g
    }

    #[test]
    fn can_be_won_with_sensible_play() {
        let g = run(true);
        eprintln!("bot: {:?} day {} pop {:.0} dead {:.0} hope {:.0} disc {:.0} res {:?}", g.state, g.day(), g.total(), g.dead, g.hope, g.disc, g.res.map(|x| x as i64));
        assert_eq!(g.state, State::Won);
        assert!(g.total() > 20.0);
    }

    #[test]
    fn doing_nothing_loses() {
        let g = run(false);
        eprintln!("idle: {:?} day {}", g.state, g.day());
        assert!(matches!(g.state, State::Lost(_)));
    }

    #[test]
    fn cold_start_needs_ignition() {
        let mut g = Game::new();
        assert!(!g.lit);
        assert_eq!(g.heat, 0);
        assert_eq!(g.cold_level(), 2);
        assert!(g.used() == 0 && g.total() > 0.0);
        g.apply(Cmd::Heat(3));
        assert_eq!(g.heat, 0, "без огня режим генератора не переключается");
        g.apply(Cmd::Ignite);
        assert!(g.lit);
        assert_eq!(g.heat, 1);
        g.apply(Cmd::Heat(3));
        assert_eq!(g.heat, 3);
        g.res[0] = 500.0;
        g.tick();
        assert!(g.fuel_ok);
        assert!(g.t_in > g.t_out);
    }

    #[test]
    fn ignition_costs_wood() {
        let mut g = Game::new();
        g.res[1] = IGNITE_WOOD - 1.0;
        g.apply(Cmd::Ignite);
        assert!(!g.lit);
        g.res[1] = IGNITE_WOOD;
        g.apply(Cmd::Ignite);
        assert!(g.lit);
        assert!(g.res[1] < 1.0);
    }

    #[test]
    fn scouts_open_places_and_expeditions_bring_loot() {
        let mut g = Game::new();
        g.res[2] = 2000.0;
        g.apply(Cmd::Explore(-1));
        assert!(g.exploring());
        assert_eq!(g.known_count(), 0, "место открывается только по возвращении");
        for _ in 0..(EXPLORE_HOURS / DT) as usize + 2 {
            g.tick();
        }
        assert!(!g.exploring());
        assert_eq!(g.known_count(), 1);
        let i = (0..LOC_COUNT).find(|&i| g.loc_known(i)).unwrap();
        g.apply(Cmd::Explore(i as i32));
        assert!(g.exploring());
        for _ in 0..((6.0 + LOCS[i].dist as f64 * 2.0) / DT) as usize + 2 {
            g.tick();
        }
        assert!(!g.exploring());
        assert!(g.log.iter().any(|l| l.contains("вернулась")), "в хронике есть отчёт о походе");
    }

    #[test]
    fn levels_speed_work_and_raids_check_defense() {
        let mut g = Game::new();
        g.res[1] = 5000.0;
        g.res[3] = 5000.0;
        g.res[2] = 5000.0;
        g.res[0] = 5000.0;
        g.count[0] = 1;
        let base = g.per_worker(0);
        for _ in 0..9 {
            g.apply(Cmd::LevelUp(0));
        }
        assert_eq!(g.lvl[0], 10);
        g.apply(Cmd::LevelUp(0));
        assert_eq!(g.lvl[0], 10, "выше десятого уровня не поднять");
        assert!(g.per_worker(0) > base * 1.8);
        // налёт без защиты бьёт по городу, с защитой — отбит
        let mut a = Game::new();
        a.hour = 11.5 * 24.0;
        a.ticks = (a.hour / DT) as u64;
        a.last_raid = 4.5;
        a.lit = true;
        a.heat = 1;
        a.res[0] = 500.0;
        let hope0 = a.hope;
        for _ in 0..4 {
            a.tick();
        }
        assert!(a.dead > 0.0 && a.hope < hope0, "налёт без обороны прорвался");
        let mut b = Game::new();
        b.hour = 11.5 * 24.0;
        b.ticks = (b.hour / DT) as u64;
        b.last_raid = 4.5;
        b.lit = true;
        b.heat = 1;
        b.res[0] = 500.0;
        b.arms = 30;
        for _ in 0..4 {
            b.tick();
        }
        assert!(b.dead < 0.01, "с защитой налёт не уносит людей");
        assert!(b.log.iter().any(|l| l.contains("Налёт отбит")));
    }

    #[test]
    fn dungeon_needs_weapons_and_unknown_places_are_grey() {
        let mut g = Game::new();
        g.res[2] = 2000.0;
        let d = (0..LOC_COUNT).find(|&i| LOCS[i].kind == 6).unwrap();
        g.known |= 1 << d;
        g.apply(Cmd::Explore(d as i32));
        assert!(!g.exploring(), "без оружия в подземелье не идут");
        g.arms = 1;
        g.apply(Cmd::Explore(d as i32));
        assert!(g.exploring());
        // у всех 24 мест есть имя, тип, опасность и добыча
        assert_eq!(LOCS.len(), 24);
        for l in LOCS.iter() {
            assert!(!l.name.is_empty() && l.dist > 0.0 && l.loot.iter().sum::<f32>() > 0.0);
        }
    }
}

// ---------- сетевой обмен: текстовый снимок состояния и команды ----------
impl Game {
    /// Снимок состояния одной строкой (без переводов строк и табуляций внутри полей).
    pub fn encode(&self) -> String {
        let join = |v: Vec<String>| v.join(" ");
        let (code, why) = match &self.state {
            State::Play => (0, String::new()),
            State::Won => (1, String::new()),
            State::Lost(w) => (2, w.clone()),
        };
        let nums = join(
            [
                self.ticks.to_string(),
                self.hour.to_string(),
                self.healthy.to_string(),
                self.sick.to_string(),
                self.dead.to_string(),
                self.hope.to_string(),
                self.disc.to_string(),
                self.t_out.to_string(),
                self.t_in.to_string(),
                self.last_dead.to_string(),
                self.exp_t.to_string(),
                self.exp_dur.to_string(),
                self.last_raid.to_string(),
            ]
            .to_vec(),
        );
        let arrs = join(
            self.res
                .iter()
                .map(|v| v.to_string())
                .chain(self.count.iter().map(|v| v.to_string()))
                .chain(self.work.iter().map(|v| v.to_string()))
                .chain(self.up.iter().map(|v| (*v as u8).to_string()))
                .chain(self.lvl.iter().map(|v| v.to_string()))
                .collect(),
        );
        let misc = join(
            [
                self.chapel as u64,
                self.heat as u64,
                self.insul as u64,
                self.overtime as u64,
                self.soup as u64,
                self.fuel_ok as u64,
                self.starving as u64,
                self.lit as u64,
                code,
                self.known,
                (self.exp_loc + 1) as u64,
                self.arms as u64,
                self.walls as u64,
            ]
            .iter()
            .map(|v| v.to_string())
            .collect(),
        );
        let log: Vec<&str> = self.log.iter().rev().take(6).rev().map(|s| s.as_str()).collect();
        format!("{nums}\t{arrs}\t{misc}\t{why}\t{}", log.join("\u{1}"))
    }

    /// Разбор снимка. При любой ошибке состояние не меняется.
    pub fn decode(&mut self, s: &str) -> bool {
        let parts: Vec<&str> = s.split('\t').collect();
        if parts.len() < 5 {
            return false;
        }
        let nums: Vec<f64> = parts[0].split(' ').filter_map(|v| v.parse().ok()).collect();
        let arrs: Vec<f64> = parts[1].split(' ').filter_map(|v| v.parse().ok()).collect();
        let misc: Vec<u64> = parts[2].split(' ').filter_map(|v| v.parse().ok()).collect();
        if nums.len() != 13 || arrs.len() != 4 + 6 + 6 + 3 + 6 || misc.len() != 13 {
            return false;
        }
        self.ticks = nums[0] as u64;
        self.hour = nums[1];
        self.healthy = nums[2];
        self.sick = nums[3];
        self.dead = nums[4];
        self.hope = nums[5];
        self.disc = nums[6];
        self.t_out = nums[7];
        self.t_in = nums[8];
        self.last_dead = nums[9];
        self.exp_t = nums[10];
        self.exp_dur = nums[11];
        self.last_raid = nums[12];
        for i in 0..4 {
            self.res[i] = arrs[i];
        }
        for i in 0..6 {
            self.count[i] = arrs[4 + i] as u32;
            self.work[i] = arrs[10 + i] as u32;
        }
        for i in 0..3 {
            self.up[i] = arrs[16 + i] > 0.5;
        }
        for i in 0..6 {
            self.lvl[i] = (arrs[19 + i] as u32).clamp(1, MAX_LVL);
        }
        self.chapel = misc[0] as u32;
        self.heat = (misc[1] as usize).min(3);
        self.insul = misc[2] as u32;
        self.overtime = misc[3] != 0;
        self.soup = misc[4] != 0;
        self.fuel_ok = misc[5] != 0;
        self.starving = misc[6] != 0;
        self.lit = misc[7] != 0;
        self.state = match misc[8] {
            1 => State::Won,
            2 => State::Lost(parts[3].to_string()),
            _ => State::Play,
        };
        self.known = misc[9];
        self.exp_loc = misc[10] as i32 - 1;
        self.arms = misc[11] as u32;
        self.walls = misc[12] as u32;
        self.log = parts[4].split('\u{1}').filter(|l| !l.is_empty()).map(|l| l.to_string()).collect();
        true
    }
}

impl Cmd {
    pub fn encode(&self) -> String {
        match *self {
            Cmd::Assign(b, d) => format!("A {b} {d}"),
            Cmd::Build(b) => format!("B {b}"),
            Cmd::Chapel => "K".into(),
            Cmd::Heat(l) => format!("H {l}"),
            Cmd::Ignite => "G".into(),
            Cmd::Explore(i) => format!("E {i}"),
            Cmd::LevelUp(b) => format!("L {b}"),
            Cmd::Wall => "W".into(),
            Cmd::Upgrade(i) => format!("U {i}"),
            Cmd::Insulate => "I".into(),
            Cmd::Overtime => "O".into(),
            Cmd::Soup => "S".into(),
            Cmd::Auto => "X".into(),
        }
    }
    pub fn decode(s: &str) -> Option<Cmd> {
        let mut it = s.split(' ');
        let tag = it.next()?;
        let mut n = || it.next().and_then(|v| v.parse::<i64>().ok());
        Some(match tag {
            "A" => Cmd::Assign(n()? as usize, n()? as i32),
            "B" => Cmd::Build(n()? as usize),
            "K" => Cmd::Chapel,
            "H" => Cmd::Heat(n()? as usize),
            "G" => Cmd::Ignite,
            "E" => Cmd::Explore(n()? as i32),
            "L" => Cmd::LevelUp(n()? as usize),
            "W" => Cmd::Wall,
            "U" => Cmd::Upgrade(n()? as usize),
            "I" => Cmd::Insulate,
            "O" => Cmd::Overtime,
            "S" => Cmd::Soup,
            "X" => Cmd::Auto,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod snow_tests {
    use super::*;
    #[test]
    fn snow_only_grows_and_storms_leave_more_each_time() {
        let mut prev = snow_depth(0.0);
        for i in 1..=600 {
            let d = snow_depth(i as f64 * 0.1);
            assert!(d >= prev - 1e-6, "глубина упала на дне {}", i as f64 * 0.1);
            prev = d;
        }
        let gain = |k: usize| snow_depth(STORMS[k] + 3.0) - snow_depth(STORMS[k]);
        for k in 1..STORMS.len() {
            assert!(gain(k) > gain(k - 1), "буря {k} должна оставлять больше предыдущей");
        }
        assert!(snow_depth(0.0) < 0.2 && snow_depth(WIN_DAY) > 1.0 && snow_depth(WIN_DAY) < 1.8);
    }
}

#[cfg(test)]
mod net_tests {
    use super::*;
    #[test]
    fn snapshot_roundtrip() {
        let mut a = Game::new();
        for _ in 0..500 {
            a.tick();
        }
        a.apply(Cmd::Soup);
        let mut b = Game::new();
        assert!(b.decode(&a.encode()));
        assert_eq!(a.encode(), b.encode());
    }
    #[test]
    fn cmd_roundtrip() {
        for c in [Cmd::Assign(2, -5), Cmd::Build(3), Cmd::Chapel, Cmd::Heat(2), Cmd::Ignite, Cmd::Explore(-1), Cmd::Explore(7), Cmd::LevelUp(2), Cmd::Wall, Cmd::Upgrade(1), Cmd::Insulate, Cmd::Overtime, Cmd::Soup, Cmd::Auto] {
            let d = Cmd::decode(&c.encode()).unwrap();
            assert_eq!(c.encode(), d.encode());
        }
    }
}
