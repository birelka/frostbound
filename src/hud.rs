//! Интерфейс поверх мира (egui): лёгкие полупрозрачные карточки вместо тяжёлых панелей,
//! меню, обучение при первом входе и экран игры по сети.
use crate::net::{self, Net, Role};
use crate::world::{self, Kind, Plots};
use crate::{Hud, Screen, Sess};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiContexts, egui};
use frostbound::i18n::{self, tr, trf};
use frostbound::sim::{
    self, BLD_INFO, CAP, Cmd, Game, HEAT_BONUS, HEAT_NAMES, RES, UPGRADES, WIN_DAY,
};

use egui::{Align2, Color32, RichText};

const SHORT: [&str; 6] = [
    "Шахта",
    "Лесопилка",
    "Охотники",
    "Теплица",
    "Мастерская",
    "Медпункт",
];
const RES_COL: [Color32; 5] = [
    Color32::from_rgb(160, 166, 182),
    Color32::from_rgb(204, 150, 98),
    Color32::from_rgb(128, 208, 128),
    Color32::from_rgb(130, 176, 228),
    Color32::from_rgb(176, 166, 150),
];
const ACCENT: Color32 = Color32::from_rgb(255, 190, 110);

fn focus_location(hud: &mut Hud, index: usize) {
    let location = &sim::LOCS[index];
    hud.target = world::locations::position(index);
    hud.yaw = location.angle + std::f32::consts::FRAC_PI_2;
    hud.pitch = 0.72;
    hud.dist = 34.0;
}

// --- токены интерфейса -----------------------------------------------------
// Сняты с фактических значений setup_style/frame/card, чтобы новая детализация
// не плодила свои константы. Старые литералы мигрируют по мере правки блоков.
// Поля Color32 скрыты, а from_rgba_unmultiplied не const — берём const-вариант.
const BG_CARD: Color32 = Color32::from_rgba_unmultiplied_const(12, 18, 30, 206);
const BG_MAP: Color32 = Color32::from_rgb(10, 16, 28);
const LINE_CARD: Color32 = Color32::from_rgba_unmultiplied_const(150, 180, 220, 40);
const TXT_BRIGHT: Color32 = Color32::from_rgb(226, 238, 255);
const TXT_SOFT: Color32 = Color32::from_rgb(176, 192, 216);
const TXT_FAINT: Color32 = Color32::from_rgb(150, 166, 190);
/// Красный тревоги: в файле встречались (244,128,120) и (244,120,110) — сведён к первому.
const STATE_BAD: Color32 = Color32::from_rgb(244, 128, 120);
const STATE_WARN: Color32 = Color32::from_rgb(240, 214, 100);
const STATE_GOOD: Color32 = Color32::from_rgb(86, 178, 106);
/// Тёмная тревожная красная: полоса недовольства и цены, которые не потянуть.
const STATE_DISCORD: Color32 = Color32::from_rgb(200, 84, 72);

const FONT_TINY: f32 = 9.5; // подписи на рисунках (кольцы километров)
const FONT_SM: f32 = 11.0; // легенда, всплывающие карточки
const FONT_MD: f32 = 12.5; // small() и обычные подписи
const FONT_LG: f32 = 14.5; // основной текст
const FONT_XL: f32 = 19.0; // заголовок панели
const HAIR: f32 = 1.0; // базовая обводка
const RULE: f32 = 1.4; // акцентная линия
const CHIP_R: f32 = 2.0; // плашки, иконки, полоски
const PANEL_R: f32 = 14.0; // радиус окна/карточки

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
    Quit,
}

fn setup_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|st| {
        let v = &mut st.visuals;
        v.window_fill = Color32::from_rgba_unmultiplied(12, 18, 30, 214);
        v.panel_fill = v.window_fill;
        v.window_corner_radius = egui::CornerRadius::same(14);
        v.window_shadow = egui::Shadow::NONE;
        v.popup_shadow = egui::Shadow::NONE;
        v.window_stroke =
            egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 180, 220, 46));
        let r = egui::CornerRadius::same(8);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.noninteractive,
        ] {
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
        .fill(BG_CARD)
        .corner_radius(PANEL_R)
        .inner_margin(egui::Margin::symmetric(14, 9))
        .stroke(egui::Stroke::new(HAIR, LINE_CARD))
}

/// Плавающая карточка; возвращает её прямоугольник.
fn card(
    ctx: &egui::Context,
    id: &str,
    anchor: Align2,
    off: [f32; 2],
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Rect {
    egui::Area::new(egui::Id::new(id))
        .anchor(anchor, off)
        .show(ctx, |ui| {
            frame().show(ui, add);
        })
        .response
        .rect
}

/// Шеврон сворачивания панели: клик оставляет только заголовок карточки.
/// Треугольник рисуется фигурами: в шрифтах egui нет знаков стрелок.
fn fold_btn(ui: &mut egui::Ui, folded: bool) -> egui::Response {
    let btn = ui.add(
        egui::Button::new("")
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::NONE)
            .min_size(egui::vec2(20.0, 18.0)),
    );
    let c = btn.rect.center();
    let s = 4.2;
    let pts = if folded {
        [
            egui::pos2(c.x - s * 0.55, c.y - s),
            egui::pos2(c.x - s * 0.55, c.y + s),
            egui::pos2(c.x + s * 0.85, c.y),
        ]
    } else {
        [
            egui::pos2(c.x - s, c.y - s * 0.55),
            egui::pos2(c.x + s, c.y - s * 0.55),
            egui::pos2(c.x, c.y + s * 0.85),
        ]
    };
    ui.painter().add(egui::Shape::convex_polygon(
        pts.to_vec(),
        TXT_SOFT,
        egui::Stroke::NONE,
    ));
    btn.on_hover_text(tr(if folded {
        "Развернуть панель"
    } else {
        "Свернуть панель"
    }))
}

/// Светлый тон того же ресурса — для грани/блика на значке.
const RES_HI: [Color32; 5] = [
    Color32::from_rgb(214, 220, 236),
    Color32::from_rgb(240, 192, 138),
    Color32::from_rgb(184, 242, 184),
    Color32::from_rgb(196, 230, 255),
    Color32::from_rgb(224, 214, 194),
];

const INK: Color32 = Color32::from_rgb(8, 12, 20);
const TRACK: Color32 = Color32::from_rgb(32, 40, 56);

/// Значок ресурса: цветная плашка не говорит, что это за припас, поэтому у каждого — свой силуэт.
fn res_icon(ui: &mut egui::Ui, i: usize) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    let p = ui.painter();
    let (x, y) = (r.min.x, r.min.y);
    let st = egui::Stroke::new(0.9, INK);
    let (col, hi) = (RES_COL[i], RES_HI[i]);
    let poly =
        |pts: Vec<egui::Pos2>, fill: Color32| p.add(egui::Shape::convex_polygon(pts, fill, st));
    let line =
        |a: egui::Pos2, b: egui::Pos2, w: f32| p.line_segment([a, b], egui::Stroke::new(w, INK));
    match i {
        0 => {
            // уголь: гранёный кусок со светлой верхней гранью
            poly(
                vec![
                    egui::pos2(x + 2.0, y + 6.4),
                    egui::pos2(x + 5.0, y + 1.6),
                    egui::pos2(x + 11.2, y + 3.2),
                    egui::pos2(x + 12.4, y + 9.2),
                    egui::pos2(x + 7.8, y + 12.6),
                    egui::pos2(x + 2.8, y + 11.0),
                ],
                col,
            );
            poly(
                vec![
                    egui::pos2(x + 5.0, y + 1.6),
                    egui::pos2(x + 11.2, y + 3.2),
                    egui::pos2(x + 8.6, y + 6.6),
                    egui::pos2(x + 4.2, y + 6.2),
                ],
                hi,
            );
        }
        1 => {
            // дерево: бревно с годовыми кольцами на торце
            let log = egui::Rect::from_min_max(
                egui::pos2(x + 1.2, y + 4.6),
                egui::pos2(x + 11.6, y + 9.8),
            );
            p.rect_filled(log, 2.2, col);
            p.rect_stroke(log, 2.2, st, egui::StrokeKind::Inside);
            line(
                egui::pos2(x + 3.0, y + 6.2),
                egui::pos2(x + 9.4, y + 6.2),
                0.7,
            );
            p.circle_filled(egui::pos2(x + 11.4, y + 7.2), 2.4, hi);
            p.circle_stroke(
                egui::pos2(x + 11.4, y + 7.2),
                2.4,
                egui::Stroke::new(0.8, INK),
            );
        }
        2 => {
            // еда: яблоко с плодоножкой и листом
            p.circle_filled(egui::pos2(x + 5.6, y + 8.8), 3.7, col);
            p.circle_filled(egui::pos2(x + 9.2, y + 8.8), 3.5, col);
            p.circle_filled(egui::pos2(x + 6.4, y + 7.0), 1.5, hi);
            line(
                egui::pos2(x + 7.3, y + 5.4),
                egui::pos2(x + 7.9, y + 2.4),
                1.1,
            );
            poly(
                vec![
                    egui::pos2(x + 8.1, y + 3.4),
                    egui::pos2(x + 12.4, y + 1.8),
                    egui::pos2(x + 11.2, y + 4.8),
                ],
                hi,
            );
        }
        3 => {
            // сталь: слиток с гранёной шапкой
            poly(
                vec![
                    egui::pos2(x + 1.6, y + 11.8),
                    egui::pos2(x + 12.4, y + 11.8),
                    egui::pos2(x + 10.2, y + 6.0),
                    egui::pos2(x + 3.8, y + 6.0),
                ],
                col,
            );
            poly(
                vec![
                    egui::pos2(x + 3.8, y + 6.0),
                    egui::pos2(x + 10.2, y + 6.0),
                    egui::pos2(x + 8.8, y + 2.6),
                    egui::pos2(x + 5.2, y + 2.6),
                ],
                hi,
            );
        }
        _ => {
            // камень: две неровные глыбы
            poly(
                vec![
                    egui::pos2(x + 1.6, y + 10.8),
                    egui::pos2(x + 3.2, y + 4.4),
                    egui::pos2(x + 7.0, y + 2.2),
                    egui::pos2(x + 12.2, y + 5.2),
                    egui::pos2(x + 11.0, y + 11.8),
                    egui::pos2(x + 5.0, y + 12.2),
                ],
                col,
            );
            poly(
                vec![
                    egui::pos2(x + 3.2, y + 4.4),
                    egui::pos2(x + 7.0, y + 2.2),
                    egui::pos2(x + 8.4, y + 6.8),
                    egui::pos2(x + 4.4, y + 8.2),
                ],
                hi,
            );
        }
    }
}

/// Одна цифра на экране итога: подпись сверху, значение крупно, плашка без теней.
fn end_stat(ui: &mut egui::Ui, label: &str, value: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(94.0, 42.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        r,
        CHIP_R * 2.0,
        Color32::from_rgba_unmultiplied(150, 180, 220, 16),
    );
    p.line_segment(
        [
            egui::pos2(r.min.x, r.max.y - 1.0),
            egui::pos2(r.max.x, r.max.y - 1.0),
        ],
        egui::Stroke::new(HAIR, LINE_CARD),
    );
    p.text(
        r.center() + egui::vec2(0.0, -9.0),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(FONT_SM),
        TXT_FAINT,
    );
    p.text(
        r.center() + egui::vec2(0.0, 8.0),
        Align2::CENTER_CENTER,
        value,
        egui::FontId::proportional(17.0),
        TXT_BRIGHT,
    );
}

/// Тяжесть записи журнала: беда краснеет, успех зеленеет. Ключевые слова русские, поэтому
/// тяжесть считается по шаблону записи, а не по переведённому тексту.
fn severity(s: &str) -> Color32 {
    const BAD_KW: [&str; 7] = [
        "бур",
        "погиб",
        "голод",
        "мороз",
        "сломал",
        "погас",
        "впустую",
    ];
    const OK_KW: [&str; 4] = ["постро", "вернул", "готово", "открыл"];
    let low = s.to_lowercase();
    if BAD_KW.iter().any(|k| low.contains(k)) {
        STATE_BAD
    } else if OK_KW.iter().any(|k| low.contains(k)) {
        STATE_GOOD
    } else {
        TXT_BRIGHT
    }
}

