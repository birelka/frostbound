//! Процедурные ориентиры у открытых точек глобальной карты.
use super::geom::*;
use super::nature::terrain_h;
use super::{Art, CLEAR_R, FOREST_R};
use bevy::prelude::*;
use frostbound::sim;

pub fn position(index: usize) -> Vec2 {
    let location = &sim::LOCS[index.min(sim::LOC_COUNT - 1)];
    let radius = CLEAR_R + location.dist / 9.0 * (FOREST_R - CLEAR_R);
    Vec2::new(location.angle.cos(), location.angle.sin()) * radius
}

fn beam(buf: &mut MeshBuf, cube: &Mesh, from: Vec3, to: Vec3, width: f32, color: Color) {
    let axis = to - from;
    let length = axis.length();
    if length <= 0.001 {
        return;
    }
    buf.rot(
        cube,
        (from + to) * 0.5,
        Vec3::new(width, length, width),
        Quat::from_rotation_arc(Vec3::Y, axis / length),
        color,
    );
}

fn reference_landmark(
    b: &mut MeshBuf,
    variant: usize,
    cube: &Mesh,
    rock: &Mesh,
    cone: &Mesh,
    cylinder: &Mesh,
) {
    let style = variant / 12;
    let archetype = variant;
    let scale = if style == 0 { 1.0 } else { 1.18 };
    let p = |x: f32, y: f32, z: f32| Vec3::new(x * scale, y * scale, z * scale);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x * scale, y * scale, z * scale);
    let frame = if style == 0 {
        c(116, 82, 57)
    } else {
        c(80, 94, 110)
    };
    let wall = if style == 0 {
        c(125, 129, 128)
    } else {
        c(104, 119, 133)
    };
    let glass = c(119, 184, 205);
    let brass = c(181, 130, 69);
    let glow = c(255, 170, 72);
    let snow = c(222, 234, 245);
    let iron = c(61, 68, 80);

    match archetype {
        0 => {
            for x in [-4.0, 4.0] {
                for z in [-3.0, 3.0] {
                    b.sized(cylinder, p(x, 2.4, z), d(0.35, 4.8, 0.35), frame);
                }
            }
            b.sized(cube, p(0.0, 4.5, 0.0), d(8.8, 0.55, 7.0), wall);
            b.sized(cube, p(0.0, 6.4, 0.0), d(3.2, 3.2, 3.2), frame);
            for x in [-1.4, 1.4] {
                b.sized(cylinder, p(x, 8.6, 0.0), d(0.2, 1.2, 0.2), brass);
            }
            b.sized(cone, p(0.0, 8.4, 0.0), d(4.2, 2.1, 4.2), snow);
            for x in [-7.0, 7.0] {
                b.sized(cube, p(x, 1.1, 2.0), d(3.8, 2.2, 3.0), c(170, 153, 125));
                b.sized(cone, p(x, 2.7, 2.0), d(4.3, 1.5, 3.5), frame);
            }
        }
        1 => {
            for x in [-6.0, 6.0] {
                beam(
                    b,
                    cube,
                    p(x, 0.2, -2.0),
                    p(x, 8.0, -2.0),
                    0.34 * scale,
                    frame,
                );
            }
            beam(
                b,
                cube,
                p(-7.0, 8.0, -2.0),
                p(7.0, 8.0, -2.0),
                0.36 * scale,
                frame,
            );
            beam(
                b,
                cube,
                p(-5.0, 8.0, -2.0),
                p(-1.0, 11.0, -2.0),
                0.28 * scale,
                brass,
            );
            beam(
                b,
                cube,
                p(-1.0, 11.0, -2.0),
                p(5.0, 8.0, -2.0),
                0.28 * scale,
                brass,
            );
            beam(
                b,
                cube,
                p(3.0, 8.0, -2.0),
                p(3.0, 3.0, -2.0),
                0.12 * scale,
                wall,
            );
            b.sized(cube, p(3.0, 2.6, -2.0), d(1.0, 1.0, 1.0), brass);
            for (i, x) in [-6.0, -2.0, 2.0, 6.0].into_iter().enumerate() {
                b.sized(
                    rock,
                    p(x, 0.9 + (i % 2) as f32 * 0.5, 3.0),
                    d(3.4, 1.8, 2.5),
                    if i % 2 == 0 { wall } else { frame },
                );
                b.sized(cylinder, p(x, 0.65, 6.0), d(0.8, 1.3, 0.8), brass);
            }
        }
        2 => {
            b.sized(cube, p(0.0, 0.35, 0.0), d(14.0, 0.7, 11.0), wall);
            for z in [-4.0, 0.0, 4.0] {
                for x in [-5.0, 5.0] {
                    beam(
                        b,
                        cube,
                        p(x, 0.7, z),
                        p(x * 0.64, 6.4, z),
                        0.18 * scale,
                        frame,
                    );
                }
                beam(
                    b,
                    cube,
                    p(-5.0, 0.7, z),
                    p(5.0, 0.7, z),
                    0.16 * scale,
                    frame,
                );
                b.sized(cube, p(0.0, 3.6, z), d(6.2, 4.7, 0.12), glass);
            }
            for side in [-1.0, 1.0] {
                beam(
                    b,
                    cube,
                    p(side * 5.0, 0.7, -4.0),
                    p(side * 3.2, 6.4, 0.0),
                    0.18 * scale,
                    frame,
                );
                beam(
                    b,
                    cube,
                    p(side * 3.2, 6.4, 0.0),
                    p(side * 5.0, 0.7, 4.0),
                    0.18 * scale,
                    frame,
                );
            }
            for x in [-3.5, 0.0, 3.5] {
                b.sized(cone, p(x, 0.9, 0.0), d(1.2, 1.8, 5.0), c(82, 133, 87));
            }
        }
        3 => {
            b.sized(cylinder, p(0.0, 3.0, 0.0), d(6.0, 6.0, 6.0), brass);
            b.sized(cylinder, p(-1.0, 7.5, 0.0), d(2.2, 4.0, 2.2), wall);
            b.sized(cylinder, p(-1.0, 10.1, 0.0), d(2.8, 1.0, 2.8), frame);
            b.sized(cylinder, p(4.0, 2.0, 0.0), d(1.2, 4.0, 1.2), wall);
            for y in [1.0, 3.0, 5.0] {
                beam(
                    b,
                    cylinder,
                    p(2.5, y, 0.0),
                    p(6.5, y, 0.0),
                    0.34 * scale,
                    brass,
                );
            }
            beam(
                b,
                cylinder,
                p(6.5, 1.0, 0.0),
                p(6.5, 5.0, 0.0),
                0.34 * scale,
                brass,
            );
            b.sized(cube, p(0.0, 2.8, 3.1), d(1.8, 1.8, 0.2), glow);
        }
        4 => {
            b.sized(cube, p(0.0, 2.4, 0.0), d(8.0, 4.8, 7.0), wall);
            b.sized(cube, p(0.0, 2.1, 3.7), d(3.2, 2.2, 0.18), glow);
            b.sized(cube, p(0.0, 2.1, 3.55), d(2.0, 1.2, 0.12), c(69, 43, 35));
            for x in [-3.2, 3.2] {
                b.sized(cylinder, p(x, 7.0, -1.0), d(1.2, 7.0, 1.2), frame);
                b.sized(cylinder, p(x, 10.7, -1.0), d(1.6, 0.7, 1.6), wall);
            }
            for x in [-5.0, 5.0] {
                beam(
                    b,
                    cylinder,
                    p(x, 1.0, -3.0),
                    p(x, 4.8, -3.0),
                    0.48 * scale,
                    brass,
                );
            }
            b.sized(cube, p(0.0, 5.2, -1.0), d(4.0, 0.7, 4.2), snow);
        }
        5 => {
            for x in [-3.0, 3.0] {
                for z in [-3.0, 3.0] {
                    beam(
                        b,
                        cube,
                        p(x, 0.3, z),
                        p(x * 0.65, 10.0, z * 0.65),
                        0.17 * scale,
                        frame,
                    );
                }
            }
            for y in [3.0, 6.0, 9.0] {
                for x in [-2.2, 2.2] {
                    beam(b, cube, p(-x, y, -2.2), p(x, y, 2.2), 0.12 * scale, brass);
                }
            }
            b.sized(
                cylinder,
                p(0.0, 11.0, 0.0),
                d(7.0, 0.55, 7.0),
                if style == 0 { glass } else { brass },
            );
            beam(
                b,
                cube,
                p(0.0, 10.0, 0.0),
                p(0.0, 13.0, 0.0),
                0.18 * scale,
                frame,
            );
            b.sized(cylinder, p(0.0, 13.8, 0.0), d(0.45, 1.6, 0.45), glow);
        }
        6 => {
            b.sized(rock, p(0.0, 2.0, 0.0), d(16.0, 4.2, 11.0), wall);
            b.sized(cube, p(0.0, 1.9, 5.4), d(4.0, 3.1, 0.18), c(29, 39, 51));
            b.sized(cube, p(0.0, 3.8, 5.55), d(4.6, 0.35, 0.3), brass);
            for x in [-5.0, -1.7, 1.7, 5.0] {
                b.sized(cylinder, p(x, 4.4, 0.0), d(0.72, 0.45, 0.72), iron);
            }
            b.sized(cube, p(0.0, 0.25, 8.0), d(6.0, 0.5, 5.0), snow);
            for x in [-7.0, 7.0] {
                b.sized(cube, p(x, 1.0, 0.0), d(1.2, 2.0, 7.0), frame);
            }
        }
        7 => {
            for x in [-6.0, 6.0] {
                beam(
                    b,
                    cube,
                    p(x, 0.2, -2.0),
                    p(x, 9.0, -2.0),
                    0.3 * scale,
                    frame,
                );
            }
            beam(
                b,
                cube,
                p(-7.0, 9.0, -2.0),
                p(7.0, 9.0, -2.0),
                0.32 * scale,
                frame,
            );
            beam(
                b,
                cube,
                p(-4.0, 9.0, -2.0),
                p(4.0, 9.0, -2.0),
                0.22 * scale,
                brass,
            );
            b.sized(cube, p(0.0, 3.0, 0.0), d(7.0, 5.0, 6.0), wall);
            b.sized(cube, p(0.0, 3.0, 3.2), d(2.6, 2.6, 0.2), glow);
            for x in [-2.3, 2.3] {
                beam(
                    b,
                    cylinder,
                    p(x, 0.5, 6.0),
                    p(x * 0.75, 2.0, 6.0),
                    0.45 * scale,
                    iron,
                );
                beam(
                    b,
                    cylinder,
                    p(x * 0.75, 2.0, 6.0),
                    p(0.0, 3.4, 6.0),
                    0.45 * scale,
                    brass,
                );
            }
            b.sized(cube, p(0.0, 4.2, 6.0), d(2.0, 1.6, 1.6), iron);
            b.sized(cone, p(-4.0, 9.8, 0.0), d(2.2, 3.0, 2.2), wall);
        }
        8 => {
            b.sized(rock, p(0.0, 2.1, 0.0), d(18.0, 4.2, 6.0), wall);
            b.sized(cube, p(0.0, 4.4, 0.0), d(12.0, 0.7, 5.0), frame);
            b.sized(cube, p(0.0, 6.0, -1.0), d(4.0, 3.2, 3.8), snow);
            for x in [-4.0, 4.0] {
                b.sized(cylinder, p(x, 7.7, -1.0), d(1.3, 3.0, 1.3), brass);
                b.sized(cylinder, p(x, 9.4, -1.0), d(1.7, 0.5, 1.7), wall);
            }
            beam(
                b,
                cube,
                p(-6.0, 0.5, 0.0),
                p(-6.0, 8.0, 0.0),
                0.16 * scale,
                frame,
            );
            beam(
                b,
                cube,
                p(-6.0, 8.0, 0.0),
                p(-2.0, 8.0, 0.0),
                0.16 * scale,
                frame,
            );
        }
        9 => {
            b.sized(
                cylinder,
                p(0.0, 0.14, 0.0),
                d(10.0, 0.28, 10.0),
                c(30, 39, 48),
            );
            for x in [-5.0, 5.0] {
                beam(
                    b,
                    cube,
                    p(x, 0.2, -2.0),
                    p(x * 0.55, 10.0, -2.0),
                    0.3 * scale,
                    frame,
                );
            }
            beam(
                b,
                cube,
                p(-6.0, 10.0, -2.0),
                p(6.0, 10.0, -2.0),
                0.34 * scale,
                frame,
            );
            b.sized(cylinder, p(0.0, 10.8, -2.0), d(2.4, 1.0, 2.4), brass);
            beam(
                b,
                cylinder,
                p(0.0, 10.8, -2.0),
                p(0.0, 1.0, -2.0),
                0.18 * scale,
                iron,
            );
            b.sized(cube, p(0.0, 1.4, 2.5), d(2.8, 2.8, 2.0), wall);
            for x in [-3.0, 3.0] {
                b.sized(cylinder, p(x, 0.6, 0.0), d(1.2, 1.2, 1.2), brass);
            }
        }
        10 => {
            for side in [-1.0, 1.0] {
                b.sized(rock, p(side * 6.0, 4.0, 0.0), d(7.0, 8.0, 6.0), glass);
                beam(
                    b,
                    cube,
                    p(side * 5.0, 0.2, 2.0),
                    p(side * 3.5, 7.0, 2.0),
                    0.45 * scale,
                    snow,
                );
            }
            beam(
                b,
                cube,
                p(-3.5, 7.0, 2.0),
                p(3.5, 7.0, 2.0),
                0.5 * scale,
                snow,
            );
            b.sized(cube, p(0.0, 3.2, 2.4), d(4.6, 5.8, 0.5), c(48, 101, 132));
            b.sized(
                cylinder,
                p(0.0, 3.2, 2.9),
                d(3.6, 0.5, 3.6),
                if style == 0 { glass } else { brass },
            );
            for x in [-2.4, 2.4] {
                b.sized(cylinder, p(x, 0.5, 4.0), d(0.55, 1.0, 0.55), brass);
            }
        }
        11 => {
            b.sized(cylinder, p(0.0, 3.0, 0.0), d(8.0, 6.0, 8.0), wall);
            b.sized(cone, p(0.0, 7.0, 0.0), d(10.0, 4.0, 10.0), frame);
            b.sized(cylinder, p(0.0, 9.7, 0.0), d(4.4, 2.0, 4.4), brass);
            for i in 0..8 {
                let angle = std::f32::consts::TAU * i as f32 / 8.0;
                let x = angle.cos() * 7.0;
                let z = angle.sin() * 7.0;
                beam(
                    b,
                    cylinder,
                    p(x, 0.2, z),
                    p(x * 0.45, 3.0, z * 0.45),
                    0.42 * scale,
                    brass,
                );
                b.sized(cylinder, p(x, 0.65, z), d(1.0, 1.3, 1.0), iron);
            }
            b.sized(cube, p(0.0, 3.0, 4.2), d(2.0, 2.0, 0.18), glow);
        }
        12 => {
            b.sized(cylinder, p(0.0, 0.5, 0.0), d(13.0, 1.0, 11.0), wall);
            b.sized(rock, p(0.0, 3.5, 0.0), d(9.0, 6.0, 9.0), glass);
            b.sized(cone, p(0.0, 7.0, 0.0), d(9.0, 3.0, 9.0), snow);
            beam(
                b,
                cylinder,
                p(-1.0, 5.0, 0.0),
                p(7.0, 8.5, 0.0),
                0.55 * scale,
                iron,
            );
            b.sized(cylinder, p(7.5, 8.8, 0.0), d(1.2, 0.5, 1.2), brass);
            for x in [-4.0, 4.0] {
                b.sized(cylinder, p(x, 1.3, 5.0), d(0.45, 2.6, 0.45), frame);
            }
        }
        13 => {
            b.sized(cube, p(0.0, 3.0, 0.0), d(17.0, 6.0, 3.0), wall);
            b.sized(cylinder, p(0.0, 1.0, -5.0), d(18.0, 0.35, 8.0), glass);
            b.rot(
                cylinder,
                p(0.0, 3.0, 2.0),
                d(6.0, 0.65, 6.0),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                brass,
            );
            for x in [-7.0, -4.0, 4.0, 7.0] {
                beam(b, cube, p(x, 0.2, 2.0), p(x, 6.0, 2.0), 0.22 * scale, frame);
            }
            for x in [-5.0, 5.0] {
                beam(
                    b,
                    cylinder,
                    p(x, 2.0, 2.0),
                    p(x, 5.0, 2.0),
                    0.22 * scale,
                    iron,
                );
            }
        }
        14 => {
            b.sized(cube, p(0.0, 2.5, 0.0), d(12.0, 5.0, 9.0), wall);
            b.sized(cube, p(0.0, 2.4, 4.6), d(6.0, 4.2, 0.2), c(32, 45, 57));
            b.sized(cone, p(0.0, 5.2, 0.0), d(14.0, 2.4, 11.0), frame);
            b.sized(cube, p(0.0, 1.3, 7.5), d(4.2, 1.2, 7.0), iron);
            for x in [-2.4, 2.4] {
                b.rot(
                    cylinder,
                    p(x, 0.7, 7.8),
                    d(1.2, 0.45, 1.2),
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                    iron,
                );
            }
            b.sized(cylinder, p(4.4, 6.5, -2.0), d(1.0, 5.0, 1.0), brass);
        }
        15 => {
            beam(
                b,
                cylinder,
                p(0.0, 0.0, 0.0),
                p(0.0, 12.0, 0.0),
                0.65 * scale,
                frame,
            );
            b.sized(cylinder, p(0.0, 12.0, 0.0), d(1.5, 1.5, 1.5), brass);
            for i in 0..3 {
                let angle = std::f32::consts::TAU * i as f32 / 3.0;
                let end = p(angle.cos() * 7.0, 12.0 + angle.sin() * 7.0, 0.0);
                beam(b, cube, p(0.0, 12.0, 0.0), end, 0.48 * scale, snow);
            }
            b.sized(cube, p(0.0, 0.7, 0.0), d(5.0, 1.4, 5.0), wall);
            for x in [-8.0, 8.0] {
                beam(
                    b,
                    cylinder,
                    p(x, 0.2, -3.0),
                    p(x, 5.0, -3.0),
                    0.18 * scale,
                    iron,
                );
            }
        }
        16 => {
            b.sized(cube, p(0.0, 2.2, -2.0), d(13.0, 4.4, 7.0), wall);
            b.sized(cone, p(0.0, 4.8, -2.0), d(15.0, 2.0, 8.0), snow);
            for x in [-4.0, -1.5, 1.5, 4.0] {
                beam(b, cube, p(x, 0.1, 4.0), p(x, 0.1, 11.0), 0.2 * scale, iron);
            }
            for z in [4.0, 11.0] {
                beam(b, cube, p(-5.0, 0.1, z), p(5.0, 0.1, z), 0.2 * scale, iron);
            }
            b.sized(cube, p(0.0, 1.4, 7.0), d(5.0, 2.8, 5.0), brass);
            b.sized(cube, p(0.0, 3.3, 7.0), d(2.5, 1.2, 2.5), glass);
            b.sized(cylinder, p(-1.5, 0.7, 9.2), d(1.0, 1.4, 1.0), iron);
            b.sized(cylinder, p(1.5, 0.7, 9.2), d(1.0, 1.4, 1.0), iron);
        }
        17 => {
            beam(
                b,
                cylinder,
                p(0.0, 0.0, 0.0),
                p(0.0, 12.0, 0.0),
                0.32 * scale,
                frame,
            );
            beam(
                b,
                cube,
                p(-6.0, 10.0, 0.0),
                p(6.0, 10.0, 0.0),
                0.22 * scale,
                frame,
            );
            for x in [-5.0, -2.5, 0.0, 2.5, 5.0] {
                b.sized(cylinder, p(x, 10.6, 0.0), d(0.18, 1.0, 0.18), brass);
            }
            b.sized(cube, p(6.0, 1.5, 4.0), d(7.0, 3.0, 6.0), wall);
            b.sized(cone, p(6.0, 3.5, 4.0), d(8.0, 1.8, 7.0), frame);
            for x in [-4.0, 4.0] {
                beam(
                    b,
                    cube,
                    p(x, 10.0, 0.0),
                    p(x + 4.0, 1.5, 4.0),
                    0.07 * scale,
                    iron,
                );
            }
        }
        18 => {
            b.sized(cylinder, p(0.0, 4.0, 0.0), d(5.0, 8.0, 5.0), wall);
            b.sized(cylinder, p(0.0, 8.0, 0.0), d(7.0, 0.7, 7.0), brass);
            b.sized(cylinder, p(0.0, 9.4, 0.0), d(3.2, 2.2, 3.2), glass);
            b.sized(cone, p(0.0, 11.0, 0.0), d(4.2, 2.4, 4.2), frame);
            b.sized(cube, p(0.0, 9.5, 2.5), d(1.6, 1.4, 0.2), glow);
            for x in [-2.2, 2.2] {
                beam(
                    b,
                    cube,
                    p(x, 0.3, 3.0),
                    p(x * 0.65, 8.0, 3.0),
                    0.18 * scale,
                    frame,
                );
            }
        }
        19 => {
            for (i, (x, height)) in [(-6.0, 6.0), (-3.0, 10.0), (1.0, 8.0), (5.0, 12.0)]
                .into_iter()
                .enumerate()
            {
                b.sized(
                    cone,
                    p(x, height * 0.5, -1.0),
                    d(2.4 + (i % 2) as f32, height, 2.4),
                    if i % 2 == 0 { glass } else { c(105, 163, 191) },
                );
            }
            beam(
                b,
                cube,
                p(-7.0, 1.0, 5.0),
                p(7.0, 5.0, 5.0),
                0.28 * scale,
                frame,
            );
            for x in [-6.0, 6.0] {
                beam(b, cube, p(x, 0.2, 4.0), p(x, 4.2, 4.0), 0.22 * scale, iron);
            }
            b.sized(cube, p(0.0, 0.7, 6.0), d(3.0, 1.4, 2.2), brass);
        }
        20 => {
            for x in [-8.0, 8.0] {
                beam(
                    b,
                    cube,
                    p(x, 0.2, -1.0),
                    p(x, 11.0, -1.0),
                    0.28 * scale,
                    frame,
                );
                beam(
                    b,
                    cube,
                    p(x - 2.0, 4.0, -1.0),
                    p(x + 2.0, 4.0, -1.0),
                    0.18 * scale,
                    brass,
                );
                b.sized(cylinder, p(x, 11.4, -1.0), d(0.65, 0.8, 0.65), iron);
            }
            beam(
                b,
                cube,
                p(-8.0, 11.4, -1.0),
                p(8.0, 11.4, -1.0),
                0.1 * scale,
                iron,
            );
            beam(
                b,
                cube,
                p(0.0, 11.2, -1.0),
                p(0.0, 5.0, -1.0),
                0.12 * scale,
                iron,
            );
            b.sized(cube, p(0.0, 4.0, -1.0), d(4.0, 2.4, 3.2), glass);
            b.sized(cone, p(0.0, 5.4, -1.0), d(4.8, 1.5, 4.0), snow);
            for x in [-4.0, 4.0] {
                b.sized(cylinder, p(x, 0.7, 3.0), d(0.8, 1.4, 0.8), brass);
            }
        }
        21 => {
            b.sized(rock, p(0.0, 0.6, 0.0), d(17.0, 1.2, 14.0), wall);
            b.sized(cylinder, p(0.0, 1.1, 0.0), d(9.0, 0.3, 9.0), c(35, 43, 58));
            b.sized(cube, p(0.0, 2.4, 0.0), d(8.0, 3.6, 7.0), glass);
            b.sized(cone, p(0.0, 4.8, 0.0), d(8.5, 2.4, 8.0), wall);
            for x in [-6.0, 6.0] {
                beam(
                    b,
                    cube,
                    p(x, 0.2, -4.0),
                    p(x, 8.0, -4.0),
                    0.18 * scale,
                    frame,
                );
                b.sized(cylinder, p(x, 8.5, -4.0), d(1.0, 1.0, 1.0), brass);
            }
            beam(
                b,
                cube,
                p(-6.0, 8.0, -4.0),
                p(6.0, 8.0, -4.0),
                0.16 * scale,
                iron,
            );
        }
        22 => {
            for x in [-6.0, 6.0] {
                b.sized(rock, p(x, 4.0, 0.0), d(3.0, 8.0, 3.0), glass);
                beam(
                    b,
                    cube,
                    p(x, 0.4, 0.0),
                    p(x * 0.5, 9.0, 0.0),
                    0.42 * scale,
                    snow,
                );
            }
            beam(
                b,
                cube,
                p(-3.0, 9.0, 0.0),
                p(3.0, 9.0, 0.0),
                0.5 * scale,
                snow,
            );
            b.sized(cube, p(0.0, 4.2, 0.3), d(4.4, 7.2, 0.45), c(38, 53, 74));
            b.sized(cylinder, p(0.0, 4.2, 0.6), d(2.3, 0.35, 2.3), brass);
            for z in [4.0, 6.0, 8.0] {
                b.sized(cube, p(0.0, 0.25, z), d(8.0, 0.5, 1.2), wall);
            }
        }
        _ => {
            b.sized(cylinder, p(0.0, 0.4, 0.0), d(17.0, 0.8, 13.0), glass);
            b.sized(cylinder, p(0.0, 2.0, 0.0), d(7.0, 4.0, 7.0), brass);
            for x in [-6.0, 6.0] {
                b.sized(cylinder, p(x, 6.0, -2.0), d(1.4, 12.0, 1.4), wall);
                b.sized(cylinder, p(x, 12.4, -2.0), d(2.0, 0.8, 2.0), snow);
            }
            for side in [-1.0, 1.0] {
                beam(
                    b,
                    cylinder,
                    p(side * 3.0, 0.6, 0.0),
                    p(side * 8.0, 5.0, 0.0),
                    0.4 * scale,
                    brass,
                );
                beam(
                    b,
                    cylinder,
                    p(side * 8.0, 5.0, 0.0),
                    p(side * 8.0, 9.0, 0.0),
                    0.4 * scale,
                    brass,
                );
            }
            b.sized(cube, p(0.0, 2.0, 3.8), d(2.2, 2.0, 0.18), glow);
        }
    }

    if style == 1 {
        for x in [-8.0, 8.0] {
            b.sized(cylinder, p(x, 1.0, -5.0), d(0.7, 2.0, 0.7), brass);
            b.sized(cube, p(x, 2.2, -5.0), d(1.0, 0.25, 1.0), glow);
        }
    }
}

