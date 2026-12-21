//! Интерфейс поверх мира (egui): лёгкие полупрозрачные карточки вместо тяжёлых панелей,
//! меню, обучение при первом входе и экран игры по сети.
use crate::net::{self, Net, Role};
use crate::world::{self, Kind, Plots};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use frostbound::i18n::{self, tr};
use frostbound::sim::{self, BLD_INFO, CAP, Cmd, Game, HEAT_BONUS, HEAT_NAMES, RES, UPGRADES, WIN_DAY};

use egui::{Align2, Color32, RichText};

const SHORT: [&str; 6] = ["Шахта", "Лесопилка", "Охотники", "Теплица", "Мастерская", "Медпункт"];
const RES_COL: [Color32; 4] = [
    Color32::from_rgb(160, 166, 182),
    Color32::from_rgb(204, 150, 98),
    Color32::from_rgb(128, 208, 128),
    Color32::from_rgb(130, 176, 228),
];
const ACCENT: Color32 = Color32::from_rgb(255, 190, 110);

#[derive(PartialEq)]
enum Action {
    None,
    Resume,
    NewGame,
    Tutorial,
    Menu,
    Host,
    Join,
    NetBack,
    Settings,
}

fn setup_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|st| {
        let v = &mut st.visuals;
        v.window_fill = Color32::from_rgba_unmultiplied(12, 18, 30, 214);
        v.panel_fill = v.window_fill;
        v.window_corner_radius = egui::CornerRadius::same(14);
        v.window_shadow = egui::Shadow::NONE;
        v.popup_shadow = egui::Shadow::NONE;
        v.window_stroke = egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 180, 220, 46));
        let r = egui::CornerRadius::same(8);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.noninteractive] {
            w.corner_radius = r;
        }
        v.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(70, 90, 124, 70);
        v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        v.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(100, 130, 176, 120);
        v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
        v.selection.bg_fill = Color32::from_rgb(216, 130, 60);
        st.spacing.item_spacing = egui::vec2(7.0, 5.0);
        st.spacing.button_padding = egui::vec2(9.0, 4.0);
        st.spacing.interact_size.y = 22.0;
    });
}

fn frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(12, 18, 30, 206))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(14, 9))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 180, 220, 40)))
}

/// Плавающая карточка; возвращает её прямоугольник.
fn card(ctx: &egui::Context, id: &str, anchor: Align2, off: [f32; 2], add: impl FnOnce(&mut egui::Ui)) -> egui::Rect {
    egui::Area::new(egui::Id::new(id))
        .anchor(anchor, off)
        .show(ctx, |ui| {
            frame().show(ui, add);
        })
        .response
        .rect
}

fn swatch(ui: &mut egui::Ui, col: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 3.0, col);
}

fn small(t: impl Into<String>) -> RichText {
    RichText::new(t.into()).size(12.5).color(Color32::from_rgb(168, 182, 204))
}

const AGES: [&str; 6] = ["Младенец", "Малыш", "Ребёнок", "Отрок", "Взрослый", "Старик"];

/// Карточка выбранного рабочего: возраст, текущий приказ и кнопки приказа.
fn worker(
    ctx: &egui::Context,
    sel: &Res<world::chores::Sel>,
    nodes: &Res<world::nodes::Nodes>,
    folks: &Query<(&Transform, &world::folk::Citizen)>,
    jobs: &Query<&world::chores::Job>,
    ec: &mut Commands,
    rng: &mut Rng,
    dx: f32,
) {
    let Some(e) = sel.0 else { return };
    let Ok((tfm, c)) = folks.get(e) else { return };
    let here = Vec2::new(tfm.translation.x, tfm.translation.z);
    let busy = match jobs.get(e) {
        Ok(j) => match j.kind {
            world::chores::JobKind::Chop(_) => tr("рубит дерево"),
            world::chores::JobKind::Mine(_) => tr("копает руду"),
            world::chores::JobKind::Explore(_) => tr("в разведке"),
        },
        Err(_) => tr("ждет приказа"),
    };
    let trees = nodes.nearest_tree(here, 320.0).is_some();
    let ores = nodes.nearest_ore(here, 320.0).is_some();
    card(ctx, "worker", Align2::LEFT_TOP, [dx, 268.0], |ui| {
        ui.set_max_width(260.0);
        ui.label(
            RichText::new(format!("{} · {}", tr(AGES[c.age.min(5)]), busy))
                .size(14.5)
                .color(ACCENT),
        );
        ui.horizontal(|ui| {
            ui.label(small(tr("Специальность:")));
            let spec = if c.spec == world::folk::NO_SPEC { tr("ещё не выбрал") } else { tr(world::folk::SPECS[(c.spec as usize).min(5)]) };
            ui.label(RichText::new(spec).strong().size(13.5));
        });
        if c.spec != world::folk::NO_SPEC {
            ui.horizontal(|ui| {
                ui.label(small(tr("Мастерство")));
                ui.add(
                    egui::ProgressBar::new(c.skill.clamp(0.0, 1.0))
                        .fill(Color32::from_rgb(216, 130, 60))
                        .desired_height(8.0)
                        .desired_width(120.0),
                );
                ui.label(small(format!("{:.0}%", c.skill * 100.0)));
            });
        }
        let hp = if c.sick { 0.35 } else if c.age >= 5 { 0.75 } else { 1.0 };
        ui.horizontal(|ui| {
            ui.label(small(tr("Здоровье")));
            let col = if hp < 0.5 { Color32::from_rgb(200, 84, 72) } else { Color32::from_rgb(86, 178, 106) };
            ui.add(egui::ProgressBar::new(hp).fill(col).desired_height(8.0).desired_width(120.0));
            ui.label(small(if c.sick { tr("болен") } else { tr("здоров") }));
        });
        ui.horizontal(|ui| {
            for (k, t, ok) in [
                (0u8, tr("Рубить"), trees),
                (1, tr("Копать"), ores),
                (2, tr("Разведка"), true),
            ] {
                let b = ui.add_enabled(ok, egui::Button::new(t));
                if b.clicked() {
                    if let Some(j) = world::chores::pick(nodes, here, k, rng) {
                        ec.entity(e).insert(j);
                    }
                }
            }
            if ui.button(tr("Отпустить")).clicked() {
                world::chores::release(ec, e);
            }
        });
        ui.label(small(tr("Специальность житель выбирает сам. Клик по жителю — выбрать, X/C/V/B — приказ.")));
    });
}

