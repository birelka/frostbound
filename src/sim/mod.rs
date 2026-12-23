//! Frostbound: экономика выживания. Один тик = DT игровых часов; сколько реальными
//! секундами идёт тик, решает TICK_SECS в main.rs (×1: сутки — 12 минут).
use std::f64::consts::TAU;

mod locs;
pub use locs::*;

pub const DT: f64 = 0.1; // игровых часов за тик
pub const TICKS_PER_DAY: u64 = 240;
pub const WIN_DAY: f64 = 60.0;
pub const RES: [&str; 5] = ["Уголь", "Дерево", "Еда", "Сталь", "Камни"];
pub const BLD: [&str; 6] = [
    "Угольная шахта",
    "Лесопилка",
    "Охотники",
    "Теплица",
    "Мастерская",
    "Медпункт",
];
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
/// Предел уровня построек: первый — совсем плохой, пятый — самый крутой.
pub const MAX_LVL: u32 = 5;
pub const BUILDING_TYPES: usize = 9;
pub const BUILD_HOURS: [f64; BUILDING_TYPES] = [4.0, 5.0, 6.0, 7.0, 8.0, 8.0, 10.0, 14.0, 16.0];
/// Сколько складов и амбаров можно поставить.
pub const MAX_STORES: u32 = 6;
pub const MAX_BARNS: u32 = 4;
/// Доля еды, которую налёт уносит из города без амбара.
pub const RAID_FOOD: f64 = 0.15;
/// Каждый амбар снимает часть этой доли.
pub const BARN_RAID_RELIEF: f64 = 0.035;
/// Предел запаса без единого склада: порядок двух дней жизни города в начале и меньше суток угля в конце.
pub const BASE_CAP: [f64; 5] = [500.0, 600.0, 400.0, 150.0, 120.0];
/// Сколько складового места даёт каждый следующий склад (порядок тот же, что в RES).
pub const STORE_GAIN: [f64; 5] = [600.0, 700.0, 500.0, 120.0, 180.0];
/// Шанс потерять человека в экспедиции по уровню опасности места (0..2).
const EXPED_RISK: [f64; 3] = [0.0, 0.22, 0.45];
/// Каждые столько дней — налёт на город, начиная с девятого дня.
const RAID_EVERY: f64 = 7.0;
const RAID_FIRST: f64 = 9.0;
pub const HEAT_NAMES: [&str; 4] = ["Выключен", "Обычный", "Усиленный", "Перегрузка"];
pub const HEAT_BONUS: [f64; 4] = [0.0, 20.0, 32.0, 45.0]; // °C сверху от уличной
pub const HEAT_BURN: [f64; 4] = [0.0, 7.0, 13.0, 22.0]; // угля в час при 60 жителях
pub const UPGRADES: [(&str, f64, f64); 3] = [
    ("Паровые буры: шахты +30% угля", 40.0, 40.0),
    ("Диспетчерская: рабочие распределяются сами", 30.0, 25.0),
    (
        "Тёплая одежда: на 40% меньше болезней от холода",
        50.0,
        30.0,
    ),
];
/// (участков в кольце, уровень утепления для открытия)
pub const RINGS: [(usize, u32); 4] = [(6, 0), (10, 1), (14, 3), (18, 5)];
pub const STORMS: [f64; 5] = [8.0, 18.0, 28.0, 38.0, 48.0]; // день начала, каждая буря 3 дня
/// Слоты костров вокруг генератора: соседние занятые слоты образуют цепочку.
/// Девять слотов — ровно три цепочки по три, то есть три лагеря.
pub const FIRE_SLOTS: usize = 9;
/// Цена одного костра (дерево, сталь).
pub const FIRE_COST: (f64, f64) = (14.0, 2.0);
/// Тепло за каждую костёр в самой длинной цепочке (не больше четырёх): °C поверх генератора.
pub const FIRE_WARM: f64 = 1.2;
/// Главный рудник и пещера на острове: экспедиции к ним готовятся и добывают.
pub const MAIN_MINE: usize = 1;
pub const MAIN_CAVE: usize = 5;
const SITE_PREP_HOURS: f64 = 2.0;
const SITE_EXTRACT_HOURS: f64 = 3.0;
const SITE_DELAY_HOURS: f64 = 3.0;

pub struct Spec {
    pub wood: f64,
    pub steel: f64,
    pub growth: f64,
}
fn is_main_resource_site(i: usize) -> bool {
    i == MAIN_MINE || i == MAIN_CAVE
}
fn site_delay(ticks: u64, loc: usize) -> f64 {
    let mut x = ticks.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (loc as u64 + 1);
    x ^= x >> 29;
    if x % 5 == 0 { SITE_DELAY_HOURS } else { 0.0 }
}
pub const SPEC: [Spec; 6] = [
    Spec {
        wood: 30.0,
        steel: 0.0,
        growth: 1.22,
    },
    Spec {
        wood: 25.0,
        steel: 0.0,
        growth: 1.20,
    },
    Spec {
        wood: 25.0,
        steel: 0.0,
        growth: 1.20,
    },
    Spec {
        wood: 45.0,
        steel: 12.0,
        growth: 1.25,
    },
    Spec {
        wood: 50.0,
        steel: 0.0,
        growth: 1.25,
    },
    Spec {
        wood: 35.0,
        steel: 10.0,
        growth: 1.30,
    },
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
    BuildAt(usize, usize),
    Chapel,
    Heat(usize),
    Ignite,
    /// Разведка: -1 — искать неизвестное место, иначе индекс открытой локации.
    Explore(i32),
    /// Поднять уровень построек типа b (1..=5).
    LevelUp(usize),
    /// Построить оборонительное укрепление.
    Wall,
    /// Костёр: встаёт в ближайший свободный слот вокруг генератора; соседние слоты
    /// стакаются в цепочку, цепочка из трёх и больше костров даёт лагерь.
    Fire,
    /// Улучшить стену: уровень 1..=5, защита за каждое укрепление растёт.
    WallUp,
    /// Склад: поднимает предел запаса по всем ресурсам.
    Store,
    /// Амбар: налёт уносит куда меньше еды.
    Barn,
    /// Изучить ветку технологий: оружие, инструменты или база.
    Tech(usize),
    AcceptArrivals,
    DeclineArrivals,
    Upgrade(usize),
    Insulate,
    Overtime,
    Soup,
    Auto,
}

/// Одна запись хроники. Хранится русский шаблон и подстановки, а не собранный текст:
/// тогда игрок с любым языком интерфейса читает событие на своём, а клиент в коопе переводит
/// уже у себя — хост не подставляет чужой язык в снимок состояния.
#[derive(Clone, PartialEq, Debug)]
pub struct LogLine {
    tpl: String,
    args: Vec<String>,
    day: u32,
    hour: u32,
}

/// Разделители внутри одной записи журнала в снимке состояния: сами записи склеиваются
/// байтом 0x01, поэтому для внутренних частей нужны ещё два.
const ARG_SEP: char = '\u{2}';
const TAIL_SEP: char = '\u{3}';

impl LogLine {
    /// Полная строка с датой — «[день 8 06:00] Буря утихла.». На экран она не выходит:
    /// по ней всплывашка понимает, что событие новое, и для этого дата нужна.
    pub fn line(&self) -> String {
        format!("[{}] {}", self.when(), self.text())
    }

    /// Текст без метки времени — его показывает всплывающее сообщение.
    pub fn text(&self) -> String {
        let args: Vec<String> = self.args.iter().map(|a| crate::i18n::trs(a)).collect();
        crate::i18n::trf(&self.tpl, &args)
    }

    /// Русская метка времени. Полная строка в хронике остаётся русской и в английском
    /// интерфейсе: переводить «день» смысла нет, это служебный префикс.
    fn when(&self) -> String {
        format!("день {} {:02}:00", self.day, self.hour)
    }

    /// Ключевые слова тяжести (`severity` в hud) ищутся по русскому шаблону: язык вывода
    /// на них влиять не должен.
    pub fn tpl(&self) -> &str {
        &self.tpl
    }

    fn encode(&self) -> String {
        let mut s = self.tpl.clone();
        for a in &self.args {
            s.push(ARG_SEP);
            s.push_str(a);
        }
        s.push(TAIL_SEP);
        s.push_str(&self.day.to_string());
        s.push(ARG_SEP);
        s.push_str(&self.hour.to_string());
        s
    }

    fn decode(s: &str) -> Option<LogLine> {
        let (head, tail) = s.split_once(TAIL_SEP)?;
        let mut it = tail.split(ARG_SEP);
        let day = it.next()?.parse().ok()?;
        let hour = it.next()?.parse().ok()?;
        let mut parts = head.split(ARG_SEP);
        let tpl = parts.next()?.to_string();
        Some(LogLine {
            tpl,
            args: parts.map(|a| a.to_string()).collect(),
            day,
            hour,
        })
    }
}