fn site_mesh(
    kind: u8,
    variant: usize,
    cube: &Mesh,
    rock: &Mesh,
    cone: &Mesh,
    cylinder: &Mesh,
) -> Mesh {
    let mut b = MeshBuf::new();
    let stone = c(94, 103, 119);
    let dark_stone = c(58, 65, 78);
    let snow = c(226, 238, 251);
    let timber = c(91, 61, 43);
    let timber_light = c(143, 105, 71);
    let iron = c(61, 68, 80);

    match kind {
        0 | 2 => {
            let water = if kind == 0 {
                c(72, 119, 157)
            } else {
                c(60, 106, 133)
            };
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.08, 0.0),
                Vec3::new(22.0, 0.24, 16.0),
                water,
            );
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.2, 0.0),
                Vec3::new(17.5, 0.16, 11.5),
                c(179, 212, 229),
            );
            for i in 0..7 {
                let x = -6.0 + i as f32 * 1.85;
                let z = (variant as f32 * 1.7 + i as f32 * 1.1).sin() * 3.2;
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.32, z),
                    Vec3::new(x + 1.0, 0.32, z + 0.9),
                    0.08,
                    c(111, 153, 177),
                );
            }
            for i in 0..3 {
                let x = -4.5 + i as f32 * 4.5;
                let z = if kind == 0 { -9.0 } else { 8.0 };
                b.sized(
                    cylinder,
                    Vec3::new(x, 0.8, z),
                    Vec3::new(0.22, 1.6, 0.22),
                    timber,
                );
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 1.25, z),
                    Vec3::new(x + 1.4, 0.45, z + 0.2),
                    0.09,
                    timber_light,
                );
            }
        }
        1 => {
            b.sized(
                rock,
                Vec3::new(-6.0, 3.2, 0.0),
                Vec3::new(8.5, 8.5, 7.0),
                stone,
            );
            b.sized(
                rock,
                Vec3::new(6.0, 3.5, -0.5),
                Vec3::new(8.0, 9.0, 7.5),
                dark_stone,
            );
            b.sized(
                rock,
                Vec3::new(0.0, 7.0, -0.8),
                Vec3::new(12.0, 4.0, 7.0),
                stone,
            );
            b.sized(
                cube,
                Vec3::new(0.0, 2.4, 3.2),
                Vec3::new(5.2, 4.8, 0.35),
                c(23, 28, 38),
            );
            for x in [-2.7, 2.7] {
                b.sized(
                    cylinder,
                    Vec3::new(x, 2.4, 3.0),
                    Vec3::new(0.44, 5.1, 0.44),
                    timber,
                );
                b.sized(
                    cube,
                    Vec3::new(x, 4.95, 3.0),
                    Vec3::new(0.75, 0.25, 0.75),
                    iron,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-3.0, 5.0, 3.0),
                Vec3::new(3.0, 5.0, 3.0),
                0.38,
                timber_light,
            );
            for x in [-1.4, 1.4] {
                b.sized(
                    cylinder,
                    Vec3::new(x, 0.22, 6.0),
                    Vec3::new(0.24, 0.18, 8.0),
                    iron,
                );
            }
        }
        3 => {
            for side in [-1.0, 1.0] {
                let x = side * 4.0;
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.0, 1.0),
                    Vec3::new(x * 0.55, 4.4, 4.5),
                    0.22,
                    timber,
                );
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x * 0.55, 4.4, 4.5),
                    Vec3::new(-x * 0.55, 4.4, 4.5),
                    0.22,
                    timber_light,
                );
                beam(
                    &mut b,
                    cube,
                    Vec3::new(-x * 0.55, 4.4, 4.5),
                    Vec3::new(-x, 0.0, 1.0),
                    0.22,
                    timber,
                );
            }
            b.sized(
                cube,
                Vec3::new(0.0, 2.25, 4.35),
                Vec3::new(4.3, 4.1, 0.15),
                c(121, 94, 80),
            );
            for i in 0..5 {
                let x = -3.2 + i as f32 * 1.6;
                b.sized(
                    cylinder,
                    Vec3::new(x, 0.5, -4.0),
                    Vec3::new(0.9, 0.62, 0.9),
                    if i % 2 == 0 { timber } else { timber_light },
                );
            }
            for i in 0..8 {
                let a = std::f32::consts::TAU * i as f32 / 8.0;
                b.sized(
                    rock,
                    Vec3::new(a.cos() * 2.8, 0.2, a.sin() * 2.8),
                    Vec3::splat(0.8),
                    stone,
                );
            }
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.35, 0.0),
                Vec3::new(2.5, 0.55, 2.5),
                dark_stone,
            );
        }
        4 => {
            for i in 0..5 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let x = side * (3.0 + (variant % 3) as f32 * 0.7);
                let z = -4.0 + i as f32 * 2.0;
                b.sized(
                    cylinder,
                    Vec3::new(x, 1.0, z),
                    Vec3::new(1.0, 2.0, 1.0),
                    timber,
                );
                b.sized(
                    cone,
                    Vec3::new(x, 4.0, z),
                    Vec3::new(5.0, 6.5, 5.0),
                    c(47, 79, 74),
                );
                b.sized(
                    cone,
                    Vec3::new(x, 6.3, z),
                    Vec3::new(3.7, 5.0, 3.7),
                    c(64, 101, 88),
                );
                b.sized(
                    cone,
                    Vec3::new(x, 8.2, z),
                    Vec3::new(2.1, 3.8, 2.1),
                    c(82, 122, 102),
                );
            }
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.22, 0.0),
                Vec3::new(8.0, 0.44, 8.0),
                snow,
            );
        }
        5 => {
            b.sized(
                rock,
                Vec3::new(-5.4, 3.0, 0.0),
                Vec3::new(7.4, 7.0, 7.0),
                stone,
            );
            b.sized(
                rock,
                Vec3::new(5.4, 3.3, -0.4),
                Vec3::new(7.0, 7.6, 7.0),
                dark_stone,
            );
            b.sized(
                rock,
                Vec3::new(0.0, 6.5, -0.6),
                Vec3::new(11.0, 4.6, 7.4),
                stone,
            );
            b.sized(
                cube,
                Vec3::new(0.0, 2.2, 3.0),
                Vec3::new(5.0, 4.5, 0.25),
                c(20, 26, 38),
            );
            for i in 0..6 {
                let x = -4.0 + i as f32 * 1.6;
                b.sized(
                    cone,
                    Vec3::new(x, 4.9 - (i % 3) as f32 * 0.4, 2.8),
                    Vec3::new(0.55, 2.2, 0.55),
                    snow,
                );
            }
            for side in [-1.0, 1.0] {
                b.sized(
                    rock,
                    Vec3::new(side * 7.0, 0.65, 0.0),
                    Vec3::new(2.4, 1.3, 2.4),
                    c(112, 128, 145),
                );
            }
        }
        _ => {
            for i in 0..4 {
                let x = -6.0 + i as f32 * 4.0;
                let h = 5.0 + ((variant + i) % 3) as f32 * 1.5;
                b.sized(
                    cube,
                    Vec3::new(x, h * 0.5, 0.0),
                    Vec3::new(1.7, h, 1.8),
                    if i % 2 == 0 { stone } else { dark_stone },
                );
                b.sized(cube, Vec3::new(x, h, 0.0), Vec3::new(2.2, 0.45, 2.2), snow);
            }
            for i in 0..3 {
                let x = -4.0 + i as f32 * 4.0;
                b.sized(
                    rock,
                    Vec3::new(x, 0.65, 4.0),
                    Vec3::new(2.8, 1.5, 2.4),
                    dark_stone,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-6.0, 7.0, 0.0),
                Vec3::new(6.0, 7.0, 0.0),
                0.55,
                stone,
            );
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.7, 0.0),
                Vec3::new(3.0, 1.4, 3.0),
                iron,
            );
        }
    }
    match variant {
        0 => {
            b.sized(
                cube,
                Vec3::new(0.0, 0.3, -6.0),
                Vec3::new(6.5, 0.55, 2.0),
                timber,
            );
            beam(
                &mut b,
                cube,
                Vec3::new(-3.2, 0.4, -7.0),
                Vec3::new(0.0, 0.4, -8.0),
                0.12,
                timber_light,
            );
            beam(
                &mut b,
                cube,
                Vec3::new(0.0, 0.4, -8.0),
                Vec3::new(3.2, 0.4, -7.0),
                0.12,
                timber_light,
            );
        }
        1 => {
            beam(
                &mut b,
                cube,
                Vec3::new(-5.0, 0.2, -7.0),
                Vec3::new(0.0, 7.5, -7.0),
                0.28,
                timber_light,
            );
            beam(
                &mut b,
                cube,
                Vec3::new(5.0, 0.2, -7.0),
                Vec3::new(0.0, 7.5, -7.0),
                0.28,
                timber,
            );
            b.sized(
                cylinder,
                Vec3::new(0.0, 4.0, -7.0),
                Vec3::new(2.4, 0.5, 2.4),
                iron,
            );
        }
        2 => {
            for x in [-4.0, 4.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.0, -7.0),
                    Vec3::new(x, 3.8, -7.0),
                    0.16,
                    timber,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-4.0, 3.2, -7.0),
                Vec3::new(4.0, 3.2, -7.0),
                0.16,
                timber_light,
            );
            for x in [-2.4, 0.0, 2.4] {
                b.sized(
                    cone,
                    Vec3::new(x, 1.8, -6.8),
                    Vec3::new(0.65, 1.4, 0.35),
                    c(153, 117, 81),
                );
            }
        }
        3 => {
            b.sized(
                cube,
                Vec3::new(0.0, 1.5, -7.0),
                Vec3::new(6.0, 3.0, 5.0),
                timber,
            );
            b.sized(
                cone,
                Vec3::new(0.0, 4.0, -7.0),
                Vec3::new(8.0, 2.3, 7.0),
                dark_stone,
            );
            b.sized(
                cylinder,
                Vec3::new(2.2, 4.3, -8.2),
                Vec3::new(0.55, 3.0, 0.55),
                iron,
            );
        }
        4 => {
            b.sized(
                cylinder,
                Vec3::new(-8.0, 5.0, -4.0),
                Vec3::new(1.0, 10.0, 1.0),
                timber,
            );
            for (height, size) in [(4.5, 7.0), (7.0, 5.4), (9.5, 3.4)] {
                b.sized(
                    cone,
                    Vec3::new(-8.0, height, -4.0),
                    Vec3::splat(size),
                    c(49, 88, 72),
                );
            }
        }
        5 => {
            for (x, height) in [(-5.0, 4.0), (-2.0, 6.0), (2.0, 5.0), (5.0, 3.5)] {
                b.sized(
                    cone,
                    Vec3::new(x, height * 0.5, -5.0),
                    Vec3::new(1.0, height, 1.0),
                    c(86, 128, 104),
                );
            }
        }
        6 => {
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.2, -7.0),
                Vec3::new(7.0, 0.35, 7.0),
                c(84, 138, 164),
            );
            for x in [-3.0, 3.0] {
                b.sized(
                    cylinder,
                    Vec3::new(x, 2.0, -7.0),
                    Vec3::new(0.55, 4.0, 0.55),
                    stone,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-3.0, 4.0, -7.0),
                Vec3::new(3.0, 4.0, -7.0),
                0.3,
                snow,
            );
        }
        7 => {
            b.sized(
                cube,
                Vec3::new(0.0, 0.6, -7.0),
                Vec3::new(4.5, 1.0, 3.5),
                timber,
            );
            for x in [-2.2, 2.2] {
                b.rot(
                    cylinder,
                    Vec3::new(x, 0.6, -7.0),
                    Vec3::new(0.55, 0.55, 0.55),
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                    iron,
                );
            }
            b.sized(
                rock,
                Vec3::new(0.0, 1.7, -7.0),
                Vec3::new(1.7, 1.7, 1.7),
                c(151, 92, 63),
            );
        }
        8 => {
            for i in 0..7 {
                let x = -6.0 + i as f32 * 2.0;
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.15, -7.5),
                    Vec3::new(x + 1.5, 2.3, -5.5),
                    0.34,
                    if i % 2 == 0 { timber } else { timber_light },
                );
            }
            b.sized(
                cone,
                Vec3::new(0.0, 1.0, -9.0),
                Vec3::new(2.2, 2.0, 2.2),
                dark_stone,
            );
        }
        9 => {
            b.sized(
                rock,
                Vec3::new(0.0, 2.0, -5.0),
                Vec3::new(2.0, 4.0, 1.6),
                c(75, 65, 64),
            );
            beam(
                &mut b,
                cube,
                Vec3::new(-4.0, 2.0, -5.0),
                Vec3::new(4.0, 2.0, -5.0),
                0.18,
                c(59, 52, 52),
            );
        }
        10 => {
            b.sized(
                cylinder,
                Vec3::new(-7.0, 2.3, -4.0),
                Vec3::new(0.65, 4.6, 0.65),
                c(49, 46, 44),
            );
            for side in [-1.0, 1.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(-7.0, 2.7, -4.0),
                    Vec3::new(-7.0 + side * 2.2, 4.3, -4.0),
                    0.12,
                    c(49, 46, 44),
                );
            }
        }
        11 => {
            for (x, height) in [(-5.0, 7.0), (-1.5, 10.0), (2.0, 6.0), (5.0, 8.0)] {
                b.sized(
                    cone,
                    Vec3::new(x, height * 0.5, -6.0),
                    Vec3::new(1.2, height, 1.2),
                    c(115, 188, 214),
                );
            }
        }
        12 => {
            b.sized(
                rock,
                Vec3::new(0.0, 5.0, -5.0),
                Vec3::new(2.4, 10.0, 2.4),
                c(158, 191, 208),
            );
            b.sized(
                cube,
                Vec3::new(0.0, 10.3, -5.0),
                Vec3::new(3.3, 0.45, 3.3),
                snow,
            );
        }
        13 => {
            for x in [-4.0, 4.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.2, -7.0),
                    Vec3::new(x, 6.0, -7.0),
                    0.2,
                    iron,
                );
            }
            for y in [2.0, 4.0, 6.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(-4.0, y, -7.0),
                    Vec3::new(4.0, y, -7.0),
                    0.18,
                    timber_light,
                );
            }
            b.sized(
                rock,
                Vec3::new(0.0, 1.0, -6.7),
                Vec3::new(2.0, 2.0, 2.0),
                c(172, 124, 81),
            );
        }
        14 => {
            b.sized(
                cube,
                Vec3::new(0.0, 0.5, -6.0),
                Vec3::new(7.0, 0.45, 2.6),
                timber,
            );
            beam(
                &mut b,
                cube,
                Vec3::new(0.0, 0.8, -6.0),
                Vec3::new(0.0, 5.0, -6.0),
                0.15,
                timber_light,
            );
            b.sized(
                cube,
                Vec3::new(1.2, 3.2, -6.0),
                Vec3::new(2.2, 2.8, 0.12),
                c(214, 226, 236),
            );
        }
        15 => {
            for x in [-3.0, 3.0] {
                b.sized(
                    cylinder,
                    Vec3::new(x, 4.0, -6.0),
                    Vec3::new(0.35, 8.0, 0.35),
                    timber,
                );
            }
            b.sized(
                cube,
                Vec3::new(0.0, 8.0, -6.0),
                Vec3::new(7.0, 0.35, 5.0),
                timber_light,
            );
            b.sized(
                cone,
                Vec3::new(0.0, 10.0, -6.0),
                Vec3::new(8.0, 2.4, 6.0),
                dark_stone,
            );
        }
        16 => {
            b.sized(
                cylinder,
                Vec3::new(8.0, 7.0, -4.0),
                Vec3::new(2.0, 14.0, 2.0),
                timber,
            );
            for (height, size) in [(8.0, 12.0), (12.0, 9.0), (16.0, 5.5)] {
                b.sized(
                    cone,
                    Vec3::new(8.0, height, -4.0),
                    Vec3::splat(size),
                    c(42, 78, 64),
                );
            }
        }
        17 => {
            for x in [-6.0, -2.0, 2.0, 6.0] {
                b.sized(
                    cone,
                    Vec3::new(x, 5.5, -4.0),
                    Vec3::new(0.8, 5.0, 0.8),
                    c(139, 173, 180),
                );
            }
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.12, -5.0),
                Vec3::new(8.0, 0.2, 5.0),
                c(70, 107, 120),
            );
        }
        18 => {
            b.sized(
                cylinder,
                Vec3::new(0.0, 0.18, -6.0),
                Vec3::new(9.0, 0.3, 7.0),
                c(34, 49, 69),
            );
            for i in 0..5 {
                let x = -5.0 + i as f32 * 2.5;
                b.sized(
                    rock,
                    Vec3::new(x, 1.0 + (i % 2) as f32, -6.0),
                    Vec3::splat(1.8),
                    c(58, 76, 96),
                );
            }
        }
        19 => {
            b.rot(
                cylinder,
                Vec3::new(0.0, 2.5, -6.0),
                Vec3::new(3.0, 3.0, 0.5),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                c(126, 79, 58),
            );
            b.sized(
                cylinder,
                Vec3::new(0.0, 2.5, -6.0),
                Vec3::new(0.45, 5.0, 0.45),
                iron,
            );
            for x in [-5.0, 5.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 0.2, -6.0),
                    Vec3::new(x, 5.0, -6.0),
                    0.18,
                    timber,
                );
            }
        }
        20 => {
            for x in [-4.0, 4.0] {
                b.sized(
                    cube,
                    Vec3::new(x, 3.5, -6.0),
                    Vec3::new(0.55, 7.0, 0.55),
                    stone,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-4.0, 7.0, -6.0),
                Vec3::new(4.0, 7.0, -6.0),
                0.45,
                dark_stone,
            );
            for x in [-1.8, 0.0, 1.8] {
                b.sized(
                    cone,
                    Vec3::new(x, 1.0, -6.0),
                    Vec3::new(1.0, 2.0, 1.0),
                    c(77, 102, 110),
                );
            }
        }
        21 => {
            for i in 0..5 {
                let x = -6.0 + i as f32 * 3.0;
                let z = if i % 2 == 0 { -7.0 } else { -3.0 };
                b.sized(
                    cube,
                    Vec3::new(x, 1.4, z),
                    Vec3::new(2.5, 2.8, 1.0),
                    if i % 2 == 0 { stone } else { dark_stone },
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-7.0, 3.0, -5.0),
                Vec3::new(7.0, 3.0, -5.0),
                0.2,
                snow,
            );
        }
        22 => {
            for x in [-5.0, 5.0] {
                b.sized(
                    cube,
                    Vec3::new(x, 4.5, -6.0),
                    Vec3::new(2.6, 9.0, 2.6),
                    stone,
                );
                b.sized(
                    cone,
                    Vec3::new(x, 10.0, -6.0),
                    Vec3::new(3.4, 3.0, 3.4),
                    c(132, 178, 204),
                );
            }
            b.sized(
                cube,
                Vec3::new(0.0, 2.5, -6.0),
                Vec3::new(8.0, 5.0, 2.0),
                dark_stone,
            );
        }
        23 => {
            for x in [-6.0, 6.0] {
                b.sized(
                    rock,
                    Vec3::new(x, 2.0, -7.0),
                    Vec3::new(3.0, 4.0, 3.0),
                    dark_stone,
                );
            }
            beam(
                &mut b,
                cube,
                Vec3::new(-6.0, 2.8, -7.0),
                Vec3::new(6.0, 2.8, -7.0),
                0.35,
                timber,
            );
            for x in [-4.0, 0.0, 4.0] {
                beam(
                    &mut b,
                    cube,
                    Vec3::new(x, 2.8, -7.0),
                    Vec3::new(x, 4.2, -7.0),
                    0.14,
                    timber_light,
                );
            }
        }
        _ => {}
    }
    reference_landmark(&mut b, variant, cube, rock, cone, cylinder);
    let hue = variant as f32 * std::f32::consts::TAU / sim::LOC_COUNT as f32;
    let accent = c(
        (128.0 + 88.0 * hue.cos()) as u8,
        (128.0 + 88.0 * (hue - std::f32::consts::TAU / 3.0).cos()) as u8,
        (128.0 + 88.0 * (hue + std::f32::consts::TAU / 3.0).cos()) as u8,
    );
    let sign_x = if variant % 2 == 0 { -10.0 } else { 10.0 };
    beam(
        &mut b,
        cube,
        Vec3::new(sign_x, 0.2, -12.0),
        Vec3::new(sign_x, 4.0, -12.0),
        0.16,
        timber,
    );
    b.sized(
        rock,
        Vec3::new(sign_x, 0.45, -12.0),
        Vec3::new(0.9, 0.9, 0.9),
        dark_stone,
    );
    b.sized(
        cube,
        Vec3::new(sign_x + 1.0, 3.2, -12.0),
        Vec3::new(2.0, 1.05, 0.16),
        accent,
    );
    b.sized(
        cube,
        Vec3::new(sign_x + 1.0, 2.65, -12.0),
        Vec3::new(1.65, 0.12, 0.18),
        snow,
    );
    b.build()
}

