mod audio;
mod cine;
mod hud;
mod net;
mod settings;
mod world;

use bevy::app::AppExit;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::prelude::*;
use bevy::render::view::Tonemapping;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass, egui};
use frostbound::sim::{self, Game};
use world::{Kind, Plots};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Menu,
    /// Идёт пролог: мир на паузе, камерой управляет катсцена.
    Cine,
    Play,
    /// Окно настроек поверх того экрана, откуда его открыли.
    Settings,
    /// Пауза по ESC: оверлей с кнопками, включая выход из игры.
    Pause,
}

#[derive(Resource)]
pub struct Sess {
    pub game: Game,
    pub speed: u32,
    pub acc: f32,
}

#[derive(Resource, Default)]
pub struct HoverNode(pub Option<world::chores::JobKind>);

#[derive(Resource)]
pub struct Hud {
    pub screen: Screen,
    pub selected: Option<Kind>,
    pub hover: Option<usize>,
    pub free: egui::Rect,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: Vec2,
    pub rmb_travel: f32,
    pub autoplay: bool,
    /// Окно «Управление» (рабочие, развитие, законы).
    pub show_manage: bool,
    /// Шаг обучения (None — обучение выключено).
    pub tut: Option<usize>,
    pub tut_base: usize,
    pub did_auto: bool,
    pub tut_seen: bool,
    /// Прямоугольники интерфейса для подсветки в обучении: верх, город, управление, постройки.
    pub rects: [egui::Rect; 4],
    pub menu_net: bool,
    pub show_map: bool,
    /// Показывать неизвестные ориентиры карты для свободного осмотра.
    pub all_locations: bool,
    /// Раздел «База»: статистика города и уровни построек.
    pub show_stats: bool,
    /// Свёрнутые карточки панелей (город, постройки, разведка, база): true — виден только заголовок.
    pub fold_city: bool,
    pub fold_build: bool,
    pub fold_scout: bool,
    pub fold_stats: bool,
    pub over_ui: bool,
    pub ip_input: String,
    /// Чистый кадр для промо: интерфейс скрыт, но открытые по таймлайну панели остаются.
    pub clean: bool,
    /// Мини-катсцены в чистом кадре (по умолчанию выключены ради съёмки).
    pub mini_cine: bool,
    /// Вкладка окна настроек.
    pub settings_tab: usize,
    /// Экран, с которого открыли настройки: на него же и возвращаемся.
    pub settings_from: Screen,
    /// Строка ссылки, которую только что скопировали во вкладке «Соцсети».
    pub copied: Option<usize>,
    /// Счётчик нажатий «Проверить звук»: сигнал уходит в очередь, когда число меняется.
    pub test_sound: u32,
    /// «Выйти из игры» из меню паузы: отдельная система шлёт `AppExit`.
    pub quit: bool,
    /// Живые жители: сколько сущностей реально стоит в мире, их возрастные группы и роли.
    pub live_pop: usize,
    pub ages: [usize; 6],
    pub sick_live: usize,
    pub work_live: usize,
    /// Забранные пасхалки и подсказка «F» рядом с найденной.
    pub eggs: u8,
    pub egg_near: bool,
    /// Нажатие F на этом кадре; `dev_take` — FB_TAKE для съёмочных кадров.
    pub take_egg: bool,
    pub dev_take: bool,
    /// Всплывашки «+N» с иконкой ресурса: (индекс ресурса, количество, время появления).
    pub pops: Vec<(usize, f64, f64)>,
    /// FB_POPUP="idx:amount" — повторяющийся попап для съёмки интерфейса.
    pub dev_popup: Option<(usize, f64)>,
}
impl Hud {
    fn new(autoplay: bool) -> Self {
        let intro = std::env::var("FB_INTRO").is_ok();
        // FB_SETTINGS="4" — сразу открыть окно настроек на этой вкладке (для кадров интерфейса).
        let settings_at = std::env::var("FB_SETTINGS")
            .ok()
            .map(|v| v.trim().parse::<usize>().unwrap_or(0).min(4));
        // FB_PAUSE — сразу меню паузы (для кадра интерфейса ESC).
        let pause = std::env::var("FB_PAUSE").is_ok();
        let mut h = Hud {
            screen: if intro {
                Screen::Cine
            } else if settings_at.is_some() {
                Screen::Settings
            } else if pause {
                Screen::Pause
            } else if autoplay {
                Screen::Play
            } else {
                Screen::Menu
            },
            selected: None,
            hover: None,
            free: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1440.0, 880.0)),
            yaw: -0.9,
            pitch: 0.62,
            dist: 78.0,
            target: Vec2::ZERO,
            rmb_travel: 0.0,
            autoplay,
            show_manage: true,
            tut: None,
            tut_base: 0,
            did_auto: false,
            tut_seen: tutorial_seen(),
            rects: [egui::Rect::NOTHING; 4],
            menu_net: false,
            show_map: std::env::var("FB_MAP").is_ok(),
            all_locations: false,
            show_stats: std::env::var("FB_STATS").is_ok(),
            // FB_FOLD — сразу свернуть все карточки-панели (для кадров свёрнутого интерфейса).
            fold_city: std::env::var("FB_FOLD").is_ok(),
            fold_build: std::env::var("FB_FOLD").is_ok(),
            fold_scout: std::env::var("FB_FOLD").is_ok(),
            fold_stats: std::env::var("FB_FOLD").is_ok(),
            over_ui: false,
            ip_input: load_last_ip(),
            clean: std::env::var("FB_HIDE_UI").is_ok(),
            mini_cine: std::env::var("FB_CINE").is_ok(),
            settings_tab: settings_at.unwrap_or(0),
            settings_from: Screen::Menu,
            copied: None,
            test_sound: 0,
            quit: false,
            live_pop: 0,
            ages: [0; 6],
            sick_live: 0,
            work_live: 0,
            eggs: 0,
            egg_near: false,
            take_egg: false,
            dev_take: std::env::var("FB_TAKE").is_ok(),
            pops: Vec::new(),
            dev_popup: None,
        };
        // FB_CAM="yaw,pitch,dist,tx,tz" — стартовый ракурс для съёмки кадров
        if let Ok(cam) = std::env::var("FB_CAM") {
            let v: Vec<f32> = cam
                .split(',')
                .filter_map(|x| x.trim().parse().ok())
                .collect();
            if v.len() >= 5 {
                h.yaw = v[0];
                h.pitch = v[1];
                h.dist = v[2];
                h.target = Vec2::new(v[3], v[4]);
            }
        }
        // FB_POPUP="idx:amount" — повторяющийся попап прихода ресурса для кадров интерфейса
        h.dev_popup = std::env::var("FB_POPUP").ok().and_then(|v| {
            let (i, a) = v.split_once(':')?;
            Some((i.trim().parse().ok()?, a.trim().parse().ok()?))
        });
        h
    }

    /// Экран, где город под курсором молчит, а клики по интерфейсу не озвучиваются:
    /// меню и настройки, открытые из меню. Из настроек посреди партии клики слышно.
    pub fn ui_quiet(&self) -> bool {
        self.screen == Screen::Menu
            || (self.screen == Screen::Settings && self.settings_from != Screen::Play)
    }
}

