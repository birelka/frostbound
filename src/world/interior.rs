//! Интерьеры домов: мебель, печь с очагом и места жильцов. Меш виден, когда курсор наведён на
//! здание вблизи: оболочка становится полупрозрачной, и внутри видна жизнь.
use super::Kind;
use super::geom::*;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const WOOD: [u8; 3] = [138, 96, 58];
const WOOD_D: [u8; 3] = [96, 66, 42];
const PLANK: [u8; 3] = [176, 130, 84];
const BRICK: [u8; 3] = [136, 88, 72];
const STONE: [u8; 3] = [110, 116, 130];
const IRON: [u8; 3] = [62, 66, 78];
const COAL: [u8; 3] = [32, 34, 40];
const LINEN: [u8; 3] = [226, 220, 204];
const BLANKET: [u8; 3] = [150, 84, 78];
const BLUE: [u8; 3] = [86, 112, 150];
const GREEN: [u8; 3] = [76, 168, 96];
const COPPER: [u8; 3] = [184, 108, 64];
const GOLD: [u8; 3] = [226, 190, 98];

/// Уровень пола внутри (верх основания).
pub const FLOOR: f32 = 0.37;

fn col(a: [u8; 3]) -> Color {
    c(a[0], a[1], a[2])
}

/// Печь из кирпича с дверцей и трубой вверх. `dir` — куда смотрит дверца (радианы вокруг Y).
fn stove(b: &mut MeshBuf, bm: &Mesh, cyl: &Mesh, p: Vec3, dir: f32) {
    let rot = Quat::from_rotation_y(dir);
    let off = |v: Vec3| p + rot * v;
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.55, 0.0)),
        Vec3::new(0.9, 1.1, 0.9),
        rot,
        col(BRICK),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 1.14, 0.0)),
        Vec3::new(1.0, 0.1, 1.0),
        rot,
        col(STONE),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.62, 0.46)),
        Vec3::new(0.5, 0.4, 0.06),
        rot,
        col(IRON),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.2, 0.47)),
        Vec3::new(0.5, 0.18, 0.05),
        rot,
        col(COAL),
    );
    b.add(
        cyl,
        Transform::from_translation(off(Vec3::new(0.0, 1.9, -0.05)))
            .with_scale(Vec3::new(0.3, 1.5, 0.3)),
        col(IRON),
    );
}
fn table(b: &mut MeshBuf, bm: &Mesh, p: Vec3, w: f32, d: f32, rot: Quat) {
    let off = |v: Vec3| p + rot * v;
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.78, 0.0)),
        Vec3::new(w, 0.08, d),
        rot,
        col(PLANK),
    );
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            b.rot(
                bm,
                off(Vec3::new(sx * (w / 2.0 - 0.1), 0.38, sz * (d / 2.0 - 0.1))),
                Vec3::new(0.09, 0.76, 0.09),
                rot,
                col(WOOD_D),
            );
        }
    }
}
fn stool(b: &mut MeshBuf, cyl: &Mesh, p: Vec3) {
    b.add(
        cyl,
        Transform::from_translation(p + Vec3::Y * 0.42).with_scale(Vec3::new(0.38, 0.07, 0.38)),
        col(WOOD),
    );
    b.add(
        cyl,
        Transform::from_translation(p + Vec3::Y * 0.2).with_scale(Vec3::new(0.12, 0.4, 0.12)),
        col(WOOD_D),
    );
}
fn shelf(b: &mut MeshBuf, bm: &Mesh, p: Vec3, w: f32, rot: Quat, items: [[u8; 3]; 3]) {
    let off = |v: Vec3| p + rot * v;
    for k in 0..3 {
        let y = 0.7 + k as f32 * 0.62;
        b.rot(
            bm,
            off(Vec3::new(0.0, y, 0.0)),
            Vec3::new(w, 0.07, 0.38),
            rot,
            col(WOOD_D),
        );
        for j in 0..3 {
            let x = (j as f32 - 1.0) * w * 0.3;
            b.rot(
                bm,
                off(Vec3::new(x, y + 0.2, 0.0)),
                Vec3::new(0.26, 0.34, 0.26),
                rot,
                col(items[(j + k) % 3]),
            );
        }
    }
    for sx in [-1.0f32, 1.0] {
        b.rot(
            bm,
            off(Vec3::new(sx * w / 2.0, 1.05, 0.0)),
            Vec3::new(0.07, 1.5, 0.38),
            rot,
            col(WOOD_D),
        );
    }
}
fn bed(b: &mut MeshBuf, bm: &Mesh, p: Vec3, rot: Quat, blanket: [u8; 3]) {
    let off = |v: Vec3| p + rot * v;
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.3, 0.0)),
        Vec3::new(0.9, 0.2, 1.9),
        rot,
        col(WOOD_D),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.5, 0.0)),
        Vec3::new(0.82, 0.2, 1.8),
        rot,
        col(LINEN),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.62, 0.3)),
        Vec3::new(0.86, 0.1, 1.2),
        rot,
        col(blanket),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.64, -0.72)),
        Vec3::new(0.6, 0.16, 0.36),
        rot,
        col(LINEN),
    );
    b.rot(
        bm,
        off(Vec3::new(0.0, 0.7, -0.98)),
        Vec3::new(0.94, 0.9, 0.08),
        rot,
        col(WOOD_D),
    );
}
fn barrel(b: &mut MeshBuf, cyl: &Mesh, p: Vec3, r: f32, h: f32) {
    b.add(
        cyl,
        Transform::from_translation(p + Vec3::Y * h / 2.0).with_scale(Vec3::new(
            r * 2.0,
            h,
            r * 2.0,
        )),
        col(WOOD),
    );
    for k in [0.25f32, 0.75] {
        b.add(
            cyl,
            Transform::from_translation(p + Vec3::Y * h * k).with_scale(Vec3::new(
                r * 2.08,
                0.07,
                r * 2.08,
            )),
            col(IRON),
        );
    }
}
fn crate_(b: &mut MeshBuf, bm: &Mesh, p: Vec3, s: f32, rot: Quat) {
    b.rot(bm, p + Vec3::Y * s / 2.0, Vec3::splat(s), rot, col(PLANK));
    b.rot(
        bm,
        p + Vec3::Y * s / 2.0,
        Vec3::new(s * 1.02, 0.07, s * 1.02),
        rot,
        col(WOOD_D),
    );
}
fn rug(b: &mut MeshBuf, cyl: &Mesh, p: Vec3, r: f32, tint: [u8; 3]) {
    b.add(
        cyl,
        Transform::from_translation(p + Vec3::Y * 0.02).with_scale(Vec3::new(
            r * 2.0,
            0.03,
            r * 1.5,
        )),
        col(tint),
    );
}