pub fn ui_system(
    mut contexts: EguiContexts,
    mut s: ResMut<Sess>,
    mut hud: ResMut<Hud>,
    plots: Res<Plots>,
    mut net: ResMut<Net>,
    mut init: Local<bool>,
    mut toast: Local<(String, f64)>,
    mut ec: Commands,
    sel: Res<world::chores::Sel>,
    nodes: Res<world::nodes::Nodes>,
    mut rng: ResMut<Rng>,
    folks: Query<(&Transform, &world::folk::Citizen)>,
    jobs: Query<&world::chores::Job>,
    asm: Res<world::Assembly>,
    mut cine: ResMut<crate::cine::Cine>,
    mut conf: ResMut<crate::settings::Settings>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    if !*init {
        *init = true;
        setup_style(&ctx);
    }
    let mut cmds = Vec::new();
    let mut speed = s.speed;
    let mut selected = hud.selected;
    let mut action = Action::None;
    let client = net.role == Role::Client;
    match hud.screen {
        Screen::Menu => {
            hud.free = ctx.viewport_rect();
            let can_continue = (s.game.ticks > 0 && s.game.state == sim::State::Play) || net.connected;
            menu(&ctx, &mut action, can_continue, &mut hud, &mut net);
            hud.over_ui = true;
        }
        Screen::Cine => {
            hud.free = ctx.viewport_rect();
            cine_overlay(&ctx, &cine);
            hud.over_ui = true;
        }
        Screen::Settings => {
            hud.free = ctx.viewport_rect();
            settings(&ctx, &mut hud, &mut conf);
            hud.over_ui = true;
        }
        Screen::Play => {
            hud.free = ctx.viewport_rect();
            if hud.clean {
                if hud.show_map {
                    map_panel(&ctx, &s.game, &mut cmds, &mut hud);
                }
                if hud.show_stats {
                    stats_card(&ctx, &s.game, &mut cmds);
                }
                if cine.playing {
                    cine_overlay(&ctx, &cine);
                }
                hud.over_ui = hud.show_map || hud.show_stats;
            } else {
            let rects = play(&ctx, &s.game, &mut hud, &plots, &mut cmds, &mut speed, &mut selected, &mut action, &net, &mut toast);
            hud.rects = rects;
            if !client {
                worker(&ctx, &sel, &nodes, &folks, &jobs, &mut ec, &mut rng, if hud.show_stats { 262.0 } else { 10.0 });
            }
            gathering(&ctx, &asm);
            tutorial(&ctx, &mut hud, &s.game, selected, &mut speed, &cmds);
            if cine.playing {
                cine_overlay(&ctx, &cine);
            }
            if hud.show_map {
                map_panel(&ctx, &s.game, &mut cmds, &mut hud);
            }
            hud.over_ui = ctx.is_pointer_over_egui() || hud.show_map;
            }
        }
    }
    for c in cmds {
        if client {
            net.send(&format!("C {}", c.encode()));
        } else {
            s.game.apply(c);
        }
    }
    if !client {
        s.speed = speed;
    }
    hud.selected = selected;
    match action {
        Action::NewGame | Action::Tutorial => {
            net.stop();
            s.game = sim::Game::new();
            s.speed = 1;
            s.acc = 0.0;
            hud.screen = Screen::Play;
            hud.selected = None;
            hud.did_auto = false;
            hud.tut_base = s.game.used();
            if action == Action::Tutorial || !hud.tut_seen {
                hud.tut = Some(0);
                hud.show_manage = true;
            }
            if action == Action::NewGame && conf.prologue {
                cine.play(crate::cine::intro(), true);
                hud.screen = Screen::Cine;
            }
        }
        Action::Resume => hud.screen = Screen::Play,
        Action::Menu => {
            hud.screen = Screen::Menu;
            hud.selected = None;
        }
        Action::Host => {
            s.game = sim::Game::new();
            s.speed = 1;
            s.acc = 0.0;
            hud.selected = None;
            hud.tut = None;
            net.host();
        }
        Action::Join => {
            let ip = hud.ip_input.clone();
            crate::save_last_ip(&ip);
            hud.tut = None;
            hud.selected = None;
            net.join(&ip);
        }
        Action::NetBack => {
            net.stop();
            hud.menu_net = false;
        }
        Action::Settings => {
            hud.settings_from = hud.screen;
            hud.copied = None;
            hud.screen = Screen::Settings;
        }
        Action::None => {}
    }
    Ok(())
}

fn big_button(ui: &mut egui::Ui, text: &str, primary: bool) -> bool {
    let mut b = egui::Button::new(RichText::new(text).size(18.0).color(Color32::WHITE)).min_size(egui::vec2(260.0, 36.0));
    if primary {
        b = b.fill(Color32::from_rgb(196, 112, 48));
    }
    ui.add(b).clicked()
}

/// Цвета по слотам — те же, что у колец курсоров на участках (`world::Art.peer`).
const PEER_COLORS: [Color32; net::SLOTS] = [
    Color32::from_rgb(255, 196, 92),
    Color32::from_rgb(120, 232, 152),
    Color32::from_rgb(108, 208, 255),
    Color32::from_rgb(214, 138, 255),
];

/// Список мест в лобби: кто в городе и каким цветом подсветят его курсор.
fn slots(ui: &mut egui::Ui, net: &Net) {
    for s in 0..net::SLOTS {
        let here = s == net.slot;
        let who = if s == 0 { tr("Хост").to_string() } else { format!("{} {}", tr("Игрок"), s) };
        let (dot, state) = if here {
            (PEER_COLORS[s], tr("это вы"))
        } else if net.peer(s).on {
            (PEER_COLORS[s], tr("в игре"))
        } else {
            (Color32::from_rgb(86, 96, 112), tr("свободно"))
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("●").size(14.0).color(dot));
            ui.label(RichText::new(format!("{who} · {}", state)).size(14.0).color(if here || net.peer(s).on { Color32::WHITE } else { Color32::from_rgb(150, 162, 178) }));
        });
    }
}