pub(crate) fn data_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default()
}
pub fn tutorial_seen() -> bool {
    data_dir().join("frostbound_tutorial.done").exists()
}
pub fn mark_tutorial_seen() {
    let _ = std::fs::write(data_dir().join("frostbound_tutorial.done"), "1");
}
pub fn load_last_ip() -> String {
    std::fs::read_to_string(data_dir().join("frostbound_last_ip.txt"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}
pub fn save_last_ip(ip: &str) {
    let _ = std::fs::write(data_dir().join("frostbound_last_ip.txt"), ip);
}
pub fn save_lang(l: frostbound::i18n::Lang) {
    let _ = std::fs::write(
        data_dir().join("frostbound_lang.txt"),
        frostbound::i18n::code(l),
    );
}
/// Язык интерфейса: из файла рядом с игрой, иначе из FB_LANG, иначе русский.
pub fn load_lang() -> frostbound::i18n::Lang {
    std::fs::read_to_string(data_dir().join("frostbound_lang.txt"))
        .ok()
        .and_then(|s| frostbound::i18n::from_code(&s))
        .or_else(|| {
            std::env::var("FB_LANG")
                .ok()
                .and_then(|s| frostbound::i18n::from_code(&s))
        })
        .unwrap_or(frostbound::i18n::Lang::Ru)
}

#[derive(Resource)]
pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Планы захвата кадров: FB_SHOT="6:shots/day.png,24:shots/night.png".
#[derive(Resource)]
struct Shots(Vec<(f32, String)>);

#[derive(Clone, Copy)]
struct CamKey {
    t: f32,
    yaw: f32,
    pitch: f32,
    dist: f32,
    target: Vec2,
}

/// Ключевые точки камеры: `FB_CAM_PATH="0:a,b,c,d,e|4:f,g,h,i,j"`.
#[derive(Resource)]
struct CamPath(Vec<CamKey>);

impl CamPath {
    fn sample(&self, t: f32) -> Option<(f32, f32, f32, Vec2)> {
        if self.0.is_empty() {
            return None;
        }
        if self.0.len() == 1 || t <= self.0[0].t {
            let k = self.0[0];
            return Some((k.yaw, k.pitch, k.dist, k.target));
        }
        let last = self.0[self.0.len() - 1];
        if t >= last.t {
            return Some((last.yaw, last.pitch, last.dist, last.target));
        }
        let index = self
            .0
            .windows(2)
            .position(|w| t >= w[0].t && t <= w[1].t)
            .unwrap_or(0);
        let (a, b) = (self.0[index], self.0[index + 1]);
        let span = (b.t - a.t).max(f32::EPSILON);
        let x = ((t - a.t) / span).clamp(0.0, 1.0);
        let x = x * x * (3.0 - 2.0 * x);
        Some((
            a.yaw + (b.yaw - a.yaw) * x,
            a.pitch + (b.pitch - a.pitch) * x,
            a.dist + (b.dist - a.dist) * x,
            a.target.lerp(b.target, x),
        ))
    }
}

fn parse_cam_path(value: &str) -> CamPath {
    CamPath(
        value
            .split('|')
            .filter_map(|raw| {
                let (time, params) = raw.trim().split_once(':')?;
                let v: Vec<f32> = params
                    .split(',')
                    .filter_map(|x| x.trim().parse().ok())
                    .collect();
                if v.len() < 5 {
                    return None;
                }
                Some(CamKey {
                    t: time.trim().parse().ok()?,
                    yaw: v[0],
                    pitch: v[1],
                    dist: v[2],
                    target: Vec2::new(v[3], v[4]),
                })
            })
            .collect(),
    )
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 48.0f32.to_radians(),
            near: 0.4,
            far: 2600.0,
            ..default()
        }),
        Transform::from_xyz(60.0, 60.0, 60.0).looking_at(Vec3::ZERO, Vec3::Y),
        Bloom {
            intensity: 0.3,
            prefilter: BloomPrefilter {
                threshold: 2.0,
                threshold_softness: 0.5,
            },
            composite_mode: BloomCompositeMode::Additive,
            ..Bloom::NATURAL
        },
        Tonemapping::TonyMcMapface,
        AmbientLight {
            color: Color::srgb_u8(158, 182, 222),
            brightness: 26.0,
            ..default()
        },
        DistanceFog {
            color: Color::srgb_u8(176, 196, 224),
            falloff: FogFalloff::ExponentialSquared { density: 0.0042 },
            ..default()
        },
    ));
}