/// Где у печи горит огонь: центр светящейся вставки и её размер (в координатах здания).
pub fn hearth(kind: Kind) -> Option<(Vec3, Vec3)> {
    let mouth = |x: f32, z: f32| (Vec3::new(x, FLOOR + 0.62, z), Vec3::new(0.34, 0.2, 0.04));
    match kind {
        Kind::B(0) => Some(mouth(-2.3, -0.5)),
        Kind::B(1) => Some(mouth(2.1, -1.25)),
        Kind::B(2) => Some(mouth(0.1, -0.94)),
        Kind::B(4) => Some(mouth(-2.0, -1.04)),
        Kind::B(5) => Some(mouth(-2.0, -0.94)),
        Kind::Chapel => Some(mouth(1.3, -1.09)),
        _ => None,
    }
}

/// Позиции жильцов внутри: место и поворот вокруг Y.
pub fn seats(kind: Kind) -> [(Vec3, f32); 4] {
    let f = FLOOR;
    let s = |x: f32, z: f32, a: f32| (Vec3::new(x, f, z), a);
    match kind {
        Kind::B(0) => [
            s(-0.2, 0.6, 0.0),
            s(0.9, 0.2, -1.2),
            s(-1.3, 1.1, 0.6),
            s(0.6, 1.5, 3.1),
        ],
        Kind::B(1) => [
            s(-1.4, 0.2, 0.3),
            s(0.8, -0.4, PI),
            s(1.6, 0.3, -1.0),
            s(-0.3, -1.2, 0.0),
        ],
        Kind::B(2) => [
            s(-1.6, 0.2, 0.4),
            s(-0.3, 0.4, -0.6),
            s(-1.9, -1.1, 0.9),
            s(0.2, -1.0, PI),
        ],
        Kind::B(3) => [
            s(-1.7, 1.3, 0.0),
            s(0.0, 1.3, 0.0),
            s(1.7, 1.3, 0.0),
            s(0.0, -1.3, PI),
        ],
        Kind::B(4) => [
            s(-0.6, 0.5, 0.4),
            s(0.8, -0.6, PI),
            s(1.6, 0.9, -0.8),
            s(-1.6, 1.2, 0.2),
        ],
        Kind::B(_) => [
            s(-1.4, 0.2, 1.5),
            s(0.6, 0.7, 3.1),
            s(-0.2, -0.7, 0.0),
            s(1.2, 0.5, 2.0),
        ],
        Kind::Chapel => [
            s(-0.7, 0.5, PI),
            s(0.7, 0.5, PI),
            s(-0.7, 1.7, PI),
            s(0.7, 1.7, PI),
        ],
        Kind::Store => [
            s(-1.5, 1.05, PI),
            s(0.9, 0.9, -1.4),
            s(1.9, -0.9, 0.4),
            s(-0.4, -1.2, PI),
        ],
        Kind::Barn => [
            s(-1.2, 0.9, PI),
            s(0.6, -0.9, 0.0),
            s(1.8, 0.8, -2.2),
            s(-0.2, 1.4, PI),
        ],
    }
}