/// Полоска-заполнение с рисками по четвертям: запас видно без подписи предела.
fn meter(ui: &mut egui::Ui, w: f32, h: f32, frac: f32, col: Color32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, (h / 2.0).min(CHIP_R), TRACK);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.02 {
        let fill = egui::Rect::from_min_size(r.min, egui::vec2(r.width() * f, r.height()));
        p.rect_filled(fill, (h / 2.0).min(CHIP_R), col);
    }
    for q in 1..4 {
        let qx = r.min.x + r.width() * q as f32 / 4.0;
        p.line_segment(
            [egui::pos2(qx, r.min.y + 0.6), egui::pos2(qx, r.max.y - 0.6)],
            egui::Stroke::new(0.6, INK),
        );
    }
    resp
}

fn small(t: impl Into<String>) -> RichText {
    RichText::new(t.into())
        .size(12.5)
        .color(Color32::from_rgb(168, 182, 204))
}

const AGES: [&str; 6] = [
    "Младенец",
    "Малыш",
    "Ребёнок",
    "Отрок",
    "Взрослый",
    "Старик",
];

/// Карточка выбранного рабочего: возраст, текущий приказ и кнопки приказа.
fn worker(
    ctx: &egui::Context,
    sel: &Res<world::chores::Sel>,
    nodes: &Res<world::nodes::Nodes>,
    folks: &Query<(&Transform, &world::folk::Citizen)>,
    jobs: &Query<&world::chores::Job>,
    ec: &mut Commands,
    dx: f32,
) {
    let Some(e) = sel.0 else { return };
    let Ok((_, c)) = folks.get(e) else { return };
    let busy = match jobs.get(e) {
        Ok(j) => match j.kind {
            world::chores::JobKind::Chop(_) => tr("рубит дерево"),
            world::chores::JobKind::Mine(_) => tr("копает руду"),
            world::chores::JobKind::Gather(_) => tr("собирает ягоды"),
            world::chores::JobKind::Explore(_) => tr("в разведке"),
            world::chores::JobKind::TargetChop => tr("выбирает дерево"),
            world::chores::JobKind::TargetMine => tr("выбирает руду"),
            world::chores::JobKind::TargetGather => tr("выбирает ягоды"),
            world::chores::JobKind::TargetExplore => tr("выбирает точку"),
        },
        Err(_) => tr("ждет приказа"),
    };
    let selected = if sel.1.is_empty() {
        vec![e]
    } else {
        sel.1.clone()
    };
    let trees = selected.iter().any(|entity| {
        folks.get(*entity).ok().is_some_and(|(transform, _)| {
            nodes
                .nearest_tree(
                    Vec2::new(transform.translation.x, transform.translation.z),
                    320.0,
                )
                .is_some()
        })
    });
    let ores = selected.iter().any(|entity| {
        folks.get(*entity).ok().is_some_and(|(transform, _)| {
            nodes
                .nearest_ore(
                    Vec2::new(transform.translation.x, transform.translation.z),
                    320.0,
                )
                .is_some()
        })
    });
    let berries = !nodes.gatherables.is_empty();
    card(ctx, "worker", Align2::LEFT_TOP, [dx, 268.0], |ui| {
        ui.set_max_width(260.0);
        ui.label(
            RichText::new(format!("{} · {}", tr(AGES[c.age.min(5)]), busy))
                .size(14.5)
                .color(ACCENT),
        );
        if selected.len() > 1 {
            ui.label(small(trf(
                "Выбрана группа: {0} жителей",
                &[selected.len().to_string()],
            )));
        }
        ui.horizontal(|ui| {
            ui.label(small(tr("Специальность:")));
            let spec = if c.spec == world::folk::NO_SPEC {
                tr("ещё не выбрал")
            } else {
                tr(world::folk::SPECS[(c.spec as usize).min(5)])
            };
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
        let hp = if c.sick {
            0.35
        } else if c.age >= 5 {
            0.75
        } else {
            1.0
        };
        ui.horizontal(|ui| {
            ui.label(small(tr("Здоровье")));
            let col = if hp < 0.5 {
                Color32::from_rgb(200, 84, 72)
            } else {
                Color32::from_rgb(86, 178, 106)
            };
            ui.add(
                egui::ProgressBar::new(hp)
                    .fill(col)
                    .desired_height(8.0)
                    .desired_width(120.0),
            );
            ui.label(small(if c.sick {
                tr("болен")
            } else {
                tr("здоров")
            }));
        });
        ui.horizontal(|ui| {
            for (kind, text, enabled) in [
                (world::chores::JobKind::TargetChop, tr("Рубить"), trees),
                (world::chores::JobKind::TargetMine, tr("Копать"), ores),
                (
                    world::chores::JobKind::TargetGather,
                    tr("Собирать"),
                    berries,
                ),
                (world::chores::JobKind::TargetExplore, tr("Разведка"), true),
            ] {
                let b = ui.add_enabled(enabled, egui::Button::new(text));
                if b.clicked() {
                    for entity in &selected {
                        ec.entity(*entity).insert(world::chores::Job {
                            kind,
                            prog: 0.0,
                            chop_started: false,
                        });
                    }
                }
            }
            if ui.button(tr("Отпустить")).clicked() {
                for entity in &selected {
                    world::chores::release(ec, *entity);
                }
            }
        });
        if let Ok(j) = jobs.get(e) {
            let hint = match j.kind {
                world::chores::JobKind::TargetChop => Some("Кликните по дереву на карте"),
                world::chores::JobKind::TargetMine => Some("Кликните по руде на карте"),
                world::chores::JobKind::TargetGather => Some("Кликните по ягодному кусту"),
                world::chores::JobKind::TargetExplore => Some("Кликните по месту для разведки"),
                _ => None,
            };
            if let Some(hint) = hint {
                ui.label(small(tr(hint)));
            }
        }
        ui.label(small(tr(
            "Кликните по жителю, выберите действие и цель на карте. Esc отменяет выбор цели.",
        )));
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
            let can_continue =
                (s.game.ticks > 0 && s.game.state == sim::State::Play) || net.connected;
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
        Screen::Pause => {
            hud.free = ctx.viewport_rect();
            pause_menu(&ctx, &mut action);
            hud.over_ui = true;
        }
        Screen::Play => {
            hud.free = ctx.viewport_rect();
            if hud.clean {
                if hud.show_map {
                    map_panel(&ctx, &s.game, &mut cmds, &mut hud);
                }
                if hud.show_stats {
                    stats_card(&ctx, &s.game, &mut cmds, &mut hud);
                }
                if cine.playing {
                    cine_overlay(&ctx, &cine);
                }
                hud.over_ui = hud.show_map || hud.show_stats;
            } else {
                let rects = play(
                    &ctx,
                    &s.game,
                    &mut hud,
                    &plots,
                    &mut cmds,
                    &mut speed,
                    &mut selected,
                    &mut action,
                    &net,
                    &mut toast,
                );
                hud.rects = rects;
                if !client {
                    worker(
                        &ctx,
                        &sel,
                        &nodes,
                        &folks,
                        &jobs,
                        &mut ec,
                        if hud.show_stats { 262.0 } else { 10.0 },
                    );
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
        Action::Quit => {
            net.stop();
            hud.quit = true;
        }
        Action::None => {}
    }
    Ok(())
}

fn big_button(ui: &mut egui::Ui, text: &str, primary: bool) -> bool {
    let mut b = egui::Button::new(RichText::new(text).size(18.0).color(Color32::WHITE))
        .min_size(egui::vec2(260.0, 36.0));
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
        let who = if s == 0 {
            tr("Хост").to_string()
        } else {
            format!("{} {}", tr("Игрок"), s)
        };
        let (dot, state) = if here {
            (PEER_COLORS[s], tr("это вы"))
        } else if net.peer(s).on {
            (PEER_COLORS[s], tr("в игре"))
        } else {
            (Color32::from_rgb(86, 96, 112), tr("свободно"))
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("●").size(14.0).color(dot));
            ui.label(
                RichText::new(format!("{who} · {}", state))
                    .size(14.0)
                    .color(if here || net.peer(s).on {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(150, 162, 178)
                    }),
            );
        });
    }
}

/// Меню паузы: открывается по ESC. Мир уже замер — симуляция не идёт вне `Screen::Play`.
fn pause_menu(ctx: &egui::Context, action: &mut Action) {
    egui::Area::new(egui::Id::new("pause"))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            frame()
                .inner_margin(egui::Margin::symmetric(30, 24))
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(tr("Пауза"))
                                .size(30.0)
                                .strong()
                                .color(TXT_BRIGHT),
                        );
                        ui.add_space(10.0);
                        if big_button(ui, tr("Продолжить"), true) {
                            *action = Action::Resume;
                        }
                        if big_button(ui, tr("Настройки"), false) {
                            *action = Action::Settings;
                        }
                        if big_button(ui, tr("Выйти в меню"), false) {
                            *action = Action::Menu;
                        }
                        if big_button(ui, tr("Выйти из игры"), false) {
                            *action = Action::Quit;
                        }
                        ui.add_space(6.0);
                        ui.label(small(tr("Esc — продолжить")));
                    });
                });
        });
}

fn menu(
    ctx: &egui::Context,
    action: &mut Action,
    can_continue: bool,
    hud: &mut Hud,
    net: &mut Net,
) {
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
                    ui.label(small(trf("в брандмауэре Windows (порт {0}).", &[net::PORT.to_string()])));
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
fn row_slider(
    ui: &mut egui::Ui,
    label: &'static str,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    pct: bool,
) -> bool {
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
                        // Проверка идёт в обход правила «в меню и в настройках из меню
                        // интерфейс молчит»: иначе кнопка молчала бы ровно там, где её жмут.
                        let muted = conf.master <= 0.001;
                        if ui.add_enabled(!muted, egui::Button::new(tr("Проверить звук"))).clicked() {
                            hud.test_sound = hud.test_sound.wrapping_add(1);
                        }
                        ui.label(small(tr("Громкость применяется сразу, в том же кадре — перезапуск не нужен.")));
                        ui.label(small(if muted {
                            tr("Общая громкость на нуле — поднимите ползунок, иначе проверку не слышно.")
                        } else {
                            tr("Слышны оба удара — вывод работает. Тишина чаще всего значит, что система направила звук на другое устройство: проверьте динамик в настройках ОС.")
                        }));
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
    if steel > 0.0 {
        format!("{wood:.0} {} + {steel:.0} {}", tr("дер."), tr("ст."))
    } else {
        format!("{wood:.0} {}", tr("дер."))
    }
}
fn cost_short((wood, steel): (f64, f64)) -> String {
    if steel > 0.0 {
        format!("{wood:.0}{} {steel:.0}{}", tr("д"), tr("с"))
    } else {
        format!("{wood:.0}{}", tr("д"))
    }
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
        ui.label(
            RichText::new(trf("Сход · {0}", &[topic.to_string()]))
                .size(15.0)
                .strong()
                .color(ACCENT),
        );
        if asm.voting {
            let all = (asm.yes + asm.no).max(1) as f32;
            ui.horizontal(|ui| {
                ui.label(small(trf("за {0}", &[asm.yes.to_string()])));
                ui.add(egui::ProgressBar::new(asm.yes as f32 / all).desired_width(150.0));
                ui.label(small(trf("против {0}", &[asm.no.to_string()])));
            });
        } else {
            ui.label(small(tr("народ собирается на площадь")));
        }
    });
}