fn menu(ctx: &egui::Context, action: &mut Action, can_continue: bool, hud: &mut Hud, net: &mut Net) {
    egui::Area::new(egui::Id::new("menu")).anchor(Align2::LEFT_CENTER, [64.0, 0.0]).show(ctx, |ui| {
        frame().inner_margin(egui::Margin::symmetric(26, 22)).show(ui, |ui| {
            ui.set_width(290.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("FROSTBOUND").size(42.0).strong().color(Color32::from_rgb(226, 238, 255)));
                ui.label(RichText::new(tr("Последний генератор")).size(16.0).color(ACCENT));
                ui.add_space(6.0);
                ui.label(small(tr("Мир замёрз. Продержитесь 60 дней.")));
                ui.add_space(12.0);
                if !hud.menu_net {
                    if can_continue && big_button(ui, tr("Продолжить"), true) {
                        *action = Action::Resume;
                    }
                    if net.role == Role::Off {
                        if big_button(ui, if can_continue { tr("Новая игра") } else { tr("Начать игру") }, !can_continue) {
                            *action = Action::NewGame;
                        }
                        if big_button(ui, tr("Обучение"), false) {
                            *action = Action::Tutorial;
                        }
                    }
                    if big_button(ui, if net.active() { tr("Сетевая игра…") } else { tr("Игра по сети") }, false) {
                        hud.menu_net = true;
                    }
                    if big_button(ui, tr("Настройки"), false) {
                        *action = Action::Settings;
                    }
                    ui.add_space(10.0);
                    ui.label(small(tr("Правая кнопка — поворот · колесо — масштаб")));
                    ui.label(small(tr("Стрелки — сдвиг · Tab — управление · Пробел — пауза")));
                } else {
                    ui.label(RichText::new(tr("Игра по сети: до четырёх")).size(17.0).strong());
                    ui.label(small(tr("Вы вместе управляете одним городом.")));
                    ui.add_space(8.0);
                    match net.role {
                        Role::Off => {
                            if big_button(ui, tr("Создать игру"), true) {
                                *action = Action::Host;
                            }
                            ui.add_space(6.0);
                            ui.label(small(tr("или подключитесь к другу:")));
                            ui.add(egui::TextEdit::singleline(&mut hud.ip_input).hint_text(tr("IP друга, например 192.168.1.5")).desired_width(260.0));
                            if big_button(ui, tr("Подключиться"), false) && !hud.ip_input.trim().is_empty() {
                                *action = Action::Join;
                            }
                        }
                        Role::Host => {
                            ui.label(RichText::new(format!("{}:{}", net.local_ip, net::PORT)).size(22.0).strong().color(ACCENT));
                            ui.label(small(tr("Назовите этот адрес друзьям. Вы в одной сети Wi-Fi или LAN.")));
                            ui.add_space(8.0);
                            slots(ui, net);
                            ui.add_space(6.0);
                            ui.label(small(&net.status));
                        }
                        Role::Client => {
                            ui.label(small(&net.status));
                            ui.add_space(8.0);
                            slots(ui, net);
                        }
                    }
                    if net.role != Role::Off && !net.status.is_empty() && net.role == Role::Client {
                        ui.add_space(2.0);
                    }
                    ui.add_space(8.0);
                    if big_button(ui, if net.active() { tr("Отключиться") } else { tr("Назад") }, false) {
                        *action = Action::NetBack;
                    }
                    ui.add_space(6.0);
                    ui.label(small(tr("Если друг не подключается, разрешите игре доступ")));
                    ui.label(small(format!("в брандмауэре Windows (порт {}).", net::PORT)));
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for l in i18n::ALL {
                        if ui.selectable_label(i18n::get() == l, i18n::label(l)).clicked() {
                            i18n::set(l);
                            crate::save_lang(l);
                        }
                    }
                });
            });
        });
    });
}

const TABS: [&str; 5] = ["Игра", "Звук", "Экран", "Язык", "Соцсети"];

/// Ползунок настройки. Файл пишем, когда палец отпустили, а не каждый кадр перетаскивания.
fn row_slider(ui: &mut egui::Ui, label: &'static str, v: &mut f32, range: std::ops::RangeInclusive<f32>, pct: bool) -> bool {
    let mut s = egui::Slider::new(v, range).text(tr(label));
    if pct {
        s = s.custom_formatter(|x, _| format!("{:.0}%", x * 100.0));
    }
    ui.add(s).drag_stopped()
}

/// Галочка настройки: применяется в том же кадре, что и нажимается.
fn row_check(ui: &mut egui::Ui, label: &'static str, note: &'static str, v: &mut bool) -> bool {
    let clicked = ui.checkbox(v, tr(label)).clicked();
    ui.label(small(tr(note)));
    ui.add_space(2.0);
    clicked
}

/// Окно настроек: партия, звук, картинка, язык и страницы проекта.
fn settings(ctx: &egui::Context, hud: &mut Hud, conf: &mut crate::settings::Settings) {
    egui::Area::new(egui::Id::new("settings"))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            frame().inner_margin(egui::Margin::symmetric(28, 20)).show(ui, |ui| {
                ui.set_min_size(egui::vec2(520.0, 0.0));
                ui.spacing_mut().slider_width = 300.0;
                ui.label(RichText::new(tr("Настройки")).size(26.0).strong().color(Color32::from_rgb(226, 238, 255)));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for (i, t) in TABS.iter().enumerate() {
                        if ui.selectable_label(hud.settings_tab == i, tr(*t)).clicked() {
                            hud.settings_tab = i;
                            hud.copied = None;
                        }
                    }
                });
                ui.separator();
                let mut save = false;
                match hud.settings_tab {
                    0 => {
                        save |= row_check(ui, "Короткие наезды камеры", "Пара секунд на постройку, улучшение или открытие нового участка.", &mut conf.cutscenes);
                        save |= row_check(ui, "Пролог при новой игре", "Пять кадров о том, как город остался без тепла.", &mut conf.prologue);
                    }
                    1 => {
                        save |= row_slider(ui, "Общая громкость", &mut conf.master, 0.0..=1.0, true);
                        save |= row_slider(ui, "Музыка", &mut conf.music, 0.0..=1.0, true);
                        save |= row_slider(ui, "Эффекты", &mut conf.sfx, 0.0..=1.0, true);
                        ui.add_space(4.0);
                        ui.label(small(tr("Громкость применяется сразу, в том же кадре — перезапуск не нужен.")));
                    }
                    2 => {
                        save |= row_check(ui, "Полный экран", "Без рамок и заголовка окна — игра занимает весь монитор.", &mut conf.fullscreen);
                        save |= row_check(ui, "Вертикальная синхронизация", "Выключите, если не хватает кадров, — картинка может рваться.", &mut conf.vsync);
                        save |= row_slider(ui, "Свечение огня", &mut conf.glow, 0.0..=0.6, true);
                    }
                    3 => {
                        ui.horizontal(|ui| {
                            for l in i18n::ALL {
                                if ui.selectable_label(i18n::get() == l, i18n::label(l)).clicked() {
                                    i18n::set(l);
                                    crate::save_lang(l);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(small(tr("Интерфейс меняется сразу, выбор сохраняется между запусками.")));
                    }
                    _ => {
                        for (i, l) in crate::settings::LINKS.iter().enumerate() {
                            ui.add_space(3.0);
                            ui.label(RichText::new(tr(l.name)).size(16.0).strong().color(ACCENT));
                            ui.label(small(tr(l.note)));
                            ui.horizontal(|ui| {
                                if ui.button(tr("Открыть")).clicked() {
                                    crate::settings::open_url(l.url);
                                }
                                if ui.button(tr("Копировать")).clicked() {
                                    ctx.copy_text(l.url.to_string());
                                    hud.copied = Some(i);
                                }
                                if hud.copied == Some(i) {
                                    ui.label(RichText::new(tr("Ссылка скопирована")).size(12.5).color(Color32::from_rgb(140, 214, 150)));
                                }
                            });
                        }
                        ui.add_space(4.0);
                        ui.label(small(tr("Ссылки заданы в игре и ведут на страницы проекта.")));
                    }
                }
                if save {
                    conf.save();
                }
                ui.add_space(12.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(tr("Закрыть")).clicked() {
                        conf.save();
                        hud.copied = None;
                        hud.screen = hud.settings_from;
                    }
                    ui.label(small(tr("F1 или Esc — закрыть")));
                });
            });
        });
}

