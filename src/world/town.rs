//! Город: объёмные здания, палатки, участки застройки, индикаторы рабочих и тревог.
use super::geom::*;
use super::{Art, Kind, N_PLOTS, PLOT_R, Plots, plot_pos, plot_ring, ring_unlocked};
use crate::{Hud, Screen, Sess};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

// Ночной север: дерево и холст выцвели и остыли, иначе город на снегу выглядит игрушечным.
const WOOD: [u8; 3] = [122, 88, 60];
const WOOD_D: [u8; 3] = [86, 62, 44];
const PLANK: [u8; 3] = [162, 126, 86];
const STONE: [u8; 3] = [110, 116, 130];
const STONE_D: [u8; 3] = [74, 80, 92];
const SLATE: [u8; 3] = [54, 58, 70];
const BRICK: [u8; 3] = [112, 76, 68];
const STEEL: [u8; 3] = [140, 150, 166];
const COAL: [u8; 3] = [32, 34, 40];
const SNOW: [u8; 3] = [238, 245, 254];
const CREAM: [u8; 3] = [226, 220, 204];
const RED: [u8; 3] = [196, 62, 58];
const GOLD: [u8; 3] = [238, 192, 94];
const CANVAS: [u8; 3] = [146, 120, 92];

fn walls(b: &mut MeshBuf, m: &Mesh, w: f32, h: f32, d: f32, x: f32, z: f32, col: Color) {
    b.sized(m, Vec3::new(x, h / 2.0 + 0.3, z), Vec3::new(w, h, d), col);
}
fn roof(
    b: &mut MeshBuf,
    prism: &Mesh,
    bm: &Mesh,
    w: f32,
    d: f32,
    h: f32,
    y: f32,
    x: f32,
    z: f32,
    col: Color,
) {
    b.at(prism, Vec3::new(x, y, z), col);
    roof_snow(b, bm, w, d, h, y, x, z, c(SNOW[0], SNOW[1], SNOW[2]));
}

/// Светящиеся вставки: 0 — тёплое окно, 1 — стекло теплицы.
pub fn glow_boxes(kind: Kind) -> Vec<(Vec3, Vec3, u8)> {
    let w = |x: f32, y: f32, z: f32, sx: f32, sy: f32| {
        (Vec3::new(x, y, z), Vec3::new(sx, sy, 0.12), 0u8)
    };
    match kind {
        Kind::B(0) => vec![w(-1.7, 1.9, 2.21, 0.7, 0.7), w(0.5, 1.9, 2.21, 0.7, 0.7)],
        Kind::B(1) => vec![
            w(-1.6, 2.0, 1.21, 0.8, 0.7),
            w(0.6, 2.0, 1.21, 0.8, 0.7),
            w(2.0, 2.0, 1.21, 0.6, 0.7),
        ],
        Kind::B(2) => vec![w(-1.0, 1.7, 1.11, 0.65, 0.65)],
        Kind::B(3) => vec![
            (Vec3::new(0.0, 1.75, 0.0), Vec3::new(5.3, 2.3, 3.5), 1),
            (Vec3::new(0.0, 3.05, 0.0), Vec3::new(5.0, 0.9, 3.2), 1),
        ],
        Kind::B(4) => vec![w(-1.5, 2.2, 2.01, 0.75, 0.8), w(0.4, 2.2, 2.01, 0.75, 0.8)],
        Kind::B(5) => vec![w(-1.3, 1.9, 1.91, 0.7, 0.8), w(1.3, 1.9, 1.91, 0.7, 0.8)],
        Kind::Chapel => vec![
            (Vec3::new(0.0, 2.1, 2.51), Vec3::new(0.9, 1.7, 0.12), 0),
            (Vec3::new(0.0, 4.6, -1.69), Vec3::new(0.6, 1.0, 0.12), 0),
        ],
        _ => vec![],
    }
}

/// Где висит фонарь у двери.
pub fn lamp_pos(kind: Kind) -> Vec3 {
    match kind {
        Kind::B(0) => Vec3::new(0.7, 2.1, 2.34),
        Kind::B(1) => Vec3::new(0.25, 2.2, 1.34),
        Kind::B(2) => Vec3::new(-0.1, 1.9, 1.24),
        Kind::B(3) => Vec3::new(2.7, 2.7, 2.07),
        Kind::B(4) => Vec3::new(2.0, 2.0, 2.14),
        Kind::B(_) => Vec3::new(1.1, 2.1, 2.04),
        Kind::Chapel => Vec3::new(1.0, 2.3, 3.04),
        Kind::Store => Vec3::new(1.5, 1.9, 2.02),
        Kind::Barn => Vec3::new(1.15, 2.5, 1.78),
    }
}

/// Мелкие детали: рамы, переплёты, подоконники со снегом, ставни, фонарь и сугробы у стен.
fn dress(b: &mut MeshBuf, bm: &Mesh, ico: &Mesh, kind: Kind) {
    let wood_d = c(WOOD_D[0], WOOD_D[1], WOOD_D[2]);
    let snow = c(SNOW[0], SNOW[1], SNOW[2]);
    let shutter = c(104, 62, 50);
    for (pos, size, mat) in glow_boxes(kind) {
        if mat != 0 || size.z > 0.2 || pos.z < 0.0 {
            continue;
        }
        let (sx, sy) = (size.x, size.y);
        b.sized(bm, pos, Vec3::new(sx + 0.2, sy + 0.2, 0.1), wood_d);
        b.sized(bm, pos, Vec3::new(0.07, sy, 0.17), wood_d);
        b.sized(bm, pos, Vec3::new(sx, 0.07, 0.17), wood_d);
        b.sized(
            bm,
            pos + Vec3::new(0.0, -sy / 2.0 - 0.17, 0.08),
            Vec3::new(sx + 0.4, 0.09, 0.26),
            wood_d,
        );
        shelf_snow(
            b,
            bm,
            pos + Vec3::new(0.0, -sy / 2.0 - 0.1, 0.09),
            Vec3::new(sx + 0.3, 0.06, 0.2),
            snow,
        );
        for sd in [-1.0f32, 1.0] {
            b.sized(
                bm,
                pos + Vec3::new(sd * (sx / 2.0 + 0.26), 0.0, 0.03),
                Vec3::new(0.24, sy + 0.12, 0.08),
                shutter,
            );
        }
    }
    let lp = lamp_pos(kind);
    b.sized(
        bm,
        lp + Vec3::new(0.0, 0.0, -0.1),
        Vec3::new(0.06, 0.06, 0.2),
        wood_d,
    );
    b.sized(
        bm,
        lp + Vec3::new(0.0, 0.2, 0.0),
        Vec3::new(0.32, 0.06, 0.32),
        wood_d,
    );
    b.sized(
        bm,
        lp + Vec3::new(0.0, -0.18, 0.0),
        Vec3::new(0.27, 0.05, 0.27),
        wood_d,
    );
    shelf_snow(
        b,
        bm,
        lp + Vec3::new(0.0, 0.25, 0.0),
        Vec3::new(0.2, 0.05, 0.2),
        snow,
    );
    let kc = super::kind_code(kind) as i32;
    for k in 0..10 {
        let a = TAU * k as f32 / 10.0 + hash(k, kc) * 0.3;
        let (w, h) = (1.3 + hash(k, kc + 9) * 0.9, 0.5 + hash(k + 3, kc) * 0.35);
        b.add(
            ico,
            Transform::from_xyz(a.cos() * 3.7, 0.3, a.sin() * 3.35)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(Vec3::new(w, h, w * 0.85)),
            snow,
        );
    }
}