// ---------- разведка и карта ----------
/// Раздел «База»: уровни и число построек, доходы и расходы, население, оборона.
fn stats_card(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>, hud: &mut Hud) {
    card(ctx, "stats", Align2::LEFT_TOP, [10.0, 250.0], |ui| {
        ui.set_width(238.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("База")).strong().color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if fold_btn(ui, hud.fold_stats).clicked() {
                    hud.fold_stats = !hud.fold_stats;
                }
                ui.label(small(trf("защита {0}", &[format!("{:.0}", g.defense())])));
            });
        });
        if hud.fold_stats {
            return;
        }
        ui.label(small(tr("Уровни построек")));
        for b in 0..sim::BUILDING_TYPES {
            if g.level_count(b) == 0 {
                continue;
            }
            let lv = g.lvl[b];
            ui.horizontal(|ui| {
                let name = match b {
                    0..=5 => tr(SHORT[b]),
                    6 => tr("Часовня"),
                    7 => tr("Склад"),
                    _ => tr("Амбар"),
                };
                let count = g.level_count(b);
                ui.label(
                    RichText::new(name)
                        .size(12.5)
                        .color(Color32::from_rgb(214, 224, 240)),
                );
                ui.label(small(format!("×{} · {} {}", count, tr("ур."), lv)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cost = g.lvl_cost(b);
                    let ok = lv < sim::MAX_LVL && afford(g, cost);
                    let effect = if b < 6 {
                        trf(
                            "+15% к выработке за уровень · следующий ур. {0}",
                            &[(lv + 1).to_string()],
                        )
                    } else {
                        trf(
                            "улучшение интерьера и наружного вида · следующий ур. {0}",
                            &[(lv + 1).to_string()],
                        )
                    };
                    let tip = format!("{} · {}", effect, cost_txt(cost));
                    if ui
                        .add_enabled(ok, egui::Button::new("+").min_size(egui::vec2(22.0, 18.0)))
                        .on_hover_text(tip)
                        .clicked()
                    {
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
                    ui.label(small(format!(
                        "{} +{:.1}{}",
                        nm[b],
                        w * g.per_worker(b),
                        tr("/ч")
                    )));
                }
            }
        });
        ui.label(small(format!(
            "{}: -{:.1} {} · {}: -{:.1}/{}",
            tr("Горит"),
            g.burn_per_hour(),
            tr("угля/ч"),
            tr("еда"),
            g.food_per_hour(),
            tr("ч")
        )));
        ui.separator();
        ui.label(small(format!("{} {}: {} {:.0}, {} {:.0}", tr("Население"), hud.live_pop, tr("больных"), g.sick, tr("погибло"), g.dead)));
        let kids = hud.ages[0] + hud.ages[1] + hud.ages[2] + hud.ages[3];
        ui.label(small(format!(
            "{} {} · {} {} · {} {}",
            tr("дети"), kids,
            tr("взрослые"), hud.ages[4],
            tr("старики"), hud.ages[5]
        )));
        ui.label(small(format!(
            "{} {} · {} {}",
            tr("работают"), hud.work_live,
            tr("свободны"), hud.live_pop.saturating_sub(hud.sick_live + hud.work_live)
        )));
        ui.label(small(format!("{}: {}/8", tr("Пасхалки"), hud.eggs)));
        ui.separator();
        ui.label(small(tr("Верстак: технологии")));
        for i in 0..3 {
            let name = tr(["Оружейное дело", "Инструменты", "Архитектура"][i]);
            if g.tech[i] {
                ui.label(small(format!("{} · {}", name, tr("Изучено"))));
                continue;
            }
            let prereq = g.tech_prereq(i);
            let cost = g.tech_cost(i);
            let effect = tr([
                "+35% скорость ковки оружия",
                "+15% к работе инструментами",
                "-25% стоимость апгрейда зданий",
            ][i]);
            let ok = prereq && afford(g, cost);
            let label = if prereq {
                trf("Изучить {0} · {1}", &[name.to_string(), cost_short(cost)])
            } else {
                tr("Нужна предыдущая технология").to_string()
            };
            if ui
                .add_enabled(
                    ok,
                    egui::Button::new(label).min_size(egui::vec2(168.0, 18.0)),
                )
                .on_hover_text(effect)
                .clicked()
            {
                cmds.push(Cmd::Tech(i));
            }
        }
        let cost = g.wall_cost();
        let ok = g.walls < 16 && afford(g, cost);
        let tip = trf(
            "Ограждение вокруг города: +{0} к защите за каждое укрепление при уровне стены {1} из 5. Ближайший налёт: сила {2} против защиты {3}.",
            &[
                format!("{}", 1 + g.wall_lvl),
                g.wall_lvl.to_string(),
                format!("{:.0}", g.next_raid_force()),
                format!("{:.0}", g.defense()),
            ],
        );
        if ui
            .add_enabled(
                ok,
                egui::Button::new(trf(
                    "Укрепить · {0} ({1}/16)",
                    &[cost_short(cost), g.walls.to_string()],
                )),
            )
            .on_hover_text(tip)
            .clicked()
        {
            cmds.push(Cmd::Wall);
        }
        let wup = g.wall_up_cost();
        let wup_ok = g.walls > 0 && g.wall_lvl < 5 && afford(g, wup);
        let wup_tip = trf(
            "Уровень стены: частокол, укреплённый частокол, каменная стена, башни, ворота. С уровнем каждое укрепление защищает сильнее.",
            &[],
        );
        if ui
            .add_enabled(
                wup_ok,
                egui::Button::new(trf(
                    "Улучшить стену · {0} (ур. {1}/5)",
                    &[cost_short(wup), g.wall_lvl.to_string()],
                )),
            )
            .on_hover_text(wup_tip)
            .clicked()
        {
            cmds.push(Cmd::WallUp);
        }
        let fired = g.fires.iter().filter(|f| **f).count();
        let fok = fired < sim::FIRE_SLOTS && afford(g, sim::FIRE_COST);
        let ftip = trf(
            "Костёр в кольце вокруг генератора. Соседние костры стакаются: цепочка из трёх костров даёт лагерь и открывает новое кольцо городских участков. Тепло: +{0}°C за костёр в цепочке (не больше четырёх).",
            &[format!("{:.1}", sim::FIRE_WARM)],
        );
        if ui
            .add_enabled(
                fok,
                egui::Button::new(trf(
                    "Костёр · {0} ({1}/{2})",
                    &[
                        cost_short(sim::FIRE_COST),
                        fired.to_string(),
                        sim::FIRE_SLOTS.to_string(),
                    ],
                )),
            )
            .on_hover_text(ftip)
            .clicked()
        {
            cmds.push(Cmd::Fire);
        }
        ui.label(small(format!(
            "{} {:.0} · {}: {}",
            tr("Налёт: сила"),
            g.next_raid_force(),
            tr("оружие мастерской"),
            g.arms
        )));
    });
}