fn tcol(t: f64) -> Color32 {
    if t >= -10.0 {
        Color32::from_rgb(140, 220, 150)
    } else if t >= -25.0 {
        Color32::from_rgb(240, 214, 100)
    } else {
        Color32::from_rgb(244, 128, 120)
    }
}
fn afford(g: &Game, (wood, steel): (f64, f64)) -> bool {
    g.res[1] >= wood && g.res[3] >= steel
}
fn cost_txt((wood, steel): (f64, f64)) -> String {
    if steel > 0.0 { format!("{wood:.0} дер. + {steel:.0} ст.") } else { format!("{wood:.0} дер.") }
}
fn cost_short((wood, steel): (f64, f64)) -> String {
    if steel > 0.0 { format!("{wood:.0}{} {steel:.0}{}", tr("д"), tr("с")) } else { format!("{wood:.0}{}", tr("д")) }
}

#[allow(clippy::too_many_arguments)]
/// Плашка схода: повод и счёт голосов, пока народ на площади.
fn gathering(ctx: &egui::Context, asm: &world::Assembly) {
    if asm.until <= 0.0 {
        return;
    }
    let topic = tr(world::folk::TOPICS[(asm.topic as usize).min(world::folk::TOPICS.len() - 1)]);
    card(ctx, "assembly", Align2::CENTER_TOP, [0.0, 98.0], |ui| {
        ui.set_max_width(420.0);
        ui.label(RichText::new(format!("Сход · {topic}")).size(15.0).strong().color(ACCENT));
        if asm.voting {
            let all = (asm.yes + asm.no).max(1) as f32;
            ui.horizontal(|ui| {
                ui.label(small(format!("за {}", asm.yes)));
                ui.add(egui::ProgressBar::new(asm.yes as f32 / all).desired_width(150.0));
                ui.label(small(format!("против {}", asm.no)));
            });
        } else {
            ui.label(small(tr("народ собирается на площадь")));
        }
    });
}

// ---------- разведка и карта ----------
/// Раздел «База»: уровни и число построек, доходы и расходы, население, оборона.
fn stats_card(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>) {
    card(ctx, "stats", Align2::LEFT_TOP, [10.0, 250.0], |ui| {
        ui.set_width(238.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("База")).strong().color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(format!("защита {:.0}", g.defense())));
            });
        });
        ui.label(small(tr("Уровни построек")));
        for b in 0..6 {
            if g.count[b] == 0 {
                continue;
            }
            let lv = g.lvl[b];
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(SHORT[b])).size(12.5).color(Color32::from_rgb(214, 224, 240)));
                ui.label(small(format!("×{} · {} {}", g.count[b], tr("ур."), lv)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cost = g.lvl_cost(b);
                    let ok = lv < sim::MAX_LVL && afford(g, cost);
                    let tip = format!("Ур. {}: +10% к выработке · {}", lv + 1, cost_txt(cost));
                    if ui.add_enabled(ok, egui::Button::new("+").min_size(egui::vec2(22.0, 18.0))).on_hover_text(tip).clicked() {
                        cmds.push(Cmd::LevelUp(b));
                    }
                });
            });
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let nm = [tr("уголь"), tr("дерево"), tr("еда"), tr("еда"), tr("сталь")];
            for b in 0..5 {
                let w = g.work[b] as f64;
                if w > 0.0 {
                    ui.label(small(format!("{} +{:.1}/ч", nm[b], w * g.per_worker(b))));
                }
            }
        });
        ui.label(small(format!("{}: -{:.1} {} · {}: -{:.1}/{}", tr("Горит"), g.burn_per_hour(), tr("угля/ч"), tr("еда"), g.food_per_hour(), tr("ч"))));
        ui.separator();
        ui.label(small(format!("{} {:.0}: {} {:.0}, {} {:.0}", tr("Население"), g.total(), tr("больных"), g.sick, tr("погибло"), g.dead)));
        let cost = g.wall_cost();
        let ok = g.walls < 16 && afford(g, cost);
        let tip = format!("Частокол вокруг города: +2 к защите. Ближайший налёт: сила {:.0} против защиты {:.0}.", g.next_raid_force(), g.defense());
        if ui.add_enabled(ok, egui::Button::new(format!("Укрепить · {} ({}/16)", cost_short(cost), g.walls))).on_hover_text(tip).clicked() {
            cmds.push(Cmd::Wall);
        }
        ui.label(small(format!("{} {:.0} · {}: {}", tr("Налёт: сила"), g.next_raid_force(), tr("оружие мастерской"), g.arms)));
    });
}

/// Карточка разведки: отправить разведку и открыть карту.
fn scout_card(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>, hud: &mut Hud) {
    card(ctx, "scout", Align2::RIGHT_BOTTOM, [-10.0, -14.0], |ui| {
        ui.set_width(214.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Разведка")).strong().color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tr("Карта · M")).clicked() {
                    hud.show_map = true;
                }
            });
        });
        if g.exploring() {
            let p = (1.0 - g.exp_t / g.exp_dur.max(0.01)) as f32;
            ui.add(egui::ProgressBar::new(p.clamp(0.0, 1.0)).fill(Color32::from_rgb(130, 176, 228)).desired_height(8.0));
            let what = if g.exp_loc < 0 {
                tr("ищут новые места").to_string()
            } else {
                format!("идут в «{}»", sim::LOCS[(g.exp_loc as usize).min(sim::LOC_COUNT - 1)].name)
            };
            ui.label(small(format!("{}: {what}, {} {:.0} {}", tr("Отряд в пути"), tr("ещё"), g.exp_t.ceil(), tr("ч"))));
        } else {
            ui.label(small(format!("{}: {} / {}", tr("Открыто мест"), g.known_count(), sim::LOC_COUNT)));
            let can = g.res[2] >= sim::EXPLORE_FOOD && (g.known_count() as usize) < sim::LOC_COUNT;
            if ui.add_enabled(can, egui::Button::new(format!("Разведать неизвестное · {:.0} еды", sim::EXPLORE_FOOD))).clicked() {
                cmds.push(Cmd::Explore(-1));
            }
        }
        if g.arms > 0 {
            ui.label(small(format!("{}: {}", tr("Оружие мастерской"), g.arms)));
        }
    });
}

