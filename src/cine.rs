//! Катсцены: пролог «как мы тут оказались» и короткие наезды камеры на постройку,
//! улучшение и открытие нового. На время сцены камерой управляет она сама, интерфейс
//! и симуляция остаются как были (пролог ставит игру на паузу до своего конца).
use crate::world::{Kind, N_PLOTS, Plots, kind_name, plot_pos};
use crate::{Hud, Screen, Sess};
use bevy::prelude::*;
use frostbound::i18n::tr;
use frostbound::sim::{BLD_INFO, UPGRADES};

#[derive(Clone)]
pub struct Shot {
    pub title: String,
    pub text: String,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: Vec2,
    pub dur: f32,
}

#[derive(Resource, Default)]
pub struct Cine {
    shots: Vec<Shot>,
    idx: usize,
    pub t: f32,
    pub playing: bool,
    /// Идёт пролог перед началом игры (мир на паузе, меню скрыто).
    pub intro: bool,
}

pub fn shot(
    title: &str,
    text: &str,
    target: Vec2,
    yaw: f32,
    pitch: f32,
    dist: f32,
    dur: f32,
) -> Shot {
    Shot {
        title: title.into(),
        text: text.into(),
        yaw,
        pitch,
        dist,
        target,
        dur,
    }
}

impl Cine {
    pub fn play(&mut self, shots: Vec<Shot>, intro: bool) {
        self.shots = shots;
        self.idx = 0;
        self.t = 0.0;
        self.playing = true;
        self.intro = intro;
    }
    pub fn current(&self) -> Option<&Shot> {
        self.shots.get(self.idx)
    }
    /// Номер текущего кадра и всего кадров — для точек-индикаторов.
    pub fn progress(&self) -> (usize, usize) {
        (self.idx, self.shots.len())
    }
}

/// Пролог: пять кадров о том, как мы здесь оказались и зачем отстраиваться.
/// Субтитры старта — только английские, независимо от языка интерфейса.
pub fn intro() -> Vec<Shot> {
    vec![
        shot(
            "FROSTBOUND",
            "Winter never ended. One by one, the cities went dark.",
            Vec2::new(0.0, 8.0),
            -0.9,
            0.40,
            134.0,
            4.3,
        ),
        shot(
            "The Last Generator",
            "You arrived with what you could carry. The generator is cold — the fire is not lit yet.",
            Vec2::ZERO,
            -0.55,
            0.28,
            23.0,
            4.6,
        ),
        shot(
            "Sixty Survivors",
            "You have wood, food and sixty days. What comes after is your call.",
            Vec2::ZERO,
            0.5,
            0.22,
            33.0,
            4.4,
        ),
        shot(
            "Rebuild the Town",
            "Mines give coal, sawmills give wood, hunters give food. Insulation opens new plots.",
            Vec2::ZERO,
            1.5,
            0.50,
            64.0,
            4.6,
        ),
        shot(
            "Five Storms",
            "The storms come one after another. Keep the fire lit, keep your people alive — and the town holds.",
            Vec2::ZERO,
            -0.9,
            0.58,
            104.0,
            4.7,
        ),
    ]
}

/// Часы катсцены: смена кадров, пропуск по Esc (в прологе — ещё пробел и клик).
pub fn tick(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut cine: ResMut<Cine>,
    mut hud: ResMut<Hud>,
) {
    if !cine.playing {
        return;
    }
    cine.t += time.delta_secs();
    let skip = keys.just_pressed(KeyCode::Escape)
        || (cine.intro
            && (keys.just_pressed(KeyCode::Space) || mouse.just_pressed(MouseButton::Left)));
    let dur = cine.current().map(|s| s.dur).unwrap_or(0.5);
    if cine.t < dur && !skip {
        return;
    }
    if skip {
        cine.idx = cine.shots.len();
    } else {
        cine.idx += 1;
    }
    cine.t = 0.0;
    if cine.idx >= cine.shots.len() {
        cine.playing = false;
        cine.shots.clear();
        cine.idx = 0;
        if cine.intro {
            cine.intro = false;
            hud.screen = Screen::Play;
        }
    }
}

#[derive(Default)]
pub struct Seen {
    init: bool,
    slots: Vec<Option<Kind>>,
    up: [bool; 3],
    insul: u32,
    lit: bool,
}

/// Следит за городом и запускает короткую сцену на постройку, улучшение и открытие.
pub fn watch(
    s: Res<Sess>,
    hud: Res<Hud>,
    plots: Res<Plots>,
    mut cine: ResMut<Cine>,
    mut seen: Local<Seen>,
    conf: Res<crate::settings::Settings>,
) {
    let g = &s.game;
    let remember = |seen: &mut Seen| {
        seen.init = true;
        // список участков копируем только когда он реально поменялся
        if seen.slots != plots.slots {
            seen.slots.clone_from(&plots.slots);
        }
        seen.up = g.up;
        seen.insul = g.insul;
        seen.lit = g.lit;
    };
    if !seen.init {
        remember(&mut seen);
        return;
    }
    // наезд играет только в игре, по своему переключателю и не в чистом кадре ради съёмки
    let allow = conf.cutscenes && !(hud.clean && !hud.mini_cine);
    if hud.screen != Screen::Play || cine.playing || !allow {
        remember(&mut seen);
        return;
    }
    let mut scene: Option<Shot> = None;
    if g.lit && !seen.lit {
        scene = Some(shot(
            tr("Огонь разожжён"),
            tr("Генератор гудит. В город вернулось тепло."),
            Vec2::ZERO,
            -0.7,
            0.3,
            26.0,
            2.8,
        ));
    }
    for i in 0..N_PLOTS.min(seen.slots.len()) {
        if plots.slots[i] == seen.slots[i] {
            continue;
        }
        if let Some(k) = plots.slots[i] {
            let text = match k {
                Kind::B(b) => tr(BLD_INFO[b]),
                Kind::Chapel => tr("Люди чуть увереннее смотрят вперёд"),
                Kind::Store => tr("Добываемое теперь где-то помещается"),
                Kind::Barn => tr("Зерно под замком: налёт унесёт меньше"),
            };
            let yaw = if i % 2 == 0 { 0.55 } else { -0.55 };
            scene = Some(shot(
                &format!("{}{}", tr("Построено: "), kind_name(k)),
                text,
                plot_pos(i),
                yaw,
                0.36,
                27.0,
                2.4,
            ));
        }
    }
    for i in 0..3 {
        if g.up[i] && !seen.up[i] {
            let full = tr(UPGRADES[i].0);
            let name = full.split(':').next().unwrap_or(full);
            scene = Some(shot(
                &format!("{}{}", tr("Улучшение: "), name),
                full,
                Vec2::ZERO,
                -0.8,
                0.34,
                44.0,
                2.6,
            ));
        }
    }
    if g.insul > seen.insul {
        scene = Some(shot(
            &format!("{}{}", tr("Утепление: уровень "), g.insul),
            tr("Город теплее, открыты новые участки."),
            Vec2::ZERO,
            -0.75,
            0.5,
            62.0,
            2.6,
        ));
    }
    remember(&mut seen);
    if let Some(sh) = scene {
        cine.play(vec![sh], false);
    }
}