/// Карточка разведки: отправить разведку и открыть карту.
fn scout_card(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>, hud: &mut Hud) {
    card(ctx, "scout", Align2::RIGHT_BOTTOM, [-10.0, -14.0], |ui| {
        ui.set_width(214.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Разведка")).strong().color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if fold_btn(ui, hud.fold_scout).clicked() {
                    hud.fold_scout = !hud.fold_scout;
                }
                if ui.button(tr("Карта · M")).clicked() {
                    hud.show_map = true;
                }
            });
        });
        if hud.fold_scout {
            return;
        }
        if g.exploring() {
            let p = (1.0 - g.exp_t / g.exp_dur.max(0.01)) as f32;
            ui.add(
                egui::ProgressBar::new(p.clamp(0.0, 1.0))
                    .fill(Color32::from_rgb(130, 176, 228))
                    .desired_height(8.0),
            );
            let what = if g.exp_loc < 0 {
                tr("ищут новые места").to_string()
            } else {
                trf(
                    "идут в «{0}»",
                    &[
                        tr(sim::LOCS[(g.exp_loc as usize).min(sim::LOC_COUNT - 1)].name)
                            .to_string(),
                    ],
                )
            };
            ui.label(small(format!(
                "{}: {what}, {} {:.0} {}",
                tr("Отряд в пути"),
                tr("ещё"),
                g.exp_t.ceil(),
                tr("ч")
            )));
        } else {
            ui.label(small(format!(
                "{}: {} / {}",
                tr("Открыто мест"),
                g.known_count(),
                sim::LOC_COUNT
            )));
            let can = g.res[2] >= sim::EXPLORE_FOOD && (g.known_count() as usize) < sim::LOC_COUNT;
            if ui
                .add_enabled(
                    can,
                    egui::Button::new(trf(
                        "Разведать неизвестное · {0} еды",
                        &[format!("{:.0}", sim::EXPLORE_FOOD)],
                    )),
                )
                .clicked()
            {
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
/// Стороны света на розе ветров: в кириллических локалях свои сокращения, в латинице — N/E/S/W.
fn compass() -> [&'static str; 4] {
    match i18n::get() {
        i18n::Lang::En => ["N", "E", "S", "W"],
        i18n::Lang::De => ["N", "O", "S", "W"],
        i18n::Lang::Uk => ["Пн", "Сх", "Пд", "Зх"],
        _ => ["С", "В", "Ю", "З"],
    }
}

/// Детерминированный шум подложки карты: один и тот же узор каждый кадр.
fn map_n(a: i32, b: i32) -> f32 {
    let mut x = (a as u32).wrapping_mul(0x9E37_79B9) ^ (b as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x27D4_EB4F);
    x ^= x >> 12;
    x as f32 / u32::MAX as f32
}

fn tri(p: &egui::Painter, pts: [egui::Pos2; 3], col: Color32) {
    p.add(egui::Shape::convex_polygon(
        pts.to_vec(),
        col,
        egui::Stroke::NONE,
    ));
}

/// Значок места: у каждого типа свой силуэт, чтобы карту читали без подписей.
fn loc_glyph(p: &egui::Painter, at: egui::Pos2, kind: u8, col: Color32) {
    let ink = Color32::from_rgb(8, 13, 23);
    let st = egui::Stroke::new(1.15, ink);
    p.circle_filled(at, 7.4, col);
    p.circle_stroke(
        at,
        7.4,
        egui::Stroke::new(1.1, Color32::from_rgb(8, 12, 20)),
    );
    match kind {
        0 => {
            // вода: две волны
            for k in [-1.0f32, 1.0] {
                let y = at.y + k * 1.9;
                p.line_segment(
                    [
                        egui::pos2(at.x - 4.4, y + 1.0),
                        egui::pos2(at.x - 1.5, y - 1.0),
                    ],
                    st,
                );
                p.line_segment(
                    [
                        egui::pos2(at.x - 1.5, y - 1.0),
                        egui::pos2(at.x + 1.5, y + 1.0),
                    ],
                    st,
                );
                p.line_segment(
                    [
                        egui::pos2(at.x + 1.5, y + 1.0),
                        egui::pos2(at.x + 4.4, y - 1.0),
                    ],
                    st,
                );
            }
        }
        1 => {
            // рудник: гора с выработкой
            tri(
                p,
                [
                    egui::pos2(at.x - 4.6, at.y + 3.6),
                    egui::pos2(at.x, at.y - 4.4),
                    egui::pos2(at.x + 4.6, at.y + 3.6),
                ],
                ink,
            );
            tri(
                p,
                [
                    egui::pos2(at.x - 1.2, at.y + 3.6),
                    egui::pos2(at.x + 0.4, at.y - 0.6),
                    egui::pos2(at.x + 2.4, at.y + 3.6),
                ],
                col,
            );
        }
        2 => {
            // рыба: тело и хвост
            p.circle_filled(at + egui::vec2(-1.2, 0.0), 2.9, ink);
            tri(
                p,
                [
                    egui::pos2(at.x + 1.4, at.y),
                    egui::pos2(at.x + 5.0, at.y - 2.8),
                    egui::pos2(at.x + 5.0, at.y + 2.8),
                ],
                ink,
            );
        }
        3 => {
            // стан: шатёр с входом
            tri(
                p,
                [
                    egui::pos2(at.x - 4.8, at.y + 3.8),
                    egui::pos2(at.x, at.y - 4.6),
                    egui::pos2(at.x + 4.8, at.y + 3.8),
                ],
                ink,
            );
            tri(
                p,
                [
                    egui::pos2(at.x - 1.1, at.y + 3.8),
                    egui::pos2(at.x, at.y - 0.4),
                    egui::pos2(at.x + 1.1, at.y + 3.8),
                ],
                col,
            );
        }
        4 => {
            // бор: ёлка в три яруса
            for (k, w) in [4.6f32, 3.4, 2.2].iter().enumerate() {
                let y = at.y + 3.4 - k as f32 * 2.6;
                tri(
                    p,
                    [
                        egui::pos2(at.x - w, y),
                        egui::pos2(at.x, y - 3.4),
                        egui::pos2(at.x + w, y),
                    ],
                    ink,
                );
            }
        }
        5 => {
            // пещера: арка входа
            p.circle_filled(at + egui::vec2(0.0, 1.2), 3.6, ink);
            p.rect_filled(
                egui::Rect::from_min_size(egui::pos2(at.x - 3.6, at.y + 1.2), egui::vec2(7.2, 3.4)),
                0.0,
                col,
            );
            p.line_segment(
                [
                    egui::pos2(at.x - 4.8, at.y + 4.6),
                    egui::pos2(at.x + 4.8, at.y + 4.6),
                ],
                st,
            );
        }
        _ => {
            // подземелье: череп
            p.circle_filled(at + egui::vec2(0.0, -1.2), 3.2, ink);
            p.rect_filled(
                egui::Rect::from_min_size(egui::pos2(at.x - 2.0, at.y + 1.2), egui::vec2(4.0, 2.6)),
                1.0,
                ink,
            );
            p.circle_filled(at + egui::vec2(-1.3, -1.6), 1.0, col);
            p.circle_filled(at + egui::vec2(1.3, -1.6), 1.0, col);
        }
    }
}

/// Пунктирная тропа от города к месту.
fn trail(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2, col: Color32) {
    let d = b - a;
    let len = d.length();
    if len < 1.0 {
        return;
    }
    let u = d / len;
    let step = 9.0;
    let mut t = 5.0;
    while t < len - 4.0 {
        p.line_segment(
            [a + u * t, a + u * (t + 4.2).min(len - 4.0)],
            egui::Stroke::new(1.1, col),
        );
        t += step;
    }
}

fn map_panel(ctx: &egui::Context, g: &Game, cmds: &mut Vec<Cmd>, hud: &mut Hud) {
    let size = egui::vec2(724.0, 512.0);
    let time = ctx.input(|i| i.time as f32);
    egui::Area::new(egui::Id::new("map")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        frame().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Карта земель")).size(19.0).strong().color(ACCENT));
                if ui
                    .selectable_label(hud.all_locations, tr("Осмотр всех локаций"))
                    .clicked()
                {
                    hud.all_locations = !hud.all_locations;
                }
                if hud.all_locations {
                    ui.menu_button(tr("Перейти к локации"), |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(380.0)
                            .show(ui, |ui| {
                                for (index, location) in sim::LOCS.iter().enumerate() {
                                    if ui.button(tr(location.name)).clicked() {
                                        focus_location(hud, index);
                                        hud.show_map = false;
                                    }
                                }
                            });
                    });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("Закрыть · Esc")).clicked() {
                        hud.show_map = false;
                    }
                });
            });
            let all_locations = hud.all_locations;
            let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, PANEL_R, BG_MAP);
            // легенда идёт отдельной колонкой слева, поэтому круг сдвинут вправо и подогнан под обе оси
            let col_w = 152.0f32;
            let radius = ((size.y - 26.0) * 0.5).min((size.x - col_w - 20.0) * 0.5);
            let c = egui::pos2(rect.min.x + col_w + radius + 6.0, rect.center().y);
            let rk = |d: f32| 30.0 + (d / 9.0) * (radius - 46.0);
            let at = |angle: f32, r: f32| c + egui::vec2(angle.cos(), -angle.sin()) * r;
            // экранная ось Y смотрит вниз, а углы мест заданы в математической: разворачиваем обратно
            let ang = |q: egui::Pos2| -(q - c).angle();
            // ---------- подложка: чертёжная сетка, рельеф, лес и озёра ----------
            let grid = egui::Stroke::new(0.6, Color32::from_rgba_unmultiplied(120, 150, 190, 16));
            let mut k = 0i32;
            while (c.x - radius) + k as f32 * 22.0 < c.x + radius {
                let x = (c.x - radius) + k as f32 * 22.0;
                p.line_segment([egui::pos2(x, c.y - radius), egui::pos2(x, c.y + radius)], grid);
                let y = (c.y - radius) + k as f32 * 22.0;
                p.line_segment([egui::pos2(c.x - radius, y), egui::pos2(c.x + radius, y)], grid);
                k += 1;
            }
            // сектор неизвестен, если в нём не бывали: рельеф проступает только там, где ходили разведчики
            let full = std::f32::consts::TAU;
            let sectors = 12usize;
            let known_sector = |a: f32| -> bool {
                let s = (a.rem_euclid(full) / full * sectors as f32) as usize % sectors;
                (0..sim::LOC_COUNT).any(|i| {
                    let ai = sim::LOCS[i].angle.rem_euclid(full);
                    let si = (ai / full * sectors as f32) as usize % sectors;
                    (all_locations || g.loc_known(i)) && si == s
                })
            };
            // горные хребты: три луча-ломаных, от города к краю
            for h in 0..3 {
                let base = full * h as f32 / 3.0 + 0.6;
                let mut pts: Vec<egui::Pos2> = Vec::new();
                for j in 0..7 {
                    let t = j as f32 / 6.0;
                    let a = base + (map_n(h, j) - 0.5) * 0.5;
                    pts.push(at(a, 40.0 + t * (radius - 52.0)));
                }
                for w in pts.windows(2) {
                    if known_sector(ang(w[0])) {
                        p.line_segment([w[0], w[1]], egui::Stroke::new(1.4, Color32::from_rgba_unmultiplied(96, 116, 150, 120)));
                    }
                }
                for (j, q) in pts.iter().enumerate().skip(1) {
                    if known_sector(ang(*q)) {
                        let u = (*q - pts[j - 1]).normalized();
                        let n = egui::vec2(-u.y, u.x);
                        tri(&p, [*q - u * 4.0 + n * 2.4, *q + u * 4.0 + n * 2.4, *q - n * 4.2], Color32::from_rgba_unmultiplied(150, 170, 204, 150));
                    }
                }
            }
            // озёра: пятна воды в секторе рыбных мест и озёр
            for i in (0..sim::LOC_COUNT).step_by(3) {
                let l = &sim::LOCS[i];
                if l.kind != 0 && l.kind != 2 {
                    continue;
                }
                if !all_locations && !g.loc_known(i) {
                    continue;
                }
                let q = at(l.angle, rk(l.dist));
                for o in 0..3 {
                    let off = egui::vec2(map_n(i as i32, o) - 0.5, map_n(o, i as i32) - 0.5) * 16.0;
                    p.circle_filled(q + off, 6.0 + map_n(i as i32, o + 4) * 7.0, Color32::from_rgba_unmultiplied(58, 104, 156, 96));
                }
            }
            // лес: мелкие треугольники, гуще у города
            for t in 0..190 {
                let a = map_n(t, 3) * full;
                let r = 46.0 + map_n(t, 11) * (radius - 62.0);
                if !known_sector(a) {
                    continue;
                }
                let near = 1.0 - ((r - 46.0) / (radius - 62.0)).min(1.0);
                if map_n(t, 17) > 0.34 + near * 0.5 {
                    continue;
                }
                let q = at(a, r);
                let s = 2.0 + map_n(t, 5) * 1.6;
                tri(&p, [egui::pos2(q.x - s, q.y + s), egui::pos2(q.x, q.y - s * 1.6), egui::pos2(q.x + s, q.y + s)],
                    Color32::from_rgba_unmultiplied(74, 122, 108, (70.0 + near * 90.0) as u8));
            }
            // ---------- круг города и километраж ----------
            let unit = tr("км");
            for k in 1..=4 {
                let r = rk(k as f32 * 9.0 / 4.0);
                p.circle_stroke(c, r, egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 150, 190, 34)));
                p.text(at(3.0 * std::f32::consts::FRAC_PI_4, r), Align2::CENTER_BOTTOM,
                    format!("{} {}", k * 2, unit),
                    egui::FontId::proportional(FONT_TINY), Color32::from_rgba_unmultiplied(150, 170, 200, 130));
            }
            // роза ветров
            for k in 0..24 {
                let a = full * k as f32 / 24.0;
                let big = k % 6 == 0;
                let r0 = radius - if big { 12.0 } else { 6.0 };
                p.line_segment([at(a, r0), at(a, radius - 1.0)],
                    egui::Stroke::new(if big { 1.4 } else { 0.8 }, Color32::from_rgba_unmultiplied(150, 175, 210, if big { 150 } else { 70 })));
            }
            for (i, lbl) in compass().into_iter().enumerate() {
                let a = std::f32::consts::FRAC_PI_2 - i as f32 * std::f32::consts::FRAC_PI_2;
                p.text(at(a, radius - 22.0), Align2::CENTER_CENTER, lbl, egui::FontId::proportional(13.0),
                    Color32::from_rgba_unmultiplied(206, 220, 242, 210));
            }
            // неизвестные секторы
            for s in 0..sectors {
                let a0 = full * s as f32 / sectors as f32;
                let a1 = full * (s + 1) as f32 / sectors as f32;
                if known_sector((a0 + a1) * 0.5) {
                    continue;
                }
                let mut pts: Vec<egui::Pos2> = vec![c];
                for j in 0..=12 {
                    pts.push(at(a0 + (a1 - a0) * j as f32 / 12.0, radius));
                }
                p.add(egui::Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(132, 138, 152, 26), egui::Stroke::NONE));
                let q = at((a0 + a1) * 0.5, radius * 0.66);
                p.text(q, Align2::CENTER_CENTER, "?", egui::FontId::proportional(34.0), Color32::from_rgba_unmultiplied(150, 158, 176, 58));
            }
            p.circle_stroke(c, radius, egui::Stroke::new(1.4, Color32::from_rgba_unmultiplied(150, 180, 220, 70)));
            // ---------- тропы ----------
            let going = g.exploring();
            let exp = if going && g.exp_loc >= 0 { (g.exp_loc as usize).min(sim::LOC_COUNT - 1) } else { usize::MAX };
            // exp_t тает от длительности к нулю: отряд сначала доходит, потом возвращается
            let phase = if going { (1.0 - g.exp_t / g.exp_dur.max(0.001)).clamp(0.0, 1.0) as f32 } else { 0.0 };
            for i in 0..sim::LOC_COUNT {
                if !all_locations && !g.loc_known(i) {
                    continue;
                }
                let l = &sim::LOCS[i];
                let col = if i == exp {
                    Color32::from_rgba_unmultiplied(255, 200, 120, 230)
                } else if l.danger > 0 {
                    Color32::from_rgba_unmultiplied(214, 120, 110, 90)
                } else {
                    Color32::from_rgba_unmultiplied(170, 190, 220, 60)
                };
                trail(&p, c, at(l.angle, rk(l.dist)), col);
            }
            // ---------- город ----------
            p.circle_filled(c, 17.0, Color32::from_rgba_unmultiplied(30, 40, 62, 230));
            p.circle_stroke(c, 17.0, egui::Stroke::new(1.6, Color32::from_rgba_unmultiplied(255, 190, 110, 190)));
            for k in 0..8 {
                let a = full * k as f32 / 8.0 + 0.4;
                let q = at(a, 12.0);
                tri(&p, [egui::pos2(q.x - 2.4, q.y + 2.0), egui::pos2(q.x, q.y - 2.6), egui::pos2(q.x + 2.4, q.y + 2.0)],
                    Color32::from_rgba_unmultiplied(226, 186, 128, 190));
            }
            p.circle_filled(c, 4.2, ACCENT);
            p.text(c + egui::vec2(0.0, 24.0), Align2::CENTER_TOP, tr("Город"), egui::FontId::proportional(13.5), Color32::from_rgb(255, 214, 150));
            // ---------- места ----------
            let mpos = resp.hover_pos();
            let mut hover: Option<usize> = None;
            for i in 0..sim::LOC_COUNT {
                let l = &sim::LOCS[i];
                let pos = at(l.angle, rk(l.dist));
                if let Some(m) = mpos {
                    if m.distance(pos) < 15.0 {
                        hover = Some(i);
                    }
                }
                if all_locations || g.loc_known(i) {
                    loc_glyph(&p, pos, l.kind, loc_color(l.kind));
                    for d in 0..l.danger {
                        let q = pos + egui::vec2(6.0 + d as f32 * 5.0, -9.0);
                        tri(&p, [egui::pos2(q.x - 2.2, q.y + 1.8), egui::pos2(q.x, q.y - 2.2), egui::pos2(q.x + 2.2, q.y + 1.8)],
                            if l.danger > 1 { Color32::from_rgb(236, 96, 82) } else { Color32::from_rgb(240, 172, 96) });
                    }
                    if i == exp {
                        let t = if phase < 0.5 { phase * 2.0 } else { 2.0 - phase * 2.0 };
                        p.circle_filled(c + (pos - c) * t, 3.6, Color32::from_rgb(255, 232, 176));
                        p.circle_stroke(c + (pos - c) * t, 3.6, egui::Stroke::new(1.0, Color32::from_rgb(80, 52, 16)));
                    }
                    if hover == Some(i) || !all_locations {
                        let label = if hover == Some(i) { 13.5 } else { 11.0 };
                        p.text(pos + egui::vec2(0.0, 12.0), Align2::CENTER_TOP, tr(l.name), egui::FontId::proportional(label),
                            if hover == Some(i) { Color32::from_rgb(240, 246, 255) } else { Color32::from_rgb(186, 200, 222) });
                    }
                } else {
                    p.circle_filled(pos, 8.4, Color32::from_rgb(58, 64, 78));
                    p.circle_stroke(pos, 8.4, egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 160, 180, 120)));
                    p.text(pos, Align2::CENTER_CENTER, "?", egui::FontId::proportional(FONT_SM), Color32::from_rgb(206, 214, 228));
                }
            }
            // ---------- колонка легенды слева: круг сдвинут, чтобы не задевать панели HUD ----------
            let lx = rect.min.x + 8.0;
            let sep = lx + col_w - 12.0;
            let mut ly = rect.min.y + 12.0;
            p.line_segment([egui::pos2(sep, rect.min.y + 8.0), egui::pos2(sep, rect.max.y - 8.0)],
                egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 150, 190, 46)));
            p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, tr("Условные знаки"), egui::FontId::proportional(12.5), ACCENT);
            ly += 20.0;
            for i in 0..sim::LOC_KINDS.len() {
                loc_glyph(&p, egui::pos2(lx + 10.0, ly + 7.0), i as u8, loc_color(i as u8));
                p.text(egui::pos2(lx + 24.0, ly), Align2::LEFT_TOP, tr(sim::LOC_KINDS[i]), egui::FontId::proportional(FONT_SM), Color32::from_rgb(198, 210, 228));
                ly += 19.0;
            }
            ly += 10.0;
            p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, tr("Опасность"), egui::FontId::proportional(12.5), ACCENT);
            ly += 20.0;
            for d in 0..sim::DANGER.len() {
                let q = egui::pos2(lx + 8.0, ly + 5.0);
                for k in 0..d {
                    let x = q.x + k as f32 * 6.0;
                    tri(&p, [egui::pos2(x - 2.4, q.y + 2.0), egui::pos2(x, q.y - 2.4), egui::pos2(x + 2.4, q.y + 2.0)],
                        if d > 1 { Color32::from_rgb(236, 96, 82) } else { Color32::from_rgb(240, 172, 96) });
                }
                p.text(egui::pos2(lx + 30.0, ly), Align2::LEFT_TOP, tr(sim::DANGER[d]), egui::FontId::proportional(FONT_SM), Color32::from_rgb(198, 210, 228));
                ly += 19.0;
            }
            ly += 10.0;
            let open = (0..sim::LOC_COUNT).filter(|&i| g.loc_known(i)).count();
            p.text(egui::pos2(lx, ly), Align2::LEFT_TOP,
                if all_locations {
                    tr("Все локации доступны для осмотра").to_string()
                } else {
                    trf("{0} из {1} мест", &[open.to_string(), sim::LOC_COUNT.to_string()])
                },
                egui::FontId::proportional(11.5), Color32::from_rgb(176, 192, 216));
            ly += 18.0;
            if going {
                p.line_segment([egui::pos2(lx, ly - 5.0), egui::pos2(sep - 4.0, ly - 5.0)],
                    egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 150, 190, 46)));
                p.text(egui::pos2(lx, ly), Align2::LEFT_TOP,
                    if exp == usize::MAX { tr("Разведка ищет новые места") } else { tr("Отряд в пути") },
                    egui::FontId::proportional(12.0), Color32::from_rgb(255, 200, 120));
                if exp != usize::MAX {
                    ly += 16.0;
                    p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, tr(sim::LOCS[exp].name),
                        egui::FontId::proportional(11.5), Color32::from_rgb(226, 234, 246));
                }
                ly += 16.0;
                let done = (phase * 100.0).round() as i32;
                p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, trf("пройдено {0}% пути", &[done.to_string()]),
                    egui::FontId::proportional(FONT_SM), Color32::from_rgb(176, 192, 216));
                ly += 16.0;
                p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, trf("в пути ещё {0} ч", &[g.exp_t.max(0.0).round().to_string()]),
                    egui::FontId::proportional(FONT_SM), Color32::from_rgb(176, 192, 216));
                ly += 16.0;
            }
            if sim::storm_at(g.day() as f64) {
                ly += 8.0;
                let a = 0.55 + 0.45 * (time * 3.0).sin();
                p.text(egui::pos2(lx, ly), Align2::LEFT_TOP, tr("Буря за кромкой леса"),
                    egui::FontId::proportional(12.0), Color32::from_rgba_unmultiplied(244, 128, 120, (140.0 + 115.0 * a) as u8));
            }
            // ---------- карточка под курсором ----------
            if let (Some(i), Some(m)) = (hover, mpos) {
                let l = &sim::LOCS[i];
                let w = 236.0f32;
                let discovered = g.loc_known(i);
                let visible = discovered || all_locations;
                let hgt = if visible { 148.0 } else { 46.0 };
                let mut q = egui::Rect::from_min_size(m + egui::vec2(16.0, 12.0), egui::vec2(w, hgt));
                if q.max.x > rect.max.x - 4.0 {
                    q = q.translate(egui::vec2(-(w + 32.0), 0.0));
                }
                if q.max.y > rect.max.y - 4.0 {
                    q = q.translate(egui::vec2(0.0, -(hgt + 28.0)));
                }
                p.rect_filled(q, 10.0, Color32::from_rgba_unmultiplied(14, 21, 36, 244));
                p.rect_stroke(q, 10.0, egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 180, 220, 70)), egui::StrokeKind::Inside);
                let mut y = q.min.y + 8.0;
                if visible {
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP, tr(l.name), egui::FontId::proportional(14.5), loc_color(l.kind));
                    y += 19.0;
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP,
                        format!("{} · {:.1} {}", tr(sim::LOC_KINDS[l.kind as usize]), l.dist, tr("км")),
                        egui::FontId::proportional(FONT_SM), Color32::from_rgb(176, 192, 216));
                    y += 15.0;
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP, tr(sim::DANGER[l.danger as usize]),
                        egui::FontId::proportional(FONT_SM),
                        if l.danger == 0 { Color32::from_rgb(150, 200, 160) } else { Color32::from_rgb(236, 140, 120) });
                    y += 19.0;
                    let mx = l.loot.iter().fold(1.0f32, |a, &v| a.max(v));
                    for r in 0..RES.len() {
                        let v = l.loot[r];
                        let bw = (w - 20.0) * 0.62;
                        p.text(egui::pos2(q.min.x + 10.0, y - 1.0), Align2::LEFT_TOP, tr(sim::RES[r]), egui::FontId::proportional(10.0), Color32::from_rgb(150, 166, 190));
                        p.rect_filled(egui::Rect::from_min_size(egui::pos2(q.min.x + 52.0, y), egui::vec2(bw, 6.0)), 3.0,
                            Color32::from_rgba_unmultiplied(70, 84, 110, 90));
                        if v > 0.0 {
                            p.rect_filled(egui::Rect::from_min_size(egui::pos2(q.min.x + 52.0, y), egui::vec2(bw * (v / mx).min(1.0) as f32, 6.0)),
                                3.0, RES_COL[r]);
                            p.text(egui::pos2(q.min.x + 56.0 + bw, y - 1.0), Align2::LEFT_TOP, format!("{:.0}", v),
                                egui::FontId::proportional(10.0), Color32::from_rgb(214, 224, 240));
                        }
                        y += 13.0;
                    }
                    y += 2.0;
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP,
                        if !discovered {
                            tr("Shift-клик — перейти к локации")
                        } else if g.exploring() {
                            tr("отряд уже в пути")
                        } else {
                            tr("Клик — отправить отряд")
                        },
                        egui::FontId::proportional(10.5), Color32::from_rgb(150, 166, 190));
                } else {
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP, tr("Неизвестное место"),
                        egui::FontId::proportional(14.0), Color32::from_rgb(206, 214, 228));
                    y += 19.0;
                    p.text(egui::pos2(q.min.x + 10.0, y), Align2::LEFT_TOP,
                        tr("Отправьте разведку за кромку леса."), egui::FontId::proportional(10.5), Color32::from_rgb(166, 180, 204));
                }
            }
            let msg = match hover {
                Some(i) if !g.loc_known(i) && !all_locations => tr("Здесь ещё не ступала нога разведчика — отправьте разведку за кромку леса.").to_string(),
                None if going => tr("Отряд в пути…").to_string(),
                _ if all_locations => tr("Shift-клик по месту — телепорт камеры; обычный клик отправляет экспедицию к открытому месту.").to_string(),
                _ => tr("Клик по открытому месту — экспедиция. Неизвестные места серые, со знаком вопроса.").to_string(),
            };
            ui.label(small(msg));
            if resp.clicked() {
                if let Some(cur) = resp.interact_pointer_pos() {
                    let near = (0..sim::LOC_COUNT)
                        .map(|i| (i, at(sim::LOCS[i].angle, rk(sim::LOCS[i].dist)).distance(cur)))
                        .filter(|(_, d)| *d < 15.0)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(i, _)| i);
                    if let Some(i) = near {
                        if ui.input(|input| input.modifiers.shift)
                            && (g.loc_known(i) || all_locations)
                        {
                            // Shift-клик переносит камеру к физическому ориентиру локации.
                            // Режим осмотра разрешает это и для ещё не открытых экспедицией мест.
                            focus_location(hud, i);
                            hud.show_map = false;
                        } else if g.loc_known(i) && !g.exploring() {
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
            ui.label(
                RichText::new(format!("{} {}/{}", tr("День"), g.day(), WIN_DAY as u32)).strong(),
            );
            ui.label(small(format!("{:02}:00", (g.hour % 24.0) as u32)));
            ui.separator();
            ui.colored_label(tcol(g.t_out), format!("{:.0}°", g.t_out))
                .on_hover_text(tr("Температура снаружи"));
            ui.label(small("→"));
            ui.colored_label(tcol(g.t_in), format!("{:.0}°", g.t_in))
                .on_hover_text(tr("Температура в городе"));
            ui.separator();
            for i in 0..RES.len() {
                res_icon(ui, i);
                let cap = g.cap(i);
                let full = g.full(i);
                // предел показываем, только когда он близок или склады уже есть — иначе строка шумит
                let txt = if full || g.stores > 0 || g.res[i] > cap * 0.8 {
                    format!("{:.0}/{}", g.res[i], cap as u32)
                } else {
                    format!("{:.0}", g.res[i])
                };
                let mut tip = trf(
                    "{0}: склад держит до {1}, всё сверх — добыча впустую",
                    &[tr(RES[i]).to_string(), format!("{cap:.0}")],
                );
                if full {
                    tip.push_str(&format!("\n{}", tr("Склад полон: добыча уходит впустую")));
                }
                let per_h = match i {
                    0 => g.burn_per_hour(),
                    2 => g.food_per_hour(),
                    _ => 0.0,
                };
                let hue = if full { STATE_BAD } else { Color32::WHITE };
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(txt).strong().color(hue));
                        if per_h > 0.0 {
                            let h = g.res[i] / per_h;
                            if h < 48.0 {
                                let col = if h < 12.0 { STATE_BAD } else { STATE_WARN };
                                ui.label(
                                    RichText::new(format!("{h:.0}{}", tr("ч")))
                                        .size(FONT_MD)
                                        .color(col),
                                );
                            }
                        }
                    });
                    meter(
                        ui,
                        52.0,
                        4.0,
                        (g.res[i] / cap) as f32,
                        if full { STATE_BAD } else { RES_COL[i] },
                    );
                })
                .response
                .on_hover_text(tip);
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
            if ui
                .selectable_label(hud.show_manage, tr("Управление"))
                .on_hover_text("Tab")
                .clicked()
            {
                hud.show_manage = !hud.show_manage;
            }
            if ui
                .selectable_label(hud.show_stats, tr("База"))
                .on_hover_text(tr("Статистика базы и уровни построек · N"))
                .clicked()
            {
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
            ui.label(RichText::new(format!("{}: {}", tr("Людей"), hud.live_pop)).strong());
            if hud.sick_live > 0 {
                ui.colored_label(Color32::from_rgb(190, 220, 120), format!("{} {}", tr("больных"), hud.sick_live));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if fold_btn(ui, hud.fold_city).clicked() {
                    hud.fold_city = !hud.fold_city;
                }
            });
        });
        if hud.fold_city {
            return;
        }
        let snow = crate::world::layer::depth_at(g.hour / 24.0);
        if snow > 0.05 {
            ui.label(small(format!(
                "{} {:.0} {}",
                tr("Снег"),
                snow * 100.0,
                tr("см")
            )));
        }
        // полосы настроения: значение важно видеть числом, а не только длиной
        for (name, v, col) in [
            (tr("Надежда"), g.hope, STATE_GOOD),
            (tr("Недовольство"), g.disc, STATE_DISCORD),
        ] {
            ui.horizontal(|ui| {
                ui.label(small(name));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.0}", v)).size(FONT_MD).color(col));
                    meter(ui, ui.available_width(), 7.0, (v / 100.0) as f32, col);
                });
            });
        }
        let warn = if !g.lit {
            Some((
                tr("Генератор холоден: огонь не разведён"),
                Color32::from_rgb(244, 128, 120),
            ))
        } else if g.starving {
            Some((
                tr("Голод: еда закончилась"),
                Color32::from_rgb(244, 128, 120),
            ))
        } else if g.heat > 0 && !g.fuel_ok {
            Some((
                tr("Генератор встал: нет угля"),
                Color32::from_rgb(244, 128, 120),
            ))
        } else {
            match g.cold_level() {
                1 => Some((
                    tr("Холодно: растёт число больных"),
                    Color32::from_rgb(240, 214, 100),
                )),
                2 => Some((
                    tr("Лютый мороз: люди гибнут"),
                    Color32::from_rgb(244, 128, 120),
                )),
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
                    let tip = trf(
                        "{0}: +{1}°C, {2} угля/ч",
                        &[
                            HEAT_NAMES[l].to_string(),
                            format!("{:.0}", HEAT_BONUS[l]),
                            format!("{:.1}", burn),
                        ],
                    );
                    if ui
                        .selectable_label(g.heat == l, names[l])
                        .on_hover_text(tip)
                        .clicked()
                    {
                        cmds.push(Cmd::Heat(l));
                    }
                }
            });
        } else {
            ui.label(small(tr("Огонь не разведён")));
            let can = g.can_ignite();
            let b = ui.add_enabled(
                can,
                egui::Button::new(
                    RichText::new(trf(
                        "Развести огонь · {0} дер.",
                        &[format!("{:.0}", sim::IGNITE_WOOD)],
                    ))
                    .strong(),
                )
                .fill(Color32::from_rgb(196, 112, 48)),
            );
            if b.clicked() {
                cmds.push(Cmd::Ignite);
            }
            if !can {
                ui.label(small(trf(
                    "Нужно {0} дерева",
                    &[format!("{:.0}", sim::IGNITE_WOOD)],
                )));
            }
        }
    });

    // --- справа: рабочие, развитие, законы (по желанию) ---
    if hud.show_manage && !hud.show_map {
        rects[2] =
            card(ctx, "manage", Align2::RIGHT_TOP, [10.0, 62.0], |ui| {
                ui.set_width(274.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("Рабочие")).color(TXT_SOFT));
                    ui.label(RichText::new(g.idle().to_string()).strong().color(
                        if g.idle() == 0 {
                            STATE_WARN
                        } else {
                            TXT_BRIGHT
                        },
                    ));
                    ui.label(small(tr("свободно")));
                    if ui
                        .button(tr("Авто"))
                        .on_hover_text(tr("Распределить рабочих автоматически"))
                        .clicked()
                    {
                        cmds.push(Cmd::Auto);
                    }
                });
                if g.up[1] {
                    ui.label(small(tr("Диспетчерская раздаёт работу сама.")));
                }
                let out = [0usize, 1, 2, 2, 3];
                egui::Grid::new("workers")
                    .num_columns(4)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        let shift = ui.input(|i| i.modifiers.shift);
                        let step = if shift { 5 } else { 1 };
                        for b in 0..6 {
                            if g.count[b] == 0 {
                                continue;
                            }
                            // название — отдельной ячейкой: в vertical() внутри Grid egui переносит
                            // текст по ширине соседней полоски, и слово рвётся на «Лесопил/ка»
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{} ×{}", tr(SHORT[b]), g.count[b]))
                                        .size(FONT_MD),
                                )
                                .wrap_mode(egui::TextWrapMode::Truncate),
                            )
                            .on_hover_text(tr(SHORT[b]));
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button("−")
                                    .on_hover_text(tr("Shift — по 5"))
                                    .clicked()
                                {
                                    cmds.push(Cmd::Assign(b, -step));
                                }
                                if ui
                                    .small_button("+")
                                    .on_hover_text(tr("Shift — по 5"))
                                    .clicked()
                                {
                                    cmds.push(Cmd::Assign(b, step));
                                }
                            });
                            if b < 5 {
                                ui.label(small(format!(
                                    "{:+.1}{}",
                                    g.work[b] as f64 * g.per_worker(b),
                                    tr("/ч")
                                )));
                            } else {
                                ui.label("");
                            }
                            // полоска занята по цветам ресурса: видно, какая стройка недобита
                            let room_slots = (CAP * g.count[b]) as f32;
                            meter(
                                ui,
                                52.0,
                                3.0,
                                g.work[b] as f32 / room_slots,
                                RES_COL[out[b.min(4)]],
                            )
                            .on_hover_text(trf(
                                "Рабочих {0}/{1}",
                                &[g.work[b].to_string(), (CAP * g.count[b]).to_string()],
                            ));
                            ui.end_row();
                        }
                    });
                ui.add_space(2.0);
                egui::CollapsingHeader::new(tr("Развитие"))
                    .default_open(false)
                    .show(ui, |ui| {
                        let c = g.insul_cost();
                        ui.horizontal(|ui| {
                            ui.label(trf("Утепление {0}/8", &[g.insul.to_string()]));
                            if g.insul < 8
                                && ui
                                    .add_enabled(afford(g, c), egui::Button::new(cost_txt(c)))
                                    .on_hover_text(tr("+4°C и новые участки на уровнях 1, 3, 5"))
                                    .clicked()
                            {
                                cmds.push(Cmd::Insulate);
                            }
                        });
                        for (i, (name, wood, steel)) in UPGRADES.iter().enumerate() {
                            if g.up[i] {
                                ui.colored_label(
                                    Color32::LIGHT_GREEN,
                                    format!("✔ {}", name.split(':').next().unwrap_or(name)),
                                );
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label(name.split(':').next().unwrap_or(name));
                                    if ui
                                        .add_enabled(
                                            afford(g, (*wood, *steel)),
                                            egui::Button::new(cost_txt((*wood, *steel))),
                                        )
                                        .on_hover_text(*name)
                                        .clicked()
                                    {
                                        cmds.push(Cmd::Upgrade(i));
                                    }
                                });
                            }
                        }
                    });
                egui::CollapsingHeader::new(tr("Законы"))
                    .default_open(false)
                    .show(ui, |ui| {
                        let mut v = g.overtime;
                        if ui
                            .checkbox(&mut v, tr("Сверхурочные"))
                            .on_hover_text(tr("+25% выработки, больше болезней"))
                            .changed()
                        {
                            cmds.push(Cmd::Overtime);
                        }
                        let mut v = g.soup;
                        if ui
                            .checkbox(&mut v, tr("Жидкая похлёбка"))
                            .on_hover_text(tr("Еды на 40% меньше уходит, падает настроение"))
                            .changed()
                        {
                            cmds.push(Cmd::Soup);
                        }
                    });
            });
    }

    // --- снизу: постройки ---
    // Режим карты — модальное окно: ряд построек уезжает под неё, поэтому прячем его,
    // как и панель «Управление».
    if !hud.show_map {
        rects[3] = card(ctx, "build", Align2::CENTER_BOTTOM, [0.0, -10.0], |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Постройки")).strong().color(ACCENT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if fold_btn(ui, hud.fold_build).clicked() {
                        hud.fold_build = !hud.fold_build;
                    }
                });
            });
            if hud.fold_build {
                return;
            }
            ui.horizontal(|ui| {
                let list = [
                    (Kind::B(0), "Q"),
                    (Kind::B(1), "W"),
                    (Kind::B(2), "E"),
                    (Kind::B(3), "R"),
                    (Kind::B(4), "T"),
                    (Kind::B(5), "Y"),
                    (Kind::Chapel, "U"),
                    (Kind::Store, "I"),
                    (Kind::Barn, "O"),
                ];
                let room = g.used() < g.capacity();
                for (k, key) in list {
                    let built = match k {
                        Kind::Store => g.stores >= sim::MAX_STORES,
                        Kind::Barn => g.barns >= sim::MAX_BARNS,
                        Kind::Chapel => g.chapel >= 3,
                        _ => false,
                    };
                    let cost = world::kind_cost(g, k);
                    let ok = room && afford(g, cost) && !built;
                    let [r, gr, b] = world::kind_rgb(k);
                    let col = if ok {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(130, 138, 152)
                    };
                    let name = world::kind_name(k);
                    let short = match k {
                        Kind::B(i) => tr(SHORT[i]),
                        Kind::Chapel => tr("Часовня"),
                        Kind::Store => tr("Склад"),
                        Kind::Barn => tr("Амбар"),
                    };
                    // кнопка читается за кадр: горячая клавиша, название, и цена своим цветом
                    let hint = if built {
                        tr("достроено")
                    } else if !room {
                        tr("нет места")
                    } else if !afford(g, cost) {
                        tr("не хватает")
                    } else {
                        ""
                    };
                    let hcol = if hint.is_empty() {
                        TXT_SOFT
                    } else if built || !room {
                        TXT_FAINT
                    } else {
                        STATE_DISCORD
                    };
                    let mut job = egui::text::LayoutJob::default();
                    let fmt = |size: f32, color: Color32| egui::text::TextFormat {
                        font_id: egui::FontId::proportional(size),
                        color,
                        ..Default::default()
                    };
                    job.append(key, 0.0, fmt(10.0, if ok { ACCENT } else { TXT_FAINT }));
                    job.append(" ", 0.0, fmt(12.5, col));
                    job.append(short, 0.0, fmt(12.5, col));
                    job.append("\n", 0.0, fmt(10.0, col));
                    if hint.is_empty() {
                        let price = cost_short(cost);
                        job.append(
                            &price,
                            0.0,
                            fmt(10.0, if ok { TXT_SOFT } else { TXT_FAINT }),
                        );
                    } else {
                        job.append(hint, 0.0, fmt(10.0, hcol));
                    }
                    let resp = ui.add(
                        egui::Button::new(job)
                            .selected(*selected == Some(k))
                            .stroke(egui::Stroke::new(
                                if ok { RULE } else { HAIR },
                                Color32::from_rgb(r, gr, b),
                            ))
                            .min_size(egui::vec2(72.0, 42.0)),
                    );
                    if resp.clicked() {
                        *selected = if *selected == Some(k) { None } else { Some(k) };
                    }
                    let tip = match k {
                        Kind::B(b) => format!(
                            "[{key}] {name}\n{}\n{}",
                            tr(BLD_INFO[b]),
                            trf("Стоимость: {0}", &[cost_txt(cost)])
                        ),
                        Kind::Chapel => format!(
                            "[{key}] {name}\n{}\n{}",
                            tr("даёт надежду"),
                            trf("Стоимость: {0}", &[cost_txt(cost)])
                        ),
                        Kind::Store => {
                            let mut tip = format!("[{key}] {name}\n");
                            for i in 0..RES.len() {
                                tip.push_str(&trf(
                                    "{0}: до {1} → до {2}",
                                    &[
                                        tr(RES[i]).to_string(),
                                        format!("{:.0}", g.cap(i)),
                                        format!("{:.0}", g.cap(i) + sim::STORE_GAIN[i]),
                                    ],
                                ));
                                tip.push('\n');
                            }
                            tip.push_str(&format!(
                                "{}\n{}\n{}",
                                tr("всё, что не влезет, рабочие добывают впустую"),
                                trf(
                                    "построено {0}/{1}",
                                    &[g.stores.to_string(), sim::MAX_STORES.to_string()]
                                ),
                                trf("Стоимость: {0}", &[cost_txt(cost)]),
                            ));
                            tip
                        }
                        Kind::Barn => format!(
                            "[{key}] {name}\n{}\n{}\n{}",
                            trf(
                                "при прорыве налёт уносит {0}% еды, без амбара — {1}%",
                                &[
                                    format!("{:.0}", g.raid_food_share() * 100.0),
                                    format!("{:.0}", sim::RAID_FOOD * 100.0)
                                ]
                            ),
                            trf(
                                "построено {0}/{1}",
                                &[g.barns.to_string(), sim::MAX_BARNS.to_string()]
                            ),
                            trf("Стоимость: {0}", &[cost_txt(cost)]),
                        ),
                    };
                    resp.on_hover_text(tip);
                }
            });
            // счётчик участков второй строкой: иначе карточка доезжает до панели разведки
            ui.horizontal(|ui| {
                ui.label(small(format!(
                    "{} {}/{}",
                    tr("Участки"),
                    g.used(),
                    g.capacity()
                )));
                if g.used() >= g.capacity() {
                    ui.label(
                        RichText::new(tr("утеплите город"))
                            .size(FONT_MD)
                            .color(STATE_WARN),
                    );
                }
            });
            if !g.construction.is_empty() {
                ui.separator();
                ui.label(small(tr("Очередь строительства")));
                for c in &g.construction {
                    let name = match c.kind {
                        0..=5 => tr(sim::BLD[c.kind]),
                        6 => tr("Часовня"),
                        7 => tr("Склад"),
                        _ => tr("Амбар"),
                    };
                    let hours = c.remaining.ceil().max(0.0) as u32;
                    ui.label(small(trf(
                        "{0} · участок {1}: остаток {2} ч",
                        &[
                            name.to_string(),
                            (c.plot + 1).to_string(),
                            hours.to_string(),
                        ],
                    )));
                }
            }
        });
    }

    // --- разведка и карта (правый нижний угол) ---
    scout_card(ctx, g, cmds, hud);
    if hud.show_stats {
        stats_card(ctx, g, cmds, hud);
    }

    // --- короткое сообщение о событии ---
    let now = ctx.input(|i| i.time);
    if let Some(last) = g.log.last() {
        if last.line() != toast.0 {
            *toast = (last.line(), now);
        }
        // Текст берётся из той же записи, что задала всплывашку: новая запись всегда
        // перезапускает таймер, поэтому показать старую событие не может.
        // Тяжесть — по русскому шаблону: на английском интерфейсе беда должна краснеть так же.
        if now - toast.1 < 7.0 && !hud.show_map {
            let text = last.text();
            let col = severity(last.tpl());
            // Уведомление садится выше панели построек: на узких окнах оно наезжало на левую кнопку хоткея.
            let lift = if rects[3].height() > 0.0 {
                rects[3].height() + 18.0
            } else {
                92.0
            };
            card(ctx, "toast", Align2::LEFT_BOTTOM, [10.0, -lift], |ui| {
                ui.set_max_width(340.0);
                ui.horizontal(|ui| {
                    // вертикальная метка цвета беды: сообщение видно боковым зрением
                    let (r, _) =
                        ui.allocate_exact_size(egui::vec2(3.0, 26.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 1.5, col);
                    ui.label(small(text).color(col));
                });
            });
        }
    }

    // --- подсказка забора пасхалки рядом с найденной ---
    if hud.egg_near && !hud.clean {
        card(ctx, "egg_hint", Align2::CENTER_TOP, [0.0, rects[0].height() + 14.0], |ui| {
            ui.label(small(tr("F — забрать пасхалку")));
        });
    }

    // --- попапы «+N»: иконка ресурса и всплывающее число прихода ---
    for (k, &(i, amt, t0)) in hud.pops.iter().enumerate() {
        let age = (now - t0) as f32;
        let fade = (1.0 - age / 1.8).clamp(0.0, 1.0);
        let src = RES_COL[i];
        let col = Color32::from_rgba_premultiplied(src.r(), src.g(), src.b(), (fade * 255.0) as u8);
        let lift = rects[0].height() + 16.0 + k as f32 * 24.0 - age * 14.0;
        egui::Area::new(egui::Id::new(("res_pop", k)))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, lift))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    res_icon(ui, i);
                    ui.label(RichText::new(format!("+{:.0}", amt)).strong().color(col));
                });
            });
    }

    // --- баннер бури ---
    let (storm, d) = g.storm_info();
    if (storm || d < 1.5) && !hud.show_map {
        let col = if storm { STATE_BAD } else { STATE_WARN };
        let hrs = (d * 24.0).round().max(0.0) as i32;
        let txt = if storm {
            trf("БУРЯ · ещё {0} ч", &[hrs.to_string()])
        } else {
            trf("Буря через {0} ч", &[hrs.to_string()])
        };
        // буря из STORMS длится ровно трое суток, значит полосу можно считать назад
        let frac = if storm {
            (3.0 - d) / 3.0
        } else {
            1.0 - d / 1.5
        };
        card(ctx, "banner", Align2::CENTER_TOP, [0.0, 58.0], |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(30.0, 26.0), egui::Sense::hover());
                let p = ui.painter();
                let soft = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34);
                p.rect_filled(r, CHIP_R * 2.0, soft);
                p.rect_stroke(
                    r,
                    CHIP_R * 2.0,
                    egui::Stroke::new(HAIR, col),
                    egui::StrokeKind::Inside,
                );
                // косые штрихи ходят по плашке: ветер не стоит на месте
                let shift = (now * 26.0 % 22.0) as f32;
                for s in 0..3 {
                    let x = r.min.x + 3.0 + (s as f32 * 7.4 + shift) % 22.0;
                    p.line_segment(
                        [
                            egui::pos2(x + 3.0, r.min.y + 4.0),
                            egui::pos2(x - 3.0, r.max.y - 4.0),
                        ],
                        egui::Stroke::new(RULE, col),
                    );
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(txt).size(15.0).strong().color(col));
                    meter(ui, 150.0, 4.0, frac.clamp(0.0, 1.0) as f32, col);
                });
            });
        });
    }

    let hour = g.hour.rem_euclid(24.0);
    let until_wave = (20.0 - hour).rem_euclid(24.0);
    if !hud.show_map && (g.undead > 0 || until_wave <= 6.0) {
        let (text, color, progress) = if g.undead > 0 {
            let label = if g.undead_boss_active() {
                trf("Босс нежити нападает · {0}", &[g.undead.to_string()])
            } else {
                trf("Нежить нападает · {0}", &[g.undead.to_string()])
            };
            (label, STATE_BAD, (g.undead as f32 / 12.0).clamp(0.08, 1.0))
        } else {
            (
                trf("Ночная волна через {0} ч", &[until_wave.ceil().to_string()]),
                STATE_WARN,
                (1.0 - until_wave as f32 / 6.0).clamp(0.08, 1.0),
            )
        };
        let y = if storm || d < 1.5 { 104.0 } else { 58.0 };
        card(ctx, "undead-banner", Align2::CENTER_TOP, [0.0, y], |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(text).size(14.5).strong().color(color));
                meter(ui, 180.0, 4.0, progress, color);
            });
        });
    }

    // --- подсказка над участком (своя) ---
    if let (Some(i), Some(p)) = (hud.hover, ctx.input(|i| i.pointer.hover_pos())) {
        let ring = world::plot_ring(i);
        let text = if !world::ring_unlocked(g, ring) {
            trf(
                "Участок закрыт: нужно утепление {0} ур.",
                &[sim::RINGS[ring].1.to_string()],
            )
        } else if !world::plot_warm(g, i) {
            tr("Костёр не греет этот участок: постройте ближний костёр.").to_string()
        } else {
            match plots.slots[i] {
                None => tr("Свободный участок").to_string(),
                Some(Kind::Chapel) => trf(
                    "Часовня ×{0} · ур. {1}: даёт надежду",
                    &[g.chapel.to_string(), g.lvl[6].to_string()],
                ),
                Some(Kind::Store) => {
                    let caps = (0..RES.len())
                        .map(|i| format!("{} {:.0}/{:.0}", tr(RES[i]), g.res[i], g.cap(i)))
                        .collect::<Vec<_>>()
                        .join("  ");
                    format!(
                        "{}\n{caps}",
                        trf(
                            "Склад ×{0} · ур. {1}: предел запаса",
                            &[g.stores.to_string(), g.lvl[7].to_string()]
                        )
                    )
                }
                Some(Kind::Barn) => trf(
                    "Амбар ×{0} · ур. {1}: при прорыве уходит {2}% еды, а не {3}%",
                    &[
                        g.barns.to_string(),
                        g.lvl[8].to_string(),
                        format!("{:.0}", g.raid_food_share() * 100.0),
                        format!("{:.0}", sim::RAID_FOOD * 100.0),
                    ],
                ),
                Some(Kind::B(b)) => format!(
                    "{} ×{} · ур. {}\n{}",
                    tr(sim::BLD[b]),
                    g.count[b],
                    g.lvl[b],
                    trf(
                        "Рабочих {0}/{1}",
                        &[g.work[b].to_string(), (CAP * g.count[b]).to_string()]
                    )
                ),
            }
        };
        egui::Area::new(egui::Id::new("tip"))
            .fixed_pos(p + egui::vec2(16.0, 16.0))
            .interactable(true)
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                frame()
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.label(small(text));
                        if let Some(kind) = plots.slots[i] {
                            let code = world::kind_code(kind);
                            let level = g.lvl[code];
                            if level < sim::MAX_LVL {
                                let cost = g.lvl_cost(code);
                                let ok = afford(g, cost);
                                if ui
                                    .add_enabled(
                                        ok,
                                        egui::Button::new(trf(
                                            "Прокачать до ур. {0} · {1}",
                                            &[(level + 1).to_string(), cost_short(cost)],
                                        )),
                                    )
                                    .clicked()
                                {
                                    cmds.push(Cmd::LevelUp(code));
                                }
                            } else {
                                ui.label(small(tr("Максимальный уровень")));
                            }
                        }
                    });
            });
    }

    // --- итог ---
    if g.state != sim::State::Play {
        egui::Area::new(egui::Id::new("result"))
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                frame()
                    .inner_margin(egui::Margin::symmetric(30, 22))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            match &g.state {
                                sim::State::Won => {
                                    ui.label(
                                        RichText::new(tr("Буря позади"))
                                            .size(FONT_XL)
                                            .strong()
                                            .color(STATE_GOOD),
                                    );
                                    ui.label(
                                        RichText::new(trf(
                                            "Выжили {0} человек",
                                            &[total.round().to_string()],
                                        ))
                                        .size(FONT_LG)
                                        .color(TXT_BRIGHT),
                                    );
                                }
                                sim::State::Lost(why) => {
                                    // Причина приходит от хоста по-русски — переводим уже на экране.
                                    ui.label(
                                        RichText::new(i18n::trs(why))
                                            .size(FONT_XL)
                                            .strong()
                                            .color(STATE_BAD),
                                    );
                                }
                                sim::State::Play => {}
                            };
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                end_stat(ui, tr("Дней"), &g.day().to_string());
                                end_stat(ui, tr("погибло"), &format!("{:.0}", g.dead));
                                end_stat(ui, tr("Людей"), &format!("{:.0}", total));
                            });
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
    if g.pending_people > 0 && g.state == sim::State::Play {
        card(
            ctx,
            "arrival-offer",
            Align2::CENTER_CENTER,
            [0.0, 0.0],
            |ui| {
                ui.set_width(330.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(tr("Переселенцы у ворот"))
                            .strong()
                            .color(ACCENT),
                    );
                    ui.label(trf(
                        "Ждут решения: {0} человек. Они принесут дерево и еду.",
                        &[g.pending_people.to_string()],
                    ));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Принять людей")).clicked() {
                            cmds.push(Cmd::AcceptArrivals);
                        }
                        if ui.button(tr("Отказать")).clicked() {
                            cmds.push(Cmd::DeclineArrivals);
                        }
                    });
                });
            },
        );
    }
    rects
}