/// Цвет метки места на карте по его типу (см. sim::LOC_KINDS).
fn loc_color(kind: u8) -> Color32 {
    match kind {
        0 => Color32::from_rgb(130, 186, 236), // озеро
        1 => Color32::from_rgb(190, 194, 208), // рудник
        2 => Color32::from_rgb(110, 210, 200), // рыбное место
        3 => Color32::from_rgb(206, 162, 112), // стан
        4 => Color32::from_rgb(130, 196, 130), // бор
        5 => Color32::from_rgb(176, 146, 116), // пещера
        _ => Color32::from_rgb(228, 122, 98),  // подземелье
    }
}

/// Глобальная карта земель: город в центре, открытые места цветом, остальное серым со знаком вопроса.
fn map_panel(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>, hud: &mut Hud) {
    let size = egui::vec2(700.0, 560.0);
    egui::Area::new(egui::Id::new("map")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        frame().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Карта земель")).size(19.0).strong().color(ACCENT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("Закрыть · Esc")).clicked() {
                        hud.show_map = false;
                    }
                });
            });
            let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            let p = ui.painter_at(rect);
            let c = rect.center();
            let radius = (size.y * 0.5 - 8.0).min(size.x * 0.5 - 8.0);
            p.rect_filled(rect, 12.0, Color32::from_rgb(10, 16, 28));
            let rk = |d: f32| 26.0 + (d / 9.0) * (radius - 40.0);
            let at = |angle: f32, r: f32| c + egui::vec2(angle.cos(), -angle.sin()) * r;
            for k in 1..=4 {
                p.circle_stroke(c, rk(k as f32 * 9.0 / 4.0), egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 150, 190, 34)));
            }
            // сектора, где разведчиков ещё не было, — серые, со знаком вопроса
            let sectors = 12usize;
            let full = std::f32::consts::TAU;
            for s in 0..sectors {
                let a0 = full * s as f32 / sectors as f32;
                let a1 = full * (s + 1) as f32 / sectors as f32;
                let touched = (0..sim::LOC_COUNT).any(|i| {
                    let a = sim::LOCS[i].angle.rem_euclid(full);
                    g.loc_known(i) && a >= a0 && a < a1
                });
                if touched {
                    continue;
                }
                let mut pts: Vec<egui::Pos2> = vec![c];
                for j in 0..=12 {
                    pts.push(at(a0 + (a1 - a0) * j as f32 / 12.0, radius));
                }
                p.add(egui::Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(132, 138, 152, 24), egui::Stroke::NONE));
                let q = at((a0 + a1) * 0.5, radius * 0.66);
                p.text(q, Align2::CENTER_CENTER, "?", egui::FontId::proportional(40.0), Color32::from_rgba_unmultiplied(150, 158, 176, 54));
            }
            // город
            p.circle_filled(c, 6.0, Color32::from_rgb(255, 190, 110));
            p.circle_stroke(c, 10.0, egui::Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 190, 110, 150)));
            p.text(c + egui::vec2(14.0, 0.0), Align2::LEFT_CENTER, tr("Город"), egui::FontId::proportional(12.0), Color32::from_rgb(255, 214, 150));
            // места
            let mpos = resp.hover_pos();
            let mut hover: Option<usize> = None;
            for i in 0..sim::LOC_COUNT {
                let l = &sim::LOCS[i];
                let pos = at(l.angle, rk(l.dist));
                if let Some(m) = mpos {
                    if m.distance(pos) < 13.0 {
                        hover = Some(i);
                    }
                }
                if g.loc_known(i) {
                    let col = loc_color(l.kind);
                    p.circle_filled(pos, 6.0, col);
                    p.circle_stroke(pos, 6.0, egui::Stroke::new(1.2, Color32::from_rgb(8, 12, 20)));
                    if l.danger > 0 {
                        p.circle_filled(pos + egui::vec2(7.0, -6.0), 2.6, Color32::from_rgb(244, 128, 120));
                    }
                    p.text(pos + egui::vec2(0.0, 10.0), Align2::CENTER_TOP, tr(l.name), egui::FontId::proportional(10.5), Color32::from_rgb(196, 208, 226));
                } else {
                    p.circle_filled(pos, 9.0, Color32::from_rgb(72, 78, 92));
                    p.circle_stroke(pos, 9.0, egui::Stroke::new(1.0, Color32::from_rgb(108, 114, 130)));
                    p.text(pos, Align2::CENTER_CENTER, "?", egui::FontId::proportional(12.0), Color32::from_rgb(210, 216, 228));
                }
            }
            let msg = match hover {
                Some(i) if g.loc_known(i) => {
                    let l = &sim::LOCS[i];
                    format!(
                        "{} «{}» · {} · {:.1} км · добыча: уголь {:.0}, дерево {:.0}, еда {:.0}, сталь {:.0}. Клик — отправить отряд.",
                        tr(sim::LOC_KINDS[l.kind as usize]), tr(l.name), tr(sim::DANGER[l.danger as usize]), l.dist, l.loot[0], l.loot[1], l.loot[2], l.loot[3]
                    )
                }
                Some(_) => tr("Здесь ещё не ступала нога разведчика — отправьте разведку за кромку леса.").to_string(),
                None if g.exploring() => tr("Отряд в пути…").to_string(),
                None => tr("Клик по открытому месту — экспедиция. Неизвестные места серые, со знаком вопроса.").to_string(),
            };
            ui.label(small(msg));
            if resp.clicked() {
                if let Some(cur) = resp.interact_pointer_pos() {
                    let near = (0..sim::LOC_COUNT)
                        .map(|i| (i, at(sim::LOCS[i].angle, rk(sim::LOCS[i].dist)).distance(cur)))
                        .filter(|(_, d)| *d < 14.0)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(i, _)| i);
                    if let Some(i) = near {
                        if g.loc_known(i) && !g.exploring() {
                            cmds.push(Cmd::Explore(i as i32));
                        }
                    }
                }
            }
        });
    });
}

