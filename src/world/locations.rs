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
