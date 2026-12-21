//! Граница мира: две гряды гор за лесом и пояс низкой мглы у их подножия,
//! чтобы край земли не обрывался в пустоту.
use super::Art;
use super::geom::*;
use super::nature::terrain_h;
use crate::Rng;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Гора из двух конусов: каменный склон и снежная шапка. `y` — подошва.
fn peak(b: &mut MeshBuf, cone: &Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, rock: Color, snow: Color, ry: f32) {
    let rot = Quat::from_rotation_y(ry);
    b.add(cone, Transform::from_xyz(x, y, z).with_rotation(rot).with_scale(Vec3::new(w, h, w)), rock);
    let cap = h * 0.34;
    b.add(cone, Transform::from_xyz(x, y + h - cap, z).with_rotation(rot).with_scale(Vec3::new(w * 0.4, cap, w * 0.4)), snow);
}

pub fn spawn_border(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, art: &Art, rng: &mut Rng) {
    let cone = cone_mesh(7);
    let rock = c(74, 82, 98);
    let rock_d = c(54, 60, 76);
    let snow = c(228, 238, 250);

    // ближняя гряда: встаёт сразу за лесом
    let mut b = MeshBuf::new();
    let n = 84;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32 + rng.range(-0.025, 0.025);
        let band = rng.f();
        let r = 252.0 + band * 34.0;
        let (x, z) = (a.cos() * r, a.sin() * r);
        let y = terrain_h(x, z) - 5.0;
        let h = rng.range(22.0, 46.0) + band * 26.0;
        let w = h * rng.range(0.8, 1.2);
        let col = if rng.f() < 0.5 { rock } else { rock_d };
        peak(&mut b, &cone, x, y, z, w, h, col, snow, rng.f() * TAU);
    }
    let near = meshes.add(b.build());
    commands.spawn((Mesh3d(near), MeshMaterial3d(art.solid.clone()), Transform::IDENTITY));

    // дальняя гряда: выше и растворяется в дымке
    let mut b2 = MeshBuf::new();
    for i in 0..52 {
        let a = TAU * i as f32 / 52.0 + 0.06 + rng.range(-0.03, 0.03);
        let r = rng.range(286.0, 314.0);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let h = rng.range(56.0, 104.0);
        let w = h * rng.range(0.75, 1.15);
        peak(&mut b2, &cone, x, terrain_h(x, z) - 7.0, z, w, h, rock_d, snow, rng.f() * TAU);
    }
    let far = meshes.add(b2.build());
    commands.spawn((Mesh3d(far), MeshMaterial3d(art.solid.clone()), Transform::IDENTITY));

    // пояс мглы у подножия гор: три яруса широких полупрозрачных полотнищ
    let mist = materials.add(StandardMaterial {
        base_color: ca(206, 220, 240, 0.30),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });
    let quad = meshes.add(quad_mesh());
    for k in 0..3 {
        let y = 9.0 + k as f32 * 10.0;
        let r = 288.0 + k as f32 * 10.0;
        let size = 120.0 - k as f32 * 12.0;
        for j in 0..7 {
            let a = TAU * j as f32 / 7.0 + k as f32 * 0.31;
            let tilt = Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_y(a * 1.7 + k as f32);
            commands.spawn((
                Mesh3d(quad.clone()),
                MeshMaterial3d(mist.clone()),
                Transform::from_xyz(a.cos() * r, y, a.sin() * r).with_rotation(tilt).with_scale(Vec3::new(size, size, 1.0)),
                bevy::light::NotShadowCaster,
                bevy::light::NotShadowReceiver,
            ));
        }
    }
}