fn play(
    ctx: &egui::Context,
    g: &Game,
    hud: &mut Hud,
    plots: &Plots,
    cmds: &mut Vec<Cmd>,
    speed: &mut u32,
    selected: &mut Option<Kind>,
    action: &mut Action,
    net: &Net,
    toast: &mut (String, f64),
) -> [egui::Rect; 4] {
    let total = g.total();
    let client = net.role == Role::Client;
    let mut rects = [egui::Rect::NOTHING; 4];

    // --- верхняя капсула: время, температура, запасы, скорость ---
    rects[0] = card(ctx, "top", Align2::CENTER_TOP, [0.0, 8.0], |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} {}/{}", tr("День"), g.day(), WIN_DAY as u32)).strong());
            ui.label(small(format!("{:02}:00", (g.hour % 24.0) as u32)));
            ui.separator();
            ui.colored_label(tcol(g.t_out), format!("{:.0}°", g.t_out)).on_hover_text(tr("Температура снаружи"));
            ui.label(small("→"));
            ui.colored_label(tcol(g.t_in), format!("{:.0}°", g.t_in)).on_hover_text(tr("Температура в городе"));
            ui.separator();
            for i in 0..4 {
                swatch(ui, RES_COL[i]);
                ui.label(RichText::new(format!("{:.0}", g.res[i])).strong()).on_hover_text(tr(RES[i]));
                let per_h = match i {
                    0 => g.burn_per_hour(),
                    2 => g.food_per_hour(),
                    _ => 0.0,
                };
                if per_h > 0.0 {
                    let h = g.res[i] / per_h;
                    if h < 48.0 {
                        let col = if h < 12.0 { Color32::from_rgb(244, 120, 110) } else { Color32::from_rgb(240, 208, 100) };
                        ui.label(RichText::new(format!("{h:.0}ч")).size(12.5).color(col)).on_hover_text(tr("Запаса хватит примерно на столько часов"));
                    }
                }
                ui.add_space(4.0);
            }
            ui.separator();
            ui.add_enabled_ui(!client, |ui| {
                for (label, v) in [("II", 0u32), ("1×", 1), ("2×", 2), ("4×", 4)] {
                    if ui.selectable_label(*speed == v, label).clicked() {
                        *speed = v;
                    }
                }
            });
            ui.separator();
            if ui.selectable_label(hud.show_manage, tr("Управление")).on_hover_text("Tab").clicked() {
                hud.show_manage = !hud.show_manage;
            }
            if ui.selectable_label(hud.show_stats, tr("База")).on_hover_text(tr("Статистика базы и уровни построек · N")).clicked() {
                hud.show_stats = !hud.show_stats;
            }
            if ui.button(tr("Настройки")).on_hover_text("F1").clicked() {
                *action = Action::Settings;
            }
            if ui.button(tr("Меню")).clicked() {
                *action = Action::Menu;
            }
            if net.connected {
                ui.colored_label(Color32::LIGHT_GREEN, format!("● {}", net.players()))
                    .on_hover_text(tr("Игроков в этом городе"));
            }
        });
    });

    // --- слева: состояние города и генератор ---
    rects[1] = card(ctx, "city", Align2::LEFT_TOP, [10.0, 62.0], |ui| {
        ui.set_width(196.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{}: {:.0}", tr("Людей"), total)).strong());
            if g.sick >= 1.0 {
                ui.colored_label(Color32::from_rgb(190, 220, 120), format!("больных {:.0}", g.sick));
            }
        });
        let snow = crate::world::layer::depth_at(g.hour / 24.0);
        if snow > 0.05 {
            ui.label(small(format!("{} {:.0} {}", tr("Снег"), snow * 100.0, tr("см"))));
        }
        for (name, v, col) in [(tr("Надежда"), g.hope, Color32::from_rgb(86, 178, 106)), (tr("Недовольство"), g.disc, Color32::from_rgb(200, 84, 72))] {
            ui.horizontal(|ui| {
                ui.label(small(name));
                ui.add(egui::ProgressBar::new((v / 100.0) as f32).fill(col).desired_height(8.0).desired_width(ui.available_width()));
            });
        }
        let warn = if !g.lit {
            Some((tr("Генератор холоден: огонь не разведён"), Color32::from_rgb(244, 128, 120)))
        } else if g.starving {
            Some((tr("Голод: еда закончилась"), Color32::from_rgb(244, 128, 120)))
        } else if g.heat > 0 && !g.fuel_ok {
            Some((tr("Генератор встал: нет угля"), Color32::from_rgb(244, 128, 120)))
        } else {
            match g.cold_level() {
                1 => Some((tr("Холодно: растёт число больных"), Color32::from_rgb(240, 214, 100))),
                2 => Some((tr("Лютый мороз: люди гибнут"), Color32::from_rgb(244, 128, 120))),
                _ => None,
            }
        };
        if let Some((t, c)) = warn {
            ui.colored_label(c, RichText::new(t).size(13.0));
        }
        ui.add_space(2.0);
        if g.lit {
            ui.label(small(tr("Генератор")));
            ui.horizontal(|ui| {
                let names = [tr("Выкл"), tr("Обыч."), tr("Усил."), tr("Макс.")];
                for l in 0..4 {
                    let burn = sim::HEAT_BURN[l] * (0.5 + total / 90.0);
                    let tip = format!("{}: +{:.0}°C, {:.1} угля/ч", HEAT_NAMES[l], HEAT_BONUS[l], burn);
                    if ui.selectable_label(g.heat == l, names[l]).on_hover_text(tip).clicked() {
                        cmds.push(Cmd::Heat(l));
                    }
                }
            });
        } else {
            ui.label(small(tr("Огонь не разведён")));
            let can = g.can_ignite();
            let b = ui.add_enabled(
                can,
                egui::Button::new(RichText::new(format!("Развести огонь · {:.0} дер.", sim::IGNITE_WOOD)).strong())
                    .fill(Color32::from_rgb(196, 112, 48)),
            );
            if b.clicked() {
                cmds.push(Cmd::Ignite);
            }
            if !can {
                ui.label(small(format!("Нужно {:.0} дерева", sim::IGNITE_WOOD)));
            }
        }
    });

    // --- справа: рабочие, развитие, законы (по желанию) ---
    if hud.show_manage {
        rects[2] = card(ctx, "manage", Align2::RIGHT_TOP, [10.0, 62.0], |ui| {
            ui.set_width(250.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Рабочие: {} свободно", g.idle())).strong());
                if ui.button(tr("Авто")).on_hover_text(tr("Распределить рабочих автоматически")).clicked() {
                    cmds.push(Cmd::Auto);
                }
            });
            if g.up[1] {
                ui.label(small(tr("Диспетчерская раздаёт работу сама.")));
            }
            let out = [0usize, 1, 2, 2, 3];
            egui::Grid::new("workers").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                let shift = ui.input(|i| i.modifiers.shift);
                let step = if shift { 5 } else { 1 };
                for b in 0..6 {
                    if g.count[b] == 0 {
                        continue;
                    }
                    ui.label(format!("{} ×{}", tr(SHORT[b]), g.count[b]));
                    ui.label(small(format!("{}/{}", g.work[b], CAP * g.count[b])));
                    ui.horizontal(|ui| {
                        if ui.small_button("−").on_hover_text(tr("Shift — по 5")).clicked() {
                            cmds.push(Cmd::Assign(b, -step));
                        }
                        if ui.small_button("+").on_hover_text(tr("Shift — по 5")).clicked() {
                            cmds.push(Cmd::Assign(b, step));
                        }
                    });
                    if b < 5 {
                        ui.label(small(format!("{:+.1}/ч", g.work[b] as f64 * g.per_worker(b))));
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                    let _ = out[b.min(4)];
                }
            });
            ui.add_space(2.0);
            egui::CollapsingHeader::new(tr("Развитие")).default_open(false).show(ui, |ui| {
                let c = g.insul_cost();
                ui.horizontal(|ui| {
                    ui.label(format!("Утепление {}/8", g.insul));
                    if g.insul < 8 && ui.add_enabled(afford(g, c), egui::Button::new(cost_txt(c))).on_hover_text(tr("+4°C и новые участки на уровнях 1, 3, 5")).clicked() {
                        cmds.push(Cmd::Insulate);
                    }
                });
                for (i, (name, wood, steel)) in UPGRADES.iter().enumerate() {
                    if g.up[i] {
                        ui.colored_label(Color32::LIGHT_GREEN, format!("✔ {}", name.split(':').next().unwrap_or(name)));
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(name.split(':').next().unwrap_or(name));
                            if ui.add_enabled(afford(g, (*wood, *steel)), egui::Button::new(cost_txt((*wood, *steel)))).on_hover_text(*name).clicked() {
                                cmds.push(Cmd::Upgrade(i));
                            }
                        });
                    }
                }
            });
            egui::CollapsingHeader::new(tr("Законы")).default_open(false).show(ui, |ui| {
                let mut v = g.overtime;
                if ui.checkbox(&mut v, tr("Сверхурочные")).on_hover_text(tr("+25% выработки, больше болезней")).changed() {
                    cmds.push(Cmd::Overtime);
                }
                let mut v = g.soup;
                if ui.checkbox(&mut v, tr("Жидкая похлёбка")).on_hover_text(tr("Еды на 40% меньше уходит, падает настроение")).changed() {
                    cmds.push(Cmd::Soup);
                }
            });
        });
    }

    // --- снизу: постройки ---
    rects[3] = card(ctx, "build", Align2::CENTER_BOTTOM, [0.0, -10.0], |ui| {
        ui.horizontal(|ui| {
            let list = [
                (Kind::B(0), "Q"), (Kind::B(1), "W"), (Kind::B(2), "E"), (Kind::B(3), "R"),
                (Kind::B(4), "T"), (Kind::B(5), "Y"), (Kind::Chapel, "U"),
            ];
            let room = g.used() < g.capacity();
            for (k, key) in list {
                let cost = world::kind_cost(g, k);
                let ok = room && afford(g, cost) && !(k == Kind::Chapel && g.chapel >= 3);
                let [r, gr, b] = world::kind_rgb(k);
                let col = if ok { Color32::WHITE } else { Color32::from_rgb(130, 138, 152) };
                let name = world::kind_name(k);
                let short = match k {
                    Kind::B(i) => tr(SHORT[i]),
                    Kind::Chapel => tr("Часовня"),
                };
                let text = RichText::new(format!("{short}\n{}", cost_short(cost))).size(13.0).color(col);
                let resp = ui
                    .add(
                        egui::Button::new(text)
                            .selected(*selected == Some(k))
                            .stroke(egui::Stroke::new(1.6, Color32::from_rgb(r, gr, b)))
                            .min_size(egui::vec2(72.0, 40.0)),
                    );
                if resp.clicked() {
                    *selected = if *selected == Some(k) { None } else { Some(k) };
                }
                let tip = match k {
                    Kind::B(b) => format!("[{key}] {name}\n{}\nСтоимость: {}", BLD_INFO[b], cost_txt(cost)),
                    Kind::Chapel => format!("[{key}] {name}\nдаёт надежду\nСтоимость: {}", cost_txt(cost)),
                };
                resp.on_hover_text(tip);
            }
            ui.separator();
            ui.label(small(format!("{} {}/{}", tr("Участки"), g.used(), g.capacity())));
            if !room {
                ui.colored_label(Color32::from_rgb(240, 214, 100), tr("утеплите город"));
            }
        });
    });

    // --- разведка и карта (правый нижний угол) ---
    scout_card(ctx, g, cmds, hud);
    if hud.show_stats {
        stats_card(ctx, g, cmds);
    }

    // --- короткое сообщение о событии ---
    let now = ctx.input(|i| i.time);
    if let Some(last) = g.log.last() {
        if *last != toast.0 {
            *toast = (last.clone(), now);
        }
    }
    if now - toast.1 < 7.0 && !toast.0.is_empty() {
        let text = toast.0.split("] ").last().unwrap_or(&toast.0).to_string();
        card(ctx, "toast", Align2::LEFT_BOTTOM, [10.0, -92.0], |ui| {
            ui.set_max_width(320.0);
            ui.label(small(text));
        });
    }

    // --- баннер бури ---
    let (storm, d) = g.storm_info();
    if storm || d < 1.5 {
        let (txt, col) = if storm {
            (format!("БУРЯ · ещё {:.0} ч", d * 24.0), Color32::from_rgb(244, 128, 120))
        } else {
            (format!("Буря через {:.0} ч", d * 24.0), Color32::from_rgb(240, 214, 100))
        };
        card(ctx, "banner", Align2::CENTER_TOP, [0.0, 58.0], |ui| {
            ui.set_max_width(360.0);
            ui.label(RichText::new(txt).size(16.0).strong().color(col));
        });
    }

    // --- подсказка над участком (своя) ---
    if let (Some(i), Some(p)) = (hud.hover, ctx.input(|i| i.pointer.hover_pos())) {
        let ring = world::plot_ring(i);
        let text = if !world::ring_unlocked(g, ring) {
            format!("Участок закрыт: нужно утепление {} ур.", sim::RINGS[ring].1)
        } else {
            match plots.slots[i] {
                None => tr("Свободный участок").to_string(),
                Some(Kind::Chapel) => format!("Часовня ×{}: даёт надежду", g.chapel),
                Some(Kind::B(b)) => format!("{} ×{}\nРабочих {}/{}", sim::BLD[b], g.count[b], g.work[b], CAP * g.count[b]),
            }
        };
        egui::Area::new(egui::Id::new("tip")).fixed_pos(p + egui::vec2(16.0, 16.0)).interactable(false).order(egui::Order::Tooltip).show(ctx, |ui| {
            frame().inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.label(small(text));
            });
        });
    }

    // --- итог ---
    if g.state != sim::State::Play {
        egui::Area::new(egui::Id::new("result")).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            frame().inner_margin(egui::Margin::symmetric(30, 22)).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    match &g.state {
                        sim::State::Won => ui.label(RichText::new(format!("Буря позади. Выжили {:.0} человек.", total)).size(22.0).strong()),
                        sim::State::Lost(why) => ui.label(RichText::new(why.as_str()).size(22.0).strong().color(Color32::from_rgb(244, 128, 120))),
                        sim::State::Play => ui.label(""),
                    };
                    ui.label(small(format!("Дней: {} · погибло: {:.0}", g.day(), g.dead)));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if !client && ui.button(tr("Новая игра")).clicked() {
                            *action = Action::NewGame;
                        }
                        if ui.button(tr("В меню")).clicked() {
                            *action = Action::Menu;
                        }
                    });
                });
            });
        });
    }
    rects
}