pub fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art) {
    let cube = box_mesh();
    let rock = ico_mesh(1);
    let cone = cone_mesh(8);
    let cylinder = cyl_mesh(10);
    for (index, location) in sim::LOCS.iter().enumerate() {
        let pos = position(index);
        let y = terrain_h(pos.x, pos.y) - 0.2;
        commands.spawn((
            Mesh3d(meshes.add(site_mesh(
                location.kind,
                index,
                &cube,
                &rock,
                &cone,
                &cylinder,
            ))),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_xyz(pos.x, y, pos.y)
                .with_rotation(Quat::from_rotation_y(index as f32 * 0.37)),
            bevy::light::NotShadowReceiver,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    #[test]
    fn all_twenty_four_locations_have_distinct_camera_destinations_in_range() {
        let destinations: Vec<_> = (0..sim::LOC_COUNT).map(position).collect();
        assert_eq!(destinations.len(), 24);
        for (index, destination) in destinations.iter().enumerate() {
            assert!(
                destination.x.abs() <= 250.0,
                "location {index} exceeds camera bounds"
            );
            assert!(
                destination.y.abs() <= 250.0,
                "location {index} exceeds camera bounds"
            );
            for other in destinations.iter().skip(index + 1) {
                assert!(destination.distance(*other) > 0.1, "two locations overlap");
            }
        }
    }

    #[test]
    fn all_twenty_four_landmark_models_are_distinct() {
        let cube = box_mesh();
        let rock = ico_mesh(1);
        let cone = cone_mesh(8);
        let cylinder = cyl_mesh(10);
        let mut signatures = HashSet::new();

        for variant in 0..sim::LOC_COUNT {
            let mut landmark = MeshBuf::new();
            reference_landmark(&mut landmark, variant, &cube, &rock, &cone, &cylinder);
            let mesh = landmark.build();
            let positions = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(bevy::mesh::VertexAttributeValues::Float32x3(values)) => values,
                _ => panic!("landmark {variant} has no positions"),
            };
            let colors = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(bevy::mesh::VertexAttributeValues::Float32x4(values)) => values,
                _ => panic!("landmark {variant} has no colors"),
            };
            assert!(!positions.is_empty(), "landmark {variant} is empty");

            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            for value in positions.iter().flatten().chain(colors.iter().flatten()) {
                value.to_bits().hash(&mut hasher);
            }
            signatures.insert(hasher.finish());
        }

        assert_eq!(signatures.len(), sim::LOC_COUNT);
    }
}