fn capture(mut commands: Commands, time: Res<Time>, mut shots: ResMut<Shots>, exit: Res<ExitAt>) {
    let t = time.elapsed_secs();
    while !shots.0.is_empty() && t >= shots.0[0].0 {
        let (_, path) = shots.0.remove(0);
        if let Some(dir) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if let Some(limit) = exit.0 {
        if t >= limit {
            std::process::exit(0);
        }
    }
}

#[derive(Resource)]
struct ExitAt(Option<f32>);

fn main() {
    frostbound::i18n::set(load_lang());
    let autoplay = std::env::var("FB_AUTOPLAY").is_ok();
    let shots = std::env::var("FB_SHOT")
        .ok()
        .map(|s| {
            s.split(',')
                .filter_map(|p| {
                    let (t, path) = p.split_once(':')?;
                    Some((t.trim().parse::<f32>().ok()?, path.trim().to_string()))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // FB_DAY=30.75 — промотать партию ботом до дня 30, 18:00 (для кадров глубокого снега и ночи)
    let mut game = Game::new();
    if let Some(day) = std::env::var("FB_DAY")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
    {
        while game.state == sim::State::Play && game.hour < day * 24.0 {
            sim::bot_step(&mut game);
            game.tick();
        }
    }
    // FB_FIRES=k — сразу разжечь k костров в слотах (для кадров костров-лагерей)
    if let Some(k) = std::env::var("FB_FIRES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        game.res[1] = 300.0;
        game.res[3] = 40.0;
        for _ in 0..k {
            game.apply(sim::Cmd::Fire);
        }
    }
    // FB_WALLS="n,lvl" — сразу выставить n укреплений стены и уровень lvl (для кадров уровней стены)
    if let Ok(w) = std::env::var("FB_WALLS") {
        if let Some((n, lvl)) = w.split_once(',') {
            if let (Ok(n), Ok(lvl)) = (n.trim().parse::<u32>(), lvl.trim().parse::<u32>()) {
                game.walls = n;
                game.wall_lvl = lvl.clamp(1, 5);
            }
        }
    }
    let exit_at = std::env::var("FB_EXIT_AT")
        .ok()
        .and_then(|v| v.parse::<f32>().ok());
    let cam_path = std::env::var("FB_CAM_PATH")
        .map(|v| parse_cam_path(&v))
        .unwrap_or_else(|_| CamPath(Vec::new()));
    let window_size = std::env::var("FB_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
        })
        .unwrap_or((1440, 880));
    let conf = settings::Settings::load();
    let mut cine0 = cine::Cine::default();
    if std::env::var("FB_INTRO").is_ok() {
        cine0.play(cine::intro(), true);
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: frostbound::i18n::tr("Frostbound — последний генератор").into(),
                resolution: window_size.into(),
                mode: if conf.fullscreen {
                    WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                } else {
                    WindowMode::Windowed
                },
                present_mode: if conf.vsync {
                    PresentMode::AutoVsync
                } else {
                    PresentMode::AutoNoVsync
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_resource(conf)
        .insert_resource(ClearColor(Color::srgb(0.05, 0.07, 0.10)))
        .insert_resource(Sess {
            game,
            speed: std::env::var("FB_SPEED")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(if autoplay { 4 } else { 1 }),
            acc: 0.0,
        })
        .insert_resource(Hud::new(autoplay))
        .init_resource::<HoverNode>()
        .init_resource::<world::chores::SelectionDrag>()
        .init_resource::<world::chores::Squads>()
        .insert_resource(net::Net::new())
        .insert_resource(cine0)
        .insert_resource(Plots::new())
        .insert_resource(Rng(world::nature::world_seed()))
        .insert_resource(Shots(shots))
        .insert_resource(cam_path)
        .insert_resource(ExitAt(exit_at))
        .init_resource::<audio::Queue>()
        .add_systems(Startup, (spawn_camera, world::setup, audio::setup).chain())
        .add_systems(
            Update,
            (
                net_system,
                run_sim,
                input,
                camera,
                world::reconcile,
                world::sync_buildings,
                world::update_plots,
                world::update_fire,
                world::update_pips,
                world::update_alerts,
                world::update_tents,
                world::emit,
                world::particles,
                world::snow,
                world::billboards,
                world::sky_light,
                world::assemblies,
                world::citizens,
                world::animals,
                capture,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                world::window_lights,
                world::update_undead
                    .after(world::window_lights)
                    .after(run_sim),
                world::update_peer,
                world::obstacles.after(world::reconcile),
                world::chores::jobs.after(world::citizens),
                world::chores::move_marker.after(world::chores::jobs),
                world::nodes::update_falling_trees,
                world::house_life,
                world::snow_layer.before(world::citizens),
                world::footprints.after(world::citizens),
                world::cleaners.after(world::chores::jobs),
                world::insects,
                world::update_levels,
                world::update_walls,
                world::update_fire_slots.after(world::update_fire),
                world::update_mist.after(world::sky_light),
                world::update_eggs,
                world::eggs::take_eggs,
                cine::tick.before(camera),
                cine::watch.after(world::reconcile),
            ),
        )
        .add_systems(
            Update,
            (
                world::chores::move_target_marker,
                world::folk::night_markers,
                world::folk::selected_markers,
            ),
        )
        .add_systems(
            Update,
            (audio::bridge, audio::play, audio::bed, audio::score)
                .chain()
                .after(run_sim),
        )
        .add_systems(
            Update,
            (
                world::chores::dev_work.after(world::citizens).before(world::chores::jobs),
                world::chores::swing.after(world::chores::jobs),
                popup_tick,
            ),
        )
        .add_systems(Update, settings::apply)
        .add_systems(Update, window_title)
        .add_systems(Update, exit_game)
        .add_systems(EguiPrimaryContextPass, hud::ui_system)
        .add_systems(
            EguiPrimaryContextPass,
            hud::job_overlays.after(hud::ui_system),
        )
        .add_systems(
            EguiPrimaryContextPass,
            hud::squad_overlays.after(hud::ui_system),
        )
        .run();
}

/// «Выйти из игры» из меню паузы: `AppExit` уходит сообщением (tuple-лимит в `ui_system` уже выбран).
fn exit_game(hud: Res<Hud>, mut exit: MessageWriter<AppExit>) {
    if hud.quit {
        exit.write(AppExit::Success);
    }
}

/// Попапы прихода ресурсов: забирает разовые `game.gains` и держит их всплывашками над верхней панелью.
fn popup_tick(mut s: ResMut<Sess>, mut hud: ResMut<Hud>, time: Res<Time>) {
    let now = time.elapsed_secs() as f64;
    for (i, amt) in s.game.gains.drain(..) {
        if amt > 0.05 {
            hud.pops.push((i, amt, now));
        }
    }
    if let Some((i, amt)) = hud.dev_popup {
        if hud.pops.is_empty() {
            hud.pops.push((i, amt, now));
        }
    }
    hud.pops.retain(|p| now - p.2 < 1.8);
}

/// Заголовок окна ставится один раз при старте, а язык в настройках переключается на лету.
fn window_title(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut last: Local<Option<frostbound::i18n::Lang>>,
) {
    let lang = frostbound::i18n::get();
    if *last == Some(lang) {
        return;
    }
    *last = Some(lang);
    if let Ok(mut win) = windows.single_mut() {
        win.title = frostbound::i18n::tr("Frostbound — последний генератор").into();
    }
}

/// Сетевая синхронизация: хост принимает команды и рассылает снимки, гость применяет снимки.
fn net_system(
    time: Res<Time>,
    mut net: ResMut<net::Net>,
    mut s: ResMut<Sess>,
    mut plots: ResMut<Plots>,
    mut hud: ResMut<Hud>,
) {
    if !net.active() {
        return;
    }
    let polled = net.poll();
    // только первый гость выбрасывает в игру и откладывает снимок; следующие приходят на лету
    let first = net.players() <= 2;
    if polled.connected {
        // кто-то подключился посреди настроек — не выбрасываем из окна, игра и так видна за ним
        if hud.screen != Screen::Settings {
            hud.screen = Screen::Play;
        }
        if first {
            hud.selected = None;
            if net.role == net::Role::Host {
                net.timer = 1.0;
            }
        }
    }
    if polled.closed && net.role == net::Role::Client {
        hud.screen = Screen::Menu;
    }
    if polled.joined.is_some() || polled.left.is_some() {
        // состав изменился: свой курсор отправим заново, иначе кольца встанут не сразу
        net.sent_cursor = (None, None);
    }
    for l in polled.lines {
        match net.role {
            net::Role::Host => {
                if let Some(rest) = l.strip_prefix("C ") {
                    if let Some(c) = sim::Cmd::decode(rest) {
                        s.game.apply(c);
                    }
                } else if let Some(rest) = l.strip_prefix("P ") {
                    let v: Vec<usize> = rest.split(' ').filter_map(|x| x.parse().ok()).collect();
                    if let (Some(&k), Some(&i)) = (v.first(), v.get(1)) {
                        if let Some(kind) = world::kind_from_code(k) {
                            world::try_place(&mut s.game, &mut plots, kind, i);
                        }
                    }
                }
            }
            net::Role::Client => {
                if let Some(rest) = l.strip_prefix("S|") {
                    let mut it = rest.splitn(3, '|');
                    if let (Some(pl), Some(sp), Some(game)) = (it.next(), it.next(), it.next()) {
                        if s.game.decode(game) {
                            plots.decode(pl);
                            s.speed = sp.parse().unwrap_or(1);
                        }
                    }
                }
            }
            net::Role::Off => {}
        }
    }
    if !net.connected {
        return;
    }
    net.timer -= time.delta_secs();
    if net.timer <= 0.0 {
        net.timer = 0.12;
        if net.role == net::Role::Host {
            let line = format!("S|{}|{}|{}", plots.encode(), s.speed, s.game.encode());
            net.send(&line);
        }
        let cur = (hud.hover, hud.selected.map(world::kind_code));
        if cur != net.sent_cursor {
            net.sent_cursor = cur;
            net.set_cursor(cur.0, cur.1);
        }
    }
}

/// Реальных секунд на один тик симуляции. Тик двигает мир на sim::DT часов, поэтому
/// сутки длятся 240 * TICK_SECS / скорость секунд: ×1 — 12 минут, ×4 — 3 минуты.
/// Игровой час длится примерно 30 секунд реального времени.
const TICK_SECS: f32 = 3.0;

fn run_sim(time: Res<Time>, mut s: ResMut<Sess>, hud: Res<Hud>, net: Res<net::Net>) {
    if net.role == net::Role::Client {
        return; // у гостя город считает хост
    }
    let hosting = net.role == net::Role::Host && net.connected;
    if (hud.screen != Screen::Play && !hosting) || s.speed == 0 || s.game.state != sim::State::Play
    {
        return;
    }
    s.acc += time.delta_secs() * s.speed as f32;
    let mut n = 0;
    while s.acc >= TICK_SECS && n < 40 {
        if hud.autoplay {
            sim::bot_step(&mut s.game);
        }
        s.game.tick();
        s.acc -= TICK_SECS;
        n += 1;
    }
    if s.acc > TICK_SECS * 8.0 {
        s.acc = 0.0;
    }
}

fn ground_hit(cam: &Camera, cam_tr: &GlobalTransform, p: Vec2) -> Option<Vec2> {
    let ray = cam.viewport_to_world(cam_tr, p).ok()?;
    if ray.direction.y.abs() < 1e-5 {
        return None;
    }
    let t = -ray.origin.y / ray.direction.y;
    if t < 0.0 {
        return None;
    }
    let hit = ray.origin + *ray.direction * t;
    Some(Vec2::new(hit.x, hit.z))
}

fn closest_projected_node(
    candidates: impl Iterator<Item = (u32, Vec3)>,
    cam: &Camera,
    cam_tr: &GlobalTransform,
    cursor: Vec2,
    radius: f32,
) -> Option<u32> {
    candidates
        .filter_map(|(id, pos)| {
            cam.world_to_viewport(cam_tr, pos)
                .ok()
                .map(|screen| (id, screen.distance(cursor)))
        })
        .filter(|(_, distance)| *distance <= radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

fn node_target_at(
    action: world::chores::JobKind,
    nodes: &world::nodes::Nodes,
    cam: &Camera,
    cam_tr: &GlobalTransform,
    cursor: Vec2,
) -> Option<world::chores::JobKind> {
    match action {
        world::chores::JobKind::TargetChop => closest_projected_node(
            nodes.trees.iter().map(|tree| {
                (
                    tree.id,
                    Vec3::new(tree.pos.x, tree.base_y + tree.s * 5.0, tree.pos.y),
                )
            }),
            cam,
            cam_tr,
            cursor,
            56.0,
        )
        .map(world::chores::JobKind::Chop),
        world::chores::JobKind::TargetMine => closest_projected_node(
            nodes.ores.iter().map(|ore| {
                (
                    ore.id,
                    Vec3::new(
                        ore.pos.x,
                        world::nature::terrain_h(ore.pos.x, ore.pos.y) + 1.2,
                        ore.pos.y,
                    ),
                )
            }),
            cam,
            cam_tr,
            cursor,
            48.0,
        )
        .map(world::chores::JobKind::Mine),
        world::chores::JobKind::TargetGather => closest_projected_node(
            nodes.gatherables.iter().map(|berry| {
                (
                    berry.id,
                    Vec3::new(
                        berry.pos.x,
                        world::nature::terrain_h(berry.pos.x, berry.pos.y) + 0.6,
                        berry.pos.y,
                    ),
                )
            }),
            cam,
            cam_tr,
            cursor,
            48.0,
        )
        .map(world::chores::JobKind::Gather),
        _ => None,
    }
}

fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    folks: Query<(Entity, &Transform, Option<&world::chores::Job>), With<world::folk::Citizen>>,
    nodes: Res<world::nodes::Nodes>,
    mut sel: ResMut<world::chores::Sel>,
    mut rng: ResMut<Rng>,
    mut commands: Commands,
    mut s: ResMut<Sess>,
    mut hud: ResMut<Hud>,
    mut plots: ResMut<Plots>,
    mut net: ResMut<net::Net>,
    mut cue: ResMut<audio::Queue>,
    mut hover_node: ResMut<HoverNode>,
    mut selection_drag: ResMut<world::chores::SelectionDrag>,
) {
    let Ok(win) = windows.single() else { return };
    hud.hover = None;
    hover_node.0 = None;
    // Настройки открываются и из меню, и из партии; в прологе (Cine) их не звать.
    if hud.screen != Screen::Cine
        && (keys.just_pressed(KeyCode::F1)
            || (hud.screen == Screen::Settings && keys.just_pressed(KeyCode::Escape)))
    {
        if hud.screen == Screen::Settings {
            hud.screen = hud.settings_from;
        } else {
            hud.settings_from = hud.screen;
            hud.copied = None;
            hud.screen = Screen::Settings;
        }
    }
    if hud.screen == Screen::Pause && keys.just_pressed(KeyCode::Escape) {
        hud.screen = Screen::Play;
    }
    if hud.screen != Screen::Play {
        selection_drag.start = None;
        return;
    }
    if net.role != net::Role::Client {
        if keys.just_pressed(KeyCode::Space) {
            s.speed = if s.speed == 0 { 1 } else { 0 };
        }
        for (k, v) in [
            (KeyCode::Digit1, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::Digit3, 4),
        ] {
            if keys.just_pressed(k) {
                s.speed = v;
            }
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        hud.show_manage = !hud.show_manage;
    }
    let hotkeys = [
        (KeyCode::KeyQ, Kind::B(0)),
        (KeyCode::KeyF, Kind::B(1)),
        (KeyCode::KeyE, Kind::B(2)),
        (KeyCode::KeyR, Kind::B(3)),
        (KeyCode::KeyT, Kind::B(4)),
        (KeyCode::KeyY, Kind::B(5)),
        (KeyCode::KeyU, Kind::Chapel),
        (KeyCode::KeyI, Kind::Store),
        (KeyCode::KeyO, Kind::Barn),
    ];
    for (k, kind) in hotkeys {
        if keys.just_pressed(k) {
            hud.selected = Some(kind);
        }
    }
    if keys.just_pressed(KeyCode::KeyM) {
        hud.show_map = !hud.show_map;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        hud.show_stats = !hud.show_stats;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        hud.take_egg = true;
    }
    if keys.just_pressed(KeyCode::Escape) {
        let targeting: Vec<_> = sel
            .1
            .iter()
            .copied()
            .filter(|ent| {
                folks
                    .get(*ent)
                    .ok()
                    .and_then(|(_, _, job)| job)
                    .is_some_and(|job| {
                        matches!(
                            job.kind,
                            world::chores::JobKind::TargetChop
                                | world::chores::JobKind::TargetMine
                                | world::chores::JobKind::TargetGather
                                | world::chores::JobKind::TargetExplore
                        )
                    })
            })
            .collect();
        if !targeting.is_empty() {
            for ent in targeting {
                commands.entity(ent).remove::<world::chores::Job>();
            }
            return;
        }
        // сначала закрываем то, что открыто поверх мира; только потом — меню паузы
        if hud.show_map {
            hud.show_map = false;
        } else if hud.selected.is_some() {
            hud.selected = None;
        } else {
            hud.screen = Screen::Pause;
        }
    }
    let Some(p) = win.cursor_position() else {
        if mouse.just_released(MouseButton::Left) {
            selection_drag.start = None;
        }
        return;
    };
    if hud.over_ui || !hud.free.contains(egui::pos2(p.x, p.y)) {
        if mouse.just_released(MouseButton::Left) {
            selection_drag.start = None;
        }
        return;
    }
    let Ok((cam, cam_tr)) = cam_q.single() else {
        return;
    };
    let target_mode = sel
        .0
        .and_then(|ent| folks.get(ent).ok())
        .and_then(|(_, _, job)| job)
        .map(|job| job.kind);
    if mouse.just_pressed(MouseButton::Left)
        && net.role != net::Role::Client
        && hud.selected.is_none()
        && !matches!(
            target_mode,
            Some(
                world::chores::JobKind::TargetChop
                    | world::chores::JobKind::TargetMine
                    | world::chores::JobKind::TargetExplore
            )
        )
    {
        selection_drag.start = Some(p);
    }
    if mouse.just_released(MouseButton::Left) {
        if let Some(start) = selection_drag.start.take() {
            if start.distance(p) >= 14.0 && hud.selected.is_none() && net.role != net::Role::Client
            {
                let min = start.min(p);
                let max = start.max(p);
                let selected: Vec<_> = folks
                    .iter()
                    .filter_map(|(entity, transform, _)| {
                        let screen = cam
                            .world_to_viewport(cam_tr, transform.translation + Vec3::Y * 0.9)
                            .ok()?;
                        (screen.x >= min.x
                            && screen.x <= max.x
                            && screen.y >= min.y
                            && screen.y <= max.y)
                            .then_some(entity)
                    })
                    .collect();
                sel.replace(selected);
                return;
            }
        }
    }
    if let Some(
        action @ (world::chores::JobKind::TargetChop
        | world::chores::JobKind::TargetMine
        | world::chores::JobKind::TargetGather),
    ) = target_mode
    {
        if let Some(kind) = node_target_at(action, &nodes, cam, cam_tr, p) {
            hover_node.0 = Some(kind);
        }
    }
    if mouse.just_pressed(MouseButton::Left)
        && matches!(
            target_mode,
            Some(
                world::chores::JobKind::TargetChop
                    | world::chores::JobKind::TargetMine
                    | world::chores::JobKind::TargetGather
                    | world::chores::JobKind::TargetExplore
            )
        )
    {
        let target = match target_mode {
            Some(world::chores::JobKind::TargetExplore) => {
                ground_hit(cam, cam_tr, p).map(world::chores::JobKind::Explore)
            }
            Some(
                action @ (world::chores::JobKind::TargetChop
                | world::chores::JobKind::TargetMine
                | world::chores::JobKind::TargetGather),
            ) => node_target_at(action, &nodes, cam, cam_tr, p),
            _ => None,
        };
        if let Some(kind) = target {
            for ent in &sel.1 {
                commands.entity(*ent).insert(world::chores::Job {
                    kind,
                    prog: 0.0,
                    chop_started: false,
                });
            }
        }
        return;
    }
    let Some(w) = ground_hit(cam, cam_tr, p) else {
        return;
    };
    hud.hover = (0..world::N_PLOTS)
        .map(|i| (i, world::plot_pos(i).distance(w)))
        .filter(|(_, d)| *d < world::PLOT_R * 1.05)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i);
    if mouse.just_pressed(MouseButton::Left) {
        if let (Some(i), Some(kind)) = (hud.hover, hud.selected) {
            if net.role == net::Role::Client {
                if plots.slots[i].is_none() {
                    net.send(&format!("P {} {}", world::kind_code(kind), i));
                }
            } else if world::try_place(&mut s.game, &mut plots, kind, i) {
                cue.items.push(audio::Cue::Place);
            } else {
                cue.items.push(audio::Cue::Error);
            }
        }
    }
    if net.role != net::Role::Client
        && hud.selected.is_none()
        && mouse.just_pressed(MouseButton::Left)
    {
        // клик по жителю — выбрать; клик мимо — снять выбор
        let clicked = folks
            .iter()
            .map(|(e, tr, _)| (e, Vec2::new(tr.translation.x, tr.translation.z).distance(w)))
            .filter(|(_, d)| *d < 2.6)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(e, _)| e);
        if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
            if let Some(entity) = clicked {
                if let Some(index) = sel.1.iter().position(|selected| *selected == entity) {
                    sel.1.remove(index);
                } else {
                    sel.1.push(entity);
                }
                sel.0 = sel.1.first().copied();
            }
        } else {
            sel.replace(clicked.into_iter().collect());
        }
    }
    if net.role != net::Role::Client {
        if !sel.1.is_empty() {
            for (k, job) in [
                (KeyCode::KeyX, 0u8),
                (KeyCode::KeyC, 1),
                (KeyCode::KeyV, 2),
                (KeyCode::KeyG, 3),
                (KeyCode::KeyB, 4),
            ] {
                if keys.just_pressed(k) {
                    if job == 4 {
                        for ent in &sel.1 {
                            world::chores::release(&mut commands, *ent);
                        }
                        continue;
                    }
                    for ent in &sel.1 {
                        let Ok((_, tr, _)) = folks.get(*ent) else {
                            continue;
                        };
                        let here = Vec2::new(tr.translation.x, tr.translation.z);
                        if let Some(j) = world::chores::pick(&nodes, here, job, &mut rng) {
                            commands.entity(*ent).insert(j);
                        }
                    }
                }
            }
        }
    }
}

fn camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut hud: ResMut<Hud>,
    cine: Res<cine::Cine>,
    path: Res<CamPath>,
    mut cam: Query<&mut Transform, With<Camera3d>>,
) {
    let dt = time.delta_secs();
    if let Some(sh) = cine.current() {
        let focus = Vec3::new(sh.target.x, 2.5, sh.target.y);
        let yaw = sh.yaw + (cine.t * 0.42).sin() * 0.035;
        let pitch = (sh.pitch + (cine.t * 0.31).cos() * 0.012).clamp(0.12, 1.45);
        let off = Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        ) * sh.dist;
        if let Ok(mut tr) = cam.single_mut() {
            tr.translation = focus + off;
            tr.look_at(focus, Vec3::Y);
        }
        return;
    }
    if let Some((yaw, pitch, dist, target)) = path.sample(time.elapsed_secs()) {
        hud.yaw = yaw;
        hud.pitch = pitch;
        hud.dist = dist;
        hud.target = target;
    }
    let yaw = hud.yaw;
    let fwd = Vec3::new(-yaw.cos(), 0.0, -yaw.sin());
    let right = Vec3::new(yaw.sin(), 0.0, -yaw.cos());

    let mut d = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        d.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        d.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        d.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        d.y -= 1.0;
    }
    let mv = right * d.x + fwd * d.y;
    let k = 30.0 * (hud.dist / 96.0) * dt;
    hud.target += Vec2::new(mv.x, mv.z) * k;

    if mouse.pressed(MouseButton::Middle) {
        let k = hud.dist * 0.0017;
        let w = -right * motion.delta.x + fwd * motion.delta.y;
        hud.target += Vec2::new(w.x, w.z) * k;
    }
    if mouse.just_pressed(MouseButton::Right) {
        hud.rmb_travel = 0.0;
    }
    if mouse.pressed(MouseButton::Right) {
        hud.rmb_travel += motion.delta.length();
        hud.yaw -= motion.delta.x * 0.005;
        hud.pitch = (hud.pitch + motion.delta.y * 0.004).clamp(0.16, 1.42);
    }
    if mouse.just_released(MouseButton::Right) && hud.rmb_travel < 7.0 {
        hud.selected = None;
    }
    if scroll.delta.y != 0.0 {
        hud.dist = (hud.dist * (1.0 - scroll.delta.y * 0.09)).clamp(20.0, 250.0);
    }
    if keys.just_pressed(KeyCode::Home) {
        hud.yaw = -0.9;
        hud.pitch = 0.62;
        hud.dist = 78.0;
        hud.target = Vec2::ZERO;
    }
    hud.target = hud.target.clamp(Vec2::splat(-250.0), Vec2::splat(250.0));

    let (yaw, pitch, dist) = (hud.yaw, hud.pitch, hud.dist);
    let focus = Vec3::new(hud.target.x, 2.5, hud.target.y);
    let off = Vec3::new(
        yaw.cos() * pitch.cos(),
        pitch.sin(),
        yaw.sin() * pitch.cos(),
    ) * dist;
    if let Ok(mut tr) = cam.single_mut() {
        tr.translation = focus + off;
        tr.look_at(focus, Vec3::Y);
    }
}
