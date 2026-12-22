//! Насекомые: мошкара у тёплых костров, мотыльки у огня и снежные блохи на насте.
//! Мелкие точки со своим простым танцем — живут отдельно от зверей и ничего не стоят.
use super::Art;
use super::geom::*;
use super::nature::{daylight, terrain_h};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use frostbound::sim;
use std::f32::consts::TAU;

const K_MIDGE: u8 = 0;
const K_MOTH: u8 = 1;
const K_FLEA: u8 = 2;

#[derive(Component)]
pub struct Insect {
    kind: u8,
    home: Vec3,
    phase: f32,
    rad: f32,
    spd: f32,
    hgt: f32,
}

fn speck_mesh(bm: &Mesh, color: Color, size: Vec3) -> Mesh {
    let mut b = MeshBuf::new();
    b.sized(bm, Vec3::ZERO, size, color);
    b.build()
}

fn spawn_one(commands: &mut Commands, art: &Art, mesh: &Handle<Mesh>, i: Insect, at: Vec3) {
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(art.solid.clone()),
        Transform::from_translation(at),
        Visibility::Hidden,
        i,
        bevy::light::NotShadowCaster,
        bevy::light::NotShadowReceiver,
    ));
}

pub fn spawn_insects(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, rng: &mut Rng) {
    let bm = box_mesh();
    let midge = meshes.add(speck_mesh(&bm, c(34, 32, 38), Vec3::new(0.1, 0.07, 0.1)));
    let moth = meshes.add(speck_mesh(
        &bm,
        c(228, 222, 198),
        Vec3::new(0.17, 0.03, 0.21),
    ));
    let flea = meshes.add(speck_mesh(
        &bm,
        c(40, 46, 64),
        Vec3::new(0.075, 0.06, 0.075),
    ));

    // костры: центральный и три малых по кругу — вокруг них вьётся живность
    let mut fires = vec![Vec3::ZERO];
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0 + 0.9;
        fires.push(Vec3::new(a.cos() * 16.5, 0.0, a.sin() * 16.5));
    }
    for &f in &fires {
        for _ in 0..26 {
            let a = rng.f() * TAU;
            let r = rng.range(1.2, 5.8);
            let home = f + Vec3::new(a.cos() * r, rng.range(1.0, 3.8), a.sin() * r);
            let i = Insect {
                kind: K_MIDGE,
                home,
                phase: rng.f() * TAU,
                rad: rng.range(0.25, 0.9),
                spd: rng.range(3.0, 6.5),
                hgt: rng.range(0.2, 0.5),
            };
            spawn_one(commands, art, &midge, i, home);
        }
        for _ in 0..5 {
            let home = f + Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(1.4, 3.4),
                rng.range(-1.0, 1.0),
            );
            let i = Insect {
                kind: K_MOTH,
                home,
                phase: rng.f() * TAU,
                rad: rng.range(0.5, 1.6),
                spd: rng.range(1.4, 2.6),
                hgt: rng.range(0.3, 0.8),
            };
            spawn_one(commands, art, &moth, i, home);
        }
    }
    // снежные блохи: тёмные точки на насте вдоль троп и по кромке леса
    for _ in 0..56 {
        let a = rng.f() * TAU;
        let r = rng.range(9.0, 70.0);
        let (x, z) = (a.cos() * r, a.sin() * r);
        let home = Vec3::new(x, terrain_h(x, z), z);
        let i = Insect {
            kind: K_FLEA,
            home,
            phase: rng.f() * TAU,
            rad: rng.range(0.15, 0.5),
            spd: rng.range(0.4, 0.9),
            hgt: rng.range(0.18, 0.42),
        };
        spawn_one(commands, art, &flea, i, home);
    }
}

pub fn insects(
    time: Res<Time>,
    s: Res<Sess>,
    hud: Res<Hud>,
    mut q: Query<(&Insect, &mut Transform, &mut Visibility)>,
) {
    if hud.screen != Screen::Play {
        for (_, _, mut vis) in &mut q {
            *vis = Visibility::Hidden;
        }
        return;
    }
    let g = &s.game;
    let t = time.elapsed_secs();
    let storm = sim::storm_ramp(g.hour / 24.0) > 0.15;
    let lit = g.lit && g.fuel_ok && g.heat > 0;
    let night = 1.0 - daylight(g.hour).clamp(0.0, 1.0);
    for (ins, mut tr, mut vis) in &mut q {
        let show = match ins.kind {
            K_MIDGE => lit && !storm,
            K_MOTH => lit && !storm && night > 0.3,
            _ => !storm,
        };
        if !show {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        tr.translation = match ins.kind {
            K_FLEA => {
                // короткие прыжки с места: точка то подскакивает, то замирает
                let hop = ((t * 2.6 * ins.spd + ins.phase).sin() * 0.5 + 0.5).powi(8);
                let wob = Vec3::new(
                    (t * 0.3 + ins.phase).sin(),
                    0.0,
                    (t * 0.23 + ins.phase * 2.0).cos(),
                ) * ins.rad;
                ins.home + wob + Vec3::Y * (0.03 + hop * ins.hgt)
            }
            K_MOTH => {
                let a = t * ins.spd + ins.phase;
                let r = ins.rad * (1.0 + 0.35 * (t * 2.1 + ins.phase).sin());
                ins.home
                    + Vec3::new(
                        a.cos() * r,
                        (t * 3.3 + ins.phase).sin() * ins.hgt,
                        a.sin() * r,
                    )
            }
            _ => {
                let a = t * ins.spd + ins.phase;
                let r = ins.rad * (1.0 + 0.25 * (t * ins.spd * 0.7 + ins.phase).sin());
                ins.home
                    + Vec3::new(
                        a.cos() * r,
                        (t * ins.spd * 1.9 + ins.phase).sin() * ins.hgt,
                        a.sin() * r,
                    )
            }
        };
    }
}