pub fn building_mesh(
    kind: Kind,
    level: u32,
    bm: &Mesh,
    cone: &Mesh,
    cyl: &Mesh,
    ico: &Mesh,
) -> Mesh {
    let mut b = MeshBuf::new();
    let wood = c(WOOD[0], WOOD[1], WOOD[2]);
    let wood_d = c(WOOD_D[0], WOOD_D[1], WOOD_D[2]);
    let plank = c(PLANK[0], PLANK[1], PLANK[2]);
    let stone = c(STONE[0], STONE[1], STONE[2]);
    let stone_d = c(STONE_D[0], STONE_D[1], STONE_D[2]);
    let slate = c(SLATE[0], SLATE[1], SLATE[2]);
    let brick = c(BRICK[0], BRICK[1], BRICK[2]);
    let steel = c(STEEL[0], STEEL[1], STEEL[2]);
    let coal = c(COAL[0], COAL[1], COAL[2]);
    let snow = c(SNOW[0], SNOW[1], SNOW[2]);
    let cream = c(CREAM[0], CREAM[1], CREAM[2]);
    let red = c(RED[0], RED[1], RED[2]);
    let gold = c(GOLD[0], GOLD[1], GOLD[2]);
    let dark = c(20, 18, 18);

    b.sized(
        bm,
        Vec3::new(0.0, 0.15, 0.0),
        Vec3::new(7.4, 0.3, 6.6),
        stone_d,
    );
    shelf_snow(
        &mut b,
        bm,
        Vec3::new(0.0, 0.32, 0.0),
        Vec3::new(7.0, 0.1, 6.2),
        snow,
    );

    let prism = |w: f32, d: f32, h: f32| prism_mesh(w, d, h);
    match kind {
        Kind::B(0) => {
            walls(&mut b, bm, 4.6, 2.8, 3.6, -0.6, 0.4, stone);
            for k in 0..3 {
                b.sized(
                    bm,
                    Vec3::new(-0.6, 0.9 + k as f32 * 0.9, 2.22),
                    Vec3::new(4.6, 0.12, 0.06),
                    stone_d,
                );
            }
            let p = prism(5.0, 4.0, 1.3);
            roof(&mut b, &p, bm, 5.0, 4.0, 1.3, 3.1, -0.6, 0.4, slate);
            b.sized(
                bm,
                Vec3::new(-0.6, 1.2, 2.25),
                Vec3::new(1.7, 2.1, 0.3),
                wood_d,
            );
            b.sized(
                bm,
                Vec3::new(-0.6, 1.05, 2.42),
                Vec3::new(1.3, 1.8, 0.1),
                dark,
            );
            for sx in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    b.sized(
                        bm,
                        Vec3::new(2.3 + sx * 0.85, 3.4, -0.6 + sz * 0.85),
                        Vec3::new(0.22, 6.5, 0.22),
                        wood_d,
                    );
                }
            }
            for y in [2.2f32, 4.4] {
                b.sized(
                    bm,
                    Vec3::new(2.3, y, -0.6),
                    Vec3::new(1.9, 0.16, 0.16),
                    wood,
                );
                b.sized(
                    bm,
                    Vec3::new(2.3, y, -0.6),
                    Vec3::new(0.16, 0.16, 1.9),
                    wood,
                );
            }
            b.add(
                &Torus::new(0.72, 0.95).mesh().build(),
                Transform::from_xyz(2.3, 6.4, -0.6).with_rotation(Quat::from_rotation_x(PI / 2.0)),
                steel,
            );
            b.sized(
                bm,
                Vec3::new(2.3, 6.4, -0.6),
                Vec3::new(0.14, 0.14, 1.9),
                steel,
            );
            b.add(
                cone,
                Transform::from_xyz(-2.7, 0.3, -1.7).with_scale(Vec3::new(2.6, 1.2, 2.6)),
                coal,
            );
            b.add(
                cone,
                Transform::from_xyz(-2.0, 0.3, -2.4).with_scale(Vec3::new(1.7, 0.8, 1.7)),
                coal,
            );
            b.sized(
                bm,
                Vec3::new(-2.3, 2.0, -1.0),
                Vec3::new(0.62, 3.4, 0.62),
                brick,
            );
            b.sized(
                bm,
                Vec3::new(-2.3, 3.75, -1.0),
                Vec3::new(0.8, 0.2, 0.8),
                stone_d,
            );
        }
        Kind::B(1) => {
            walls(&mut b, bm, 5.4, 3.0, 3.4, 0.0, -0.5, wood);
            for k in 0..4 {
                b.sized(
                    bm,
                    Vec3::new(0.0, 0.75 + k as f32 * 0.72, 1.22),
                    Vec3::new(5.4, 0.14, 0.06),
                    plank,
                );
            }
            let p = prism(5.8, 3.8, 1.2);
            roof(&mut b, &p, bm, 5.8, 3.8, 1.2, 3.3, 0.0, -0.5, wood_d);
            for row in 0..3 {
                for i in 0..3 {
                    b.add(
                        cyl,
                        Transform::from_xyz(-2.3 + i as f32 * 0.62, 0.55 + row as f32 * 0.56, 2.1)
                            .with_rotation(Quat::from_rotation_z(PI / 2.0))
                            .with_scale(Vec3::new(0.56, 2.6, 0.56)),
                        if (row + i) % 2 == 0 { wood_d } else { wood },
                    );
                }
            }
            b.sized(
                bm,
                Vec3::new(2.5, 0.9, 1.7),
                Vec3::new(0.2, 1.5, 0.2),
                wood_d,
            );
            b.add(
                cyl,
                Transform::from_xyz(2.5, 1.7, 1.7)
                    .with_rotation(Quat::from_rotation_x(PI / 2.0))
                    .with_scale(Vec3::new(1.7, 0.1, 1.7)),
                steel,
            );
            b.add(
                cyl,
                Transform::from_xyz(2.5, 1.7, 1.7)
                    .with_rotation(Quat::from_rotation_x(PI / 2.0))
                    .with_scale(Vec3::new(0.4, 0.16, 0.4)),
                stone_d,
            );
            b.sized(
                bm,
                Vec3::new(1.9, 2.3, -1.9),
                Vec3::new(0.6, 4.0, 0.6),
                brick,
            );
            b.sized(
                bm,
                Vec3::new(1.9, 4.35, -1.9),
                Vec3::new(0.78, 0.2, 0.78),
                stone_d,
            );
            b.sized(
                bm,
                Vec3::new(-1.0, 1.1, 1.24),
                Vec3::new(1.1, 1.9, 0.14),
                wood_d,
            );
        }
        Kind::B(2) => {
            walls(&mut b, bm, 3.4, 2.4, 3.0, -1.0, -0.4, wood);
            let p = prism(3.8, 3.4, 1.1);
            roof(&mut b, &p, bm, 3.8, 3.4, 1.1, 2.7, -1.0, -0.4, wood_d);
            b.sized(
                bm,
                Vec3::new(-1.0, 1.0, 1.12),
                Vec3::new(0.9, 1.7, 0.12),
                wood_d,
            );
            b.add(
                cone,
                Transform::from_xyz(2.0, 0.3, 1.1).with_scale(Vec3::new(3.0, 2.4, 3.0)),
                c(CANVAS[0], CANVAS[1], CANVAS[2]),
            );
            b.add(
                cone,
                Transform::from_xyz(2.0, 1.85, 1.1).with_scale(Vec3::new(1.5, 0.9, 1.5)),
                snow,
            );
            b.add(
                cone,
                Transform::from_xyz(2.0, 0.35, 2.35).with_scale(Vec3::new(0.9, 1.4, 0.5)),
                dark,
            );
            for sx in [-1.0f32, 1.0] {
                b.sized(
                    bm,
                    Vec3::new(1.9 + sx * 1.1, 1.3, -2.0),
                    Vec3::new(0.14, 2.3, 0.14),
                    wood_d,
                );
            }
            b.sized(
                bm,
                Vec3::new(1.9, 2.35, -2.0),
                Vec3::new(2.4, 0.12, 0.12),
                wood_d,
            );
            for k in 0..3 {
                b.sized(
                    bm,
                    Vec3::new(1.2 + k as f32 * 0.7, 1.85, -2.0),
                    Vec3::new(0.22, 0.9, 0.06),
                    c(150, 110, 90),
                );
            }
            b.sized(
                bm,
                Vec3::new(-2.6, 0.6, 1.9),
                Vec3::new(0.9, 0.9, 0.9),
                plank,
            );
            b.sized(
                bm,
                Vec3::new(-2.6, 1.35, 1.9),
                Vec3::new(0.75, 0.6, 0.75),
                wood_d,
            );
        }
        Kind::B(3) => {
            for sx in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    b.sized(
                        bm,
                        Vec3::new(sx * 2.7, 1.6, sz * 1.85),
                        Vec3::new(0.18, 2.6, 0.18),
                        steel,
                    );
                }
            }
            for k in 0..4 {
                b.sized(
                    bm,
                    Vec3::new(-2.0 + k as f32 * 1.35, 1.6, 1.85),
                    Vec3::new(0.12, 2.6, 0.12),
                    steel,
                );
                b.sized(
                    bm,
                    Vec3::new(-2.0 + k as f32 * 1.35, 1.6, -1.85),
                    Vec3::new(0.12, 2.6, 0.12),
                    steel,
                );
            }
            b.sized(
                bm,
                Vec3::new(0.0, 2.95, 0.0),
                Vec3::new(5.6, 0.16, 3.9),
                steel,
            );
            let p = prism(5.6, 3.9, 1.0);
            b.at(&p, Vec3::new(0.0, 3.0, 0.0), steel);
            roof_snow(&mut b, bm, 5.6, 3.9, 1.0, 3.0, 0.0, 0.0, snow);
            for k in 0..3 {
                b.sized(
                    bm,
                    Vec3::new(-1.7 + k as f32 * 1.7, 0.65, 0.0),
                    Vec3::new(1.2, 0.5, 2.6),
                    c(70, 96, 66),
                );
                b.add(
                    ico,
                    Transform::from_xyz(-1.7 + k as f32 * 1.7, 1.05, 0.0)
                        .with_scale(Vec3::new(1.0, 0.7, 2.2)),
                    c(76, 168, 96),
                );
            }
            b.sized(
                bm,
                Vec3::new(2.9, 1.4, -1.0),
                Vec3::new(0.5, 2.2, 0.5),
                brick,
            );
        }
        Kind::B(4) => {
            walls(&mut b, bm, 5.2, 3.4, 4.0, 0.0, 0.0, c(86, 96, 118));
            for k in 0..4 {
                b.sized(
                    bm,
                    Vec3::new(0.0, 0.8 + k as f32 * 0.85, 2.02),
                    Vec3::new(5.2, 0.1, 0.05),
                    stone_d,
                );
            }
            let p = prism(5.6, 4.4, 1.2);
            roof(&mut b, &p, bm, 5.6, 4.4, 1.2, 3.7, 0.0, 0.0, slate);
            b.sized(
                bm,
                Vec3::new(2.0, 2.8, -1.4),
                Vec3::new(0.85, 5.2, 0.85),
                brick,
            );
            b.sized(
                bm,
                Vec3::new(2.0, 5.45, -1.4),
                Vec3::new(1.05, 0.22, 1.05),
                stone_d,
            );
            b.add(
                &Torus::new(0.62, 0.86).mesh().build(),
                Transform::from_xyz(-2.0, 2.3, 2.06).with_rotation(Quat::from_rotation_x(PI / 2.0)),
                steel,
            );
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                b.sized(
                    bm,
                    Vec3::new(-2.0 + a.cos() * 0.95, 2.3 + a.sin() * 0.95, 2.06),
                    Vec3::new(0.22, 0.22, 0.14),
                    steel,
                );
            }
            b.sized(
                bm,
                Vec3::new(1.4, 0.75, 2.5),
                Vec3::new(1.0, 0.5, 0.6),
                stone_d,
            );
            b.sized(
                bm,
                Vec3::new(1.4, 1.1, 2.5),
                Vec3::new(0.7, 0.24, 0.4),
                steel,
            );
            for k in 0..3 {
                b.rot(
                    bm,
                    Vec3::new(-2.6 + k as f32 * 0.22, 1.0, -2.3),
                    Vec3::new(0.1, 1.7, 1.1),
                    Quat::from_rotation_z(0.22),
                    steel,
                );
            }
        }
        Kind::B(5) => {
            walls(&mut b, bm, 4.8, 3.0, 3.8, 0.0, 0.0, c(236, 240, 246));
            let p = prism(5.2, 4.2, 1.1);
            roof(
                &mut b,
                &p,
                bm,
                5.2,
                4.2,
                1.1,
                3.3,
                0.0,
                0.0,
                c(176, 186, 200),
            );
            b.sized(
                bm,
                Vec3::new(0.0, 2.0, 1.93),
                Vec3::new(1.5, 0.42, 0.1),
                red,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 2.0, 1.93),
                Vec3::new(0.42, 1.5, 0.1),
                red,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 0.95, 1.95),
                Vec3::new(1.0, 1.6, 0.12),
                c(120, 132, 150),
            );
            b.sized(
                bm,
                Vec3::new(0.0, 0.4, 2.5),
                Vec3::new(1.8, 0.2, 1.0),
                stone,
            );
            b.sized(
                bm,
                Vec3::new(-2.5, 1.5, -1.0),
                Vec3::new(0.5, 2.4, 0.5),
                brick,
            );
        }
        Kind::Chapel => {
            walls(&mut b, bm, 3.6, 3.2, 5.0, 0.0, 0.4, cream);
            let p = prism(4.0, 5.4, 1.4);
            roof(
                &mut b,
                &p,
                bm,
                4.0,
                5.4,
                1.4,
                3.5,
                0.0,
                0.4,
                c(120, 104, 92),
            );
            b.sized(
                bm,
                Vec3::new(0.0, 3.3, -2.4),
                Vec3::new(1.9, 6.0, 1.9),
                cream,
            );
            b.add(
                cone,
                Transform::from_xyz(0.0, 6.3, -2.4).with_scale(Vec3::new(2.7, 2.6, 2.7)),
                c(120, 104, 92),
            );
            b.add(
                cone,
                Transform::from_xyz(0.0, 7.6, -2.4).with_scale(Vec3::new(1.3, 1.3, 1.3)),
                snow,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 9.3, -2.4),
                Vec3::new(0.14, 1.1, 0.14),
                gold,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 9.5, -2.4),
                Vec3::new(0.62, 0.14, 0.14),
                gold,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 1.1, 2.93),
                Vec3::new(1.0, 1.9, 0.12),
                wood_d,
            );
            b.sized(
                bm,
                Vec3::new(0.0, 0.4, 3.4),
                Vec3::new(1.8, 0.2, 0.9),
                stone,
            );
        }
        Kind::Store => {
            walls(&mut b, bm, 5.6, 2.5, 4.2, 0.0, -0.3, plank);
            for k in 0..4 {
                b.sized(
                    bm,
                    Vec3::new(0.0, 0.62 + k as f32 * 0.6, 1.82),
                    Vec3::new(5.6, 0.1, 0.06),
                    wood_d,
                );
            }
            let p = prism(6.1, 4.7, 1.15);
            roof(&mut b, &p, bm, 6.1, 4.7, 1.15, 2.8, 0.0, -0.3, slate);
            // ворота: створ в раме и косые тяги — склад должен читаться как склад
            b.sized(
                bm,
                Vec3::new(0.8, 1.3, 1.83),
                Vec3::new(2.5, 2.4, 0.12),
                wood_d,
            );
            b.sized(
                bm,
                Vec3::new(0.8, 1.25, 1.95),
                Vec3::new(2.0, 2.0, 0.08),
                dark,
            );
            for k in 0..3 {
                b.rot(
                    bm,
                    Vec3::new(0.2 + k as f32 * 0.6, 1.25, 2.0),
                    Vec3::new(0.1, 2.1, 0.05),
                    Quat::from_rotation_z(if k % 2 == 0 { 0.5 } else { -0.5 }),
                    steel,
                );
            }
            b.sized(
                bm,
                Vec3::new(0.8, 2.62, 2.4),
                Vec3::new(3.1, 0.14, 1.2),
                wood,
            );
            for sx in [-1.0f32, 1.0] {
                b.sized(
                    bm,
                    Vec3::new(0.8 + sx * 1.35, 2.15, 2.9),
                    Vec3::new(0.14, 1.05, 0.14),
                    wood_d,
                );
            }
            // товар снаружи: ящики у стены и бочки в ряд
            for k in 0..3 {
                let s = 0.78 + 0.2 * k as f32;
                b.rot(
                    bm,
                    Vec3::new(
                        -2.6 + k as f32 * 0.55,
                        0.35 + s / 2.0,
                        -1.4 + k as f32 * 0.8,
                    ),
                    Vec3::new(s, s, s),
                    Quat::from_rotation_y(0.34 * k as f32),
                    if k == 1 { wood } else { wood_d },
                );
            }
            for k in 0..3 {
                b.add(
                    cyl,
                    Transform::from_xyz(2.5, 0.78, -2.4 + k as f32 * 0.85)
                        .with_scale(Vec3::new(0.62, 0.9, 0.62)),
                    c(112, 84, 58),
                );
                b.add(
                    cyl,
                    Transform::from_xyz(2.5, 1.24, -2.4 + k as f32 * 0.85)
                        .with_scale(Vec3::new(0.56, 0.07, 0.56)),
                    steel,
                );
            }
            b.sized(
                bm,
                Vec3::new(-1.2, 0.55, 2.6),
                Vec3::new(2.2, 0.2, 1.4),
                wood,
            );
        }
        Kind::Barn => {
            // амбар на каменном подкладке: зерно не должно касаться мёрзлой земли
            b.sized(
                bm,
                Vec3::new(0.0, 0.62, -0.2),
                Vec3::new(5.7, 0.45, 4.1),
                stone,
            );
            walls(&mut b, bm, 5.1, 2.7, 3.5, 0.0, -0.2, wood);
            for k in 0..4 {
                b.sized(
                    bm,
                    Vec3::new(0.0, 1.15 + k as f32 * 0.62, 1.56),
                    Vec3::new(5.1, 0.12, 0.06),
                    wood_d,
                );
            }
            let p = prism(5.6, 4.0, 1.7);
            roof(
                &mut b,
                &p,
                bm,
                5.6,
                4.0,
                1.7,
                3.0,
                0.0,
                -0.2,
                c(150, 92, 70),
            );
            b.sized(
                bm,
                Vec3::new(-1.3, 1.5, 1.57),
                Vec3::new(1.3, 2.1, 0.12),
                wood_d,
            );
            b.sized(
                bm,
                Vec3::new(-1.3, 1.5, 1.66),
                Vec3::new(1.0, 1.8, 0.06),
                dark,
            );
            b.sized(
                bm,
                Vec3::new(-1.3, 0.95, 2.15),
                Vec3::new(1.6, 0.22, 1.0),
                stone_d,
            );
            // сеноподъёмник: рама у стены, блок и верёвка к загрузочному люку
            b.sized(
                bm,
                Vec3::new(1.2, 2.55, 1.57),
                Vec3::new(1.4, 0.95, 0.14),
                dark,
            );
            for sx in [0.6f32, 1.8] {
                b.sized(
                    bm,
                    Vec3::new(sx, 1.5, 2.45),
                    Vec3::new(0.16, 3.0, 0.16),
                    wood_d,
                );
            }
            b.sized(
                bm,
                Vec3::new(1.2, 3.06, 2.1),
                Vec3::new(1.5, 0.16, 0.8),
                wood,
            );
            b.add(
                cyl,
                Transform::from_xyz(1.2, 2.9, 2.35)
                    .with_rotation(Quat::from_rotation_x(PI / 2.0))
                    .with_scale(Vec3::new(0.34, 0.14, 0.34)),
                steel,
            );
            b.sized(
                bm,
                Vec3::new(1.2, 1.95, 2.35),
                Vec3::new(0.06, 1.8, 0.06),
                plank,
            );
            // мешки у входа — их таскают в дом и обратно
            for k in 0..3 {
                b.add(
                    ico,
                    Transform::from_xyz(-2.5 + k as f32 * 0.62, 0.68, 2.25 - (k % 2) as f32 * 0.5)
                        .with_scale(Vec3::new(0.62, 0.42, 0.5)),
                    c(198, 172, 128),
                );
            }
        }
        _ => {}
    }
    let lv = level.clamp(1, 5) as f32;
    if lv >= 2.0 {
        // Уровни выше первого получают металлические обвязки и более прочные углы.
        let metal = c(STEEL[0], STEEL[1], STEEL[2]);
        for k in 0..4 {
            let a = TAU * k as f32 / 4.0;
            b.sized(
                bm,
                Vec3::new(a.cos() * 3.45, 1.4, a.sin() * 3.45),
                Vec3::new(0.12, 2.8 * (0.7 + lv * 0.06), 0.12),
                metal,
            );
        }
    }
    if lv >= 4.0 {
        // Каменные борта, стеклянные окна, трубы и фонари старших уровней.
        b.sized(
            bm,
            Vec3::new(0.0, 4.25, -2.2),
            Vec3::new(4.8, 0.16, 0.16),
            c(STONE[0], STONE[1], STONE[2]),
        );
        b.sized(
            bm,
            Vec3::new(-2.9, 2.2, 2.4),
            Vec3::new(0.38, 3.8, 0.38),
            c(STEEL[0], STEEL[1], STEEL[2]),
        );
        b.sized(
            bm,
            Vec3::new(2.9, 2.5, -1.8),
            Vec3::new(0.34, 4.2, 0.34),
            c(STEEL[0], STEEL[1], STEEL[2]),
        );
        for k in 0..(lv as i32) {
            let x = -2.0 + k as f32 * 1.0;
            b.sized(
                bm,
                Vec3::new(x, 2.0, 3.05),
                Vec3::new(0.32, 0.32, 0.32),
                gold,
            );
        }
    }
    dress(&mut b, bm, ico, kind);
    b.build()
}

