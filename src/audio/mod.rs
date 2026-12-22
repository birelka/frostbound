//! Эффекты и слои саундтрека процедурные, как графика: при старте синтезируются буферы.
//! Внешних звуковых файлов тоже нет: музыкальная постель — восемь треков, встроенные
//! в исполняемый файл (`include_bytes!`, см. `tracks`).
//!
//! События снимаются дифом состояния (`bridge`), а не из симуляции: партия остаётся
//! детерминированной, а сетевой кодек не получает новых полей.

use std::collections::{HashMap, VecDeque};

use bevy::audio::{
    AudioPlayer, AudioSinkPlayback, AudioSource, GlobalVolume, PlaybackSettings, Volume,
};
use bevy::prelude::*;
use frostbound::sim::{self, State};

use crate::world::nature::daylight;
use crate::{Hud, Screen, Sess};

pub mod music;
pub mod sfx;
pub mod synth;
pub mod tracks;

pub use tracks::bed;

use synth::Sound;

/// Что озвучить. Ключ банка эффектов и кулдаунов.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Click,
    Hover,
    Error,
    Open,
    Close,
    Build,
    Place,
    Ignite,
    Coal,
    Wood,
    Food,
    Steel,
    Saw,
    Hunt,
    Scout,
    Wolf,
    Bear,
    Thunder,
    Storm,
    Bell,
    Cold,
    Death,
    Hope,
    Fuel,
    Sick,
    Alarm,
    Hit,
    Victory,
    Defeat,
}

pub const ALL: [Cue; 29] = [
    Cue::Click,
    Cue::Hover,
    Cue::Error,
    Cue::Open,
    Cue::Close,
    Cue::Build,
    Cue::Place,
    Cue::Ignite,
    Cue::Coal,
    Cue::Wood,
    Cue::Food,
    Cue::Steel,
    Cue::Saw,
    Cue::Hunt,
    Cue::Scout,
    Cue::Wolf,
    Cue::Bear,
    Cue::Thunder,
    Cue::Storm,
    Cue::Bell,
    Cue::Cold,
    Cue::Death,
    Cue::Hope,
    Cue::Fuel,
    Cue::Sick,
    Cue::Alarm,
    Cue::Hit,
    Cue::Victory,
    Cue::Defeat,
];

impl Cue {
    /// Буфер эффекта.
    fn sound(self) -> Sound {
        match self {
            Cue::Click => sfx::ui_click(),
            Cue::Hover => sfx::ui_hover(),
            Cue::Error => sfx::ui_error(),
            Cue::Open => sfx::ui_open(),
            Cue::Close => sfx::ui_close(),
            Cue::Build => sfx::build(),
            Cue::Place => sfx::place(),
            Cue::Ignite => sfx::ignite(),
            Cue::Coal => sfx::coal(),
            Cue::Wood => sfx::wood(),
            Cue::Food => sfx::food(),
            Cue::Steel => sfx::steel(),
            Cue::Saw => sfx::saw(),
            Cue::Hunt => sfx::hunt(),
            Cue::Scout => sfx::scout(),
            Cue::Wolf => sfx::wolf(),
            Cue::Bear => sfx::bear(),
            Cue::Thunder => sfx::thunder(),
            Cue::Storm => sfx::storm_rise(),
            Cue::Bell => sfx::day_bell(),
            Cue::Cold => sfx::cold_warn(),
            Cue::Death => sfx::death(),
            Cue::Hope => sfx::hope_up(),
            Cue::Fuel => sfx::fuel_low(),
            Cue::Sick => sfx::sick(),
            Cue::Alarm => sfx::raid_alarm(),
            Cue::Hit => sfx::raid_hit(),
            Cue::Victory => {
                let mut s = music::fanfare();
                s.mix(&sfx::victory(), 0.0, 0.85);
                s
            }
            Cue::Defeat => sfx::defeat(),
        }
    }

