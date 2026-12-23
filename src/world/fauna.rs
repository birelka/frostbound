//! Зимняя фауна: олени, зайцы, лисы, волки, вороны, рыси, бараны, лоси, коты и птичьи стайки у кромки леса.
//! Фигуры склеиваются в несколько общих мешей — по одному на вид и мастей.
use super::fire::puff;
use super::geom::*;
use super::nature::terrain_h;
use super::{Art, Blockers, CLEAR_R, FOREST_R};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use frostbound::sim;
use std::f32::consts::{PI, TAU};

// ---------- виды ----------
const SP_DEER: u8 = 0;
const SP_HARE: u8 = 1;
const SP_FOX: u8 = 2;
const SP_WOLF: u8 = 3;
const SP_RAVEN: u8 = 4;
const SP_GROUSE: u8 = 5;
const SP_BOAR: u8 = 6;
const SP_BEAR: u8 = 7;
const SP_OWL: u8 = 8;
const SP_ERMINE: u8 = 9;
const SP_LYNX: u8 = 10;
const SP_RAM: u8 = 11;
const SP_MOOSE: u8 = 12;
const SP_CAT: u8 = 13;

// ---------- состояния ----------
const ST_IDLE: u8 = 0;
const ST_WALK: u8 = 1;
const ST_FEED: u8 = 2;
const ST_FLEE: u8 = 3;
const ST_BED: u8 = 4;
const ST_FLY: u8 = 5;

/// Ярко освещённый и натоптанный круг у генератора и кострищ.
const FIRE_R: f32 = 26.0;
/// Сколько групповых слотов заводим под куропаток и воронов.
const N_ANCHORS: usize = 17;

// ---------- палитра зимнего леса ----------
const DEER_W: [u8; 3] = [152, 134, 116];
const DEER_S: [u8; 3] = [124, 90, 60];
const HARE_W: [u8; 3] = [238, 243, 250];
const HARE_G: [u8; 3] = [172, 164, 156];
const FOX_R: [u8; 3] = [196, 96, 40];
const FOX_P: [u8; 3] = [214, 142, 82];
const WOLF_G: [u8; 3] = [122, 124, 132];
const WOLF_L: [u8; 3] = [162, 162, 160];
const RAVEN: [u8; 3] = [26, 28, 38];
const GROUSE: [u8; 3] = [134, 108, 84];
const BULL: [u8; 3] = [94, 98, 112];
const BOAR: [u8; 3] = [94, 86, 78];
const BEAR: [u8; 3] = [112, 97, 86];
const OWL_D: [u8; 3] = [146, 144, 147];
const ERMINE: [u8; 3] = [236, 238, 240];
const LYNX: [u8; 3] = [166, 154, 138];
const RAM: [u8; 3] = [222, 214, 196];
const MOOSE: [u8; 3] = [120, 96, 74];
const CAT: [u8; 3] = [136, 140, 150];
const BELLY: [u8; 3] = [236, 238, 236];
const INK: [u8; 3] = [32, 28, 30];

fn co(a: [u8; 3]) -> Color {
    c(a[0], a[1], a[2])
}
/// Осветлить (k > 0) или затемнить (k < 0) цвет.
fn tint(col: Color, k: f32) -> Color {
    if k >= 0.0 {
        col.mix(&Color::WHITE, k.min(1.0))
    } else {
        col.mix(&Color::BLACK, (-k).min(1.0))
    }
}

// ---------- геометрия ----------

/// Нога копытного: от сустава вниз, с копытцем. Начало координат — в суставе.
fn hoof_leg(bm: &Mesh, len: f32, w: f32, fur: Color, hoof: Color, bend: f32) -> Mesh {
    let mut b = MeshBuf::new();
    let knee = Vec3::new(0.0, -len * 0.52, bend * 0.4);
    let foot = Vec3::new(0.0, -len, bend);
    strut(&mut b, bm, Vec3::ZERO, knee, w * 1.25, fur);
    strut(&mut b, bm, knee, foot, w * 0.85, tint(fur, -0.2));
    b.sized(
        bm,
        Vec3::new(0.0, -len + w * 0.4, bend + w * 0.5),
        Vec3::new(w * 1.2, w * 1.8, w * 2.1),
        hoof,
    );
    b.build()
}

/// Хвост: растёт из начала координат по направлению `dir`, кончик другого цвета.
fn tail_mesh(
    bm: &Mesh,
    sph: &Mesh,
    dir: Vec3,
    len: f32,
    w0: f32,
    w1: f32,
    droop: f32,
    fur: Color,
    tip: Color,
) -> Mesh {
    let mut b = MeshBuf::new();
    let d = dir.normalize_or_zero() * len;
    let mid = d * 0.55 + Vec3::Y * (-droop * len * 0.4);
    let end = d + Vec3::Y * (-droop * len);
    strut(&mut b, bm, Vec3::ZERO, mid, w0, fur);
    strut(&mut b, bm, mid, end, w1, fur);
    b.add(
        sph,
        Transform::from_translation(end).with_scale(Vec3::splat(w1 * 2.2)),
        tip,
    );
    b.build()
}

/// Олень: узкий корпус, тонкая шея, белые «зеркала» на крупе, рога у самцов.
fn deer_body(coat: [u8; 3], male: bool, bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.4);
    let light = tint(fur, 0.28);
    let white = co(BELLY);
    let ink = co(INK);
    let bone = c(214, 200, 172);
    // корпус: грудь шире, пояс уже
    b.sized(
        bm,
        Vec3::new(0.0, 1.06, -0.06),
        Vec3::new(0.6, 0.66, 1.28),
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.2, 0.42),
        Vec3::new(0.56, 0.6, 0.52),
        Quat::from_rotation_x(-0.24),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.06, -0.7).with_scale(Vec3::new(1.08, 1.14, 1.0)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.76, -0.04),
        Vec3::new(0.5, 0.18, 1.12),
        light,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 1.38, -0.1),
        Vec3::new(0.54, 0.14, 1.24),
        tint(fur, 0.08),
    );
    // белые поля на крупе
    b.sized(
        bm,
        Vec3::new(0.0, 1.18, -0.98),
        Vec3::new(0.48, 0.4, 0.1),
        white,
    );
    // шея
    strut(
        &mut b,
        bm,
        Vec3::new(0.0, 1.22, 0.48),
        Vec3::new(0.0, 1.78, 0.86),
        0.3,
        fur,
    );
    // голова с тёмным рылом
    b.rot(
        bm,
        Vec3::new(0.0, 1.9, 1.02),
        Vec3::new(0.24, 0.3, 0.6),
        Quat::from_rotation_x(-0.28),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 1.82, 1.3),
        Vec3::new(0.18, 0.16, 0.24),
        dark,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.86, 1.42).with_scale(Vec3::splat(0.11)),
        ink,
    );
    for sx in [-1.0f32, 1.0] {
        let ear = Quat::from_rotation_z(sx * 0.42) * Quat::from_rotation_x(-0.5);
        b.rot(
            cone,
            Vec3::new(sx * 0.16, 2.02, 0.92),
            Vec3::new(0.2, 0.34, 0.12),
            ear,
            fur,
        );
        b.rot(
            cone,
            Vec3::new(sx * 0.16, 2.0, 0.92),
            Vec3::new(0.12, 0.2, 0.08),
            ear,
            tint(fur, -0.3),
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.12, 1.96, 1.16).with_scale(Vec3::splat(0.075)),
            ink,
        );
    }
    // рога: ствол с тремя отростками
    if male {
        for sx in [-1.0f32, 1.0] {
            let base = Vec3::new(sx * 0.1, 2.08, 0.92);
            let top = Vec3::new(sx * 0.22, 2.62, 0.7);
            strut(&mut b, bm, base, top, 0.08, bone);
            for (t, th) in [(0.34f32, 0.36f32), (0.6, 0.44), (0.84, 0.32)] {
                let pv = base.lerp(top, t);
                strut(
                    &mut b,
                    bm,
                    pv,
                    pv + Vec3::new(sx * th * 0.75, th, th * 0.45),
                    0.062,
                    bone,
                );
            }
            strut(
                &mut b,
                bm,
                top,
                top + Vec3::new(sx * 0.12, 0.28, -0.24),
                0.062,
                bone,
            );
        }
    }
    b.build()
}

/// Заяц-беляк: круглый ком, длинные уши с тёмными концами.
fn hare_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.22);
    let ink = co(INK);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.3, -0.1).with_scale(Vec3::new(0.64, 0.58, 0.92)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.36, 0.18).with_scale(Vec3::new(0.52, 0.5, 0.5)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.44, 0.44).with_scale(Vec3::splat(0.34)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.4, -0.56).with_scale(Vec3::splat(0.26)),
        dark,
    );
    for sx in [-1.0f32, 1.0] {
        let ear = Quat::from_rotation_z(sx * 0.2) * Quat::from_rotation_x(-0.3);
        b.rot(
            bm,
            Vec3::new(sx * 0.07, 0.62, 0.4),
            Vec3::new(0.09, 0.36, 0.06),
            ear,
            fur,
        );
        b.rot(
            bm,
            Vec3::new(sx * 0.105, 0.82, 0.34),
            Vec3::new(0.085, 0.12, 0.058),
            ear,
            ink,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.1, 0.48, 0.55).with_scale(Vec3::splat(0.06)),
            ink,
        );
    }
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.42, 0.6).with_scale(Vec3::splat(0.07)),
        tint(fur, -0.5),
    );
    b.build()
}

