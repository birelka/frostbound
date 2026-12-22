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

pub fn spawn_border(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, rng: &mut Rng) {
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

    // пояс мглы у подножия гор: мягкие клубы вместо плоских полотнищ, чтобы край
    // земли растворялся в дымке, а не обрывался белыми квадратами
    let n = 48;
    for i in 0..n {
        let tier = (i % 3) as f32;
        let a = TAU * i as f32 / n as f32 + rng.range(-0.12, 0.12);
        let r = 244.0 + tier * 24.0 + rng.range(-9.0, 9.0);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let lift = 2.0 + tier * 4.0 + rng.range(0.0, 5.0);
        let size = rng.range(34.0, 58.0) + tier * 8.0;
        commands.spawn((
            Mesh3d(art.m.quad.clone()),
            MeshMaterial3d(art.mist.clone()),
            Transform::from_xyz(x, terrain_h(x, z) + lift, z).with_scale(Vec3::splat(size)),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
            MistPuff {
                ang: a,
                r,
                lift,
                size,
                drift: rng.range(0.004, 0.012) * if rng.f() < 0.5 { 1.0 } else { -1.0 },
                sway: rng.f() * TAU,
            },
        ));
    }
}

/// Клуб мглы: ползёт по кольцу у подножия гор и всё время повёрнут к камере по горизонтали.
#[derive(Component)]
pub struct MistPuff {
    ang: f32,
    r: f32,
    lift: f32,
    size: f32,
    drift: f32,
    sway: f32,
}

/// Дрейф, покачивание и дыхание клубов. Цвет и прозрачность берутся из тумана камеры,
/// поэтому ночью мгла темнеет и почти исчезает, а в бурю густеет и распухает.
pub fn update_mist(
    time: Res<Time>,
    s: Res<crate::Sess>,
    fog: Query<&DistanceFog, With<Camera3d>>,
    cam: Query<&Transform, With<Camera3d>>,
    art: Res<Art>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(&MistPuff, &mut Transform), Without<Camera3d>>,
) {
    let t = time.elapsed_secs();
    let ramp = frostbound::sim::storm_ramp(s.game.hour / 24.0) as f32;
    let h = (s.game.hour % 24.0) as f32;
    let day = (((h - 6.0) / 12.0 * std::f32::consts::PI).sin() * 2.4).clamp(0.0, 1.0);
    if let (Some(f), Some(mut m)) = (fog.iter().next(), mats.get_mut(&art.mist)) {
        let c = f.color.to_srgba();
        // днём мгла чуть светлее тумана неба, иначе сливается с ним; ночью остаётся тёмной
        let lift = 0.05 + day * 0.13;
        m.base_color = Color::srgba(
            c.red * (1.0 - lift) + lift,
            c.green * (1.0 - lift) + lift,
            c.blue * (1.0 - lift) + lift,
            0.10 + ramp * 0.10,
        );
    }
    let Some(cp) = cam.iter().next() else { return };
    let cp = cp.translation;
    for (p, mut tr) in &mut q {
        let a = p.ang + t * p.drift;
        let x = a.cos() * p.r;
        let z = a.sin() * p.r;
        tr.translation = Vec3::new(x, terrain_h(x, z) + p.lift + (t * 0.28 + p.sway).sin() * 1.1, z);
        tr.rotation = Quat::from_rotation_y((cp.x - x).atan2(cp.z - z));
        // ниже, чем в ширину: мгла лежит полосой у земли, а не висит столбом перед камерой
        let s = p.size * (1.0 + (t * 0.2 + p.sway).sin() * 0.05 + ramp * 0.3);
        tr.scale = Vec3::new(s, s * 0.5, s);
    }
}

/// Сегмент частокола: одно укрепление из шестнадцати по кольцу вокруг города.
#[derive(Component)]
pub struct WallSeg(pub u32);

fn palisade_mesh(width: f32, height: f32, log: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let wood = c(118, 84, 54);
    let wood_d = c(88, 62, 40);
    let snow = c(230, 240, 252);
    let n = 6;
    for i in 0..n {
        let x = -width * 0.5 + width * (i as f32 + 0.5) / n as f32;
        let h = height * (0.86 + 0.14 * ((i * 37 % 5) as f32 / 4.0));
        b.add(log, Transform::from_xyz(x, h * 0.5, 0.0).with_scale(Vec3::new(0.42, h, 0.42)), if i % 2 == 0 { wood } else { wood_d });
        b.add(log, Transform::from_xyz(x, h + 0.02, 0.0).with_scale(Vec3::new(0.46, 0.14, 0.46)), snow);
    }
    b.add(
        log,
        Transform::from_xyz(0.0, height * 0.62, 0.26).with_rotation(Quat::from_rotation_z(FRAC_PI_2)).with_scale(Vec3::new(0.3, width, 0.3)),
        wood_d,
    );
    b.build()
}

/// Шестнадцать сегментов частокола по кольцу вокруг города; видны первые `walls`.
pub fn spawn_walls(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, _rng: &mut Rng) {
    let log = cyl_mesh(8);
    let wall = meshes.add(palisade_mesh(6.0, 3.0, &log));
    for i in 0..16u32 {
        let a = TAU * i as f32 / 16.0 + 0.1;
        let r = 47.5;
        let (x, z) = (a.cos() * r, a.sin() * r);
        commands.spawn((
            Mesh3d(wall.clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_xyz(x, terrain_h(x, z), z).with_rotation(Quat::from_rotation_y(-(a + FRAC_PI_2))),
            Visibility::Hidden,
            WallSeg(i),
        ));
    }
}

/// Показывает столько укреплений, сколько построено.
pub fn update_walls(s: Res<crate::Sess>, mut q: Query<(&WallSeg, &mut Visibility)>, mut last: Local<u32>) {
    let n = s.game.walls;
    if n == *last {
        return;
    }
    *last = n;
    for (w, mut v) in &mut q {
        *v = if w.0 < n { Visibility::Visible } else { Visibility::Hidden };
    }
}