/// Вся мебель здания одним мешем (цвета — в вершинах).
pub fn interior_mesh(kind: Kind, level: u32, bm: &Mesh, cyl: &Mesh, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let f = FLOOR;
    let y0 = Quat::IDENTITY;
    let (cx, cz, w, d) = match kind {
        Kind::B(0) => (-0.6, 0.4, 4.2, 3.2),
        Kind::B(1) => (0.0, -0.5, 5.0, 3.0),
        Kind::B(2) => (-1.0, -0.4, 3.0, 2.6),
        Kind::B(3) => (0.0, 0.0, 5.2, 3.5),
        Kind::B(4) => (0.0, 0.0, 4.8, 3.6),
        Kind::B(_) => (0.0, 0.0, 4.4, 3.4),
        Kind::Chapel => (0.0, 0.4, 3.2, 4.6),
        Kind::Store => (0.0, -0.3, 5.2, 3.8),
        Kind::Barn => (0.0, -0.2, 4.7, 3.1),
    };
    // пол из досок и входной коврик
    if kind != Kind::B(3) {
        b.sized(
            bm,
            Vec3::new(cx, f - 0.02, cz),
            Vec3::new(w, 0.06, d),
            col(PLANK),
        );
        for k in 0..6 {
            let z = cz - d / 2.0 + (k as f32 + 0.5) * d / 6.0;
            b.sized(
                bm,
                Vec3::new(cx, f + 0.012, z),
                Vec3::new(w, 0.01, 0.03),
                col(WOOD_D),
            );
        }
    }
    let ang = |a: f32| Quat::from_rotation_y(a);
    match kind {
        Kind::B(0) => {
            stove(&mut b, bm, cyl, Vec3::new(-2.3, f, -0.95), 0.0);
            table(&mut b, bm, Vec3::new(-0.1, f, 1.2), 1.4, 0.8, y0);
            stool(&mut b, cyl, Vec3::new(-0.7, f, 1.9));
            stool(&mut b, cyl, Vec3::new(0.6, f, 1.9));
            b.sized(
                bm,
                Vec3::new(-0.2, f + 0.45, -1.1),
                Vec3::new(2.0, 0.9, 0.5),
                col(WOOD),
            );
            for k in 0..3 {
                b.rot(
                    bm,
                    Vec3::new(-0.8 + k as f32 * 0.55, f + 1.45, -1.3),
                    Vec3::new(0.07, 0.9, 0.07),
                    Quat::from_rotation_z(0.15),
                    col(WOOD_D),
                );
                b.sized(
                    bm,
                    Vec3::new(-0.8 + k as f32 * 0.55 + 0.1, f + 1.9, -1.3),
                    Vec3::new(0.5, 0.08, 0.08),
                    col(IRON),
                );
            }
            b.sized(
                bm,
                Vec3::new(1.15, f + 0.4, -0.7),
                Vec3::new(0.9, 0.8, 0.9),
                col(WOOD_D),
            );
            b.add(
                ico,
                Transform::from_xyz(1.15, f + 0.95, -0.7).with_scale(Vec3::new(0.85, 0.5, 0.85)),
                col(COAL),
            );
            barrel(&mut b, cyl, Vec3::new(1.2, f, 1.5), 0.3, 0.8);
            rug(&mut b, cyl, Vec3::new(-0.1, f, 0.3), 0.9, BLANKET);
        }
        Kind::B(1) => {
            stove(&mut b, bm, cyl, Vec3::new(2.1, f, -1.7), 0.0);
            for k in 0..4 {
                b.add(
                    cyl,
                    Transform::from_xyz(-2.2 + k as f32 * 0.46, f + 0.28, -1.8)
                        .with_rotation(Quat::from_rotation_z(PI / 2.0))
                        .with_scale(Vec3::new(0.4, 1.2, 0.4)),
                    col(WOOD),
                );
            }
            b.add(
                cyl,
                Transform::from_xyz(-2.0, f + 0.7, -1.8)
                    .with_rotation(Quat::from_rotation_z(PI / 2.0))
                    .with_scale(Vec3::new(0.4, 1.2, 0.4)),
                col(WOOD_D),
            );
            b.sized(
                bm,
                Vec3::new(-0.6, f + 0.45, 0.2),
                Vec3::new(1.8, 0.1, 0.8),
                col(PLANK),
            );
            b.sized(
                bm,
                Vec3::new(-0.6, f + 0.22, 0.2),
                Vec3::new(0.3, 0.44, 0.3),
                col(WOOD_D),
            );
            b.rot(
                bm,
                Vec3::new(-1.0, f + 0.55, 0.2),
                Vec3::new(0.9, 0.06, 0.1),
                Quat::from_rotation_z(0.0),
                col(IRON),
            );
            b.rot(
                bm,
                Vec3::new(-1.45, f + 0.58, 0.2),
                Vec3::new(0.08, 0.5, 0.08),
                ang(0.0),
                col(WOOD_D),
            );
            table(&mut b, bm, Vec3::new(1.2, f, 0.5), 1.2, 0.8, y0);
            stool(&mut b, cyl, Vec3::new(0.7, f, 1.0));
            stool(&mut b, cyl, Vec3::new(1.7, f, 1.0));
            crate_(&mut b, bm, Vec3::new(2.2, f, 0.7), 0.55, ang(0.3));
            barrel(&mut b, cyl, Vec3::new(-2.2, f, 0.8), 0.3, 0.85);
        }
        Kind::B(2) => {
            stove(&mut b, bm, cyl, Vec3::new(0.1, f, -1.4), 0.0);
            bed(&mut b, bm, Vec3::new(-2.05, f, -0.7), y0, BLANKET);
            table(&mut b, bm, Vec3::new(-0.7, f, 0.3), 1.0, 0.7, y0);
            stool(&mut b, cyl, Vec3::new(-0.7, f, 0.95));
            // шкуры на стене и лук
            for k in 0..3 {
                b.sized(
                    bm,
                    Vec3::new(-2.5, f + 1.5, 0.0 + k as f32 * 0.5),
                    Vec3::new(0.05, 0.8, 0.4),
                    col([150, 110, 80]),
                );
            }
            b.rot(
                bm,
                Vec3::new(0.55, f + 1.4, 0.4),
                Vec3::new(0.05, 1.1, 0.05),
                Quat::from_rotation_z(0.0),
                col(WOOD_D),
            );
            b.sized(
                bm,
                Vec3::new(0.62, f + 0.45, 0.9),
                Vec3::new(0.6, 0.9, 0.6),
                col(WOOD),
            );
        }
        Kind::B(3) => {
            for k in 0..3 {
                b.sized(
                    bm,
                    Vec3::new(-1.7 + k as f32 * 1.7, f + 0.25, 0.0),
                    Vec3::new(1.2, 0.4, 2.6),
                    col([70, 96, 66]),
                );
                for j in 0..4 {
                    let z = -0.9 + j as f32 * 0.6;
                    b.add(
                        ico,
                        Transform::from_xyz(
                            -1.7 + k as f32 * 1.7 + (j % 2) as f32 * 0.25 - 0.12,
                            f + 0.6,
                            z,
                        )
                        .with_scale(Vec3::splat(0.38)),
                        col(GREEN),
                    );
                }
            }
            barrel(&mut b, cyl, Vec3::new(2.4, f, 1.4), 0.28, 0.7);
            b.sized(
                bm,
                Vec3::new(-2.4, f + 0.4, 1.2),
                Vec3::new(0.5, 0.8, 0.5),
                col(WOOD),
            );
        }
        Kind::B(4) => {
            stove(&mut b, bm, cyl, Vec3::new(-2.0, f, -1.5), 0.0);
            b.sized(
                bm,
                Vec3::new(0.7, f + 0.45, -1.3),
                Vec3::new(2.4, 0.9, 0.8),
                col(WOOD),
            );
            b.sized(
                bm,
                Vec3::new(0.7, f + 0.92, -1.3),
                Vec3::new(2.5, 0.08, 0.9),
                col(IRON),
            );
            b.sized(
                bm,
                Vec3::new(1.4, f + 1.05, -1.3),
                Vec3::new(0.5, 0.2, 0.4),
                col(IRON),
            );
            b.sized(
                bm,
                Vec3::new(0.9, f + 0.3, 0.2),
                Vec3::new(0.7, 0.6, 0.6),
                col(IRON),
            );
            b.sized(
                bm,
                Vec3::new(0.9, f + 0.66, 0.2),
                Vec3::new(0.9, 0.14, 0.4),
                col(IRON),
            );
            shelf(
                &mut b,
                bm,
                Vec3::new(2.15, f, 0.2),
                1.5,
                ang(-PI / 2.0),
                [IRON, COPPER, BLUE],
            );
            barrel(&mut b, cyl, Vec3::new(1.9, f, 1.4), 0.32, 0.9);
            crate_(&mut b, bm, Vec3::new(-0.5, f, 1.3), 0.6, ang(0.4));
            crate_(&mut b, bm, Vec3::new(-0.4, f + 0.6, 1.25), 0.4, ang(-0.2));
        }
        Kind::B(_) => {
            stove(&mut b, bm, cyl, Vec3::new(-2.0, f, -1.4), 0.0);
            bed(&mut b, bm, Vec3::new(-0.2, f, -0.7), y0, [190, 90, 80]);
            bed(&mut b, bm, Vec3::new(0.95, f, -0.7), y0, BLUE);
            bed(&mut b, bm, Vec3::new(2.05, f, -0.7), y0, BLANKET);
            shelf(
                &mut b,
                bm,
                Vec3::new(-1.0, f, 1.55),
                1.4,
                ang(PI),
                [[236, 240, 246], [190, 90, 80], BLUE],
            );
            table(&mut b, bm, Vec3::new(1.3, f, 1.2), 0.9, 0.7, y0);
            stool(&mut b, cyl, Vec3::new(1.3, f, 1.8));
        }
        Kind::Chapel => {
            // алтарь, крест, скамьи и свечи
            b.sized(
                bm,
                Vec3::new(0.0, f + 0.5, -1.55),
                Vec3::new(1.6, 1.0, 0.7),
                col(STONE),
            );
            b.sized(
                bm,
                Vec3::new(0.0, f + 1.05, -1.55),
                Vec3::new(1.8, 0.1, 0.8),
                col(LINEN),
            );
            b.sized(
                bm,
                Vec3::new(0.0, f + 1.9, -1.8),
                Vec3::new(0.12, 1.1, 0.1),
                col(GOLD),
            );
            b.sized(
                bm,
                Vec3::new(0.0, f + 2.15, -1.8),
                Vec3::new(0.5, 0.12, 0.1),
                col(GOLD),
            );
            for sx in [-1.0f32, 1.0] {
                b.add(
                    cyl,
                    Transform::from_xyz(sx * 0.6, f + 1.3, -1.55)
                        .with_scale(Vec3::new(0.12, 0.35, 0.12)),
                    col(LINEN),
                );
                for k in 0..2 {
                    let z = 0.2 + k as f32 * 1.2;
                    b.sized(
                        bm,
                        Vec3::new(sx * 0.95, f + 0.28, z),
                        Vec3::new(1.0, 0.08, 0.42),
                        col(WOOD_D),
                    );
                    b.sized(
                        bm,
                        Vec3::new(sx * 0.95, f + 0.58, z - 0.22),
                        Vec3::new(1.0, 0.5, 0.06),
                        col(WOOD_D),
                    );
                    b.sized(
                        bm,
                        Vec3::new(sx * 0.95, f + 0.14, z),
                        Vec3::new(0.9, 0.28, 0.3),
                        col(WOOD),
                    );
                }
            }
            stove(&mut b, bm, cyl, Vec3::new(1.3, f, -1.55), 0.0);
            rug(&mut b, cyl, Vec3::new(0.0, f, 0.4), 0.8, BLANKET);
            // лестница на колокольню (проём в задней стене)
            for k in 0..5 {
                b.sized(
                    bm,
                    Vec3::new(-1.3, f + 0.2 + k as f32 * 0.3, 2.0 + k as f32 * 0.16),
                    Vec3::new(0.5, 0.08, 0.3),
                    col(WOOD),
                );
            }
        }
        Kind::Store => {
            // конторка с книгой учёта у двери, вдоль задней стены — стеллаж
            table(&mut b, bm, Vec3::new(-1.6, f, 1.05), 1.2, 0.75, y0);
            stool(&mut b, cyl, Vec3::new(-1.6, f, 1.72));
            b.sized(
                bm,
                Vec3::new(-1.6, f + 0.84, 1.0),
                Vec3::new(0.45, 0.06, 0.32),
                col(LINEN),
            );
            shelf(
                &mut b,
                bm,
                Vec3::new(0.3, f, -1.9),
                3.8,
                ang(PI),
                [PLANK, COPPER, BLUE],
            );
            for k in 0..3 {
                crate_(
                    &mut b,
                    bm,
                    Vec3::new(1.5 + k as f32 * 0.66, f, 0.85 + (k % 2) as f32 * 0.55),
                    0.56,
                    ang(0.22 * k as f32),
                );
            }
            crate_(&mut b, bm, Vec3::new(1.9, f + 0.56, 0.95), 0.42, ang(-0.3));
            barrel(&mut b, cyl, Vec3::new(-2.5, f, -0.7), 0.32, 0.9);
            barrel(&mut b, cyl, Vec3::new(-2.5, f, 0.25), 0.3, 0.75);
            for k in 0..3 {
                b.add(
                    ico,
                    Transform::from_xyz(
                        -0.5 + k as f32 * 0.62,
                        f + 0.21,
                        1.55 - (k % 2) as f32 * 0.75,
                    )
                    .with_scale(Vec3::new(0.58, 0.4, 0.44)),
                    col([198, 172, 128]),
                );
            }
            b.sized(
                bm,
                Vec3::new(2.3, f + 1.7, -1.9),
                Vec3::new(0.9, 0.12, 0.9),
                col(WOOD_D),
            );
        }
        Kind::Barn => {
            // открытый затор: ящик с зерном, мешки в ряд и лестница к люку
            b.sized(
                bm,
                Vec3::new(-1.4, f + 0.45, -0.7),
                Vec3::new(1.9, 0.9, 1.3),
                col(WOOD_D),
            );
            for (i, j) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
                b.add(
                    ico,
                    Transform::from_xyz(
                        -1.85 + i as f32 * 0.9,
                        f + 0.95 + j as f32 * 0.06,
                        -1.1 + j as f32 * 0.4,
                    )
                    .with_scale(Vec3::new(0.72, 0.34, 0.62)),
                    col(GOLD),
                );
            }
            for k in 0..4 {
                b.add(
                    ico,
                    Transform::from_xyz(
                        1.0 + (k % 2) as f32 * 0.7,
                        f + 0.2 + (k / 2) as f32 * 0.42,
                        -0.9 + (k % 2) as f32 * 0.6,
                    )
                    .with_scale(Vec3::new(0.66, 0.42, 0.5)),
                    col([198, 172, 128]),
                );
            }
            for k in 0..5 {
                b.sized(
                    bm,
                    Vec3::new(2.0, f + 0.25 + k as f32 * 0.42, 0.4 - k as f32 * 0.3),
                    Vec3::new(0.55, 0.09, 0.34),
                    col(WOOD),
                );
            }
            table(&mut b, bm, Vec3::new(-0.4, f, 1.1), 1.0, 0.7, y0);
            b.sized(
                bm,
                Vec3::new(-0.4, f + 0.86, 1.1),
                Vec3::new(0.5, 0.1, 0.5),
                col(IRON),
            );
            b.add(
                cyl,
                Transform::from_xyz(-1.9, f + 0.5, 1.35).with_scale(Vec3::new(0.56, 1.0, 0.56)),
                col(WOOD),
            );
            // весло и крюк на стене — чем зерно ворочают
            b.rot(
                bm,
                Vec3::new(1.5, f + 1.5, -1.45),
                Vec3::new(0.08, 1.5, 0.08),
                Quat::from_rotation_z(0.12),
                col(WOOD_D),
            );
            b.rot(
                bm,
                Vec3::new(1.5, f + 0.8, -1.45),
                Vec3::new(0.42, 0.1, 0.24),
                Quat::from_rotation_z(0.12),
                col(WOOD_D),
            );
        }
    }
    let lv = level.clamp(1, 5);
    if lv >= 3 {
        let n = (lv - 2) as usize;
        for k in 0..n {
            let x = cx - w / 2.0 + (k as f32 + 1.0) * w / (n as f32 + 1.0);
            shelf(
                &mut b,
                bm,
                Vec3::new(x, f, cz - d * 0.36),
                0.9,
                y0,
                [IRON, COPPER, BLUE],
            );
        }
    }
    if lv >= 5 {
        for k in 0..3 {
            b.sized(
                bm,
                Vec3::new(cx - 1.0 + k as f32, f + 1.2, cz + d * 0.42),
                Vec3::new(0.28, 0.28, 0.28),
                col(GOLD),
            );
        }
    }
    let _ = TAU;
    b.build()
}