/// Лисица: рыжий корпус, белая грудь, чёрные «чулки», острая морда.
fn fox_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.5);
    let white = c(240, 236, 226);
    let ink = co(INK);
    b.sized(
        bm,
        Vec3::new(0.0, 0.56, -0.04),
        Vec3::new(0.42, 0.4, 0.9),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.58, -0.5).with_scale(Vec3::new(0.46, 0.44, 0.42)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.46, 0.24),
        Vec3::new(0.36, 0.28, 0.44),
        white,
    );
    // голова
    b.rot(
        bm,
        Vec3::new(0.0, 0.72, 0.5),
        Vec3::new(0.32, 0.3, 0.34),
        Quat::from_rotation_x(-0.16),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.68, 0.62),
        Vec3::new(0.2, 0.32, 0.2),
        Quat::from_rotation_x(PI / 2.0 - 0.08),
        ink,
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.11, 0.86, 0.46),
            Vec3::new(0.16, 0.24, 0.09),
            Quat::from_rotation_z(sx * 0.22),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.11, 0.78, 0.6).with_scale(Vec3::splat(0.055)),
            ink,
        );
    }
    b.build()
}

/// Волк: сухощавый, длинноногий, с тёмной гривой на холке.
fn wolf_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let cape = tint(fur, -0.35);
    let light = tint(fur, 0.3);

    let amber = c(226, 166, 58);
    b.sized(
        bm,
        Vec3::new(0.0, 1.04, -0.08),
        Vec3::new(0.5, 0.52, 1.24),
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.14, 0.38),
        Vec3::new(0.54, 0.46, 0.5),
        Quat::from_rotation_x(-0.14),
        cape,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.98, -0.68).with_scale(Vec3::new(0.48, 0.5, 0.5)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.78, -0.06),
        Vec3::new(0.42, 0.16, 1.06),
        light,
    );
    // шея и голова
    strut(
        &mut b,
        bm,
        Vec3::new(0.0, 1.16, 0.5),
        Vec3::new(0.0, 1.42, 0.86),
        0.34,
        cape,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.52, 1.04),
        Vec3::new(0.28, 0.3, 0.5),
        Quat::from_rotation_x(-0.1),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 1.46, 1.2),
        Vec3::new(0.18, 0.34, 0.18),
        Quat::from_rotation_x(PI / 2.0 - 0.1),
        tint(fur, -0.5),
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.11, 1.66, 0.94),
            Vec3::new(0.16, 0.26, 0.1),
            Quat::from_rotation_z(sx * 0.2),
            cape,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.1, 1.58, 1.14).with_scale(Vec3::splat(0.062)),
            amber,
        );
    }
    b.build()
}

/// Ворон: плотный чёрный корпус с синим отливом на спине.
fn raven_body(bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(RAVEN);
    let blue = tint(fur, 0.16).mix(&c(70, 92, 150), 0.35);
    let beak = c(66, 66, 74);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.28, -0.02).with_scale(Vec3::new(0.5, 0.56, 1.0)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.34, 0.02),
        Vec3::new(0.46, 0.34, 0.6),
        blue,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.42, 0.3).with_scale(Vec3::splat(0.34)),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.4, 0.42),
        Vec3::new(0.1, 0.2, 0.1),
        Quat::from_rotation_x(PI / 2.0 - 0.1),
        beak,
    );
    for sx in [-1.0f32, 1.0] {
        b.add(
            sph,
            Transform::from_xyz(sx * 0.09, 0.46, 0.36).with_scale(Vec3::splat(0.07)),
            c(226, 166, 58),
        );
    }
    b.build()
}

/// Крыло птицы: плоская лопасть от запястья вбок; `side` = +1 вправо, -1 влево.
fn wing_mesh(bm: &Mesh, side: f32, len: f32, w: f32, col: Color) -> Mesh {
    let mut b = MeshBuf::new();
    strut(
        &mut b,
        bm,
        Vec3::ZERO,
        Vec3::new(side * len * 0.55, 0.02, -0.02),
        w * 1.6,
        col,
    );
    b.rot(
        bm,
        Vec3::new(side * len * 0.78, 0.0, -0.07),
        Vec3::new(len * 0.52, w * 0.8, w * 3.4),
        Quat::from_rotation_y(side * 0.24),
        col,
    );
    b.build()
}

/// Куропатка или снегирь: пушистый комок, у снаря — серая спинка и красная грудка.
fn grouse_body(bull: bool, bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let ink = co(INK);
    let (body, breast, cap) = if bull {
        (co(BULL), c(198, 62, 52), ink)
    } else {
        (co(GROUSE), c(198, 178, 150), tint(co(GROUSE), -0.4))
    };
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.16, -0.02).with_scale(Vec3::new(0.4, 0.4, 0.52)),
        body,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.17, 0.14).with_scale(Vec3::splat(0.3)),
        breast,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.27, 0.2).with_scale(Vec3::splat(0.22)),
        if bull { ink } else { body },
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.26, 0.3),
        Vec3::new(0.07, 0.11, 0.07),
        Quat::from_rotation_x(PI / 2.0),
        c(212, 190, 120),
    );
    b.rot(
        bm,
        Vec3::new(0.0, 0.16, -0.3),
        Vec3::new(0.16, 0.05, 0.24),
        Quat::from_rotation_x(0.35),
        cap,
    );
    for sx in [-1.0f32, 1.0] {
        b.add(
            sph,
            Transform::from_xyz(sx * 0.07, 0.3, 0.26).with_scale(Vec3::splat(0.05)),
            ink,
        );
        b.rot(
            bm,
            Vec3::new(sx * 0.12, 0.18, 0.0),
            Vec3::new(0.16, 0.05, 0.18),
            Quat::from_rotation_z(sx * 0.2),
            cap,
        );
    }
    b.build()
}

/// Кабан: приземистый, щетинистый, с рылом и клыками.
fn boar_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.4);
    let light = tint(fur, 0.25);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.62, -0.05).with_scale(Vec3::new(0.8, 0.72, 1.2)),
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 0.86, 0.08),
        Vec3::new(0.66, 0.32, 0.84),
        Quat::from_rotation_x(-0.12),
        dark,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.56, 0.48),
        Vec3::new(0.62, 0.56, 0.52),
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 0.64, 0.92),
        Vec3::new(0.42, 0.42, 0.5),
        Quat::from_rotation_x(-0.22),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.56, 1.2),
        Vec3::new(0.26, 0.3, 0.22),
        Quat::from_rotation_x(PI / 2.0 - 0.12),
        light,
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.17, 0.88, 0.76),
            Vec3::new(0.14, 0.22, 0.08),
            Quat::from_rotation_z(sx * 0.3),
            dark,
        );
        b.rot(
            cone,
            Vec3::new(sx * 0.17, 0.6, 1.12),
            Vec3::new(0.05, 0.16, 0.05),
            Quat::from_rotation_x(0.5),
            c(232, 226, 206),
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.15, 0.72, 1.0).with_scale(Vec3::splat(0.045)),
            co(INK),
        );
    }
    b.build()
}

/// Медведь: тяжёлый бурый корпус, горб над лопатками, круглые уши.
fn bear_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.35);
    let light = tint(fur, 0.3);
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.06, 0.0).with_scale(Vec3::new(1.05, 1.0, 1.5)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.36, 0.5).with_scale(Vec3::new(0.86, 0.72, 0.8)),
        dark,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.74, 0.0),
        Vec3::new(0.84, 0.24, 1.2),
        light,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.24, 1.0).with_scale(Vec3::new(0.74, 0.68, 0.72)),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 1.16, 1.34),
        Vec3::new(0.3, 0.34, 0.3),
        Quat::from_rotation_x(PI / 2.0),
        light,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.18, 1.46).with_scale(Vec3::splat(0.1)),
        co(INK),
    );
    for sx in [-1.0f32, 1.0] {
        b.add(
            sph,
            Transform::from_xyz(sx * 0.32, 1.56, 0.9).with_scale(Vec3::splat(0.17)),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.19, 1.32, 1.26).with_scale(Vec3::splat(0.07)),
            co(INK),
        );
    }
    b.build()
}

/// Горностай: тонкий белый силуэт, тёмные глазки-бусинки.
fn ermine_body(coat: [u8; 3], _bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let ink = co(INK);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.32, -0.04).with_scale(Vec3::new(0.36, 0.34, 0.96)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.43, 0.26).with_scale(Vec3::new(0.34, 0.32, 0.34)),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.42, 0.45),
        Vec3::new(0.15, 0.2, 0.15),
        Quat::from_rotation_x(PI / 2.0),
        tint(fur, -0.25),
    );
    for sx in [-1.0f32, 1.0] {
        b.add(
            sph,
            Transform::from_xyz(sx * 0.13, 0.57, 0.28).with_scale(Vec3::new(0.1, 0.15, 0.07)),
            fur,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.1, 0.48, 0.42).with_scale(Vec3::splat(0.045)),
            ink,
        );
    }
    b.build()
}

/// Филин: крупная голова с перьевыми «ушками», янтарные глаза, пёстрая грудь.
fn owl_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.38);
    let light = tint(fur, 0.38);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.34, -0.02).with_scale(Vec3::new(0.64, 0.68, 1.0)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.38, 0.08),
        Vec3::new(0.56, 0.3, 0.72),
        light,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.64, 0.28).with_scale(Vec3::new(0.66, 0.58, 0.58)),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.58, 0.54),
        Vec3::new(0.12, 0.18, 0.12),
        Quat::from_rotation_x(PI / 2.0 - 0.15),
        c(60, 56, 52),
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.21, 0.9, 0.28),
            Vec3::new(0.15, 0.28, 0.1),
            Quat::from_rotation_z(sx * 0.36),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.19, 0.7, 0.5).with_scale(Vec3::splat(0.115)),
            c(240, 170, 46),
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.19, 0.7, 0.57).with_scale(Vec3::splat(0.06)),
            co(INK),
        );
    }
    b.build()
}