// ---------- обучение ----------
/// (заголовок, текст, нужно ли действие игрока, что подсвечивать: 0 верх, 1 город, 2 управление, 3 постройки, 9 ничего)
const STEPS: [(&str, &str, bool, usize); 9] = [
    (
        "Добро пожаловать во Frostbound",
        "Мир замёрз, а ваш город держится на одном генераторе. Нужно продержаться 60 дней и пережить пять бурь. Покажу основы за минуту. Игра пока на паузе.",
        false,
        9,
    ),
    (
        "Разожгите огонь",
        "Генератор холоден. Нажмите «Развести огонь» слева — это стоит дерева. Пока огня нет, в городе мороз.",
        true,
        1,
    ),
    (
        "Тепло и запасы",
        "Сверху: день, температура снаружи и в городе, запасы угля, дерева, еды и стали. Когда уголь или еда подходят к концу, рядом появляются часы, на которые их хватит.",
        false,
        0,
    ),
    (
        "Генератор",
        "Слева выбирается режим генератора. Чем он сильнее, тем теплее и тем больше уходит угля. Перед бурей повышайте режим заранее.",
        false,
        1,
    ),
    (
        "Постройте здание",
        "Выберите здание внизу, например «Шахта» (клавиша Q). Шахта даёт уголь для генератора.",
        true,
        3,
    ),
    (
        "Выберите участок",
        "Теперь кликните по светящемуся кругу рядом с генератором. Правая кнопка мыши отменяет выбор.",
        true,
        9,
    ),
    (
        "Рабочие",
        "Здание работает только с людьми. Нажмите «Авто» в окне «Управление» (клавиша Tab): рабочие распределятся сами.",
        true,
        2,
    ),
    (
        "Развитие",
        "В «Управлении» есть утепление: оно греет город и открывает новые участки. Копите дерево и сталь. Там же улучшения и законы.",
        false,
        2,
    ),
    (
        "Камера и скорость",
        "Правая кнопка мыши — поворот, колесо — масштаб, WASD или стрелки — сдвиг. Пробел — пауза, 1/2/3 — скорость. Удачи!",
        false,
        9,
    ),
];