pub fn tent_mesh(bm: &Mesh, cone: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let canvas = c(CANVAS[0], CANVAS[1], CANVAS[2]);
    let snow = c(SNOW[0], SNOW[1], SNOW[2]);
    b.add(
        cone,
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(3.4, 2.5, 3.4)),
        canvas,
    );
    b.add(
        cone,
        Transform::from_xyz(0.0, 1.55, 0.0).with_scale(Vec3::new(1.7, 1.0, 1.7)),
        snow,
    );
    b.add(
        cone,
        Transform::from_xyz(0.0, 0.02, 1.5).with_scale(Vec3::new(1.0, 1.5, 0.6)),
        c(28, 24, 22),
    );
    b.sized(
        bm,
        Vec3::new(0.0, 1.4, 0.0),
        Vec3::new(0.1, 2.9, 0.1),
        c(80, 62, 46),
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.06, 0.0),
        Vec3::new(3.9, 0.12, 3.9),
        c(226, 234, 246),
    );
    b.build()
}

// ---------- участки ----------
pub const P_LOCKED: usize = 0;
pub const P_FREE: usize = 1;
pub const P_PULSE: usize = 2;
pub const P_HOVER: usize = 10;
pub const P_USED: usize = 11;

#[derive(Resource)]
pub struct PlotPalette {
    pub disc: Vec<Handle<StandardMaterial>>,
    pub ring: Vec<Handle<StandardMaterial>>,
}