    /// Громкость относительно мастера.
    fn gain(self) -> f32 {
        use Cue::*;
        match self {
            Click => 0.5,
            Hover => 0.22,
            Error => 0.45,
            Open | Close => 0.4,
            Build => 0.72,
            Place => 0.5,
            Ignite => 0.6,
            Coal | Wood | Food | Steel => 0.34,
            Saw => 0.3,
            Hunt => 0.4,
            Scout => 0.4,
            Wolf => 0.55,
            Bear => 0.55,
            Thunder => 0.8,
            Storm => 0.7,
            Bell => 0.5,
            Cold => 0.4,
            Death => 0.55,
            Hope => 0.42,
            Fuel => 0.5,
            Sick => 0.3,
            Alarm => 0.7,
            Hit => 0.62,
            Victory | Defeat => 0.95,
        }
    }

    /// Минимальная пауза между повторами, сек.
    fn gap(self) -> f32 {
        use Cue::*;
        match self {
            Click => 0.06,
            Hover => 0.12,
            Error => 0.3,
            Open | Close => 0.15,
            Build => 0.4,
            Place => 0.25,
            Ignite => 2.0,
            Coal | Wood | Food | Steel => 1.5,
            Saw => 3.0,
            Hunt => 4.0,
            Scout => 5.0,
            Wolf => 11.0,
            Bear => 17.0,
            Thunder => 6.0,
            Storm => 4.0,
            Bell => 3.0,
            Cold => 12.0,
            Death => 3.5,
            Hope => 9.0,
            Fuel => 14.0,
            Sick => 7.0,
            Alarm => 6.0,
            Hit => 1.2,
            Victory | Defeat => 60.0,
        }
    }

    /// Мелкие щелчки и звериные голоса слегка расходятся по темпу, чтобы не звучать машинно.
    fn jitter(self) -> bool {
        use Cue::*;
        matches!(
            self,
            Coal | Wood | Food | Steel | Saw | Hunt | Death | Sick | Place | Build | Wolf
        )
    }
}

/// Слой саундтрека или амбиентной петли.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Track {
    Base,
    Tension,
    Storm,
    Raid,
    Wind,
    Fire,
}

pub const TRACKS: [Track; 6] = [
    Track::Base,
    Track::Tension,
    Track::Storm,
    Track::Raid,
    Track::Wind,
    Track::Fire,
];

impl Track {
    fn sound(self) -> Sound {
        match self {
            Track::Base => music::base(),
            Track::Tension => music::tension(),
            Track::Storm => music::storm(),
            Track::Raid => music::raid(),
            Track::Wind => sfx::wind_loop(),
            Track::Fire => sfx::fire_loop(),
        }
    }

    /// Скорость подведения громкости, 1/сек: больше — резче переход.
    fn rate(self) -> f32 {
        match self {
            Track::Base => 0.45,
            Track::Tension => 0.5,
            Track::Storm => 0.7,
            Track::Raid => 1.6,
            Track::Wind => 0.6,
            Track::Fire => 1.4,
        }
    }
}

struct Loop {
    handle: Handle<AudioSource>,
    ent: Option<Entity>,
    gain: f32,
    target: f32,
}

/// Очередь эффектов на кадр: симуляция и интерфейс только кладут, `play` забирает.
#[derive(Resource, Default)]
pub struct Queue {
    pub items: Vec<Cue>,
    /// Кладёт интерфейс, когда игрок ждёт звука сознательно (кнопка «Проверить звук»):
    /// обычный сигнал в меню глушится, а этот проходит и поверх тишины, и поверх кулдауна.
    pub urgent: bool,
}

#[derive(Resource)]
pub struct Audio {
    cues: HashMap<Cue, Handle<AudioSource>>,
    /// Должительности эффектов: по ним снимаем сущности, если звукового вывода нет.
    durs: HashMap<Cue, f32>,
    loops: Vec<Loop>,
    cool: HashMap<Cue, f32>,
    live: VecDeque<(Entity, f32)>,
    off: bool,
}

const MAX_LIVE: usize = 22;