fn tutorial(
    ctx: &egui::Context,
    hud: &mut Hud,
    g: &Game,
    selected: Option<Kind>,
    speed: &mut u32,
    cmds: &[Cmd],
) {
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
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("tut_hl"),
        ))
        .rect_stroke(
            hud.rects[hl].expand(5.0),
            16.0,
            egui::Stroke::new(
                2.5,
                Color32::from_rgba_unmultiplied(255, 190, 110, (110.0 + 140.0 * a) as u8),
            ),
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
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if last {
                                tr("Начать игру")
                            } else {
                                tr("Далее")
                            })
                            .strong(),
                        )
                        .fill(Color32::from_rgb(196, 112, 48)),
                    )
                    .clicked()
                {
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
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cine_bars"),
    ));
    p.rect_filled(
        egui::Rect::from_min_size(vp.min, egui::vec2(vp.width(), top)),
        0.0,
        Color32::BLACK,
    );
    p.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(vp.min.x, vp.max.y - bot),
            egui::vec2(vp.width(), bot),
        ),
        0.0,
        Color32::BLACK,
    );
    let a = (cine.t / 0.45).clamp(0.0, 1.0);
    let ta = (a * 255.0) as u8;
    let cx = vp.center().x;
    let lines = wrap(&sh.text, 86);
    let mut ty = vp.max.y - 26.0;
    for l in lines.iter().rev() {
        p.text(
            egui::pos2(cx, ty),
            Align2::CENTER_BOTTOM,
            l,
            egui::FontId::proportional(17.0),
            Color32::from_rgba_unmultiplied(198, 212, 234, ta),
        );
        ty -= 22.0;
    }
    let title_pos = egui::pos2(cx, ty - 8.0);
    p.text(
        title_pos + egui::vec2(1.5, 1.5),
        Align2::CENTER_BOTTOM,
        &sh.title,
        egui::FontId::proportional(30.0),
        Color32::from_rgba_unmultiplied(0, 0, 0, (170.0 * a) as u8),
    );
    p.text(
        title_pos,
        Align2::CENTER_BOTTOM,
        &sh.title,
        egui::FontId::proportional(30.0),
        Color32::from_rgba_unmultiplied(236, 242, 255, ta),
    );
    let (i, n) = cine.progress();
    if n > 1 {
        for k in 0..n {
            let col = if k == i {
                ACCENT
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 70)
            };
            let x = vp.max.x - 24.0 - (n - 1 - k) as f32 * 14.0;
            p.rect_filled(
                egui::Rect::from_min_size(egui::pos2(x, vp.min.y + 21.0), egui::vec2(10.0, 10.0)),
                2.0,
                col,
            );
        }
    }
    let hint = if cine.intro {
        tr("Пропустить · Esc")
    } else {
        tr("Esc — продолжить игру")
    };
    p.text(
        egui::pos2(vp.min.x + 24.0, vp.min.y + 26.0),
        Align2::LEFT_CENTER,
        hint,
        egui::FontId::proportional(13.0),
        Color32::from_rgba_unmultiplied(190, 204, 226, 170),
    );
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