/// Рысь: упитанная, с кисточками на ушах, густой воротник и короткий хвост.
fn lynx_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.35);
    let light = tint(fur, 0.25);
    b.sized(
        bm,
        Vec3::new(0.0, 0.6, -0.04),
        Vec3::new(0.44, 0.44, 0.92),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.62, -0.46).with_scale(Vec3::new(0.46, 0.46, 0.44)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.66, 0.4).with_scale(Vec3::new(0.42, 0.44, 0.32)),
        light,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.46, 0.1),
        Vec3::new(0.38, 0.2, 0.5),
        light,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 0.84, 0.56),
        Vec3::new(0.34, 0.3, 0.32),
        Quat::from_rotation_x(-0.12),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.78, 0.76),
        Vec3::new(0.18, 0.24, 0.16),
        Quat::from_rotation_x(PI / 2.0 - 0.1),
        dark,
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.13, 1.0, 0.5),
            Vec3::new(0.14, 0.2, 0.08),
            Quat::from_rotation_z(sx * 0.24),
            fur,
        );
        b.rot(
            cone,
            Vec3::new(sx * 0.16, 1.12, 0.48),
            Vec3::new(0.05, 0.16, 0.04),
            Quat::from_rotation_z(sx * 0.3),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.12, 0.9, 0.66).with_scale(Vec3::splat(0.055)),
            c(196, 214, 150),
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.2, 0.74, -0.12).with_scale(Vec3::new(0.06, 0.03, 0.08)),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.18, 0.68, 0.14).with_scale(Vec3::new(0.05, 0.03, 0.07)),
            dark,
        );
    }
    b.build()
}

/// Баран: шерстяной ком и голова с роговыми спиралями у щёк.
fn ram_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let wool = co(coat);
    let dark = tint(wool, -0.25);
    let face = tint(wool, -0.12);
    let horn = c(196, 176, 140);
    let ink = co(INK);
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.66, -0.06).with_scale(Vec3::new(0.62, 0.6, 0.98)),
        wool,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.72, 0.34).with_scale(Vec3::new(0.56, 0.56, 0.5)),
        wool,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.6, -0.5).with_scale(Vec3::new(0.5, 0.5, 0.46)),
        dark,
    );
    strut(
        &mut b,
        bm,
        Vec3::new(0.0, 0.78, 0.5),
        Vec3::new(0.0, 0.98, 0.72),
        0.28,
        face,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.02, 0.86),
        Vec3::new(0.26, 0.28, 0.42),
        Quat::from_rotation_x(-0.2),
        face,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.96, 1.08),
        Vec3::new(0.16, 0.2, 0.14),
        Quat::from_rotation_x(PI / 2.0 - 0.15),
        tint(face, -0.35),
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.12, 1.14, 0.74),
            Vec3::new(0.1, 0.16, 0.06),
            Quat::from_rotation_z(sx * 0.6),
            face,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.1, 1.06, 0.96).with_scale(Vec3::splat(0.05)),
            ink,
        );
        // спираль рога: дуга вокруг щеки, сужающаяся к концу
        let cx = sx * 0.2;
        let cy = 1.1f32;
        let cz = 0.72f32;
        let mut prev = Vec3::new(cx, cy + 0.26, cz + 0.04);
        for i in 1..=6 {
            let t = i as f32 / 6.0;
            let a = -0.2 + t * 4.0;
            let r = 0.26 - t * 0.16;
            let pt = Vec3::new(cx, cy + a.cos() * r, cz + a.sin() * r);
            strut(&mut b, bm, prev, pt, 0.1 - t * 0.04, horn);
            prev = pt;
        }
    }
    b.build()
}

/// Лось: высокий в холке, длинные ноги, широкие ладонные рога и подбородный подвес.
fn moose_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.35);
    let ink = co(INK);
    let antler = c(150, 128, 96);
    b.sized(
        bm,
        Vec3::new(0.0, 1.14, -0.06),
        Vec3::new(0.66, 0.72, 1.3),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.34, 0.44).with_scale(Vec3::new(0.6, 0.5, 0.6)),
        dark,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.08, -0.68).with_scale(Vec3::new(0.56, 0.56, 0.5)),
        fur,
    );
    strut(
        &mut b,
        bm,
        Vec3::new(0.0, 1.3, 0.6),
        Vec3::new(0.0, 1.86, 0.94),
        0.34,
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.92, 1.1),
        Vec3::new(0.3, 0.32, 0.62),
        Quat::from_rotation_x(-0.3),
        fur,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.8, 1.42),
        Vec3::new(0.24, 0.2, 0.4),
        Quat::from_rotation_x(-0.3),
        dark,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 1.76, 1.62).with_scale(Vec3::splat(0.12)),
        ink,
    );
    b.rot(
        bm,
        Vec3::new(0.0, 1.6, 1.14),
        Vec3::new(0.18, 0.3, 0.16),
        Quat::from_rotation_x(0.5),
        dark,
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.14, 2.06, 0.94),
            Vec3::new(0.12, 0.2, 0.08),
            Quat::from_rotation_z(sx * 0.7),
            fur,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.14, 1.98, 1.16).with_scale(Vec3::splat(0.06)),
            ink,
        );
        strut(
            &mut b,
            bm,
            Vec3::new(sx * 0.12, 2.1, 0.9),
            Vec3::new(sx * 0.3, 2.28, 0.88),
            0.07,
            antler,
        );
        b.rot(
            bm,
            Vec3::new(sx * 0.36, 2.36, 0.86),
            Vec3::new(0.52, 0.36, 0.1),
            Quat::from_rotation_z(sx * -0.5) * Quat::from_rotation_x(-0.2),
            antler,
        );
        strut(
            &mut b,
            bm,
            Vec3::new(sx * 0.42, 2.42, 0.86),
            Vec3::new(sx * 0.56, 2.64, 0.9),
            0.05,
            antler,
        );
        strut(
            &mut b,
            bm,
            Vec3::new(sx * 0.3, 2.44, 0.84),
            Vec3::new(sx * 0.34, 2.7, 0.8),
            0.05,
            antler,
        );
    }
    b.build()
}

/// Кот: стройный серый силуэт, жёлтые глаза, хвост трубой.
fn cat_body(coat: [u8; 3], bm: &Mesh, sph: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let dark = tint(fur, -0.3);
    let light = tint(fur, 0.28);
    b.sized(
        bm,
        Vec3::new(0.0, 0.42, -0.06),
        Vec3::new(0.3, 0.3, 0.72),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.44, -0.4).with_scale(Vec3::new(0.3, 0.3, 0.3)),
        fur,
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.34, 0.16),
        Vec3::new(0.26, 0.2, 0.34),
        light,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.62, 0.44).with_scale(Vec3::new(0.26, 0.24, 0.24)),
        fur,
    );
    b.rot(
        cone,
        Vec3::new(0.0, 0.56, 0.62),
        Vec3::new(0.1, 0.12, 0.08),
        Quat::from_rotation_x(PI / 2.0),
        tint(fur, -0.4),
    );
    for sx in [-1.0f32, 1.0] {
        b.rot(
            cone,
            Vec3::new(sx * 0.12, 0.8, 0.4),
            Vec3::new(0.1, 0.16, 0.05),
            Quat::from_rotation_z(sx * 0.28),
            fur,
        );
        b.rot(
            cone,
            Vec3::new(sx * 0.12, 0.79, 0.41),
            Vec3::new(0.06, 0.1, 0.03),
            Quat::from_rotation_z(sx * 0.28),
            dark,
        );
        b.add(
            sph,
            Transform::from_xyz(sx * 0.09, 0.64, 0.62).with_scale(Vec3::splat(0.05)),
            c(232, 190, 60),
        );
    }
    b.build()
}

/// Слежавшийся ком в снежной ямке: так выглядит зверь, пережидающий бурю.
fn bed_mound(coat: [u8; 3], sph: &Mesh, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let fur = co(coat);
    let snow = tint(fur, 0.22);
    b.add(
        ico,
        Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(1.5, 0.8, 1.8)),
        fur,
    );
    b.add(
        sph,
        Transform::from_xyz(0.0, 0.34, -0.2).with_scale(Vec3::new(1.5, 0.8, 1.5)),
        snow,
    );
    b.build()
}

// ---------- компоненты ----------

/// Конечность зверя: нога, хвост или крыло.
#[derive(Component)]
pub struct AnimalLeg;

/// Одна особь. Поведение — таймеровый автомат, без ресурсов и без аллокаций в кадре.
#[derive(Component)]
pub struct Animal {
    sp: u8,
    st: u8,
    grp: u8,
    vel: Vec2,
    tgt: Vec2,
    home: Vec2,
    tmr: f32,
    phase: f32,
    spd: f32,
    rmin: f32,
    rmax: f32,
    rad: f32,
    h: f32,
    fly: f32,
    alt: f32,
    orb: f32,
    yaw: f32,
    alarm: f32,
    legs: [Entity; 4],
    tail: Entity,
    stand: Handle<Mesh>,
    mound: Handle<Mesh>,
}