/// Детерминированный бросок 0..1 (xorshift, как в синтезере).
fn roll(dice: &mut u64) -> f32 {
    let mut x = *dice | 1;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *dice = x;
    (x >> 11) as f32 / (1u64 << 53) as f32
}

fn push(assets: &mut Assets<AudioSource>, s: &Sound) -> Handle<AudioSource> {
    assets.add(AudioSource {
        bytes: s.wav().into(),
    })
}

/// Синтез всего банка один раз на старте.
pub fn setup(
    mut commands: Commands,
    mut assets: ResMut<Assets<AudioSource>>,
    conf: Res<crate::settings::Settings>,
) {
    let vol = conf.master;
    commands.insert_resource(GlobalVolume::new(Volume::Linear(vol)));
    commands.insert_resource(tracks::Bed::default());
    if std::env::var("FB_NOAUDIO").is_ok() {
        commands.insert_resource(Audio {
            cues: HashMap::new(),
            durs: HashMap::new(),
            loops: Vec::new(),
            cool: HashMap::new(),
            live: VecDeque::new(),
            off: true,
        });
        return;
    }
    let t0 = std::time::Instant::now();
    let mut cues = HashMap::new();
    let mut durs = HashMap::new();
    for &c in &ALL {
        let s = c.sound();
        durs.insert(c, s.seconds());
        cues.insert(c, push(&mut assets, &s));
    }
    let loops = TRACKS
        .iter()
        .map(|&t| Loop {
            handle: push(&mut assets, &t.sound()),
            ent: None,
            gain: 0.0,
            target: 0.0,
        })
        .collect();
    info!("звук: синтез банка за {} мс", t0.elapsed().as_millis());
    commands.insert_resource(Audio {
        cues,
        durs,
        loops,
        cool: HashMap::new(),
        live: VecDeque::new(),
        off: false,
    });
}

/// Прошлый снимок состояния: диф порождает эффекты и цели слоёв.
#[derive(Default)]
pub struct Seen {
    ready: bool,
    day: u32,
    dead: f64,
    hope: f64,
    sick: f64,
    res: [f64; 4],
    used: usize,
    walls: u32,
    arms: u32,
    insul: u32,
    known: u64,
    lit: bool,
    fuel_ok: bool,
    starving: bool,
    cold: usize,
    storm: bool,
    over: u8,
    raid_at: f64,
    screen: u8,
    manage: bool,
    map: bool,
    stats: bool,
    picked: bool,
    /// Счётчик нажатий «Проверить звук» в настройках.
    test: u32,
    hover: usize,
    speed: u32,
    /// Накопленные для кванта поставки единицы ресурса.
    acc: [f64; 4],
    /// Когда грянуть следующий гром.
    thunder: f32,
    /// Таймеры цеховой работы: лесопилка, охота.
    shop: f32,
    hunt: f32,
    dice: u64,
}

fn screen_code(sc: &Screen) -> u8 {
    match sc {
        Screen::Menu => 0,
        Screen::Cine => 1,
        Screen::Play => 2,
        Screen::Settings | Screen::Pause => 3,
    }
}

fn state_code(st: &State) -> u8 {
    match st {
        State::Play => 0,
        State::Won => 1,
        State::Lost(_) => 2,
    }
}