pub fn squad_overlays(
    mut contexts: EguiContexts,
    hud: Res<Hud>,
    mut sel: ResMut<world::chores::Sel>,
    mut squads: ResMut<world::chores::Squads>,
    alive: Query<Entity, With<world::folk::Citizen>>,
) -> Result {
    if hud.screen != Screen::Play || hud.show_map || hud.clean {
        return Ok(());
    }
    sel.1.retain(|entity| alive.get(*entity).is_ok());
    sel.0 = sel.1.first().copied();
    for group in &mut squads.groups {
        group.retain(|entity| alive.get(*entity).is_ok());
    }

    let selected = sel.1.clone();
    let mut next_selection = None;
    let ctx = contexts.ctx_mut()?;
    egui::Area::new(egui::Id::new("resident_squads"))
        .order(egui::Order::Foreground)
        .anchor(Align2::LEFT_BOTTOM, [10.0, -160.0])
        .show(ctx, |ui| {
            frame().show(ui, |ui| {
                ui.label(small(tr("Выделение рамкой; Shift-клик добавляет жителей.")));
                ui.horizontal_wrapped(|ui| {
                    for index in 0..squads.groups.len() {
                        let group = &squads.groups[index];
                        if !group.is_empty() {
                            let label = trf(
                                "Отряд {0} · {1}",
                                &[(index + 1).to_string(), group.len().to_string()],
                            );
                            if ui.button(label).clicked() {
                                next_selection = Some(group.clone());
                            }
                        }
                        if selected.len() > 1 {
                            let label = trf("Сохранить в отряд {0}", &[(index + 1).to_string()]);
                            if ui.small_button(label).clicked() {
                                squads.groups[index] = selected.clone();
                            }
                        }
                    }
                });
            });
        });
    if let Some(selection) = next_selection {
        sel.replace(selection);
    }
    Ok(())
}