/// Снимок на прошлый кадр — для стаи и реакции на хищника.
#[derive(Clone, Copy)]
pub struct Probe {
    p: Vec2,
    y: f32,
    sp: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Anchor {
    p: Vec2,
    n: f32,
}

fn slot_of(sp: u8, grp: u8) -> usize {
    match sp {
        SP_GROUSE => 5 + (grp as usize % 4),
        SP_RAVEN => 4,
        SP_BOAR => 9,
        SP_BEAR => 10,
        SP_OWL => 11,
        SP_ERMINE => 12,
        SP_LYNX => 13,
        SP_RAM => 14,
        SP_MOOSE => 15,
        SP_CAT => 16,
        _ => sp as usize,
    }
}

/// Кто кого гоняет.
fn hunts(pred: u8, prey: u8) -> bool {
    matches!(
        (pred, prey),
        (SP_WOLF, SP_DEER)
            | (SP_WOLF, SP_HARE)
            | (SP_WOLF, SP_GROUSE)
            | (SP_WOLF, SP_FOX)
            | (SP_WOLF, SP_ERMINE)
            | (SP_FOX, SP_HARE)
            | (SP_FOX, SP_GROUSE)
            | (SP_FOX, SP_ERMINE)
            | (SP_BEAR, SP_DEER)
            | (SP_BEAR, SP_BOAR)
            | (SP_BEAR, SP_ERMINE)
            | (SP_ERMINE, SP_HARE)
            | (SP_ERMINE, SP_GROUSE)
            | (SP_WOLF, SP_RAM)
            | (SP_WOLF, SP_MOOSE)
            | (SP_WOLF, SP_CAT)
            | (SP_BEAR, SP_RAM)
            | (SP_BEAR, SP_MOOSE)
            | (SP_LYNX, SP_HARE)
            | (SP_LYNX, SP_GROUSE)
            | (SP_LYNX, SP_CAT)
            | (SP_LYNX, SP_ERMINE)
    )
}

/// Крылатые: ворон и филин.
fn is_flyer(sp: u8) -> bool {
    matches!(sp, SP_RAVEN | SP_OWL)
}

fn ring_point(rng: &mut Rng, r0: f32, r1: f32) -> Vec2 {
    let a = rng.f() * TAU;
    let r = rng.range(r0, r1.max(r0 + 1.0));
    Vec2::new(ops::cos(a), ops::sin(a)) * r
}

/// Держим точку в допустимом кольце.
fn clamp_band(rng: &mut Rng, p: Vec2, lo: f32, hi: f32) -> Vec2 {
    let r = p.length();
    if r > 0.5 {
        p * (r.clamp(lo, hi.max(lo + 2.0)) / r)
    } else {
        ring_point(rng, lo, hi)
    }
}

/// То же, но без генератора — вызывается каждый кадр.
fn clamp_band_raw(p: Vec2, lo: f32, hi: f32) -> Vec2 {
    let r = p.length();
    if r > 0.5 {
        p * (r.clamp(lo, hi.max(lo + 2.0)) / r)
    } else {
        p
    }
}

/// Точки крепления конечностей: четыре сустава плюс основание хвоста.
fn limb_spots(sp: u8) -> ([Vec3; 4], Vec3) {
    match sp {
        SP_DEER => (
            [
                Vec3::new(-0.2, 0.98, 0.44),
                Vec3::new(0.2, 0.98, 0.44),
                Vec3::new(-0.23, 0.96, -0.66),
                Vec3::new(0.23, 0.96, -0.66),
            ],
            Vec3::new(0.0, 1.3, -0.94),
        ),
        SP_FOX => (
            [
                Vec3::new(-0.14, 0.5, 0.28),
                Vec3::new(0.14, 0.5, 0.28),
                Vec3::new(-0.15, 0.48, -0.36),
                Vec3::new(0.15, 0.48, -0.36),
            ],
            Vec3::new(0.0, 0.68, -0.62),
        ),
        SP_WOLF => (
            [
                Vec3::new(-0.17, 1.0, 0.42),
                Vec3::new(0.17, 1.0, 0.42),
                Vec3::new(-0.18, 0.94, -0.62),
                Vec3::new(0.18, 0.94, -0.62),
            ],
            Vec3::new(0.0, 1.2, -0.84),
        ),
        SP_RAVEN => (
            [
                Vec3::new(0.09, 0.32, -0.02),
                Vec3::new(-0.09, 0.32, -0.02),
                Vec3::ZERO,
                Vec3::ZERO,
            ],
            Vec3::new(0.0, 0.3, -0.3),
        ),
        SP_BOAR => (
            [
                Vec3::new(-0.2, 0.56, 0.42),
                Vec3::new(0.2, 0.56, 0.42),
                Vec3::new(-0.2, 0.54, -0.42),
                Vec3::new(0.2, 0.54, -0.42),
            ],
            Vec3::new(0.0, 0.7, -0.72),
        ),
        SP_BEAR => (
            [
                Vec3::new(-0.32, 0.92, 0.52),
                Vec3::new(0.32, 0.92, 0.52),
                Vec3::new(-0.32, 0.88, -0.62),
                Vec3::new(0.32, 0.88, -0.62),
            ],
            Vec3::new(0.0, 1.05, -0.92),
        ),
        SP_OWL => (
            [
                Vec3::new(0.14, 0.34, -0.04),
                Vec3::new(-0.14, 0.34, -0.04),
                Vec3::ZERO,
                Vec3::ZERO,
            ],
            Vec3::new(0.0, 0.32, -0.36),
        ),
        SP_ERMINE => (
            [
                Vec3::new(-0.1, 0.26, 0.2),
                Vec3::new(0.1, 0.26, 0.2),
                Vec3::new(-0.1, 0.26, -0.24),
                Vec3::new(0.1, 0.26, -0.24),
            ],
            Vec3::new(0.0, 0.36, -0.42),
        ),
        SP_LYNX => (
            [
                Vec3::new(-0.14, 0.5, 0.26),
                Vec3::new(0.14, 0.5, 0.26),
                Vec3::new(-0.15, 0.48, -0.3),
                Vec3::new(0.15, 0.48, -0.3),
            ],
            Vec3::new(0.0, 0.62, -0.56),
        ),
        SP_RAM => (
            [
                Vec3::new(-0.16, 0.62, 0.3),
                Vec3::new(0.16, 0.62, 0.3),
                Vec3::new(-0.17, 0.6, -0.34),
                Vec3::new(0.17, 0.6, -0.34),
            ],
            Vec3::new(0.0, 0.74, -0.6),
        ),
        SP_MOOSE => (
            [
                Vec3::new(-0.24, 1.1, 0.5),
                Vec3::new(0.24, 1.1, 0.5),
                Vec3::new(-0.26, 1.06, -0.6),
                Vec3::new(0.26, 1.06, -0.6),
            ],
            Vec3::new(0.0, 1.24, -0.98),
        ),
        SP_CAT => (
            [
                Vec3::new(-0.1, 0.34, 0.2),
                Vec3::new(0.1, 0.34, 0.2),
                Vec3::new(-0.11, 0.32, -0.26),
                Vec3::new(0.11, 0.32, -0.26),
            ],
            Vec3::new(0.0, 0.5, -0.42),
        ),
        _ => ([Vec3::ZERO; 4], Vec3::ZERO),
    }
}

// ---------- рассадка ----------

/// Завести одну особь: тело плюс дети-конечности.
#[allow(clippy::too_many_arguments)]
fn one(
    commands: &mut Commands,
    art: &Art,
    rng: &mut Rng,
    sp: u8,
    grp: u8,
    p: Vec2,
    body: Handle<Mesh>,
    mound: Handle<Mesh>,
    limbs: &[&Handle<Mesh>],
    tail: Option<&Handle<Mesh>>,
    spd: f32,
    rmin: f32,
    rmax: f32,
    rad: f32,
    h: f32,
    alt: f32,
    shadow: bool,
) {
    let (spots, tail_at) = limb_spots(sp);
    let stand = body.clone();
    let mut legs = [Entity::PLACEHOLDER; 4];
    let mut kids: Vec<Entity> = Vec::new();
    for (k, lm) in limbs.iter().take(4).enumerate() {
        let mut e = commands.spawn((
            Mesh3d((*lm).clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_translation(spots[k]),
            Visibility::default(),
            AnimalLeg,
        ));
        if !shadow {
            e.insert(bevy::light::NotShadowCaster);
        }
        legs[k] = e.id();
        kids.push(legs[k]);
    }
    let mut tail_e = Entity::PLACEHOLDER;
    if let Some(tm) = tail {
        let mut e = commands.spawn((
            Mesh3d(tm.clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_translation(tail_at),
            Visibility::default(),
            AnimalLeg,
        ));
        if !shadow {
            e.insert(bevy::light::NotShadowCaster);
        }
        tail_e = e.id();
        kids.push(tail_e);
    }

    let yaw = rng.f() * TAU;
    let root = commands
        .spawn((
            Mesh3d(body),
            MeshMaterial3d(art.solid.clone()),
            Visibility::default(),
            Animal {
                sp,
                st: ST_IDLE,
                grp,
                vel: Vec2::ZERO,
                tgt: p,
                home: p,
                tmr: rng.range(0.2, 4.0),
                phase: rng.f() * TAU,
                spd,
                rmin,
                rmax,
                rad,
                h,
                fly: alt,
                alt,
                orb: rng.range(34.0, 86.0),
                yaw,
                alarm: 0.0,
                legs,
                tail: tail_e,
                stand,
                mound,
            },
            Transform::from_xyz(p.x, terrain_h(p.x, p.y) + alt, p.y)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(h)),
        ))
        .id();
    if !shadow {
        commands.entity(root).insert(bevy::light::NotShadowCaster);
    }
    if !kids.is_empty() {
        commands.entity(root).add_children(&kids);
    }
}

/// Звери и птицы зимнего леса.
pub fn spawn_fauna(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, rng: &mut Rng) {
    let bm = box_mesh();
    let sph = sphere_mesh(12);
    let ico = ico_mesh(1);
    let cone = cone_mesh(8);

    // олени: две масти, самцы с рогами; индекс = масть * 2 + пол
    let deer: Vec<Handle<Mesh>> = {
        let mut v = Vec::new();
        for coat in [DEER_W, DEER_S] {
            for male in [true, false] {
                v.push(meshes.add(deer_body(coat, male, &bm, &sph, &cone)));
            }
        }
        v
    };
    let deer_leg: Vec<Handle<Mesh>> = [DEER_W, DEER_S]
        .iter()
        .map(|&coat| {
            meshes.add(hoof_leg(
                &bm,
                0.98,
                0.11,
                tint(co(coat), -0.5),
                co(INK),
                0.07,
            ))
        })
        .collect();
    let deer_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.3, -1.0),
        0.3,
        0.13,
        0.17,
        0.2,
        tint(co(DEER_W), -0.35),
        co(BELLY),
    ));

    // зайцы
    let hare: Vec<Handle<Mesh>> = [HARE_W, HARE_G]
        .iter()
        .map(|&coat| meshes.add(hare_body(coat, &bm, &sph)))
        .collect();
    let hare_bed: Vec<Handle<Mesh>> = [HARE_W, HARE_G]
        .iter()
        .map(|&coat| meshes.add(bed_mound(coat, &sph, &ico)))
        .collect();

    // лисы
    let fox: Vec<Handle<Mesh>> = [FOX_R, FOX_P]
        .iter()
        .map(|&coat| meshes.add(fox_body(coat, &bm, &sph, &cone)))
        .collect();
    let fox_leg = meshes.add(hoof_leg(&bm, 0.5, 0.1, co(INK), co(INK), 0.03));
    let fox_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.12, -1.0),
        0.66,
        0.24,
        0.38,
        0.3,
        co(FOX_R),
        c(242, 238, 228),
    ));

    // волки
    let wolf: Vec<Handle<Mesh>> = [WOLF_G, WOLF_L]
        .iter()
        .map(|&coat| meshes.add(wolf_body(coat, &bm, &sph, &cone)))
        .collect();
    let wolf_leg = meshes.add(hoof_leg(
        &bm,
        0.98,
        0.13,
        tint(co(WOLF_G), -0.3),
        co(INK),
        0.05,
    ));
    let wolf_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, -0.3, -1.0),
        0.74,
        0.2,
        0.24,
        0.5,
        tint(co(WOLF_G), -0.15),
        tint(co(WOLF_G), -0.6),
    ));

    // вороны
    let raven = meshes.add(raven_body(&bm, &sph, &cone));
    let wing_r = meshes.add(wing_mesh(&bm, 1.0, 0.62, 0.05, tint(co(RAVEN), 0.12)));
    let wing_l = meshes.add(wing_mesh(&bm, -1.0, 0.62, 0.05, co(RAVEN)));
    let raven_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, -0.08, -1.0),
        0.3,
        0.15,
        0.17,
        0.04,
        tint(co(RAVEN), 0.08),
        tint(co(RAVEN), -0.2),
    ));

    // мелкие стайки
    let grouse = [
        meshes.add(grouse_body(false, &bm, &sph, &cone)),
        meshes.add(grouse_body(true, &bm, &sph, &cone)),
    ];
    let grouse_bed = [
        meshes.add(bed_mound(GROUSE, &sph, &ico)),
        meshes.add(bed_mound(BULL, &sph, &ico)),
    ];

    // --- стадо оленей у дальней кромки ---
    let herd = ring_point(rng, CLEAR_R + 40.0, FOREST_R - 70.0);
    for i in 0..(10 + (rng.f() * 5.0) as usize) {
        let male = i % 3 != 0;
        let coat = (i / 5) % 2;
        let vid = coat * 2 + male as usize;
        let off = Vec2::new(rng.range(-18.0, 18.0), rng.range(-18.0, 18.0));
        let p = clamp_band(rng, herd + off, CLEAR_R + 8.0, FOREST_R - 12.0);
        let spd = rng.range(2.0, 2.7);
        let h = rng.range(0.9, 1.1);
        let body = deer[vid].clone();
        let lg: &Handle<Mesh> = &deer_leg[coat];
        one(
            commands,
            art,
            rng,
            SP_DEER,
            0,
            p,
            body.clone(),
            body,
            &[lg, lg, lg, lg],
            Some(&deer_tail),
            spd,
            CLEAR_R + 6.0,
            FOREST_R - 10.0,
            0.9,
            h,
            0.0,
            true,
        );
    }

    // --- зайцы россыпью по всему лесу ---
    for _ in 0..(18 + (rng.f() * 7.0) as usize) {
        let v = (rng.f() * 2.0) as usize % 2;
        let spot = ring_point(rng, CLEAR_R + 14.0, FOREST_R - 10.0);
        let p = clamp_band(rng, spot, CLEAR_R + 10.0, FOREST_R - 6.0);
        let spd = rng.range(1.7, 2.4);
        let h = rng.range(0.66, 0.86);
        let body = hare[v].clone();
        let bed = hare_bed[v].clone();
        one(
            commands,
            art,
            rng,
            SP_HARE,
            0,
            p,
            body,
            bed,
            &[],
            None,
            spd,
            CLEAR_R + 10.0,
            FOREST_R - 6.0,
            0.32,
            h,
            0.0,
            false,
        );
    }

    // --- лисы вдоль кромки леса ---
    for _ in 0..(4 + (rng.f() * 3.0) as usize) {
        let v = (rng.f() * 2.0) as usize % 2;
        let spot = ring_point(rng, CLEAR_R + 14.0, FOREST_R - 34.0);
        let p = clamp_band(rng, spot, CLEAR_R + 8.0, FOREST_R - 22.0);
        let spd = rng.range(2.2, 2.9);
        let h = rng.range(0.8, 0.96);
        let body = fox[v].clone();
        let fl: &Handle<Mesh> = &fox_leg;
        one(
            commands,
            art,
            rng,
            SP_FOX,
            0,
            p,
            body.clone(),
            body,
            &[fl, fl, fl, fl],
            Some(&fox_tail),
            spd,
            CLEAR_R + 8.0,
            FOREST_R - 20.0,
            0.5,
            h,
            0.0,
            false,
        );
    }

    // --- стая волков у дальней границы ---
    let pack = ring_point(rng, FOREST_R - 80.0, FOREST_R - 18.0);
    for _ in 0..(5 + (rng.f() * 3.0) as usize) {
        let v = (rng.f() * 2.0) as usize % 2;
        let off = Vec2::new(rng.range(-15.0, 15.0), rng.range(-15.0, 15.0));
        let p = clamp_band(rng, pack + off, CLEAR_R + 8.0, FOREST_R - 8.0);
        let spd = rng.range(2.6, 3.4);
        let h = rng.range(0.82, 0.98);
        let body = wolf[v].clone();
        let wl: &Handle<Mesh> = &wolf_leg;
        one(
            commands,
            art,
            rng,
            SP_WOLF,
            0,
            p,
            body.clone(),
            body,
            &[wl, wl, wl, wl],
            Some(&wolf_tail),
            spd,
            CLEAR_R + 6.0,
            FOREST_R - 6.0,
            0.75,
            h,
            0.0,
            true,
        );
    }

    // --- вороны: половина кружит над городом, половина ходит по снегу ---
    for i in 0..(8 + (rng.f() * 5.0) as usize) {
        let air = i % 2 == 0;
        let p = if air {
            Vec2::new(rng.range(-45.0, 45.0), rng.range(-45.0, 45.0))
        } else {
            let ring = ring_point(rng, CLEAR_R + 5.0, CLEAR_R + 36.0);
            clamp_band(rng, ring, CLEAR_R + 4.0, FOREST_R - 12.0)
        };
        let spd = rng.range(6.0, 9.0);
        let h = rng.range(0.6, 0.78);
        let alt = if air { rng.range(22.0, 38.0) } else { 0.0 };
        let wr: &Handle<Mesh> = &wing_r;
        let wg: &Handle<Mesh> = &wing_l;
        one(
            commands,
            art,
            rng,
            SP_RAVEN,
            (i % 2) as u8,
            p,
            raven.clone(),
            raven.clone(),
            &[wr, wg],
            Some(&raven_tail),
            spd,
            CLEAR_R + 4.0,
            FOREST_R - 10.0,
            0.22,
            h,
            alt,
            false,
        );
    }

    // --- куропатки и снегири: стайки по 3-5 в кустах ---
    for f in 0..4 {
        let n = 3 + (rng.f() * 3.0) as usize;
        let ring = ring_point(rng, CLEAR_R + 16.0, FOREST_R - 44.0);
        let core = clamp_band(rng, ring, CLEAR_R + 9.0, FOREST_R - 16.0);
        for _ in 0..n {
            let off = Vec2::new(rng.range(-8.0, 8.0), rng.range(-8.0, 8.0));
            let p = clamp_band(rng, core + off, CLEAR_R + 9.0, FOREST_R - 15.0);
            let v = (f % 2 + (rng.f() * 3.0) as usize) % 2;
            let spd = rng.range(0.6, 1.0);
            let h = rng.range(0.9, 1.15);
            let body = grouse[v].clone();
            let bed = grouse_bed[v].clone();
            one(
                commands,
                art,
                rng,
                SP_GROUSE,
                f as u8,
                p,
                body,
                bed,
                &[],
                None,
                spd,
                CLEAR_R + 9.0,
                FOREST_R - 15.0,
                0.2,
                h,
                0.0,
                false,
            );
        }
    }

    // --- кабаны: плотное стадо в чаще, волков не боятся ---
    let boar = meshes.add(boar_body(BOAR, &bm, &sph, &cone));
    let boar_leg = meshes.add(hoof_leg(
        &bm,
        0.56,
        0.14,
        tint(co(BOAR), -0.45),
        co(INK),
        0.05,
    ));
    let boar_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.1, -1.0),
        0.24,
        0.08,
        0.06,
        0.8,
        tint(co(BOAR), -0.2),
        co(INK),
    ));
    let boar_herd = ring_point(rng, CLEAR_R + 34.0, FOREST_R - 80.0);
    for _ in 0..(6 + (rng.f() * 4.0) as usize) {
        let off = Vec2::new(rng.range(-13.0, 13.0), rng.range(-13.0, 13.0));
        let p = clamp_band(rng, boar_herd + off, CLEAR_R + 10.0, FOREST_R - 14.0);
        let spd = rng.range(1.5, 2.1);
        let h = rng.range(0.86, 1.06);
        let bl: &Handle<Mesh> = &boar_leg;
        one(
            commands,
            art,
            rng,
            SP_BOAR,
            0,
            p,
            boar.clone(),
            boar.clone(),
            &[bl, bl, bl, bl],
            Some(&boar_tail),
            spd,
            CLEAR_R + 10.0,
            FOREST_R - 12.0,
            0.72,
            h,
            0.0,
            true,
        );
    }

    // --- медведи: одиночки в глуши, сами охотятся на оленей и кабанов ---
    let bear = meshes.add(bear_body(BEAR, &bm, &sph, &cone));
    let bear_leg = meshes.add(hoof_leg(
        &bm,
        0.9,
        0.25,
        tint(co(BEAR), -0.35),
        co(INK),
        0.07,
    ));
    let bear_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.1, -1.0),
        0.22,
        0.16,
        0.14,
        0.0,
        tint(co(BEAR), -0.2),
        tint(co(BEAR), -0.2),
    ));
    for _ in 0..3 {
        let spot = ring_point(rng, FOREST_R - 115.0, FOREST_R - 36.0);
        let p = clamp_band(rng, spot, CLEAR_R + 30.0, FOREST_R - 18.0);
        let spd = rng.range(1.7, 2.3);
        let h = rng.range(0.96, 1.14);
        let wl: &Handle<Mesh> = &bear_leg;
        one(
            commands,
            art,
            rng,
            SP_BEAR,
            0,
            p,
            bear.clone(),
            bear.clone(),
            &[wl, wl, wl, wl],
            Some(&bear_tail),
            spd,
            CLEAR_R + 18.0,
            FOREST_R - 14.0,
            1.15,
            h,
            0.0,
            true,
        );
    }

    // --- горностаи: юркие белые хищники, гоняют зайцев и куропаток ---
    let erm = meshes.add(ermine_body(ERMINE, &bm, &sph, &cone));
    let erm_leg = meshes.add(hoof_leg(
        &bm,
        0.3,
        0.075,
        co(ERMINE),
        tint(co(ERMINE), -0.3),
        0.03,
    ));
    let erm_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.05, -1.0),
        0.44,
        0.1,
        0.09,
        0.12,
        co(ERMINE),
        co(INK),
    ));
    for _ in 0..(7 + (rng.f() * 4.0) as usize) {
        let spot = ring_point(rng, CLEAR_R + 12.0, FOREST_R - 30.0);
        let p = clamp_band(rng, spot, CLEAR_R + 8.0, FOREST_R - 16.0);
        let spd = rng.range(2.8, 3.7);
        let h = rng.range(0.74, 0.96);
        let el: &Handle<Mesh> = &erm_leg;
        one(
            commands,
            art,
            rng,
            SP_ERMINE,
            0,
            p,
            erm.clone(),
            erm.clone(),
            &[el, el, el, el],
            Some(&erm_tail),
            spd,
            CLEAR_R + 8.0,
            FOREST_R - 14.0,
            0.3,
            h,
            0.0,
            false,
        );
    }

    // --- рыси: одиночные охотницы в чаще ---
    let lynx = meshes.add(lynx_body(LYNX, &bm, &sph, &cone));
    let lynx_leg = meshes.add(hoof_leg(
        &bm,
        0.5,
        0.09,
        tint(co(LYNX), -0.4),
        co(INK),
        0.03,
    ));
    let lynx_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.35, -1.0),
        0.2,
        0.08,
        0.07,
        0.1,
        tint(co(LYNX), -0.1),
        tint(co(LYNX), -0.5),
    ));
    for _ in 0..(2 + (rng.f() * 2.0) as usize) {
        let spot = ring_point(rng, FOREST_R - 100.0, FOREST_R - 30.0);
        let p = clamp_band(rng, spot, CLEAR_R + 16.0, FOREST_R - 16.0);
        let spd = rng.range(2.6, 3.3);
        let h = rng.range(0.52, 0.64);
        let xl: &Handle<Mesh> = &lynx_leg;
        one(
            commands,
            art,
            rng,
            SP_LYNX,
            0,
            p,
            lynx.clone(),
            lynx.clone(),
            &[xl, xl, xl, xl],
            Some(&lynx_tail),
            spd,
            CLEAR_R + 12.0,
            FOREST_R - 12.0,
            0.45,
            h,
            0.0,
            true,
        );
    }

    // --- бараны: небольшое стадо у кромки леса ---
    let ram = meshes.add(ram_body(RAM, &bm, &sph, &cone));
    let ram_leg = meshes.add(hoof_leg(
        &bm,
        0.62,
        0.11,
        tint(co(RAM), -0.45),
        co(INK),
        0.04,
    ));
    let ram_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.1, -1.0),
        0.18,
        0.07,
        0.06,
        0.5,
        tint(co(RAM), -0.15),
        tint(co(RAM), -0.3),
    ));
    let ram_herd = ring_point(rng, CLEAR_R + 26.0, FOREST_R - 60.0);
    for _ in 0..(4 + (rng.f() * 3.0) as usize) {
        let off = Vec2::new(rng.range(-10.0, 10.0), rng.range(-10.0, 10.0));
        let p = clamp_band(rng, ram_herd + off, CLEAR_R + 12.0, FOREST_R - 14.0);
        let spd = rng.range(1.6, 2.2);
        let h = rng.range(0.78, 0.94);
        let rl: &Handle<Mesh> = &ram_leg;
        one(
            commands,
            art,
            rng,
            SP_RAM,
            0,
            p,
            ram.clone(),
            ram.clone(),
            &[rl, rl, rl, rl],
            Some(&ram_tail),
            spd,
            CLEAR_R + 10.0,
            FOREST_R - 12.0,
            0.55,
            h,
            0.0,
            true,
        );
    }

    // --- лоси: стадо в чаще, самые крупные звери леса ---
    let moose = meshes.add(moose_body(MOOSE, &bm, &sph, &cone));
    let moose_leg = meshes.add(hoof_leg(
        &bm,
        1.14,
        0.13,
        tint(co(MOOSE), -0.4),
        co(INK),
        0.06,
    ));
    let moose_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 0.1, -1.0),
        0.2,
        0.1,
        0.08,
        0.1,
        tint(co(MOOSE), -0.2),
        tint(co(MOOSE), -0.35),
    ));
    let moose_herd = ring_point(rng, CLEAR_R + 30.0, FOREST_R - 70.0);
    for _ in 0..(5 + (rng.f() * 3.0) as usize) {
        let off = Vec2::new(rng.range(-14.0, 14.0), rng.range(-14.0, 14.0));
        let p = clamp_band(rng, moose_herd + off, CLEAR_R + 12.0, FOREST_R - 14.0);
        let spd = rng.range(1.8, 2.5);
        let h = rng.range(1.2, 1.42);
        let ml: &Handle<Mesh> = &moose_leg;
        one(
            commands,
            art,
            rng,
            SP_MOOSE,
            0,
            p,
            moose.clone(),
            moose.clone(),
            &[ml, ml, ml, ml],
            Some(&moose_tail),
            spd,
            CLEAR_R + 10.0,
            FOREST_R - 12.0,
            0.9,
            h,
            0.0,
            true,
        );
    }

    // --- коты: любопытные жильцы кромки леса ---
    let cat = meshes.add(cat_body(CAT, &bm, &sph, &cone));
    let cat_leg = meshes.add(hoof_leg(
        &bm,
        0.32,
        0.055,
        tint(co(CAT), -0.25),
        co(INK),
        0.02,
    ));
    let cat_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, 1.0, -0.25),
        0.55,
        0.06,
        0.05,
        -0.75,
        tint(co(CAT), 0.05),
        tint(co(CAT), -0.25),
    ));
    for _ in 0..(3 + (rng.f() * 3.0) as usize) {
        let spot = ring_point(rng, CLEAR_R + 10.0, FOREST_R - 26.0);
        let p = clamp_band(rng, spot, CLEAR_R + 6.0, FOREST_R - 12.0);
        let spd = rng.range(1.6, 2.4);
        let h = rng.range(0.36, 0.46);
        let cl: &Handle<Mesh> = &cat_leg;
        one(
            commands,
            art,
            rng,
            SP_CAT,
            0,
            p,
            cat.clone(),
            cat.clone(),
            &[cl, cl, cl, cl],
            Some(&cat_tail),
            spd,
            CLEAR_R + 6.0,
            FOREST_R - 10.0,
            0.3,
            h,
            0.0,
            false,
        );
    }

    // --- филины: ночные птицы над кромкой леса ---
    let owl = meshes.add(owl_body(OWL_D, &bm, &sph, &cone));
    let owl_wr = meshes.add(wing_mesh(&bm, 1.0, 0.92, 0.08, tint(co(OWL_D), 0.16)));
    let owl_wl = meshes.add(wing_mesh(&bm, -1.0, 0.92, 0.08, tint(co(OWL_D), 0.06)));
    let owl_tail = meshes.add(tail_mesh(
        &bm,
        &sph,
        Vec3::new(0.0, -0.06, -1.0),
        0.36,
        0.2,
        0.24,
        0.02,
        tint(co(OWL_D), -0.1),
        tint(co(OWL_D), -0.32),
    ));
    for i in 0..4 {
        let p = ring_point(rng, CLEAR_R + 22.0, FOREST_R - 46.0);
        let spd = rng.range(5.4, 7.2);
        let h = rng.range(0.72, 0.88);
        let alt = rng.range(15.0, 27.0);
        let wr: &Handle<Mesh> = &owl_wr;
        let wg: &Handle<Mesh> = &owl_wl;
        one(
            commands,
            art,
            rng,
            SP_OWL,
            (i % 2) as u8,
            p,
            owl.clone(),
            owl.clone(),
            &[wr, wg],
            Some(&owl_tail),
            spd,
            CLEAR_R + 12.0,
            FOREST_R - 14.0,
            0.3,
            h,
            alt,
            false,
        );
    }
}