pub fn plot_palette(
    materials: &mut Assets<StandardMaterial>,
    tex: Option<Handle<Image>>,
) -> PlotPalette {
    let mut disc = Vec::new();
    let mut ring = Vec::new();
    let mk = |m: &mut Assets<StandardMaterial>, col: Color, soft: bool| {
        m.add(StandardMaterial {
            base_color: col,
            base_color_texture: if soft { tex.clone() } else { None },
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let dcols = [
        ca(30, 42, 66, 0.08),
        ca(72, 126, 190, 0.05),
        ca(255, 226, 140, 0.3),
        ca(26, 38, 60, 0.05),
    ];
    let rcols = [
        ca(126, 146, 180, 0.13),
        ca(168, 208, 248, 0.32),
        ca(255, 240, 172, 0.9),
        ca(152, 182, 218, 0.12),
    ];
    for i in 0..12 {
        let (d, r) = match i {
            P_LOCKED => (dcols[0], rcols[0]),
            P_FREE => (dcols[1], rcols[1]),
            P_HOVER => (dcols[2], rcols[2]),
            P_USED => (dcols[3], rcols[3]),
            k => {
                let t = (k - P_PULSE) as f32 / 7.0;
                let pulse = 0.5 - 0.5 * (t * TAU).cos();
                (
                    ca(
                        72 + (140.0 * pulse) as u8,
                        126 + (84.0 * pulse) as u8,
                        190,
                        0.04 + 0.08 * pulse,
                    ),
                    ca(
                        168 + (70.0 * pulse) as u8,
                        208 + (24.0 * pulse) as u8,
                        248,
                        0.2 + 0.3 * pulse,
                    ),
                )
            }
        };
        disc.push(mk(materials, d, true));
        ring.push(mk(materials, r, false));
    }
    PlotPalette { disc, ring }
}

#[derive(Component)]
pub struct PlotVis(pub usize, pub bool);
#[derive(Component)]
pub struct Ghost;
#[derive(Component)]
pub struct Pip(pub usize, pub usize);
#[derive(Component)]
pub struct Alert(pub usize);
#[derive(Component)]
pub struct Tent(pub usize);
/// Навесное оборудование дома по уровню (2..=5): ящики, бочки, фонари, дымовые трубы.
/// Стоит по кругу у стен и с каждым уровнем прибавляется по единице.
pub fn gear_mesh(level: usize, bm: &Mesh, cyl: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let wood = c(122, 88, 60);
    let wood_d = c(86, 62, 44);
    let steel = c(140, 150, 166);
    let amber = c(255, 196, 110);
    let snow = c(238, 246, 255);
    let n = (level - 1).min(8);
    for j in 0..n {
        let a = 0.7 + j as f32 * (std::f32::consts::TAU / 8.0) + 0.15;
        let r = 3.4 + (j % 2) as f32 * 0.45;
        let (x, z) = (a.cos() * r, a.sin() * r);
        match j % 4 {
            0 => {
                // ящик с крышкой
                b.sized(bm, Vec3::new(x, 0.35, z), Vec3::new(0.8, 0.7, 0.8), wood);
                b.sized(
                    bm,
                    Vec3::new(x, 0.74, z),
                    Vec3::new(0.88, 0.08, 0.88),
                    wood_d,
                );
                shelf_snow(
                    &mut b,
                    bm,
                    Vec3::new(x, 0.84, z),
                    Vec3::new(0.8, 0.08, 0.8),
                    snow,
                );
            }
            1 => {
                // бочка-цистерна
                b.add(
                    cyl,
                    Transform::from_xyz(x, 0.45, z).with_scale(Vec3::new(0.62, 0.9, 0.62)),
                    steel,
                );
            }
            2 => {
                // столб с фонарём
                b.sized(bm, Vec3::new(x, 1.1, z), Vec3::new(0.16, 2.2, 0.16), wood_d);
                b.sized(bm, Vec3::new(x, 2.32, z), Vec3::new(0.34, 0.3, 0.34), amber);
            }
            _ => {
                // дымовая труба
                b.add(
                    cyl,
                    Transform::from_xyz(x, 1.0, z).with_scale(Vec3::new(0.45, 2.0, 0.45)),
                    steel,
                );
                b.sized(
                    bm,
                    Vec3::new(x, 2.06, z),
                    Vec3::new(0.64, 0.12, 0.64),
                    wood_d,
                );
                shelf_snow(
                    &mut b,
                    bm,
                    Vec3::new(x, 2.17, z),
                    Vec3::new(0.58, 0.1, 0.58),
                    snow,
                );
            }
        }
    }
    b.build()
}

/// Навесное оборудование уровня: живёт ребёнком у корня дома.
#[derive(Component)]
pub struct Gear;

/// Поднимает вид построек по уровню: дом чуть растёт и обрастает оборудованием.
/// Пересобирает навесное только когда изменились уровни или число домов.
pub fn update_levels(
    mut commands: Commands,
    art: Res<Art>,
    s: Res<crate::Sess>,
    plots: Res<Plots>,
    mut roots: Query<(Entity, &BuildingRoot, &mut Transform, &mut Mesh3d)>,
    gear_q: Query<Entity, With<Gear>>,
    mut interior_q: Query<(&HouseBit, &mut Mesh3d), (With<HouseBit>, Without<BuildingRoot>)>,
    mut last: Local<([u32; 9], usize)>,
) {
    let g = &s.game;
    let sig = (g.lvl, roots.iter().count());
    if sig == *last {
        return;
    }
    *last = sig;
    for e in &gear_q {
        commands.entity(e).despawn();
    }
    for (bit, mut mesh) in &mut interior_q {
        if bit.kind != 0 {
            continue;
        }
        let Some(kind) = plots.slots.get(bit.plot).copied().flatten() else {
            continue;
        };
        let code = super::kind_code(kind);
        let lv = g.lvl[code].clamp(1, 5) as usize;
        mesh.0 = art.m.interior[code * 5 + lv - 1].clone();
    }
    for (root, br, mut tr, mut mesh) in &mut roots {
        let Some(kind) = plots.slots.get(br.0).copied().flatten() else {
            continue;
        };
        let code = super::kind_code(kind);
        let lv = g.lvl[code].clamp(1, 5) as usize;
        if g.construction.iter().any(|c| c.plot == br.0) {
            tr.scale = Vec3::splat(0.55);
            mesh.0 = art.m.building[code * 5].clone();
            continue;
        }
        tr.scale = Vec3::splat(1.0 + 0.02 * (lv as f32 - 1.0));
        mesh.0 = art.m.building[code * 5 + lv - 1].clone();
        if lv >= 2 {
            commands.entity(root).with_children(|par| {
                par.spawn((
                    Mesh3d(art.m.gear[lv - 2].clone()),
                    MeshMaterial3d(art.solid.clone()),
                    Transform::IDENTITY,
                    Gear,
                ));
            });
        }
    }
}

#[derive(Component)]
pub struct BuildingRoot(pub usize);
#[derive(Component)]
pub struct LampLight;
#[derive(Component)]
pub struct PeerMark(pub usize);
/// Окно здания: горит, когда внутри кто-то есть.
#[derive(Component)]
pub struct WindowPane(pub usize, pub usize);
/// Части интерьера: 0 — мебель, 1 — очаг печи, 2 — жилец (n), 3 — свет изнутри.
#[derive(Component)]
pub struct HouseBit {
    pub plot: usize,
    pub kind: u8,
    pub n: usize,
}

pub fn spawn_plots(commands: &mut Commands, art: &Art) {
    let disc = art.m.disc.clone();
    let ring = art.m.ring.clone();
    for i in 0..N_PLOTS {
        let p = plot_pos(i);
        let y = 0.06;
        commands.spawn((
            Mesh3d(disc.clone()),
            MeshMaterial3d(art.plot.disc[P_FREE].clone()),
            Transform::from_xyz(p.x, y, p.y).with_scale(Vec3::splat(PLOT_R)),
            bevy::light::NotShadowCaster,
            PlotVis(i, false),
        ));
        commands.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(art.plot.ring[P_FREE].clone()),
            Transform::from_xyz(p.x, y + 0.02, p.y).with_scale(Vec3::splat(PLOT_R)),
            bevy::light::NotShadowCaster,
            PlotVis(i, true),
        ));
    }
    for s in 0..crate::net::SLOTS {
        commands.spawn((
            Mesh3d(art.m.ring.clone()),
            MeshMaterial3d(art.peer[s].clone()),
            Transform::from_xyz(0.0, 0.25, 0.0)
                .with_scale(Vec3::splat(PLOT_R * (1.18 + 0.18 * s as f32))),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
            PeerMark(s),
        ));
    }
    commands.spawn((
        Mesh3d(art.m.building[0].clone()),
        MeshMaterial3d(art.ghost_ok.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
        Ghost,
    ));
}

pub fn spawn_tents(commands: &mut Commands, art: &Art) {
    for i in 0..14 {
        let a = TAU * i as f32 / 14.0 + 0.2;
        let r = 9.4;
        commands.spawn((
            Mesh3d(art.m.tent.clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform {
                translation: Vec3::new(a.cos() * r, 0.0, a.sin() * r),
                rotation: Quat::from_rotation_y(-a + PI / 2.0),
                scale: Vec3::splat(0.82),
            },
            Tent(i),
        ));
    }
}

pub fn spawn_building(
    commands: &mut Commands,
    art: &Art,
    kind: Kind,
    i: usize,
    level: u32,
) -> Entity {
    let p = plot_pos(i);
    let idx = super::kind_code(kind);
    let lv = level.clamp(1, 5) as usize;
    let root = commands
        .spawn((
            Mesh3d(art.m.building[idx * 5 + lv - 1].clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_xyz(p.x, 0.0, p.y)
                .with_rotation(Quat::from_rotation_y(-p.y.atan2(p.x) + PI / 2.0)),
            BuildingRoot(i),
        ))
        .id();
    commands.entity(root).with_children(|par| {
        let mut wn = 0;
        for (pos, size, mat) in glow_boxes(kind) {
            let mut e = par.spawn((
                Mesh3d(art.m.box_m.clone()),
                MeshMaterial3d(if mat == 1 {
                    art.glass.clone()
                } else {
                    art.window_off.clone()
                }),
                Transform::from_translation(pos).with_scale(size),
                bevy::light::NotShadowCaster,
            ));
            if mat == 0 {
                e.insert(WindowPane(i, wn));
                wn += 1;
            }
        }
        // интерьер: мебель, очаг, жильцы и свет изнутри (показываются в «разрезе»)
        par.spawn((
            Mesh3d(art.m.interior[idx * 5 + lv - 1].clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
            HouseBit {
                plot: i,
                kind: 0,
                n: 0,
            },
        ));
        if let Some((hp, hs)) = super::interior::hearth(kind) {
            par.spawn((
                Mesh3d(art.m.box_m.clone()),
                MeshMaterial3d(art.window.clone()),
                Transform::from_translation(hp).with_scale(hs),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                HouseBit {
                    plot: i,
                    kind: 1,
                    n: 0,
                },
            ));
        }
        for (n, (sp, yaw)) in super::interior::seats(kind).into_iter().enumerate() {
            let (look, leg, h) = super::folk::resident_look(n + i);
            par.spawn((
                Transform::from_translation(sp)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(0.92)),
                Visibility::Hidden,
                HouseBit {
                    plot: i,
                    kind: 2,
                    n,
                },
            ))
            .with_children(|r| {
                r.spawn((
                    Mesh3d(
                        art.m
                            .person
                            .get(look)
                            .cloned()
                            .unwrap_or_else(|| art.m.leg.clone()),
                    ),
                    MeshMaterial3d(art.solid.clone()),
                    Transform::IDENTITY,
                    bevy::light::NotShadowCaster,
                ));
                for sx in [-1.0f32, 1.0] {
                    r.spawn((
                        Mesh3d(
                            art.m
                                .person
                                .get(leg)
                                .cloned()
                                .unwrap_or_else(|| art.m.leg.clone()),
                        ),
                        MeshMaterial3d(art.solid.clone()),
                        Transform::from_xyz(sx * 0.14 * h, 0.72 * h, 0.0)
                            .with_scale(Vec3::splat(0.98 * h)),
                        bevy::light::NotShadowCaster,
                    ));
                }
            });
        }
        par.spawn((
            PointLight {
                color: c(255, 170, 88),
                intensity: 0.0,
                range: 9.0,
                radius: 0.4,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 1.8, 0.0),
            Visibility::Hidden,
            HouseBit {
                plot: i,
                kind: 3,
                n: 0,
            },
        ));
        let lp = lamp_pos(kind);
        par.spawn((
            Mesh3d(art.m.box_m.clone()),
            MeshMaterial3d(art.window.clone()),
            Transform::from_translation(lp).with_scale(Vec3::new(0.2, 0.3, 0.2)),
            bevy::light::NotShadowCaster,
        ));
        par.spawn((
            PointLight {
                color: c(255, 176, 96),
                intensity: 0.0,
                range: 15.0,
                radius: 0.2,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(lp + Vec3::new(0.0, 0.0, 0.5)),
            LampLight,
        ));
        if let Kind::B(_) = kind {
            for n in 0..5 {
                par.spawn((
                    Mesh3d(art.m.pip.clone()),
                    MeshMaterial3d(art.window.clone()),
                    Transform::from_xyz(-1.2 + 0.6 * n as f32, 5.4, 0.0)
                        .with_scale(Vec3::splat(0.5)),
                    Visibility::Hidden,
                    bevy::light::NotShadowCaster,
                    Pip(i, n),
                ));
            }
            par.spawn((
                Mesh3d(art.m.pip.clone()),
                MeshMaterial3d(art.alert.clone()),
                Transform::from_xyz(0.0, 6.2, 0.0).with_scale(Vec3::splat(1.1)),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
                Alert(i),
            ));
        }
    });
    root
}

pub fn update_plots(
    s: Res<Sess>,
    hud: Res<Hud>,
    plots: Res<Plots>,
    time: Res<Time>,
    art: Res<Art>,
    layer: Res<super::layer::SnowLayer>,
    mut q: Query<
        (
            &PlotVis,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Ghost>,
    >,
    mut ghost: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        With<Ghost>,
    >,
) {
    let g = &s.game;
    let pulse = 0.5 - 0.5 * (time.elapsed_secs() * 2.6).cos();
    let play = hud.screen == Screen::Play;
    for (pv, mut mat, mut tr, mut vis) in &mut q {
        let i = pv.0;
        let unlocked = ring_unlocked(g, plot_ring(i));
        let warm = super::plot_warm(g, i);
        let free = plots.slots[i].is_none();
        let hover = play && hud.hover == Some(i);
        let idx = if !unlocked || !warm {
            P_LOCKED
        } else if hover && free {
            P_HOVER
        } else if !free {
            P_USED
        } else if hud.selected.is_some() {
            P_PULSE + ((pulse * 7.99) as usize).min(7)
        } else {
            P_FREE
        };
        let pal = if pv.1 { &art.plot.ring } else { &art.plot.disc };
        if mat.0 != pal[idx] {
            mat.0 = pal[idx].clone();
        }
        let s = if hover && free { PLOT_R * 1.08 } else { PLOT_R };
        tr.scale = Vec3::splat(s);
        // участок лежит поверх снега, а не тонет в нём
        let pp = plot_pos(i);
        tr.translation.y = layer.h_at(pp.x, pp.y) + if pv.1 { 0.08 } else { 0.06 };
        *vis = if pv.1 || idx == P_HOVER {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (mut mesh, mut mat, mut tr, mut vis) in &mut ghost {
        *vis = Visibility::Hidden;
        if let (true, Some(i), Some(k)) = (play, hud.hover, hud.selected) {
            if plots.slots[i].is_none() && ring_unlocked(g, plot_ring(i)) && super::plot_warm(g, i)
            {
                let (w, st) = super::kind_cost(g, k);
                let ok = g.res[1] >= w && g.res[3] >= st && g.used() < g.capacity();
                let idx = super::kind_code(k);
                let lv = g.lvl[idx].clamp(1, 5) as usize;
                mesh.0 = art.m.building[idx * 5 + lv - 1].clone();
                mat.0 = if ok {
                    art.ghost_ok.clone()
                } else {
                    art.ghost_bad.clone()
                };
                let p = plot_pos(i);
                tr.translation = Vec3::new(p.x, 0.0, p.y);
                tr.rotation = Quat::from_rotation_y(-p.y.atan2(p.x) + PI / 2.0);
                *vis = Visibility::Visible;
            }
        }
    }
}

pub fn update_pips(s: Res<Sess>, plots: Res<Plots>, mut q: Query<(&Pip, &mut Visibility)>) {
    let g = &s.game;
    for (p, mut v) in &mut q {
        let on = match plots.slots[p.0] {
            Some(Kind::B(b)) => {
                let avg = g.work[b] as f32 / g.count[b].max(1) as f32;
                (p.1 as f32) < avg.round()
            }
            _ => false,
        };
        *v = if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn update_alerts(
    s: Res<Sess>,
    time: Res<Time>,
    plots: Res<Plots>,
    mut q: Query<(&Alert, &mut Visibility)>,
) {
    let g = &s.game;
    let blink = (time.elapsed_secs() * 4.0).sin() > 0.0;
    for (a, mut v) in &mut q {
        let on = match plots.slots[a.0] {
            Some(Kind::B(b)) => g.work[b] == 0 && blink,
            _ => false,
        };
        *v = if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn update_tents(s: Res<Sess>, mut q: Query<(&Tent, &mut Visibility)>) {
    let n = (s.game.total() / 6.0).ceil() as usize;
    for (t, mut v) in &mut q {
        *v = if t.0 < n {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_buildings(
    mut commands: Commands,
    art: Res<Art>,
    s: Res<crate::Sess>,
    mut plots: ResMut<Plots>,
) {
    for i in 0..N_PLOTS {
        if plots.slots[i] == plots.shown[i] {
            continue;
        }
        if let Some(e) = plots.ents[i].take() {
            commands.entity(e).despawn();
        }
        plots.shown[i] = plots.slots[i];
        if let Some(k) = plots.slots[i] {
            let lv = s.game.lvl[super::kind_code(k)].clamp(1, 5);
            plots.ents[i] = Some(spawn_building(&mut commands, &art, k, i, lv));
        }
    }
}

pub fn reconcile(s: Res<Sess>, mut plots: ResMut<Plots>, net: Res<crate::net::Net>) {
    if net.role == crate::net::Role::Client {
        return; // раскладку участков присылает хост
    }
    let g = &s.game;
    if plots.slots.iter().flatten().count() > g.used() {
        plots.reset();
    }
    for c in &g.construction {
        if c.plot < N_PLOTS && plots.slots[c.plot].is_none() {
            if let Some(kind) = crate::world::kind_from_code(c.kind) {
                plots.slots[c.plot] = Some(kind);
            }
        }
    }
    for b in 0..6 {
        while plots.count(Kind::B(b)) < g.count[b] as usize {
            let Some(i) = plots.first_free(g) else { break };
            plots.slots[i] = Some(Kind::B(b));
        }
    }
    while plots.count(Kind::Chapel) < g.chapel as usize {
        let Some(i) = plots.first_free(g) else { break };
        plots.slots[i] = Some(Kind::Chapel);
    }
    while plots.count(Kind::Store) < g.stores as usize {
        let Some(i) = plots.first_free(g) else { break };
        plots.slots[i] = Some(Kind::Store);
    }
    while plots.count(Kind::Barn) < g.barns as usize {
        let Some(i) = plots.first_free(g) else { break };
        plots.slots[i] = Some(Kind::Barn);
    }
}

/// Постройки — динамический слой препятствий: жители и звери обходят их и костры.
/// Сетка пересобирается только когда раскладка участков реально изменилась.
/// Фундамент у всех построек один 7.4×6.6 и повёрнут фасадом от центра, поэтому один круг
/// не покрывает края: ставим четыре круга с тем же поворотом, что и у меша.
pub fn obstacles(
    s: Res<Sess>,
    plots: Res<Plots>,
    mut blocks: ResMut<crate::world::Blockers>,
    mut last: Local<String>,
) {
    let tents = (s.game.total() as f32 / 6.0).ceil() as usize;
    let code = format!("{}|{}", plots.encode(), tents);
    if code == *last {
        return;
    }
    *last = code;
    let mut d: Vec<(Vec2, f32)> = Vec::new();
    for (i, slot) in plots.slots.iter().enumerate() {
        if slot.is_none() {
            continue;
        }
        let p = plot_pos(i);
        let yaw = -p.y.atan2(p.x) + std::f32::consts::PI / 2.0;
        let (sy, cy) = yaw.sin_cos();
        for (lx, lz) in [(2.0f32, 1.55f32), (-2.0, 1.55), (2.0, -1.55), (-2.0, -1.55)] {
            d.push((
                Vec2::new(p.x + lx * cy + lz * sy, p.y - lx * sy + lz * cy),
                2.7,
            ));
        }
    }
    // палатки перенаселения: коллидируют только видимые, иначе получались бы невидимые стены
    for i in 0..tents.min(14) {
        let a = TAU * i as f32 / 14.0 + 0.2;
        d.push((Vec2::new(a.cos() * 9.4, a.sin() * 9.4), 1.45));
    }
    blocks.set_dynamic(d);
}

/// Кольца на участках, куда смотрят остальные участники локальной игры: цвет по слоту.
pub fn update_peer(
    net: Res<crate::net::Net>,
    hud: Res<Hud>,
    mut q: Query<(&PeerMark, &mut Transform, &mut Visibility)>,
) {
    let show = net.connected && hud.screen == Screen::Play;
    for (mark, mut tr, mut vis) in &mut q {
        let peer = net.peer(mark.0);
        match (show && net.shows(mark.0), peer.plot) {
            (true, Some(i)) if i < N_PLOTS => {
                let p = plot_pos(i);
                tr.translation = Vec3::new(p.x, 0.25, p.y);
                *vis = Visibility::Visible;
            }
            _ => *vis = Visibility::Hidden,
        }
    }
}

/// Сколько людей сейчас в здании (виден в разрезе, определяет свет в окнах).
pub fn residents(g: &frostbound::sim::Game, kind: Kind) -> usize {
    match kind {
        Kind::B(b) => {
            let avg = g.work[b] as f32 / g.count[b].max(1) as f32;
            (avg.round() as usize).min(4)
        }
        Kind::Store => {
            let h = g.hour % 24.0;
            if (8.0..17.0).contains(&h) {
                2
            } else if (6.0..20.0).contains(&h) {
                1
            } else {
                0
            }
        }
        Kind::Barn => usize::from((9.0..16.0).contains(&(g.hour % 24.0))),
        Kind::Chapel => {
            let h = g.hour % 24.0;
            let (storm, _) = g.storm_info();
            if storm || (18.0..22.0).contains(&h) {
                3
            } else if (7.0..9.0).contains(&h) {
                1
            } else {
                0
            }
        }
    }
}

/// Жизнь домов: окна горят у обитаемых зданий, при наведении виден интерьер с жильцами и печью.
pub fn house_life(
    s: Res<Sess>,
    hud: Res<Hud>,
    art: Res<Art>,
    time: Res<Time>,
    plots: Res<Plots>,
    mut roots: Query<(&BuildingRoot, &mut MeshMaterial3d<StandardMaterial>), Without<WindowPane>>,
    mut panes: Query<(&WindowPane, &mut MeshMaterial3d<StandardMaterial>), Without<BuildingRoot>>,
    mut bits: Query<(&HouseBit, &mut Visibility)>,
    mut lights: Query<(&HouseBit, &mut PointLight)>,
) {
    let g = &s.game;
    let play = hud.screen == Screen::Play;
    let ramp = frostbound::sim::storm_ramp(g.hour / 24.0) as f32;
    let dark = (1.0 - super::nature::daylight(g.hour) * (1.0 - ramp * 0.6)).clamp(0.0, 1.0);
    let t = time.elapsed_secs();
    let inside = |i: usize| -> Option<(Kind, usize)> {
        let k = plots.slots.get(i).copied().flatten()?;
        Some((k, residents(g, k)))
    };
    for (root, mut mat) in &mut roots {
        let xray = play
            && hud.hover == Some(root.0)
            && hud.dist < 95.0
            && plots.slots[root.0].is_some_and(|k| k != Kind::B(3));
        let want = if xray { &art.shell_xray } else { &art.solid };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
    for (pane, mut mat) in &mut panes {
        let lit = inside(pane.0).is_some_and(|(_, n)| pane.1 < n);
        let want = if lit { &art.window } else { &art.window_off };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
    for (bit, mut vis) in &mut bits {
        let Some((kind, n)) = inside(bit.plot) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let xray = play && hud.hover == Some(bit.plot) && hud.dist < 95.0;
        let on = match bit.kind {
            0 => xray || kind == Kind::B(3),
            1 => xray && n > 0,
            2 => xray && bit.n < n,
            _ => n > 0 && dark > 0.05,
        };
        let want = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
    }
    for (bit, mut l) in &mut lights {
        let n = inside(bit.plot).map_or(0, |(_, n)| n);
        let flick = 0.93 + 0.07 * (t * 6.0 + bit.plot as f32 * 1.7).sin();
        l.intensity = 22_000.0 * dark * dark * (0.55 + 0.15 * n.min(3) as f32) * flick;
    }
}