/// Диф состояния города и интерфейса: рождает очереди эффектов.
pub fn bridge(
    mut q: ResMut<Queue>,
    s: Res<Sess>,
    hud: Res<Hud>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut cache: Local<Seen>,
) {
    // один явный reborrow: поля нужно одалживать по отдельности
    let seen = &mut *cache;
    let g = &s.game;
    let day = g.hour / 24.0;
    let ramp = sim::storm_ramp(day) as f32;
    let now = time.elapsed_secs();

    if !seen.ready {
        seen.ready = true;
        seen.day = g.day();
        seen.dead = g.dead;
        seen.hope = g.hope;
        seen.sick = g.sick;
        seen.res = [g.res[0], g.res[1], g.res[2], g.res[3]];
        seen.used = g.used();
        seen.walls = g.walls;
        seen.arms = g.arms;
        seen.insul = g.insul;
        seen.known = g.known;
        seen.lit = g.lit;
        seen.fuel_ok = g.fuel_ok;
        seen.starving = g.starving;
        seen.cold = g.cold_level();
        seen.storm = sim::storm_at(day);
        seen.over = state_code(&g.state);
        seen.raid_at = day - g.since_raid();
        seen.screen = screen_code(&hud.screen);
        seen.manage = hud.show_manage;
        seen.map = hud.show_map;
        seen.stats = hud.show_stats;
        seen.picked = hud.selected.is_some();
        seen.hover = hud.hover.unwrap_or(usize::MAX);
        seen.speed = s.speed;
        seen.thunder = now + 5.0;
        return;
    }

    // --- интерфейс ---
    let sc = screen_code(&hud.screen);
    if sc != seen.screen {
        seen.screen = sc;
        q.items.push(if sc == 1 { Cue::Storm } else { Cue::Open });
    }
    let clicks = hud.screen != Screen::Play || hud.over_ui;
    if clicks && (mouse.pressed(MouseButton::Left) || keys.pressed(KeyCode::Enter)) {
        q.items.push(Cue::Click);
    }
    for (cur, last) in [
        (hud.show_manage, &mut seen.manage),
        (hud.show_map, &mut seen.map),
        (hud.show_stats, &mut seen.stats),
    ] {
        if cur != *last {
            *last = cur;
            q.items.push(if cur { Cue::Open } else { Cue::Close });
        }
    }
    let picked = hud.selected.is_some();
    if picked != seen.picked {
        seen.picked = picked;
        q.items.push(if picked { Cue::Click } else { Cue::Close });
    }
    if hud.test_sound != seen.test {
        seen.test = hud.test_sound;
        // звонок долгий и громкий, искра короткая: по одному лишь слышимому хвосту
        // игрок понимает, что вывод есть
        q.items.push(Cue::Bell);
        q.items.push(Cue::Ignite);
        q.urgent = true;
    }
    let hover = hud.hover.unwrap_or(usize::MAX);
    if hover != seen.hover {
        seen.hover = hover;
        if hover != usize::MAX {
            q.items.push(Cue::Hover);
        }
    }
    if s.speed != seen.speed {
        seen.speed = s.speed;
        q.items.push(Cue::Click);
    }

    // --- стройка ---
    if g.used() > seen.used || g.walls > seen.walls || g.arms > seen.arms || g.insul > seen.insul {
        q.items.push(Cue::Build);
    }
    seen.used = g.used();
    seen.walls = g.walls;
    seen.arms = g.arms;
    seen.insul = g.insul;

    if g.lit && !seen.lit {
        q.items.push(Cue::Ignite);
    }
    seen.lit = g.lit;

    if g.known & !seen.known != 0 {
        q.items.push(Cue::Scout);
    }
    seen.known = g.known;

    // --- поставки: непрерывное производство квантуем ---
    let drop = seen.res[2] - g.res[2];
    const QUANT: [f64; 4] = [7.0, 7.0, 5.0, 4.0];
    for i in 0..4 {
        let d = g.res[i] - seen.res[i];
        seen.res[i] = g.res[i];
        if d <= 0.0 {
            continue;
        }
        seen.acc[i] += d;
        if seen.acc[i] >= QUANT[i] {
            seen.acc[i] = 0.0;
            q.items
                .push([Cue::Coal, Cue::Wood, Cue::Food, Cue::Steel][i]);
        }
    }

    // --- люди ---
    if g.dead - seen.dead >= 0.6 {
        q.items.push(Cue::Death);
    }
    seen.dead = g.dead;
    if g.sick - seen.sick >= 1.0 {
        q.items.push(Cue::Sick);
    }
    seen.sick = g.sick;
    if g.hope - seen.hope >= 4.0 {
        q.items.push(Cue::Hope);
    }
    seen.hope = g.hope;

    // --- тепло и топливо ---
    let cold = g.cold_level();
    if cold > seen.cold {
        q.items.push(Cue::Cold);
    }
    seen.cold = cold;
    if (seen.fuel_ok && !g.fuel_ok && g.lit) || (g.starving && !seen.starving) {
        q.items.push(Cue::Fuel);
    }
    seen.fuel_ok = g.fuel_ok;
    seen.starving = g.starving;

    // --- буря ---
    let storm = sim::storm_at(day);
    if storm && !seen.storm {
        q.items.push(Cue::Storm);
        seen.thunder = now + 3.0 + roll(&mut seen.dice) * 2.0;
    }
    seen.storm = storm;
    if ramp > 0.45 && now >= seen.thunder {
        q.items.push(Cue::Thunder);
        seen.thunder = now + 6.0 + roll(&mut seen.dice) * 6.0;
    }

    // --- налёт: `last_raid` меняется только при самой атаке ---
    let raid_at = day - g.since_raid();
    if raid_at > seen.raid_at + 1e-6 {
        q.items.push(Cue::Alarm);
    }
    seen.raid_at = raid_at;
    if drop > 0.5 && raid_at > day - 0.1 {
        q.items.push(Cue::Hit);
    }

    // --- будни города ---
    if hud.screen == Screen::Play && s.speed > 0 && g.state == State::Play {
        seen.shop += time.delta_secs();
        seen.hunt += time.delta_secs();
        if g.work[1] > 0 && seen.shop > 3.4 {
            seen.shop = 0.0;
            q.items.push(Cue::Saw);
        }
        if g.work[2] > 0 && seen.hunt > 5.2 {
            seen.hunt = 0.0;
            q.items.push(Cue::Hunt);
        }
        if g.day() != seen.day {
            seen.day = g.day();
            q.items.push(Cue::Bell);
            let h = g.hour % 24.0;
            if h < 5.0 || h > 21.0 {
                q.items.push(Cue::Wolf);
            }
        }
    }

    // --- финал ---
    let over = state_code(&g.state);
    if seen.over == 0 && over != 0 {
        q.items
            .push(if over == 1 { Cue::Victory } else { Cue::Defeat });
    }
    seen.over = over;
}