pub fn job_overlays(
    mut contexts: EguiContexts,
    hud: Res<Hud>,
    drag: Res<world::chores::SelectionDrag>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    jobs: Query<(&Transform, &world::folk::Citizen, &world::chores::Job)>,
    nodes: Res<world::nodes::Nodes>,
) -> Result {
    if hud.screen != Screen::Play || hud.show_map || hud.clean {
        return Ok(());
    }
    let Ok((camera, camera_transform)) = cam_q.single() else {
        return Ok(());
    };
    let ctx = contexts.ctx_mut()?;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("resident_job_routes"),
    ));
    for (transform, citizen, job) in &jobs {
        let here = Vec2::new(transform.translation.x, transform.translation.z);
        let (target, label, color) = match job.kind {
            world::chores::JobKind::Chop(id) => {
                let Some(i) = nodes.tree_at(id) else { continue };
                let tree = &nodes.trees[i];
                (
                    Vec3::new(tree.pos.x, tree.base_y + tree.s * 5.0, tree.pos.y),
                    tr("Идёт рубить"),
                    Color32::from_rgb(255, 190, 92),
                )
            }
            world::chores::JobKind::Mine(id) => {
                let Some(i) = nodes.ore_at(id) else { continue };
                let ore = &nodes.ores[i];
                (
                    Vec3::new(
                        ore.pos.x,
                        world::nature::terrain_h(ore.pos.x, ore.pos.y) + 1.2,
                        ore.pos.y,
                    ),
                    tr("Идёт копать"),
                    Color32::from_rgb(114, 208, 236),
                )
            }
            world::chores::JobKind::Gather(id) => {
                let Some(i) = nodes.gatherable_at(id) else {
                    continue;
                };
                let berry = &nodes.gatherables[i];
                (
                    Vec3::new(
                        berry.pos.x,
                        world::nature::terrain_h(berry.pos.x, berry.pos.y) + 0.6,
                        berry.pos.y,
                    ),
                    tr("Идёт собирать"),
                    Color32::from_rgb(180, 218, 132),
                )
            }
            world::chores::JobKind::Explore(target) => (
                Vec3::new(
                    target.x,
                    world::nature::terrain_h(target.x, target.y) + 0.6,
                    target.y,
                ),
                tr("Идёт в разведку"),
                Color32::from_rgb(154, 218, 164),
            ),
            _ => continue,
        };
        if here.distance(Vec2::new(target.x, target.z)) <= 2.7 {
            continue;
        }
        let start = Vec3::new(
            transform.translation.x,
            transform.translation.y + citizen.h * 1.25,
            transform.translation.z,
        );
        let Ok(start) = camera.world_to_viewport(camera_transform, start) else {
            continue;
        };
        let Ok(end) = camera.world_to_viewport(camera_transform, target) else {
            continue;
        };
        let (start, end) = (egui::pos2(start.x, start.y), egui::pos2(end.x, end.y));
        let direction = (end - start).normalized();
        let side = egui::vec2(-direction.y, direction.x);
        painter.line_segment([start, end], egui::Stroke::new(2.2, color));
        painter.add(egui::Shape::convex_polygon(
            vec![
                end,
                end - direction * 9.0 + side * 4.0,
                end - direction * 9.0 - side * 4.0,
            ],
            color,
            egui::Stroke::NONE,
        ));
        let mid = start + (end - start) * 0.58 + egui::vec2(0.0, -12.0);
        let font = egui::FontId::proportional(12.0);
        let text = painter.layout_no_wrap(label.to_string(), font.clone(), color);
        let rect = egui::Rect::from_center_size(mid, text.size() + egui::vec2(12.0, 6.0));
        painter.rect_filled(rect, 5.0, Color32::from_rgba_unmultiplied(15, 22, 34, 220));
        painter.rect_stroke(
            rect,
            5.0,
            egui::Stroke::new(1.0, color),
            egui::StrokeKind::Inside,
        );
        painter.text(mid, Align2::CENTER_CENTER, label, font, color);
    }
    if mouse.pressed(MouseButton::Left) {
        if let (Some(start), Ok(window)) = (drag.start, windows.single()) {
            if let Some(cursor) = window.cursor_position() {
                let min = egui::pos2(start.x.min(cursor.x), start.y.min(cursor.y));
                let max = egui::pos2(start.x.max(cursor.x), start.y.max(cursor.y));
                painter.rect_stroke(
                    egui::Rect::from_min_max(min, max),
                    2.0,
                    egui::Stroke::new(1.5, Color32::from_rgb(255, 210, 128)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
    Ok(())
}