// ---------- обучение ----------
/// (заголовок, текст, нужно ли действие игрока, что подсвечивать: 0 верх, 1 город, 2 управление, 3 постройки, 9 ничего)
const STEPS: [(&str, &str, bool, usize); 9] = [
    ("Добро пожаловать во Frostbound", "Мир замёрз, а ваш город держится на одном генераторе. Нужно продержаться 60 дней и пережить пять бурь. Покажу основы за минуту. Игра пока на паузе.", false, 9),
    ("Разожгите огонь", "Генератор холоден. Нажмите «Развести огонь» слева — это стоит дерева. Пока огня нет, в городе мороз.", true, 1),
    ("Тепло и запасы", "Сверху: день, температура снаружи и в городе, запасы угля, дерева, еды и стали. Когда уголь или еда подходят к концу, рядом появляются часы, на которые их хватит.", false, 0),
    ("Генератор", "Слева выбирается режим генератора. Чем он сильнее, тем теплее и тем больше уходит угля. Перед бурей повышайте режим заранее.", false, 1),
    ("Постройте здание", "Выберите здание внизу, например «Шахта» (клавиша Q). Шахта даёт уголь для генератора.", true, 3),
    ("Выберите участок", "Теперь кликните по светящемуся кругу рядом с генератором. Правая кнопка мыши отменяет выбор.", true, 9),
    ("Рабочие", "Здание работает только с людьми. Нажмите «Авто» в окне «Управление» (клавиша Tab): рабочие распределятся сами.", true, 2),
    ("Развитие", "В «Управлении» есть утепление: оно греет город и открывает новые участки. Копите дерево и сталь. Там же улучшения и законы.", false, 2),
    ("Камера и скорость", "Правая кнопка мыши — поворот, колесо — масштаб, стрелки — сдвиг. Пробел — пауза, 1/2/3 — скорость. Удачи!", false, 9),
];