// ---------- поведение ----------

/// Снежный фонтанчик от рванувшего зверя.
fn kick(commands: &mut Commands, art: &Art, at: Vec3) {
    puff(
        commands,
        art,
        at + Vec3::Y * 0.25,
        Vec3::new(0.0, 1.2, 0.0),
        0.5,
        0.8,
        2.4,
        0.3,
        false,
        false,
    );
}

/// Новый замысел: состояние, сколько его держать и куда идти.
fn plan(a: &mut Animal, rng: &mut Rng, an: Anchor, storm: bool) {
    // в бурю все, кто на земле, ложатся в снег
    if storm && !is_flyer(a.sp) {
        a.st = ST_BED;
        a.fly = 0.0;
        a.tmr = rng.range(9.0, 22.0);
        return;
    }
    let f = rng.f();
    match a.sp {
        SP_DEER => {
            if f < 0.5 {
                a.st = ST_FEED;
                a.tmr = rng.range(4.0, 10.0);
            } else if f < 0.82 {
                a.st = ST_WALK;
                a.tmr = rng.range(3.0, 8.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(2.0, 6.0);
            }
        }
        SP_HARE => {
            if f < 0.45 {
                a.st = ST_FEED;
                a.tmr = rng.range(2.0, 5.0);
            } else if f < 0.86 {
                a.st = ST_WALK;
                a.tmr = rng.range(1.5, 4.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(1.0, 3.0);
            }
        }
        SP_FOX => {
            if f < 0.55 {
                a.st = ST_WALK;
                a.tmr = rng.range(4.0, 11.0);
            } else if f < 0.74 {
                a.st = ST_FEED;
                a.tmr = rng.range(2.0, 5.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(1.5, 4.0);
            }
        }
        SP_WOLF => {
            if f < 0.62 {
                a.st = ST_WALK;
                a.tmr = rng.range(5.0, 13.0);
            } else if f < 0.8 {
                a.st = ST_FEED;
                a.tmr = rng.range(3.0, 7.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(2.0, 6.0);
            }
        }
        SP_RAVEN => {
            // сидевший ворон иногда поднимается в стаю, летный — садится на снег
            let up = a.fly >= 1.0;
            let rise = !storm && !up && rng.f() < 0.3;
            let sit = storm || (!up && !rise) || f < 0.4;
            if sit {
                a.st = if f < 0.7 { ST_FEED } else { ST_IDLE };
                a.fly = 0.0;
                a.tmr = rng.range(5.0, 14.0);
            } else {
                a.st = ST_FLY;
                a.fly = a.alt;
                a.tmr = rng.range(12.0, 28.0);
            }
        }
        SP_BOAR => {
            if f < 0.5 {
                a.st = ST_FEED;
                a.tmr = rng.range(4.0, 10.0);
            } else if f < 0.8 {
                a.st = ST_WALK;
                a.tmr = rng.range(3.0, 8.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(2.0, 5.0);
            }
        }
        SP_BEAR => {
            if f < 0.55 {
                a.st = ST_WALK;
                a.tmr = rng.range(6.0, 15.0);
            } else if f < 0.78 {
                a.st = ST_FEED;
                a.tmr = rng.range(4.0, 9.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(3.0, 8.0);
            }
        }
        SP_OWL => {
            let up = a.fly >= 1.0;
            if !up && f < 0.45 && !storm {
                a.st = ST_IDLE;
                a.fly = 0.0;
                a.tmr = rng.range(4.0, 10.0);
            } else {
                a.st = ST_FLY;
                a.fly = a.alt;
                a.tmr = rng.range(14.0, 30.0);
            }
        }
        SP_ERMINE => {
            if f < 0.6 {
                a.st = ST_WALK;
                a.tmr = rng.range(2.0, 6.0);
            } else if f < 0.8 {
                a.st = ST_FEED;
                a.tmr = rng.range(1.0, 2.5);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(0.8, 2.0);
            }
        }
        SP_LYNX => {
            if f < 0.6 {
                a.st = ST_WALK;
                a.tmr = rng.range(3.0, 9.0);
            } else if f < 0.82 {
                a.st = ST_FEED;
                a.tmr = rng.range(1.5, 4.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(1.0, 3.0);
            }
        }
        SP_RAM | SP_MOOSE => {
            if f < 0.5 {
                a.st = ST_FEED;
                a.tmr = rng.range(4.0, 10.0);
            } else if f < 0.82 {
                a.st = ST_WALK;
                a.tmr = rng.range(3.0, 8.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(2.0, 6.0);
            }
        }
        SP_CAT => {
            if f < 0.4 {
                a.st = ST_FEED;
                a.tmr = rng.range(2.0, 5.0);
            } else if f < 0.8 {
                a.st = ST_WALK;
                a.tmr = rng.range(1.5, 4.0);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(1.0, 3.0);
            }
        }
        _ => {
            if f < 0.5 {
                a.st = ST_FEED;
                a.tmr = rng.range(1.2, 3.2);
            } else if f < 0.86 {
                a.st = ST_WALK;
                a.tmr = rng.range(0.7, 1.9);
            } else {
                a.st = ST_IDLE;
                a.tmr = rng.range(2.0, 6.0);
            }
        }
    }

    // цель: стадные держатся центра группы, одиночки — своей кочки
    let lo = a.rmin + 2.0;
    let hi = (a.rmax - 2.0).max(lo + 4.0);
    let social = matches!(a.sp, SP_DEER | SP_WOLF | SP_GROUSE | SP_BOAR | SP_RAM | SP_MOOSE);
    let mut tgt = if social && an.n > 0.5 {
        an.p + Vec2::new(rng.range(-9.0, 9.0), rng.range(-9.0, 9.0))
    } else {
        a.home + Vec2::new(rng.range(-15.0, 15.0), rng.range(-15.0, 15.0))
    };
    if a.st == ST_FEED {
        // кормёжка ищет открытую, защищённую от ветра поляну
        let mut best = tgt;
        let mut bs = -1.0f32;
        for _ in 0..3 {
            let q = tgt + Vec2::new(rng.range(-7.0, 7.0), rng.range(-7.0, 7.0));
            let sc = fbm(q.x * 0.02, q.y * 0.02);
            if sc > bs {
                bs = sc;
                best = q;
            }
        }
        tgt = best;
    }
    a.tgt = clamp_band(rng, tgt, lo, hi);

    // кочка, вокруг которой зверь крутится, понемногу смещается
    if rng.f() < 0.12 {
        let off = Vec2::new(rng.range(-12.0, 12.0), rng.range(-12.0, 12.0));
        a.home = clamp_band(rng, a.tgt + off, a.rmin + 4.0, a.rmax - 4.0);
    }
}

/// Частота шага (или взмаха) по виду.
fn gait_rate(sp: u8) -> f32 {
    match sp {
        SP_DEER => 5.0,
        SP_HARE => 6.6,
        SP_FOX => 7.6,
        SP_WOLF => 5.6,
        SP_RAVEN => 3.0,
        SP_BOAR => 7.0,
        SP_BEAR => 3.6,
        SP_OWL => 3.4,
        SP_ERMINE => 10.5,
        SP_LYNX => 7.4,
        SP_RAM => 4.4,
        SP_MOOSE => 3.4,
        SP_CAT => 8.4,
        _ => 9.0,
    }
}

pub fn animals(
    mut commands: Commands,
    time: Res<Time>,
    s: Res<Sess>,
    hud: Res<Hud>,
    art: Res<Art>,
    blockers: Res<Blockers>,
    mut rng: ResMut<Rng>,
    mut q: Query<(&mut Animal, &mut Transform, &mut Mesh3d), Without<AnimalLeg>>,
    mut legs: Query<&mut Transform, (With<AnimalLeg>, Without<Animal>)>,
    mut cue: ResMut<crate::audio::Queue>,
    // буферы стаи переиспользуются между кадрами, без аллокаций на кадр
    mut buf: Local<(Vec<Probe>, Vec<Anchor>)>,
) {
    if hud.screen != Screen::Play {
        return;
    }
    let paused = hud.screen == Screen::Play && s.speed == 0;
    let dt = if paused { 0.0 } else { time.delta_secs() };
    if dt <= 0.0 {
        return;
    }
    let dt = dt.min(0.12);
    let g = &s.game;
    let day = g.hour / 24.0;
    let ramp = sim::storm_ramp(day) as f32;
    let storm = ramp > 0.3 || (sim::storm_at(day) && ramp > 0.1);
    let bright = g.fuel_ok && g.heat > 0;
    let t = time.elapsed_secs();

    // снимок стаи: позиции и центры групп (переиспользуемые буферы)
    let (snap, anch) = &mut *buf;
    snap.clear();
    anch.clear();
    anch.resize(N_ANCHORS, Anchor::default());
    for (a, tr, _) in q.iter() {
        let p = Vec2::new(tr.translation.x, tr.translation.z);
        snap.push(Probe {
            p,
            y: tr.translation.y,
            sp: a.sp,
        });
        let k = slot_of(a.sp, a.grp);
        anch[k].p += p;
        anch[k].n += 1.0;
    }
    for x in anch.iter_mut() {
        if x.n > 0.5 {
            x.p *= 1.0 / x.n;
        }
    }

    for (mut a, mut tr, mut mesh) in q.iter_mut() {
        let p = Vec2::new(tr.translation.x, tr.translation.z);
        let r = p.length();
        let flyer = is_flyer(a.sp);
        let air = flyer && a.fly > 1.0;
        let an = anch[slot_of(a.sp, a.grp)];

        // --- рядом хищник: рвём когти ---
        if !flyer {
            for o in snap.iter() {
                if hunts(o.sp, a.sp) {
                    let d = p.distance(o.p);
                    if d < 14.0 && (o.y - tr.translation.y).abs() < 3.5 {
                        if a.st != ST_FLEE {
                            kick(&mut commands, &art, tr.translation);
                            // жертва поднимает тревогу голосом: волк воет, медведь рычит
                            if o.sp == SP_WOLF {
                                cue.items.push(crate::audio::Cue::Wolf);
                            } else if o.sp == SP_BEAR {
                                cue.items.push(crate::audio::Cue::Bear);
                            }
                        }
                        a.st = ST_FLEE;
                        a.tmr = a.tmr.max(1.4 + (14.0 - d) * 0.28);
                        a.alarm = 1.0;
                        let away = if r > 1.0 { p / r } else { Vec2::new(1.0, 0.0) };
                        a.tgt = clamp_band_raw(p + away * 34.0, a.rmin, a.rmax);
                    }
                }
            }
        }

        // --- огни города: разворот наружу ---
        let keep = FIRE_R
            + if matches!(a.sp, SP_WOLF | SP_BEAR | SP_LYNX) {
                14.0
            } else {
                0.0
            };
        if !air && bright && r < keep {
            let away = if r > 1.0 { p / r } else { Vec2::new(0.0, 1.0) };
            a.tgt = clamp_band_raw(away * (keep + 20.0), a.rmin, a.rmax);
            if a.st == ST_BED || a.st == ST_FEED || a.st == ST_IDLE {
                a.st = ST_WALK;
                a.tmr = a.tmr.max(2.5);
            }
        }

        // --- таймер состояний ---
        a.tmr -= dt;
        if storm && !flyer && a.st != ST_FLEE && a.st != ST_BED {
            // в бурю ложимся не гуртом, а каждый в свой момент
            a.tmr = a.tmr.min(rng.range(0.0, 0.8));
        }
        if a.tmr <= 0.0 {
            plan(&mut a, &mut rng, an, storm);
        }

        let base = match a.st {
            ST_FLEE => a.spd * if flyer { 2.0 } else { 2.7 },
            ST_WALK => a.spd,
            ST_FEED => a.spd * 0.24,
            ST_FLY => a.spd,
            _ => 0.0,
        };
        let v = base * if storm && a.st != ST_FLEE { 0.4 } else { 1.0 };

        // --- курс ---
        let mut to = a.tgt - p;
        if air {
            // две стаи кручат в разные стороны
            let dir = if a.grp == 0 { 1.0 } else { -1.0 };
            let ang = ops::atan2(p.y, p.x) + dt * dir * 0.55;
            let cr = r.max(8.0);
            let nr = cr + (a.orb - cr) * (dt * 0.7).min(1.0);
            a.tgt = Vec2::new(ops::cos(ang), ops::sin(ang)) * nr;
            to = a.tgt - p;
        }
        let dist = to.length();
        let mut vel = a.vel;
        if v > 0.02 && dist > 0.4 {
            // короткий упреждающий луч: обходим дома и костры
            let aim = if air {
                a.tgt
            } else {
                blockers.avoid(p, p + to / dist * 5.0, a.rad)
            };
            let want = (aim - p).normalize_or_zero() * v;
            vel += (want - vel) * (dt * 5.0).min(1.0);
        } else {
            vel *= 1.0 - (dt * 6.0).min(1.0);
        }

        let mut np = p + vel * dt;
        if !air {
            np = blockers.push_out(np, a.rad * 0.6);
            // в бурю волки подступают к самой кромке города
            let lo = if a.sp == SP_WOLF && storm {
                (a.rmin - 12.0).max(CLEAR_R + 2.0)
            } else {
                a.rmin
            };
            np = clamp_band_raw(np, lo, a.rmax);
        }
        tr.translation.x = np.x;
        tr.translation.z = np.y;
        a.vel = vel;
        let speed = vel.length();
        let moving = speed > 0.12;

        // --- разворот, крен, осадка ---
        let mut dy = 0.0f32;
        if moving {
            dy = (ops::atan2(vel.x, vel.y) - a.yaw + PI).rem_euclid(TAU) - PI;
            a.yaw += dy * (dt * 5.0).min(1.0);
        }
        let crouch = match a.st {
            ST_BED => 1.0,
            ST_FEED => 0.4,
            _ => 0.0,
        };
        let small = matches!(a.sp, SP_HARE | SP_GROUSE);
        let bed = a.st == ST_BED && small;
        tr.rotation = Quat::from_rotation_y(a.yaw)
            * if flyer {
                Quat::from_rotation_z(if air {
                    (-dy * 2.4).clamp(-0.7, 0.7)
                } else {
                    0.0
                })
            } else {
                Quat::from_rotation_x(-0.15 * a.alarm + 0.1 * crouch)
            };

        let ground = terrain_h(np.x, np.y);
        let gait = t * gait_rate(a.sp) + a.phase;
        let amp = if a.st == ST_BED {
            0.0
        } else {
            (speed / a.spd.max(0.1)).min(1.4)
        };
        let hop = if a.sp == SP_HARE {
            ops::sin(gait * 1.5).abs().powi(2) * 0.4 * amp
        } else if a.sp == SP_GROUSE {
            (0.05 * ops::sin(gait * 3.0).abs() + if moving { 0.05 } else { 0.0 }) * amp
        } else if flyer {
            if air {
                0.0
            } else {
                0.03 * ops::sin(gait * 2.2).abs() * amp
            }
        } else {
            0.05 * ops::sin(gait).abs() * amp
        };
        let sink = match a.sp {
            SP_DEER | SP_WOLF => 0.02,
            SP_FOX => 0.03,
            _ => 0.045,
        };
        tr.translation.y = ground - sink + hop + if air { a.fly } else { 0.0 };
        tr.scale = Vec3::new(
            a.h,
            a.h * (1.0 - crouch * if small { 0.34 } else { 0.26 }),
            a.h,
        );

        // подменяем мешок только у мелочи: без ног children там нет
        if small {
            let want = if bed { &a.mound } else { &a.stand };
            if mesh.0 != *want {
                mesh.0 = want.clone();
            }
        }

        // --- конечности ---
        for k in 0..4 {
            let Ok(mut ltr) = legs.get_mut(a.legs[k]) else {
                continue;
            };
            if flyer {
                let side = if k == 0 { 1.0 } else { -1.0 };
                let beat = if air {
                    ops::sin(t * 6.2 + a.phase)
                } else {
                    0.14
                };
                ltr.rotation = Quat::from_rotation_z(side * beat * 0.85);
            } else {
                let ph = if k == 0 || k == 3 { 0.0 } else { PI };
                let sw = if a.st == ST_BED {
                    -1.1
                } else {
                    ops::sin(gait + ph) * amp * 0.6
                };
                ltr.rotation = Quat::from_rotation_x(sw);
            }
        }
        if let Ok(mut ttr) = legs.get_mut(a.tail) {
            let flap = ops::sin(t * 1.8 + a.phase);
            ttr.rotation = if flyer {
                Quat::from_rotation_x(-0.2 + flap * 0.06)
            } else {
                Quat::from_rotation_x(0.9 * a.alarm - 0.5 * crouch + flap * 0.14 * amp)
            };
        }

        a.alarm = (a.alarm - dt * 0.45).max(0.0);
    }
}