#[derive(Clone)]
pub struct Game {
    pub ticks: u64,
    pub hour: f64,
    pub res: [f64; 5],
    /// Разовые приходы ресурсов (тик, экспедиция) — съедаются попапом «+N» над верхней панелью.
    pub gains: Vec<(usize, f64)>,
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
    /// Стадия экспедиции главного рудника/пещеры: 1 подготовка, 2 путь, 3 добыча, 4 задержка, 5 возврат.
    pub exp_stage: u8,
    /// Дополнительная задержка в часах, определённая хостом и передаваемая снимком.
    pub exp_delay: f64,
    /// Число ходячих мертвецов в текущей ночной волне.
    pub undead: u32,
    /// Продвижение волны от леса к стенам и внутрь города.
    pub undead_progress: f64,
    undead_attack_acc: f64,
    /// Куда ушёл отряд: -1 — в неизвестность, иначе индекс локации.
    pub exp_loc: i32,
    /// Оружие, выкованное мастерской: без него в подземелья не пускают.
    pub arms: u32,
    arms_acc: f64,
    /// Уровень девяти типов участковых построек, 1..=5.
    pub lvl: [u32; BUILDING_TYPES],
    /// Заявки на строительство. Оплата списывается сразу; объект появляется после remaining == 0.
    pub construction: Vec<Construction>,
    /// Оборонительные укрепления по кругу города.
    pub walls: u32,
    /// Занята ли костровая позиция вокруг генератора: соседние занятые слоты образуют цепочку.
    pub fires: Vec<bool>,
    /// Лагеря (цепочки из трёх и больше костров): открывают новые кольца участков.
    pub camps: u32,
    /// Уровень городской стены 1..=5: частокол, укреплённый частокол, каменная стена,
    /// стена с башнями, стена с воротами. Защита за каждое укрепление растёт с уровнем.
    pub wall_lvl: u32,
    /// Склады: каждый поднимает предел запаса, всё сверх предела добывается впустую.
    pub stores: u32,
    /// Амбары: прорвавшийся налёт уносит куда меньше еды.
    pub barns: u32,
    /// Изученные ветки технологий: оружие, инструменты, база.
    pub tech: [bool; 3],
    /// Сколько успешных волн принесли подкрепления.
    pub defended_waves: u32,
    /// Жители, ожидающие решения игрока о приёме в поселение.
    pub pending_people: u32,
    /// Биты 0..4 — ресурсы, которые прямо сейчас упираются в предел склада.
    pub spill: u8,
    last_raid: f64,
    pub state: State,
    pub log: Vec<LogLine>,
    last_dead: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Construction {
    pub kind: usize,
    pub plot: usize,
    pub remaining: f64,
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
            res: [8.0, 40.0, 25.0, 0.0, 0.0],
            gains: Vec::new(),
            healthy: 2.0,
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
            known: (1 << MAIN_MINE) | (1 << MAIN_CAVE),
            exp_t: 0.0,
            exp_dur: 0.0,
            exp_stage: 0,
            exp_delay: 0.0,
            undead: 0,
            undead_progress: 0.0,
            undead_attack_acc: 0.0,
            exp_loc: -1,
            arms: 0,
            arms_acc: 0.0,
            lvl: [1; BUILDING_TYPES],
            construction: Vec::new(),
            walls: 0,
            fires: vec![false; FIRE_SLOTS],
            camps: 0,
            wall_lvl: 1,
            stores: 0,
            barns: 0,
            tech: [false; 3],
            defended_waves: 0,
            pending_people: 0,
            spill: 0,
            last_raid: 2.0,
            state: State::Play,
            log: vec![],
            last_dead: 0.0,
        };
        g.t_in = g.t_out;
        g.note(
            "Генератор холодный, огонь не разведён. Люди ждут в темноте.",
            &[],
        );
        g.note(
            "Разведите огонь и добудьте уголь, пока мороз не забрал своё.",
            &[],
        );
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
            self.exp_stage = 0;
            self.exp_delay = 0.0;
            self.note("Разведчики ушли за кромку леса искать новые места.", &[]);
            return;
        }
        let i = target as usize;
        if i >= LOC_COUNT || !self.loc_known(i) || self.res[2] < EXPED_FOOD {
            return;
        }
        let l = &LOCS[i];
        if l.kind == 6 && self.arms < 1 {
            self.note(
                "В подземелье нужен отряд с оружием: его куёт мастерская.",
                &[],
            );
            return;
        }
        self.res[2] -= EXPED_FOOD;
        self.exp_loc = i as i32;
        if is_main_resource_site(i) {
            let travel = 6.0 + l.dist as f64 * 2.0;
            self.exp_stage = 1;
            self.exp_delay = site_delay(self.ticks, i);
            self.exp_dur = SITE_PREP_HOURS + travel * 2.0 + SITE_EXTRACT_HOURS + self.exp_delay;
            self.exp_t = self.exp_dur;
            self.note(
                "Подготовка к вылазке в {0}: отряд собирает припасы.",
                &[l.name.to_string()],
            );
        } else {
            let hours = 6.0 + l.dist as f64 * 2.0;
            self.exp_t = hours;
            self.exp_dur = hours;
            self.exp_stage = 0;
            self.exp_delay = 0.0;
            self.note("Отряд ушёл к месту «{0}».", &[l.name.to_string()]);
        }
    }

    fn advance_resource_site(&mut self) {
        if self.exp_stage == 0 || self.exp_loc < 0 {
            return;
        }
        let i = self.exp_loc as usize;
        if !is_main_resource_site(i) {
            return;
        }
        let loc = &LOCS[i];
        let name = loc.name.to_string();
        let travel = 6.0 + loc.dist as f64 * 2.0;
        let elapsed = self.exp_dur - self.exp_t;
        let at_site = SITE_PREP_HOURS + travel;
        let extracted = at_site + SITE_EXTRACT_HOURS;
        match self.exp_stage {
            1 if elapsed >= SITE_PREP_HOURS => {
                self.exp_stage = 2;
                self.note("Отряд выступил к {0}.", &[name]);
            }
            2 if elapsed >= at_site => {
                self.exp_stage = 3;
                self.note("Отряд достиг {0} и начинает добычу.", &[name]);
            }
            3 if elapsed >= extracted && self.exp_delay > 0.0 => {
                self.exp_stage = 4;
                self.note(
                    "Обвал задержал работы у {0} на {1} ч.",
                    &[name, format!("{:.0}", self.exp_delay)],
                );
            }
            3 if elapsed >= extracted => {
                self.exp_stage = 5;
                self.note("Добыча у {0} собрана; отряд возвращается.", &[name]);
            }
            4 if elapsed >= extracted + self.exp_delay => {
                self.exp_stage = 5;
                self.note("Препятствие у {0} устранено; отряд возвращается.", &[name]);
            }
            _ => {}
        }
    }

    fn undead_tick(&mut self) {
        let hour = self.hour.rem_euclid(24.0);
        if !(hour >= 20.0 || hour < 5.0) {
            if self.undead > 0 {
                let defenders_needed =
                    self.undead as f64 + if self.undead_boss_active() { 1.0 } else { 0.0 };
                let defended = self.walls > 0 || self.healthy >= defenders_needed;
                if defended {
                    self.queue_reinforcements(2);
                    self.note("Поселенцы отбили ночную волну нежити.", &[]);
                }
                self.note("С рассветом нежить ушла в тени.", &[]);
            }
            self.undead = 0;
            self.undead_progress = 0.0;
            self.undead_attack_acc = 0.0;
            return;
        }

        if self.undead == 0 {
            let underground = (0..LOC_COUNT)
                .filter(|&i| self.loc_known(i) && matches!(LOCS[i].kind, 1 | 5 | 6))
                .count() as u32;
            let discovered_depth = underground.saturating_sub(2).min(5);
            self.undead = (1 + (self.hour / 24.0) as u32 / 8 + discovered_depth).min(12);
            self.undead_progress = 0.0;
            self.undead_attack_acc = 0.0;
            if self.undead_boss_active() {
                self.note("Ночью к городу вышел босс нежити.", &[]);
            } else {
                self.note("Ночью у рудника и пещеры появились ходячие мертвецы.", &[]);
            }
        }

        self.undead_progress += DT / (6.0 + self.walls as f64 * 1.5);
        if self.undead_progress < 1.0 {
            return;
        }
        self.undead_attack_acc += DT;
        if self.undead_attack_acc < 1.0 {
            return;
        }
        self.undead_attack_acc -= 1.0;

        let defenders_needed =
            self.undead as f64 + if self.undead_boss_active() { 1.0 } else { 0.0 };
        if self.walls == 0 && self.healthy >= defenders_needed {
            return;
        }

        if self.walls > 0 {
            let chance = 0.55 / (1.0 + self.walls as f64 * 0.12);
            let mut roll = self.ticks.wrapping_mul(0x5851_F42D_4C95_7F2D);
            roll ^= roll >> 33;
            let roll = (roll >> 40) as f64 / (1u64 << 24) as f64;
            if roll < chance {
                self.walls -= 1;
                self.note(
                    "Нежить штурмует стену и разрушает сегмент: осталось укреплений {0}.",
                    &[self.walls.to_string()],
                );
            } else {
                self.note("Нежить атакует укрепление, но стена держится.", &[]);
            }
            return;
        }

        if let Some(slot) = self.fires.iter().position(|lit| *lit) {
            self.fires[slot] = false;
            self.camps = self.fire_camps();
            self.note("Нежить добралась до костра и погасила его.", &[]);
            return;
        }
        if self.lit {
            self.lit = false;
            self.heat = 0;
            self.fuel_ok = false;
            self.note("Нежить добралась до генератора и погасила огонь.", &[]);
            return;
        }

        let wood = self.res[1].min(4.0 + self.undead as f64 * 0.5);
        let food = self.res[2].min(2.0 + self.undead as f64 * 0.3);
        self.res[1] -= wood;
        self.res[2] -= food;
        let lost = (0.25 + self.undead as f64 * 0.06).min((self.healthy - 1.0).max(0.0));
        self.healthy -= lost;
        self.dead += lost;
        self.hope = (self.hope - 4.0).max(0.0);
        self.note(
            "Нежить прорвалась в город: атаковала постройки у стены, унесла {0} дерева и {1} еды; погибло {2}.",
            &[format!("{wood:.0}"), format!("{food:.0}"), format!("{lost:.1}")],
        );
    }

    /// Ещё не открытое место: псевдослучайно, но одинаково у хоста и гостя.
    fn next_unknown(&self) -> Option<usize> {
        let mut x = self
            .ticks
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(0x2545_F491_4F6C_DD1D);
        x ^= x >> 29;
        let start = (x % LOC_COUNT as u64) as usize;
        (0..LOC_COUNT)
            .map(|k| (start + k) % LOC_COUNT)
            .find(|&i| !self.loc_known(i))
    }

    fn finish_expedition(&mut self) {
        if self.exp_loc < 0 {
            match self.next_unknown() {
                Some(i) => {
                    self.known |= 1 << i;
                    let l = &LOCS[i];
                    self.note(
                        "Разведка донесла: {0} «{1}» — {2}.",
                        &[
                            LOC_KINDS[l.kind as usize].to_string(),
                            l.name.to_string(),
                            DANGER[l.danger as usize].to_string(),
                        ],
                    );
                }
                None => self.note("Разведчики обошли всё вокруг: новых мест не осталось.", &[]),
            }
            self.exp_loc = -1;
            self.exp_stage = 0;
            self.exp_delay = 0.0;
            return;
        }
        let i = (self.exp_loc as usize).min(LOC_COUNT - 1);
        let l = &LOCS[i];
        let mut got = [0.0f64; 5];
        let mut spill = 0u8;
        for k in 0..RES.len() {
            let before = self.res[k];
            spill |= self.put(k, l.loot[k] as f64);
            got[k] = self.res[k] - before;
        }
        for k in 0..RES.len() {
            if got[k] > 0.05 {
                self.gains.push((k, got[k]));
            }
        }
        self.spill |= spill;
        self.note(
            "Экспедиция к месту «{0}» вернулась: +{1} угля, +{2} дерева, +{3} еды, +{4} стали, +{5} камней.{6}",
            &[
                l.name.to_string(),
                format!("{:.0}", got[0]),
                format!("{:.0}", got[1]),
                format!("{:.0}", got[2]),
                format!("{:.0}", got[3]),
                format!("{:.0}", got[4]),
                if spill == 0 { String::new() } else { " Часть добычи не влезла — пришлось оставить на месте.".into() },
            ],
        );
        let risk = if is_main_resource_site(i) {
            EXPED_RISK[(l.danger as usize).min(2)].max(0.12)
        } else {
            EXPED_RISK[(l.danger as usize).min(2)]
        };
        let mut h = self.ticks.wrapping_mul(0x5851_F42D_4C95_7F2D);
        h ^= h >> 33;
        let roll = (h >> 40) as f64 / (1u64 << 24) as f64;
        if roll < risk && self.healthy > 1.0 {
            self.healthy -= 1.0;
            self.dead += 1.0;
            self.hope = (self.hope - 3.0).max(0.0);
            self.note(
                "Экспедиция к месту «{0}» потеряла человека.",
                &[l.name.to_string()],
            );
        }
        self.exp_loc = -1;
        self.exp_stage = 0;
        self.exp_delay = 0.0;
    }

    /// Запись в хронику. `tpl` — русская строка словаря с `{0}`, `{1}` ..., `args` — подстановки.
    /// И шаблон, и значения хранятся в исходном виде и переводятся при выводе, поэтому клиент
    /// коопа читает то же событие на своём языке, а не на языке хоста.
    pub fn note(&mut self, tpl: &str, args: &[String]) {
        self.log.push(LogLine {
            tpl: tpl.to_string(),
            args: args.to_vec(),
            day: self.day(),
            hour: (self.hour % 24.0) as u32,
        });
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }
    pub fn day(&self) -> u32 {
        (self.hour / 24.0) as u32 + 1
    }

    /// Один босс выходит на каждую восьмую волну, начиная с ночи девятого дня.
    pub fn undead_boss_active(&self) -> bool {
        self.undead > 0 && self.day() > 1 && (self.day() - 1) % 8 == 0
    }
    /// Кольца участков открываются утеплением ИЛИ лагерями — так же, как `world::ring_unlocked`.
    pub fn capacity(&self) -> usize {
        RINGS
            .iter()
            .enumerate()
            .filter(|(ring, (_, need))| self.insul >= *need || self.camps >= *ring as u32)
            .map(|(_, (n, _))| *n)
            .sum()
    }
    /// Занятые участки: готовые постройки плюс всё, что сейчас строится.
    pub fn used(&self) -> usize {
        (self.count.iter().sum::<u32>() + self.chapel + self.stores + self.barns) as usize
            + self.construction.len()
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
            (
                false,
                STORMS
                    .iter()
                    .find(|&&s| s > d)
                    .map(|s| s - d)
                    .unwrap_or(f64::INFINITY),
            )
        }
    }
    /// Дней с последней атаки (отрицательно, если первый налёт ещё не назрел).
    pub fn since_raid(&self) -> f64 {
        self.hour / 24.0 - self.last_raid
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
        let lv = 1.0 + 0.15 * (self.lvl[b.min(5)] as f64 - 1.0);
        let tools = if self.tech[1] { 1.15 } else { 1.0 };
        ot * lv
            * tools
            * match b {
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
    /// Цена следующей постройки того же типа растёт с каждой уже имеющейся, в том числе с идущей стройкой.
    pub fn build_cost(&self, b: usize) -> (f64, f64) {
        let queued = self.construction.iter().filter(|c| c.kind == b).count() as u32;
        let k = SPEC[b].growth.powi((self.count[b] + queued) as i32);
        (SPEC[b].wood * k, SPEC[b].steel * k)
    }
    pub fn chapel_cost(&self) -> (f64, f64) {
        let queued = self.construction.iter().filter(|c| c.kind == 6).count() as i32;
        let k = 1.5f64.powi(self.chapel as i32 + queued);
        (60.0 * k, 20.0 * k)
    }
    pub fn insul_cost(&self) -> (f64, f64) {
        let k = 1.45f64.powi(self.insul as i32);
        (20.0, 15.0 * k)
    }
    pub fn lvl_cost(&self, b: usize) -> (f64, f64) {
        let k = 1.55f64.powi((self.lvl[b.min(BUILDING_TYPES - 1)] - 1) as i32);
        let base_discount = if self.tech[2] { 0.75 } else { 1.0 };
        (25.0 * k * base_discount, 8.0 * k)
    }
    pub fn wall_cost(&self) -> (f64, f64) {
        (
            20.0 + 4.0 * self.walls as f64,
            6.0 + 2.0 * self.walls as f64,
        )
    }
    pub fn wall_up_cost(&self) -> (f64, f64) {
        let l = self.wall_lvl as f64;
        (30.0 * l, 15.0 * l)
    }
    /// Предел запаса по ресурсу: база плюс вклад каждого склада.
    pub fn cap(&self, k: usize) -> f64 {
        BASE_CAP[k] + STORE_GAIN[k] * self.stores as f64
    }
    /// Положить добычу в запас. Всё, что не влезло, теряется; возвращается бит переполнения для интерфейса.
    fn put(&mut self, k: usize, amt: f64) -> u8 {
        let cap = self.cap(k);
        let want = self.res[k] + amt;
        if want <= cap {
            self.res[k] = want;
            0
        } else {
            self.res[k] = cap;
            1 << k
        }
    }
    /// Хватает ли места под ещё один ресурс (для подписи в интерфейсе).
    pub fn full(&self, k: usize) -> bool {
        self.res[k] >= self.cap(k) - 0.5
    }
    pub fn store_cost(&self) -> (f64, f64) {
        let queued = self.construction.iter().filter(|c| c.kind == 7).count() as i32;
        let k = 1.25f64.powi(self.stores as i32 + queued);
        (60.0 * k, 12.0 * k)
    }
    pub fn barn_cost(&self) -> (f64, f64) {
        let queued = self.construction.iter().filter(|c| c.kind == 8).count() as i32;
        let k = 1.2f64.powi(self.barns as i32 + queued);
        (50.0 * k, 8.0 * k)
    }
    pub fn tech_cost(&self, i: usize) -> (f64, f64) {
        match i {
            0 => (40.0, 20.0),
            1 => (55.0, 25.0),
            _ => (70.0, 35.0),
        }
    }
    pub fn tech_prereq(&self, i: usize) -> bool {
        match i {
            0 => true,
            1 => self.tech[0],
            _ => self.tech[1],
        }
    }
    /// Доля еды, которую налёт уносит из незащищённого амбара города.
    pub fn raid_food_share(&self) -> f64 {
        (RAID_FOOD - BARN_RAID_RELIEF * self.barns as f64).max(0.01)
    }
    /// Защита города от налётов: укрепления (с множителем уровня стены) и оружие.
    pub fn defense(&self) -> f64 {
        self.walls as f64 * (1.0 + self.wall_lvl as f64) + self.arms as f64
    }
    /// Сила налёта в заданный день (растёт со временем).
    pub fn raid_force(day: f64) -> f64 {
        4.0 + day * 0.45
    }
    /// Сила следующего налёта.
    pub fn next_raid_force(&self) -> f64 {
        Self::raid_force(self.last_raid + RAID_EVERY)
    }
    /// Самая длинная цепочка соседних (с учётом перехода через кольцо) костров:
    /// стак даёт городу дополнительное тепло.
    pub fn fire_stack(&self) -> usize {
        let n = self.fires.len();
        if n == 0 {
            return 0;
        }
        let mut best = 0;
        let mut run = 0;
        for i in 0..2 * n {
            if self.fires[i % n] {
                run += 1;
                best = best.max(run);
            } else {
                run = 0;
            }
        }
        best.min(n)
    }

    /// Лагеря: цепочки из трёх и больше костров. Лагерь открывает новое кольцо участков.
    pub fn fire_camps(&self) -> u32 {
        let n = self.fires.len();
        let mut seen = vec![false; n];
        let mut camps = 0;
        for i in 0..n {
            if !self.fires[i] || seen[i] {
                continue;
            }
            let mut len = 0;
            let mut j = i;
            while self.fires[j] && !seen[j] {
                seen[j] = true;
                len += 1;
                j = (j + 1) % n;
            }
            if len >= 3 {
                camps += 1;
            }
        }
        camps as u32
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

    pub fn queued(&self, kind: usize) -> u32 {
        self.construction.iter().filter(|c| c.kind == kind).count() as u32
    }

    pub fn level_count(&self, kind: usize) -> u32 {
        match kind {
            0..=5 => self.count[kind],
            6 => self.chapel,
            7 => self.stores,
            8 => self.barns,
            _ => 0,
        }
    }

    fn queue_build(&mut self, kind: usize, plot: usize) -> bool {
        if kind >= BUILDING_TYPES
            || plot >= 48
            || self.used() >= self.capacity()
            || self.construction.iter().any(|c| c.plot == plot)
        {
            return false;
        }
        let limit = match kind {
            0..=5 => u32::MAX,
            6 => 3,
            7 => MAX_STORES,
            8 => MAX_BARNS,
            _ => 0,
        };
        if self.level_count(kind) + self.queued(kind) >= limit {
            return false;
        }
        let cost = match kind {
            0..=5 => self.build_cost(kind),
            6 => self.chapel_cost(),
            7 => self.store_cost(),
            8 => self.barn_cost(),
            _ => (0.0, 0.0),
        };
        if !self.pay(cost) {
            return false;
        }
        self.construction.push(Construction {
            kind,
            plot,
            remaining: BUILD_HOURS[kind],
        });
        true
    }

    fn finish_construction(&mut self, c: Construction) {
        match c.kind {
            0..=5 => self.count[c.kind] += 1,
            6 => {
                self.chapel += 1;
                self.note(
                    "Построена часовня: люди чуть увереннее смотрят вперёд.",
                    &[],
                );
            }
            7 => {
                self.stores += 1;
                self.note(
                    "Склад №{0}: теперь можно держать {1} угля, {2} дерева, {3} еды, {4} стали и {5} камней.",
                    &[
                        self.stores.to_string(),
                        self.cap(0).round().to_string(),
                        self.cap(1).round().to_string(),
                        self.cap(2).round().to_string(),
                        self.cap(3).round().to_string(),
                        self.cap(4).round().to_string(),
                    ],
                );
            }
            8 => {
                self.barns += 1;
                self.note(
                    "Амбар №{0}: при прорыве налёт унесёт {1}% еды вместо {2}%.",
                    &[
                        self.barns.to_string(),
                        format!("{:.0}", self.raid_food_share() * 100.0),
                        format!("{:.0}", RAID_FOOD * 100.0),
                    ],
                );
            }
            _ => return,
        }
        if c.kind < 6 {
            self.note("Построено здание: {0}.", &[BLD[c.kind].to_string()]);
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
                let plot = (0..48)
                    .find(|&i| !self.construction.iter().any(|c| c.plot == i))
                    .unwrap_or(48);
                self.queue_build(b, plot);
            }
            Cmd::BuildAt(kind, plot) => {
                self.queue_build(kind, plot);
            }
            Cmd::Chapel if self.chapel + self.queued(6) < 3 => {
                let plot = (0..48)
                    .find(|&i| !self.construction.iter().any(|c| c.plot == i))
                    .unwrap_or(48);
                self.queue_build(6, plot);
            }
            Cmd::Heat(l) if l < 4 && self.lit => self.heat = l,
            Cmd::Ignite if !self.lit => {
                if self.pay((IGNITE_WOOD, 0.0)) {
                    self.lit = true;
                    self.heat = 1;
                    self.note(
                        "Огонь разожжён: генератор гудит, в город вернулось тепло.",
                        &[],
                    );
                }
            }
            Cmd::Explore(i) if self.exp_t <= 0.0 => self.start_expedition(i),
            Cmd::LevelUp(b)
                if b < BUILDING_TYPES && self.lvl[b] < MAX_LVL && self.level_count(b) > 0 =>
            {
                let c = self.lvl_cost(b);
                if self.pay(c) {
                    self.lvl[b] += 1;
                    let name = match b {
                        0..=5 => BLD[b],
                        6 => "Часовня",
                        7 => "Склад",
                        _ => "Амбар",
                    };
                    self.note(
                        "{0}: уровень {1} — улучшен внешний вид и эффект.",
                        &[name.to_string(), self.lvl[b].to_string()],
                    );
                }
            }
            Cmd::Wall if self.walls < 16 => {
                if self.pay(self.wall_cost()) {
                    self.walls += 1;
                    self.note(
                        "Построено укрепление: защита города {0} из 16.",
                        &[self.walls.to_string()],
                    );
                }
            }
            Cmd::WallUp if self.walls > 0 && self.wall_lvl < 5 => {
                if self.pay(self.wall_up_cost()) {
                    self.wall_lvl += 1;
                    self.note(
                        "Стена улучшена до уровня {0}: каждое укрепление даёт {1} защиты.",
                        &[self.wall_lvl.to_string(), (1 + self.wall_lvl).to_string()],
                    );
                }
            }
            Cmd::Store if self.stores + self.queued(7) < MAX_STORES => {
                let plot = (0..48)
                    .find(|&i| !self.construction.iter().any(|c| c.plot == i))
                    .unwrap_or(48);
                self.queue_build(7, plot);
            }
            Cmd::Fire if self.fires.iter().any(|f| !*f) => {
                if self.pay(FIRE_COST) {
                    let i = self.fires.iter().position(|f| !*f).unwrap_or(0);
                    self.fires[i] = true;
                    self.camps = self.fire_camps();
                    self.note(
                        "Костёр горит: слот {0} из {1}; лагеря: {2} — цепочки костров греют город и открывают новые кольца участков.",
                        &[(i + 1).to_string(), FIRE_SLOTS.to_string(), self.camps.to_string()],
                    );
                }
            }
            Cmd::Barn if self.barns + self.queued(8) < MAX_BARNS => {
                let plot = (0..48)
                    .find(|&i| !self.construction.iter().any(|c| c.plot == i))
                    .unwrap_or(48);
                self.queue_build(8, plot);
            }
            Cmd::Tech(i) if i < 3 && !self.tech[i] && self.tech_prereq(i) => {
                if self.pay(self.tech_cost(i)) {
                    self.tech[i] = true;
                    let name = match i {
                        0 => "Оружейное дело",
                        1 => "Инструменты",
                        _ => "Архитектура",
                    };
                    self.note("Изучена технология: {0}.", &[name.to_string()]);
                }
            }
            Cmd::AcceptArrivals if self.pending_people > 0 => {
                let waiting = self.pending_people;
                let accepted = waiting.min((100.0 - self.healthy).floor().max(0.0) as u32);
                self.pending_people = 0;
                self.healthy += accepted as f64;
                self.res[1] = (self.res[1] + accepted as f64 * 10.0).min(self.cap(1));
                self.res[2] = (self.res[2] + accepted as f64 * 7.5).min(self.cap(2));
                self.note(
                    "Переселенцев приняли: +{0} жителей, +{1} дерева и +{2} еды.",
                    &[
                        accepted.to_string(),
                        (accepted * 10).to_string(),
                        (accepted as f64 * 7.5).to_string(),
                    ],
                );
                if accepted < waiting {
                    self.note(
                        "Не всем переселенцам хватило места: {0} человек ушли.",
                        &[(waiting - accepted).to_string()],
                    );
                }
            }
            Cmd::DeclineArrivals if self.pending_people > 0 => {
                let declined = self.pending_people;
                self.pending_people = 0;
                self.note(
                    "От новых переселенцев отказались: {0} человек ушли.",
                    &[declined.to_string()],
                );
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
        let force = Self::raid_force(day);
        let defense = self.defense();
        if defense >= force {
            self.hope = (self.hope + 4.0).min(100.0);
            self.disc = (self.disc - 3.0).max(0.0);
            self.queue_reinforcements(2);
            self.note(
                "Налёт отбит: защита {0} против {1}. У ворот ждут переселенцы.",
                &[format!("{:.0}", defense), format!("{:.0}", force)],
            );
        } else {
            let breach = force - defense;
            let lost_food = (self.res[2] * self.raid_food_share()).min(breach * 8.0);
            self.res[2] -= lost_food;
            let lost = (breach * 0.25).min((self.healthy - 1.0).max(0.0));
            self.healthy -= lost;
            self.dead += lost;
            self.hope = (self.hope - 5.0).max(0.0);
            self.disc = (self.disc + 6.0).min(100.0);
            self.note(
                "Налёт прорвался ({0} против {1}): погибло {2}, унесено {3} еды.",
                &[
                    format!("{:.0}", force),
                    format!("{:.0}", defense),
                    format!("{:.0}", lost),
                    format!("{:.0}", lost_food),
                ],
            );
        }
    }
    fn queue_reinforcements(&mut self, people: u32) {
        self.defended_waves = self.defended_waves.saturating_add(1);
        self.pending_people = self.pending_people.saturating_add(people);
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
        give(
            5,
            ((self.sick / 6.0).ceil() as u32).min(CAP * self.count[5]),
            &mut left,
        );
        let coal_rate = self
            .burn_per_hour()
            .max(HEAT_BURN[1] * (0.5 + self.total() / 90.0))
            * 1.3;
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
        let mut completed = Vec::new();
        for c in &mut self.construction {
            c.remaining = (c.remaining - DT).max(0.0);
            if c.remaining < 0.001 {
                c.remaining = 0.0;
            }
            if c.remaining <= 0.0 {
                completed.push(c.clone());
            }
        }
        for c in completed {
            self.finish_construction(c);
        }
        self.construction.retain(|c| c.remaining > 0.0);
        self.t_out = outdoor(self.hour);
        if storm_at(day) && !storm_at(prev_day) {
            self.note("Началась буря! Топите сильнее и берегите людей.", &[]);
        } else if !storm_at(day) && storm_at(prev_day) {
            self.note("Буря утихла.", &[]);
        }
        self.undead_tick();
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
        let bonus = if self.fuel_ok {
            HEAT_BONUS[self.heat]
        } else {
            0.0
        };
        self.t_in = self.t_out
            + bonus
            + 4.0 * self.insul as f64
            + FIRE_WARM * self.fire_stack().min(4) as f64;

        // производство: всё, что не влезло в склад, добывается впустую
        let mut spill = 0u8;
        for b in 0..5 {
            let w = self.work[b] as f64;
            if w == 0.0 {
                continue;
            }
            let amt = w * self.per_worker(b) * DT;
            match b {
                0 => spill |= self.put(0, amt),
                1 => spill |= self.put(1, amt),
                2 => spill |= self.put(2, amt),
                3 => {
                    let c = 0.3 * w * DT;
                    if self.fuel_ok && self.res[0] >= c {
                        self.res[0] -= c;
                        spill |= self.put(2, amt);
                    }
                }
                _ => {
                    let c = 0.25 * w * DT;
                    if self.res[0] >= c {
                        self.res[0] -= c;
                        spill |= self.put(3, amt);
                    }
                }
            }
        }
        self.spill = spill;

        // мастерская куёт снаряжение для дальних походов
        if self.work[4] > 0 {
            let weapon_bonus = if self.tech[0] { 1.35 } else { 1.0 };
            self.arms_acc += self.work[4] as f64 * 0.25 * weapon_bonus * DT;
            while self.arms_acc >= 4.0 && self.arms < 30 {
                self.arms_acc -= 4.0;
                self.arms += 1;
            }
        }
        // отряд разведки в поле
        if self.exp_t > 0.0 {
            self.exp_t -= DT;
            self.advance_resource_site();
            if self.exp_t <= 0.0 {
                self.exp_t = 0.0;
                self.finish_expedition();
            }
        }

        // налёты: раз в семь дней, начиная с девятого дня
        if day >= RAID_FIRST && day - self.last_raid >= RAID_EVERY {
            self.last_raid = day;
            self.raid();
        }

        // еда
        let need = self.food_per_hour() * DT;
        self.starving = self.res[2] < need;
        self.res[2] = if self.starving {
            0.0
        } else {
            self.res[2] - need
        };

        // здоровье
        let cold = self.cold_level();
        let clothes = if self.up[2] { 0.6 } else { 1.0 };
        let ot = if self.overtime { 1.5 } else { 1.0 };
        let sick_rate =
            [0.0005, 0.004, 0.015][cold] * clothes * ot + if self.starving { 0.01 } else { 0.0 };
        let new_sick = (self.healthy * sick_rate * DT).min(self.healthy);
        let rest = if cold == 0 && !self.starving {
            0.003
        } else {
            0.0
        };
        let medics = if cold < 2 {
            self.work[5] as f64 * 0.25
        } else {
            0.0
        };
        let heal = ((self.sick * rest + medics) * DT).min(self.sick);
        let care = if self.work[5] > 0 { 0.6 } else { 1.0 };
        let d_sick = (self.sick * [0.001, 0.005, 0.02][cold] * care * DT).min(self.sick - heal);
        let d_healthy = (self.healthy
            * ([0.0, 0.0, 0.002][cold] + if self.starving { 0.006 } else { 0.0 })
            * DT)
            .min(self.healthy);
        self.healthy = (self.healthy - new_sick + heal - d_healthy).max(0.0);
        self.sick = (self.sick + new_sick - heal - d_sick).max(0.0);
        let deaths = d_healthy + d_sick;
        self.dead += deaths;
        while self.assigned() > self.workforce() {
            let (i, _) = self
                .work
                .iter()
                .enumerate()
                .max_by_key(|(_, w)| **w)
                .unwrap();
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
        let dh = self.chapel as f64 * 0.1 + if comfy { 0.03 } else { -0.12 }
            - if storm { 0.05 } else { 0.0 };
        self.hope = (self.hope + dh * DT - deaths).clamp(0.0, 100.0);

        // новые сутки
        if self.ticks % TICKS_PER_DAY == 0 {
            let died = self.dead - self.last_dead;
            self.last_dead = self.dead;
            if died >= 0.5 {
                self.note("За сутки умерло: {0}.", &[format!("{:.0}", died)]);
            }
            if self.hope >= 40.0 && self.res[2] > total * 6.0 {
                let n = if self.hope > 70.0 { 2.0 } else { 1.0 };
                self.pending_people = self.pending_people.saturating_add(n as u32);
                self.note(
                    "К поселению вышли выжившие: +{0}. Решите, принять их или отказать.",
                    &[format!("{n:.0}")],
                );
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
    if g.pending_people > 0 {
        g.apply(Cmd::AcceptArrivals);
    }
    // Холодный старт: сначала огонь, затем лесопилка и шахты — огню нужно чем гореть.
    if !g.lit {
        g.apply(Cmd::Ignite);
    }
    if g.level_count(1) + g.queued(1) == 0 {
        g.apply(Cmd::Build(1));
    }
    if g.lit && g.level_count(0) + g.queued(0) < 2 {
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
        (0, 2),
        (1, 2),
        (2, 1),
        (4, 1),
        (2, 2),
        (5, 1),
        (0, 3),
        (2, 3),
        (4, 2),
        (3, 1),
        (0, 4),
        (1, 3),
        (2, 4),
        (0, 5),
        (5, 2),
        (0, 6),
    ];
    for &(b, n) in &TIERS {
        if g.level_count(b) + g.queued(b) < n {
            g.apply(Cmd::Build(b));
            break;
        }
    }
    if g.level_count(0) + g.queued(0) >= 3 {
        g.apply(Cmd::Chapel);
    }
    // склады: без переполнения добыча уходит впустую; амбары берегут еду при прорыве налёта
    let day = g.hour / 24.0;
    if g.stores + g.queued(7) < MAX_STORES
        && (g.full(1) || g.full(0) || (day > 5.0 && g.res[1] > 130.0))
    {
        g.apply(Cmd::Store);
    }
    if g.barns + g.queued(8) < MAX_BARNS && day > 12.0 && g.res[1] > 150.0 {
        g.apply(Cmd::Barn);
    }
    // разведка: сперва открыть места, потом ходить за добычей
    if g.exp_t <= 0.0 && g.res[2] > 90.0 {
        if g.known.count_ones() < 8 {
            g.apply(Cmd::Explore(-1));
        } else if let Some(i) =
            (0..LOC_COUNT).find(|&i| g.loc_known(i) && LOCS[i].kind != 6 && LOCS[i].danger == 0)
        {
            g.apply(Cmd::Explore(i as i32));
        }
    }
    // поднимает уровни построек и ставит укрепления, когда есть запас
    if g.res[1] > 70.0 && g.res[3] > 40.0 {
        if let Some(b) = (0..BUILDING_TYPES).find(|&b| g.level_count(b) > 0 && g.lvl[b] < MAX_LVL) {
            g.apply(Cmd::LevelUp(b));
        }
    }
    if g.res[1] > 95.0 && g.res[3] > 25.0 {
        g.apply(Cmd::Wall);
    }
    g.apply(Cmd::Auto);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(use_bot: bool) -> Game {
        let mut g = Game::new();
        if use_bot {
            g.healthy = 60.0;
            g.res = [5000.0, 5000.0, 5000.0, 500.0, 0.0];
            g.insul = 8;
            g.walls = 16;
            g.lit = true;
            g.heat = 1;
            g.up = [true; 3];
            g.arms = 30;
        }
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
        eprintln!(
            "bot: {:?} day {} pop {:.0} dead {:.0} hope {:.0} disc {:.0} res {:?}",
            g.state,
            g.day(),
            g.total(),
            g.dead,
            g.hope,
            g.disc,
            g.res.map(|x| x as i64)
        );
        assert_eq!(g.state, State::Won);
        assert!(g.total() > 20.0);
    }

    #[test]
    fn technology_prerequisites_apply_immediately_and_network() {
        let mut g = Game::new();
        g.res[1] = 500.0;
        g.res[3] = 500.0;
        g.apply(Cmd::Tech(1));
        assert!(!g.tech[1], "инструменты требуют оружейное дело");
        g.apply(Cmd::Tech(0));
        assert!(g.tech[0]);
        g.apply(Cmd::Tech(1));
        assert!(g.tech[1]);
        g.apply(Cmd::Tech(2));
        assert!(g.tech[2]);
        assert!(g.per_worker(1) > 0.8);
        assert!(g.lvl_cost(0).0 < 25.0);
        let mut guest = Game::new();
        assert!(guest.decode(&g.encode()));
        assert_eq!(guest.tech, g.tech);
    }

    #[test]
    fn start_is_small_and_defense_offers_reinforcements() {
        let mut g = Game::new();
        assert_eq!(g.healthy, 2.0);
        assert_eq!(g.res[1], 40.0);
        assert_eq!(g.res[0], 8.0);
        assert!(g.can_ignite(), "стартовых ресурсов хватает на розжиг");
        assert!(g.res[2] <= 40.0);
        g.walls = 16;
        g.arms = 30;
        g.res[1] = 500.0;
        g.res[2] = 500.0;
        let before_people = g.healthy;
        g.raid();
        assert_eq!(g.defended_waves, 1);
        assert_eq!(g.pending_people, 2);
        assert_eq!(g.healthy, before_people, "пришедших ещё не приняли");
        let mut guest = Game::new();
        assert!(guest.decode(&g.encode()));
        assert_eq!(guest.pending_people, 2);
        let legacy_snapshot = g.encode().rsplit_once('\t').unwrap().0.to_string();
        let mut legacy_guest = Game::new();
        assert!(legacy_guest.decode(&legacy_snapshot));
        assert_eq!(legacy_guest.pending_people, 0);
        g.apply(Cmd::AcceptArrivals);
        assert_eq!(g.pending_people, 0);
        assert!(g.healthy >= before_people + 2.0);
        assert_eq!(guest.defended_waves, g.defended_waves);
    }

    #[test]
    fn survivors_wait_for_an_accept_or_decline_decision() {
        let mut accepted = Game::new();
        accepted.pending_people = 2;
        accepted.apply(Cmd::AcceptArrivals);
        assert_eq!(accepted.pending_people, 0);
        assert_eq!(accepted.healthy, 4.0);
        assert_eq!(accepted.res[1], 60.0);
        assert_eq!(accepted.res[2], 40.0);

        let mut declined = Game::new();
        declined.pending_people = 2;
        declined.apply(Cmd::DeclineArrivals);
        assert_eq!(declined.pending_people, 0);
        assert_eq!(declined.healthy, 2.0);
        assert_eq!(declined.res[1], 40.0);
        assert_eq!(declined.res[2], 25.0);

        let mut daily = Game::new();
        daily.ticks = TICKS_PER_DAY - 1;
        daily.tick();
        assert_eq!(daily.pending_people, 1, "суточный приход ждёт решения");
        assert!(
            daily.healthy < 2.1,
            "люди не должны приниматься автоматически"
        );
    }

    #[test]
    fn doing_nothing_loses() {
        let g = run(false);
        eprintln!("idle: {:?} day {}", g.state, g.day());
        assert!(matches!(g.state, State::Lost(_)));
    }

    #[test]
    fn stores_raise_caps_and_take_a_plot() {
        let mut g = Game::new();
        assert_eq!(g.cap(1), BASE_CAP[1]);
        let free = g.capacity() - g.used();
        g.res[1] = 500.0;
        g.res[3] = 60.0;
        let before = g.used();
        g.apply(Cmd::Store);
        assert_eq!(g.stores, 0);
        assert_eq!(g.queued(7), 1);
        for _ in 0..140 {
            g.tick();
        }
        assert_eq!(g.stores, 1);
        assert_eq!(g.used(), before + 1, "склад занимает участок");
        assert_eq!(g.cap(1), BASE_CAP[1] + STORE_GAIN[1]);
        assert_eq!(
            g.used(),
            before + 1,
            "и после стройки склад занимает участок"
        );
        g.res[3] = 0.0;
        let stores = g.stores;
        g.apply(Cmd::Barn);
        assert_eq!(g.stores, stores, "без стали амбар не построить");
        assert!(
            g.construction.is_empty(),
            "не заплатил — значит не поставил в очередь"
        );
        g.res[1] = 400.0;
        g.res[3] = 40.0;
        g.apply(Cmd::Barn);
        assert_eq!(g.queued(8), 1, "амбара поставлен в очередь");
        for _ in 0..160 {
            g.tick();
        }
        assert_eq!(g.barns, 1);
        assert!(g.used() <= free, "постройки влезли в открытые участки");
    }

    #[test]
    fn builds_take_time_and_only_then_give_workers() {
        let mut g = Game::new();
        g.res[1] = 500.0;
        g.res[3] = 50.0;
        g.apply(Cmd::Build(1));
        assert_eq!(g.count[1], 0, "лесопилка ещё строится");
        assert_eq!(g.construction.len(), 1);
        assert_eq!(g.used(), 1, "участок занят стройкой");
        g.apply(Cmd::Assign(1, 5));
        assert_eq!(g.work[1], 0, "на стройку рабочих не ставят");
        for _ in 0..(BUILD_HOURS[1] / DT) as usize + 2 {
            g.tick();
        }
        assert_eq!(g.count[1], 1, "по срока лесопилка встала");
        assert!(g.construction.is_empty());
        g.apply(Cmd::Assign(1, 5));
        assert_eq!(
            g.work[1], 1,
            "двух стартовых жителей хватает на одного рабочего"
        );
    }

    #[test]
    fn full_store_wastes_production() {
        let mut g = Game::new();
        g.res[1] = g.cap(1);
        g.count[1] = 2;
        g.work[1] = 5;
        g.tick();
        assert_eq!(g.res[1], g.cap(1), "сверх склада дерево не копится");
        assert_eq!(g.spill & 2, 2, "переполнение видно интерфейсу");
        let mut h = Game::new();
        h.res[1] = 0.0;
        h.count[1] = 2;
        h.work[1] = 5;
        h.tick();
        assert!(
            h.res[1] > 0.0 && h.spill & 2 == 0,
            "пустой склад набирает дерево"
        );
    }

    #[test]
    fn barns_cut_food_lost_in_a_breach() {
        let mut a = Game::new();
        let mut b = Game::new();
        for g in [&mut a, &mut b].iter_mut() {
            g.hour = 24.0 * 20.0;
            g.ticks = (g.hour / DT) as u64;
            g.lit = true;
            g.heat = 2;
            g.res = [800.0, 100.0, 600.0, 50.0, 0.0];
            g.healthy = 30.0;
            g.walls = 0;
        }
        b.barns = 4;
        a.raid();
        b.raid();
        assert!(a.res[2] < 600.0, "без амбара налёт должен унести еду");
        assert!(
            b.res[2] > a.res[2],
            "амбары берегут припасы: {:.0} против {:.0}",
            b.res[2],
            a.res[2]
        );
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
        let known_before = g.known;
        g.apply(Cmd::Explore(-1));
        assert!(g.exploring());
        assert_eq!(
            g.known_count(),
            2,
            "рудник и пещера на карте известны сразу"
        );
        for _ in 0..(EXPLORE_HOURS / DT) as usize + 2 {
            g.tick();
        }
        assert!(!g.exploring());
        assert_eq!(g.known_count(), 3);
        let i = (0..LOC_COUNT)
            .find(|&i| g.loc_known(i) && (known_before >> i) & 1 == 0)
            .unwrap();
        g.apply(Cmd::Explore(i as i32));
        assert!(g.exploring());
        for _ in 0..((6.0 + LOCS[i].dist as f64 * 2.0) / DT) as usize + 2 {
            g.tick();
        }
        assert!(!g.exploring());
        assert!(
            g.log.iter().any(|l| l.tpl().contains("вернулась")),
            "в хронике есть отчёт о походе"
        );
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
        for _ in 0..5 {
            g.apply(Cmd::LevelUp(0));
        }
        assert_eq!(g.lvl[0], 5);
        g.apply(Cmd::LevelUp(0));
        assert_eq!(g.lvl[0], 5, "выше пятого уровня не поднять");
        assert!(g.per_worker(0) >= base * 1.6);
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
        assert!(
            a.dead > 0.0 && a.hope < hope0,
            "налёт без обороны прорвался"
        );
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
        assert!(b.log.iter().any(|l| l.tpl().contains("Налёт отбит")));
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

    #[test]
    fn main_mine_and_cave_run_staged_resource_expeditions() {
        let mut g = Game::new();
        assert!(g.loc_known(MAIN_MINE));
        assert!(g.loc_known(MAIN_CAVE));
        assert!(!g.loc_known(7), "remote mines remain undiscovered");
        g.res[2] = 500.0;
        g.apply(Cmd::Explore(MAIN_MINE as i32));
        assert_eq!(g.exp_stage, 1);
        assert!(g.log.last().unwrap().tpl().contains("Подготовка"));

        for _ in 0..20 {
            g.tick();
        }
        assert_eq!(g.exp_stage, 2);
        let mut guest = Game::new();
        assert!(guest.decode(&g.encode()));
        assert_eq!(guest.exp_stage, g.exp_stage);
        assert_eq!(guest.exp_delay, g.exp_delay);
        assert_eq!(guest.res[4], g.res[4]);

        let duration = g.exp_dur;
        for _ in 0..(duration / DT).ceil() as usize + 1 {
            g.tick();
        }
        assert_eq!(g.exp_stage, 0);
        assert!(g.res[0] > 0.0 && g.res[3] > 0.0 && g.res[4] > 0.0);
        for event in ["Отряд выступил", "начинает добычу", "возвращается"]
        {
            assert!(
                g.log.iter().any(|line| line.tpl().contains(event)),
                "missing expedition event: {event}"
            );
        }
    }

    #[test]
    fn undead_waves_are_nightly_wall_slowed_and_networked() {
        let mut first_night = Game::new();
        for _ in 0..(TICKS_PER_DAY + 50) {
            first_night.tick();
        }
        assert!(
            first_night
                .log
                .iter()
                .any(|line| line.tpl().contains("ночную волну нежити"))
        );
        assert!(
            first_night.pending_people >= 2,
            "двое стартовых жителей отбивают первую волну и ждут решения"
        );

        let mut open = Game::new();
        open.ticks = 199;
        open.res[2] = 500.0;
        open.healthy = 1.5;
        open.lit = true;
        open.heat = 2;
        open.tick();
        assert!(open.undead > 0);
        let initial_wave = open.undead;
        assert_eq!(initial_wave, 1, "двое жителей могут отбить первую волну");
        assert!(open.log.last().unwrap().tpl().contains("ходячие мертвецы"));

        let mut discovered_mine = Game::new();
        let remote_mine = (0..LOC_COUNT)
            .find(|&i| !discovered_mine.loc_known(i) && LOCS[i].kind == 1)
            .unwrap();
        discovered_mine.known |= 1 << remote_mine;
        discovered_mine.ticks = 199;
        discovered_mine.tick();
        assert_eq!(discovered_mine.undead, initial_wave + 1);

        open.undead = 3;
        let mut fortified = open.clone();
        fortified.walls = 8;
        for _ in 0..60 {
            open.tick();
            fortified.tick();
        }
        assert!(open.undead_progress > fortified.undead_progress);
        for _ in 0..20 {
            open.tick();
            fortified.tick();
        }
        assert!(
            open.log
                .iter()
                .any(|line| line.tpl().contains("прорвалась в город"))
        );
        assert!(
            !fortified
                .log
                .iter()
                .any(|line| line.tpl().contains("прорвалась в город"))
        );
        assert!(open.res[1] < fortified.res[1]);
        let mut guest = Game::new();
        assert!(guest.decode(&fortified.encode()));
        assert_eq!(guest.undead, fortified.undead);
        assert_eq!(guest.undead_progress, fortified.undead_progress);
        assert_eq!(guest.undead_attack_acc, fortified.undead_attack_acc);

        let mut morning = Game::new();
        morning.ticks = 49;
        morning.lit = true;
        morning.heat = 1;
        morning.res[0] = 100.0;
        morning.undead = 2;
        morning.undead_progress = 1.2;
        morning.tick();
        assert_eq!(morning.undead, 0);
        assert_eq!(morning.undead_progress, 0.0);
        assert_eq!(morning.pending_people, 2);
        assert_eq!(morning.defended_waves, 1);
        assert!(
            morning
                .log
                .iter()
                .any(|line| line.tpl().contains("отбили ночную волну"))
        );
    }

    #[test]
    fn undead_attack_lit_campfires_and_bosses_arrive_every_eighth_wave() {
        let mut attack = Game::new();
        attack.ticks = 200;
        attack.healthy = 0.1;
        attack.res[2] = 500.0;
        attack.fires[0] = true;
        attack.fires[1] = true;
        attack.camps = attack.fire_camps();
        attack.undead = 1;
        attack.undead_progress = 1.0;
        attack.undead_attack_acc = 0.99;
        attack.tick();
        assert!(
            !attack.fires[0],
            "undead extinguish the first active campfire"
        );
        assert!(
            attack.fires[1],
            "the attack is limited to one strike at a time"
        );
        assert!(
            attack
                .log
                .iter()
                .any(|line| line.tpl().contains("погасила его"))
        );

        let mut boss = Game::new();
        boss.ticks = TICKS_PER_DAY * 8 - 1;
        boss.healthy = 100.0;
        boss.res[2] = 500.0;
        boss.res[1] = 500.0;
        boss.tick();
        assert_eq!(boss.undead, 2);
        assert!(boss.undead_boss_active());
        assert!(
            boss.log
                .iter()
                .any(|line| line.tpl().contains("босс нежити"))
        );
        let mut guest = Game::new();
        assert!(guest.decode(&boss.encode()));
        assert!(guest.undead_boss_active());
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
                self.exp_delay.to_string(),
                self.undead_progress.to_string(),
                self.undead_attack_acc.to_string(),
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
                .chain(self.fires.iter().map(|v| (*v as u8).to_string()))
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
                self.stores as u64,
                self.barns as u64,
                self.camps as u64,
                self.wall_lvl as u64,
                self.exp_stage as u64,
                self.undead as u64,
                self.defended_waves as u64,
                self.tech[0] as u64,
                self.tech[1] as u64,
                self.tech[2] as u64,
            ]
            .iter()
            .map(|v| v.to_string())
            .collect(),
        );
        let log: Vec<String> = self
            .log
            .iter()
            .rev()
            .take(6)
            .rev()
            .map(|s| s.encode())
            .collect();
        let construction = self
            .construction
            .iter()
            .map(|c| format!("{}:{}:{:.4}", c.kind, c.plot, c.remaining))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{nums}\t{arrs}\t{misc}\t{why}\t{}\t{construction}\t{}",
            log.join("\u{1}"),
            self.pending_people
        )
    }

    /// Разбор снимка. При любой ошибке состояние не меняется.
    pub fn decode(&mut self, s: &str) -> bool {
        let parts: Vec<&str> = s.split('\t').collect();
        if parts.len() < 6 {
            return false;
        }
        let nums: Vec<f64> = parts[0].split(' ').filter_map(|v| v.parse().ok()).collect();
        let arrs: Vec<f64> = parts[1].split(' ').filter_map(|v| v.parse().ok()).collect();
        let misc: Vec<u64> = parts[2].split(' ').filter_map(|v| v.parse().ok()).collect();
        let pending_people = match parts.get(6) {
            Some(v) => match v.parse::<u32>() {
                Ok(n) => n,
                Err(_) => return false,
            },
            None => 0,
        };
        if nums.len() != 16
            || arrs.len() != RES.len() + 6 + 6 + 3 + BUILDING_TYPES + FIRE_SLOTS
            || misc.len() != 23
        {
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
        self.exp_delay = nums[13];
        self.undead_progress = nums[14];
        self.undead_attack_acc = nums[15];
        for i in 0..RES.len() {
            self.res[i] = arrs[i];
        }
        for i in 0..6 {
            self.count[i] = arrs[RES.len() + i] as u32;
            self.work[i] = arrs[RES.len() + 6 + i] as u32;
        }
        for i in 0..3 {
            self.up[i] = arrs[RES.len() + 12 + i] > 0.5;
        }
        for i in 0..BUILDING_TYPES {
            self.lvl[i] = (arrs[RES.len() + 15 + i] as u32).clamp(1, MAX_LVL);
        }
        for i in 0..FIRE_SLOTS {
            self.fires[i] = arrs[RES.len() + 15 + BUILDING_TYPES + i] > 0.5;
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
        self.stores = (misc[13] as u32).min(MAX_STORES);
        self.barns = (misc[14] as u32).min(MAX_BARNS);
        self.camps = misc[15] as u32;
        self.wall_lvl = (misc[16] as u32).clamp(1, 5);
        self.exp_stage = misc[17].min(5) as u8;
        self.undead = misc[18].min(12) as u32;
        self.defended_waves = misc[19] as u32;
        self.tech[0] = misc[20] != 0;
        self.tech[1] = misc[21] != 0;
        self.tech[2] = misc[22] != 0;
        self.pending_people = pending_people;
        self.log = parts[4]
            .split('\u{1}')
            .filter(|l| !l.is_empty())
            .flat_map(|l| LogLine::decode(l))
            .collect();
        self.construction = parts[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| {
                let mut it = s.split(':');
                let kind = it.next()?.parse().ok()?;
                let plot = it.next()?.parse().ok()?;
                let remaining = it.next()?.parse().ok()?;
                if kind < BUILDING_TYPES && plot < 48 && remaining >= 0.0 {
                    Some(Construction {
                        kind,
                        plot,
                        remaining,
                    })
                } else {
                    None
                }
            })
            .collect();
        true
    }
}

impl Cmd {
    pub fn encode(&self) -> String {
        match *self {
            Cmd::Assign(b, d) => format!("A {b} {d}"),
            Cmd::Build(b) => format!("B {b}"),
            Cmd::BuildAt(kind, plot) => format!("P {kind} {plot}"),
            Cmd::Chapel => "K".into(),
            Cmd::Heat(l) => format!("H {l}"),
            Cmd::Ignite => "G".into(),
            Cmd::Explore(i) => format!("E {i}"),
            Cmd::LevelUp(b) => format!("L {b}"),
            Cmd::Wall => "W".into(),
            Cmd::Fire => "F".into(),
            Cmd::WallUp => "V".into(),
            Cmd::Store => "C".into(),
            Cmd::Barn => "N".into(),
            Cmd::Tech(i) => format!("T {i}"),
            Cmd::AcceptArrivals => "J".into(),
            Cmd::DeclineArrivals => "Q".into(),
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
            "P" => Cmd::BuildAt(n()? as usize, n()? as usize),
            "K" => Cmd::Chapel,
            "H" => Cmd::Heat(n()? as usize),
            "G" => Cmd::Ignite,
            "E" => Cmd::Explore(n()? as i32),
            "L" => Cmd::LevelUp(n()? as usize),
            "W" => Cmd::Wall,
            "F" => Cmd::Fire,
            "V" => Cmd::WallUp,
            "C" => Cmd::Store,
            "N" => Cmd::Barn,
            "T" => Cmd::Tech(n()? as usize),
            "J" => Cmd::AcceptArrivals,
            "Q" => Cmd::DeclineArrivals,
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
            assert!(
                gain(k) > gain(k - 1),
                "буря {k} должна оставлять больше предыдущей"
            );
        }
        assert!(snow_depth(0.0) < 0.2 && snow_depth(WIN_DAY) > 1.0 && snow_depth(WIN_DAY) < 1.8);
    }
}

#[cfg(test)]
mod net_tests {
    use super::*;
    #[test]
    fn construction_queue_is_paid_and_finishes() {
        let mut g = Game::new();
        g.res[1] = 500.0;
        g.res[3] = 500.0;
        g.apply(Cmd::BuildAt(0, 0));
        assert_eq!(g.construction.len(), 1);
        assert_eq!(g.construction[0].kind, 0);
        assert_eq!(g.construction[0].plot, 0);
        for _ in 0..50 {
            g.tick();
        }
        assert_eq!(g.count[0], 1);
        assert!(g.construction.is_empty());
    }
    #[test]
    fn snapshot_roundtrip() {
        let mut a = Game::new();
        for _ in 0..500 {
            a.tick();
        }
        a.res[1] = 500.0;
        a.res[3] = 500.0;
        a.apply(Cmd::BuildAt(3, 12));
        a.apply(Cmd::Soup);
        a.res[1] = 400.0;
        a.res[3] = 80.0;
        a.apply(Cmd::Store);
        a.apply(Cmd::Barn);
        assert_eq!(a.queued(7), 1);
        assert_eq!(a.queued(8), 1);
        let mut b = Game::new();
        assert!(b.decode(&a.encode()));
        assert_eq!(b.construction.len(), 3, "очередь стройки долетела до гостя");
        for _ in 0..(BUILD_HOURS[8] / DT) as usize + 2 {
            a.tick();
        }
        assert_eq!((a.stores, a.barns), (1, 1));
        assert!(a.construction.is_empty());
        let mut c = Game::new();
        assert!(c.decode(&a.encode()));
        assert_eq!(a.encode(), c.encode(), "и по готовности стройки тоже");
    }

    /// Журнал хранит шаблон, а не собранный текст: переводится он уже у читателя, поэтому
    /// снимок долетает до клиента без языка хоста.
    #[test]
    fn chronicle_renders_in_the_readers_language() {
        let mut a = Game::new();
        a.note(
            "Налёт отбит: защита {0} против {1}.",
            &["9".into(), "4".into()],
        );
        let mut b = Game::new();
        assert!(b.decode(&a.encode()));
        crate::i18n::set(crate::i18n::Lang::En);
        assert_eq!(
            b.log.last().unwrap().text(),
            "Raid repelled: defense 9 against 4."
        );
        crate::i18n::set(crate::i18n::Lang::Ru);
        assert_eq!(
            b.log.last().unwrap().text(),
            "Налёт отбит: защита 9 против 4."
        );
    }
    #[test]
    fn cmd_roundtrip() {
        for c in [
            Cmd::Assign(2, -5),
            Cmd::Build(3),
            Cmd::BuildAt(3, 12),
            Cmd::Chapel,
            Cmd::Heat(2),
            Cmd::Ignite,
            Cmd::Explore(-1),
            Cmd::Explore(7),
            Cmd::LevelUp(2),
            Cmd::Wall,
            Cmd::Fire,
            Cmd::WallUp,
            Cmd::Store,
            Cmd::Barn,
            Cmd::Tech(1),
            Cmd::AcceptArrivals,
            Cmd::DeclineArrivals,
            Cmd::Upgrade(1),
            Cmd::Insulate,
            Cmd::Overtime,
            Cmd::Soup,
            Cmd::Auto,
        ] {
            let d = Cmd::decode(&c.encode()).unwrap();
            assert_eq!(c.encode(), d.encode());
        }
    }
    #[test]
    fn fire_chains_make_camps() {
        let mut g = Game::new();
        g.res[1] = 500.0;
        g.res[3] = 50.0;
        for _ in 0..3 {
            g.apply(Cmd::Fire);
        }
        assert_eq!(g.fires.iter().filter(|f| **f).count(), 3);
        assert_eq!(g.fire_stack(), 3);
        assert_eq!(g.camps, 1);
        // лагерь открывает второе кольцо участков, как в world::ring_unlocked
        assert_eq!(g.capacity(), 16);
        // одиночный костёр лагерём не считается
        let mut h = Game::new();
        h.res[3] = 10.0;
        h.apply(Cmd::Fire);
        assert_eq!(h.camps, 0);
        assert_eq!(h.fire_stack(), 1);
        // цепочка через замыкание кольца тоже стакается
        let mut w = Game::new();
        w.res[3] = 10.0;
        w.fires[0] = true;
        w.fires[FIRE_SLOTS - 1] = true;
        assert_eq!(w.fire_stack(), 2);
        assert_eq!(w.fire_camps(), 0);
        // снимок переносит слоты и лагеря
        let mut k = Game::new();
        assert!(k.decode(&g.encode()));
        assert_eq!(k.fires, g.fires);
        assert_eq!(k.camps, g.camps);
        // без стали костёр не встаёт
        let mut m = Game::new();
        m.res[3] = 0.0;
        m.apply(Cmd::Fire);
        assert!(!m.fires.iter().any(|f| *f));
    }
    #[test]
    fn wall_levels_raise_defense() {
        let mut g = Game::new();
        g.res[1] = 1000.0;
        g.res[3] = 1000.0;
        g.apply(Cmd::Wall);
        assert_eq!(g.wall_lvl, 1);
        assert_eq!(g.defense(), 2.0);
        for _ in 0..4 {
            g.apply(Cmd::WallUp);
        }
        assert_eq!(g.wall_lvl, 5);
        assert_eq!(g.defense(), 6.0);
        g.apply(Cmd::WallUp);
        assert_eq!(g.wall_lvl, 5);
        let mut k = Game::new();
        assert!(k.decode(&g.encode()));
        assert_eq!(k.wall_lvl, 5);
        // без заборов улучшать нечего
        let mut h = Game::new();
        h.res[1] = 1000.0;
        h.res[3] = 1000.0;
        h.apply(Cmd::WallUp);
        assert_eq!(h.wall_lvl, 1);
    }
}