/// Спавн однократных эффектов с кулдауном и лёгкой расстройкой темпа.
pub fn play(
    mut commands: Commands,
    mut q: ResMut<Queue>,
    mut audio: ResMut<Audio>,
    mut dice: Local<u64>,
    time: Res<Time>,
    hud: Res<Hud>,
    sinks: Query<&AudioSink>,
    conf: Res<crate::settings::Settings>,
) {
    let items = std::mem::take(&mut q.items);
    let urgent = std::mem::take(&mut q.urgent);
    if audio.off || items.is_empty() {
        return;
    }
    let now = time.elapsed_secs();
    while let Some(&(e, exp)) = audio.live.front() {
        let done = now >= exp || sinks.get(e).map(|s| s.empty()).unwrap_or(true);
        if !done {
            break;
        }
        commands.entity(e).despawn();
        audio.live.pop_front();
    }
    if hud.ui_quiet() && !urgent {
        return;
    }
    for &c in &items {
        if !urgent && audio.cool.get(&c).copied().unwrap_or(-9.0) + c.gap() > now {
            continue;
        }
        let Some(h) = audio.cues.get(&c).cloned() else {
            continue;
        };
        if audio.live.len() >= MAX_LIVE {
            if let Some((old, _)) = audio.live.pop_front() {
                commands.entity(old).despawn();
            }
        }
        audio.cool.insert(c, now);
        let mut sp = 1.0f32;
        if c.jitter() {
            sp = 0.93 + roll(&mut dice) * 0.15;
        }
        let duck = if hud.screen == Screen::Cine {
            0.75
        } else {
            1.0
        };
        let e = commands
            .spawn((
                // REMOVE, а не DESPAWN: сущность живёт до своей очереди в `live`,
                // иначе Bevy успевает удалить её раньше и despawn падает на мусор.
                AudioPlayer::new(h),
                PlaybackSettings::REMOVE
                    .with_volume(Volume::Linear(c.gain() * duck * conf.sfx))
                    .with_speed(sp),
            ))
            .id();
        let dur = audio.durs.get(&c).copied().unwrap_or(1.0) / sp + 0.6;
        audio.live.push_back((e, now + dur));
    }
}