fn tutorial(ctx: &egui::Context, hud: &mut Hud, g: &Game, selected: Option<Kind>, speed: &mut u32, cmds: &[Cmd]) {
    let Some(step) = hud.tut else { return };
    if cmds.iter().any(|c| matches!(c, Cmd::Auto)) {
        hud.did_auto = true;
    }
    if step <= 3 {
        *speed = 0;
    }
    let (title, text, wait, hl) = STEPS[step];
    let (title, text) = (tr(title), tr(text));
    let done = match step {
        1 => g.lit,
        4 => selected.is_some(),
        5 => g.used() > hud.tut_base,
        6 => hud.did_auto,
        _ => false,
    };
    let mut next = wait && done;
    let mut skip = false;

    if hl < 4 && hud.rects[hl] != egui::Rect::NOTHING {
        let a = 0.5 + 0.5 * (ctx.input(|i| i.time) as f32 * 4.0).sin();
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tut_hl"))).rect_stroke(
            hud.rects[hl].expand(5.0),
            16.0,
            egui::Stroke::new(2.5, Color32::from_rgba_unmultiplied(255, 190, 110, (110.0 + 140.0 * a) as u8)),
            egui::StrokeKind::Outside,
        );
    }
    card(ctx, "tutorial", Align2::CENTER_BOTTOM, [0.0, -86.0], |ui| {
        ui.set_width(400.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).size(17.0).strong().color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(format!("{}/{}", step + 1, STEPS.len())));
            });
        });
        ui.label(text);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if !wait {
                let last = step + 1 == STEPS.len();
                if ui.add(egui::Button::new(RichText::new(if last { tr("Начать игру") } else { tr("Далее") }).strong()).fill(Color32::from_rgb(196, 112, 48))).clicked() {
                    next = true;
                }
            } else {
                ui.label(small(tr("Выполните действие, чтобы продолжить…")));
            }
            if ui.button(tr("Пропустить обучение")).clicked() {
                skip = true;
            }
        });
    });
    if skip || (next && step + 1 == STEPS.len()) {
        hud.tut = None;
        hud.tut_seen = true;
        crate::mark_tutorial_seen();
        if *speed == 0 && step <= 3 {
            *speed = 1;
        }
    } else if next {
        hud.tut = Some(step + 1);
        if step + 1 == 4 {
            *speed = 1;
            hud.tut_base = g.used();
        }
    }
}

// ---------- катсцены ----------
/// Кинополосы, заголовок с подписью и точки-кадры поверх мира.
fn cine_overlay(ctx: &egui::Context, cine: &crate::cine::Cine) {
    let Some(sh) = cine.current() else { return };
    let vp = ctx.viewport_rect();
    let top = 52.0;
    let bot = 112.0;
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("cine_bars")));
    p.rect_filled(egui::Rect::from_min_size(vp.min, egui::vec2(vp.width(), top)), 0.0, Color32::BLACK);
    p.rect_filled(egui::Rect::from_min_size(egui::pos2(vp.min.x, vp.max.y - bot), egui::vec2(vp.width(), bot)), 0.0, Color32::BLACK);
    let a = (cine.t / 0.45).clamp(0.0, 1.0);
    let ta = (a * 255.0) as u8;
    let cx = vp.center().x;
    let lines = wrap(&sh.text, 86);
    let mut ty = vp.max.y - 26.0;
    for l in lines.iter().rev() {
        p.text(egui::pos2(cx, ty), Align2::CENTER_BOTTOM, l, egui::FontId::proportional(17.0), Color32::from_rgba_unmultiplied(198, 212, 234, ta));
        ty -= 22.0;
    }
    let title_pos = egui::pos2(cx, ty - 8.0);
    p.text(title_pos + egui::vec2(1.5, 1.5), Align2::CENTER_BOTTOM, &sh.title, egui::FontId::proportional(30.0), Color32::from_rgba_unmultiplied(0, 0, 0, (170.0 * a) as u8));
    p.text(title_pos, Align2::CENTER_BOTTOM, &sh.title, egui::FontId::proportional(30.0), Color32::from_rgba_unmultiplied(236, 242, 255, ta));
    let (i, n) = cine.progress();
    if n > 1 {
        for k in 0..n {
            let col = if k == i { ACCENT } else { Color32::from_rgba_unmultiplied(255, 255, 255, 70) };
            let x = vp.max.x - 24.0 - (n - 1 - k) as f32 * 14.0;
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, vp.min.y + 21.0), egui::vec2(10.0, 10.0)), 2.0, col);
        }
    }
    let hint = if cine.intro { tr("Пропустить · Esc") } else { tr("Esc — продолжить игру") };
    p.text(egui::pos2(vp.min.x + 24.0, vp.min.y + 26.0), Align2::LEFT_CENTER, hint, egui::FontId::proportional(13.0), Color32::from_rgba_unmultiplied(190, 204, 226, 170));
}

/// Перенос подписи по словам: длинные строки не влезают в кадр одной строкой.
fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split(' ') {
        if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > max {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