/// Адаптивный саундтрек: слои играют одновременно, режиссёр водит только громкости.
pub fn score(
    mut commands: Commands,
    mut audio: ResMut<Audio>,
    mut sinks: Query<&mut AudioSink>,
    bed: Res<tracks::Bed>,
    s: Res<Sess>,
    hud: Res<Hud>,
    time: Res<Time>,
    conf: Res<crate::settings::Settings>,
) {
    if audio.off {
        return;
    }
    let dt = time.delta_secs().min(0.25);
    let g = &s.game;
    let sr = sim::storm_ramp(g.hour / 24.0) as f32;
    let live = hud.screen == Screen::Play && g.state == State::Play;
    let night = 1.0 - daylight(g.hour);
    let since = g.since_raid();
    let raided = since >= 0.0 && since < 0.35;

    // Насколько городу плохо — от этого растёт тревожный слой.
    let mut danger = 0.0f32;
    danger += 0.55 * (1.0 - (g.hope as f32 / 100.0).clamp(0.0, 1.0));
    danger += 0.30 * (g.cold_level() as f32 / 2.0);
    danger += 0.45 * if g.starving { 1.0 } else { 0.0 };
    danger += 0.40
        * if (g.lit && g.heat > 0) && !g.fuel_ok {
            1.0
        } else {
            0.0
        };
    danger += 0.40 * (g.sick as f32 / g.total().max(1.0) as f32).clamp(0.0, 1.0);
    danger += 0.18 * night;
    if g.day() >= 7 && since > 4.0 {
        danger += 0.35 * ((since - 4.0) / 3.0).clamp(0.0, 1.0) as f32;
    }
    let danger = danger.clamp(0.0, 1.0);

    for (i, tr) in audio.loops.iter_mut().enumerate() {
        let kind = TRACKS[i];
        tr.target = match kind {
            Track::Base if live => 0.62 - 0.34 * sr,
            Track::Tension if live => 0.75 * danger * (1.0 - 0.45 * sr),
            Track::Storm if live => 0.95 * sr.powf(1.15),
            Track::Raid if live && raided => 0.85,
            Track::Wind => 0.12 + 0.58 * sr,
            Track::Fire if live && g.lit && g.heat > 0 => 0.12 + 0.05 * (g.heat.min(4) as f32),
            _ => 0.0,
        };
        // когда звучит реальная музыкальная постель, синтезированный холст уступает ей
        if kind == Track::Base && bed.gain > 0.02 {
            tr.target = 0.0;
        }
        // в прологе остаются только ветер и холст, и тише
        if hud.screen == Screen::Cine && !matches!(kind, Track::Wind | Track::Base) {
            tr.target = 0.0;
        }
        tr.target *= conf.music;
        let k = 1.0 - (-dt * kind.rate()).exp();
        tr.gain += (tr.target - tr.gain) * k;
        if tr.gain < 0.002 && tr.target < 0.002 {
            tr.gain = 0.0;
            if let Some(e) = tr.ent.take() {
                commands.entity(e).despawn();
            }
            continue;
        }
        if tr.ent.is_none() {
            let e = commands
                .spawn((
                    AudioPlayer::new(tr.handle.clone()),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(tr.gain.max(0.004))),
                ))
                .id();
            tr.ent = Some(e);
            continue;
        }
        if let Some(e) = tr.ent {
            if let Ok(mut sink) = sinks.get_mut(e) {
                // GlobalVolume в Bevy применяется только при создании sink'а,
                // поэтому мастер-громкость умножается сюда каждый кадр
                sink.set_volume(Volume::Linear(tr.gain * conf.master));
            }
        }
    }
}
