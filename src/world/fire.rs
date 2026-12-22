//! Огонь: генератор-костёр в центре, малые костры у палаток, пламя, искры, дым и тепловая зона.
use super::geom::*;
use super::town::BuildingRoot;
use super::{Art, Blockers, Kind, Plots, campfire_pos, fire_slot_pos};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use frostbound::sim;
use std::f32::consts::{PI, TAU};

pub const SMOKE_A: f32 = 0.34;
pub const DARK_A: f32 = 0.8;
pub const SMOKE_STEPS: usize = 14;
pub const DARK_STEPS: usize = 8;

#[derive(Component)]
pub struct Flame {
    pub phase: f32,
    pub base: f32,
    pub tall: f32,
}
#[derive(Component)]
pub struct FireLight {
    pub base: f32,
    pub generator: bool,
}
#[derive(Component)]
pub struct Glow(pub u8, pub f32);
#[derive(Component)]
pub struct Core;
/// Пламя и свет принадлежат костру-лагерю, а не генератору: горят даже при погасшем генераторе.
#[derive(Component)]
pub struct Camp;
/// Слот костра вокруг генератора: скрыт, пока костёр не построен.
#[derive(Component)]
pub struct FireSlot(pub usize);
#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub grow: f32,
    pub a0: f32,
    pub size: f32,
    pub dark: bool,
    pub spark: bool,
}

/// Кострище целиком в одном меше: каменное кольцо со снежными шапками, угольная подложка
/// и уложенные шалашиком дрова — кора, тёмные кольца и светлые торцы спила.
/// Собран в единичном масштабе (`r = 3.3`), сущность растягивается множителем `scale`.
pub fn fire_bed_mesh(logs: usize, stones: usize, cyl: &Mesh, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let r = 3.3f32;
    let stone = c(104, 112, 128);
    let stone_d = c(74, 82, 98);
    let snow = c(238, 246, 255);
    let ash = c(58, 56, 64);
    let coal = c(32, 30, 36);
    let bark = c(104, 70, 44);
    let bark_d = c(74, 48, 30);
    for i in 0..stones {
        let a = TAU * i as f32 / stones as f32 + (hash(i as i32, stones as i32) - 0.5) * 0.22;
        let s = 0.75 + hash(i as i32, 7) * 0.5;
        let rot = Quat::from_rotation_y(hash(i as i32, 13) * TAU);
        // камни стоят не по идеальной окружности: часть выдаётся внутрь, часть отъехала наружу
        let rr = r * (0.93 + hash(i as i32, 23) * 0.16);
        let p = Vec3::new(a.cos() * rr, 0.1 + hash(i as i32, 31) * 0.06, a.sin() * rr);
        b.rot(
            ico,
            p,
            Vec3::new(s * 1.1, s * 0.86, s * 1.0),
            rot,
            if i % 3 == 0 { stone_d } else { stone },
        );
        // шапка меньше самого камня и ниже по бокам — иначе читается как тарелка
        let cap = 0.2 + hash(i as i32, 29) * 0.18;
        b.rot(
            ico,
            p + Vec3::Y * (s * 0.34),
            Vec3::new(s * 0.82, cap, s * 0.78),
            rot,
            snow,
        );
    }
    b.sized(
        cyl,
        Vec3::new(0.0, 0.16, 0.0),
        Vec3::new(r * 2.0, 0.34, r * 2.0),
        ash,
    );
    b.sized(
        cyl,
        Vec3::new(0.0, 0.25, 0.0),
        Vec3::new(r * 1.7, 0.1, r * 1.7),
        coal,
    );
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0 + 0.4;
        b.rot(
            ico,
            Vec3::new(a.cos() * 1.05, 0.32, a.sin() * 1.05),
            Vec3::new(0.5, 0.26, 0.46),
            Quat::from_rotation_y(a),
            coal,
        );
    }
    for i in 0..logs {
        let a = TAU * i as f32 / logs as f32;
        let rot = Quat::from_euler(EulerRot::YXZ, -a, 0.0, 0.62);
        let mid = Vec3::new(a.cos() * r * 0.42, 0.85, a.sin() * r * 0.42);
        let axis = rot * Vec3::Y;
        b.rot(
            cyl,
            mid,
            Vec3::new(0.42, 2.5, 0.42),
            rot,
            if i % 2 == 0 { bark } else { bark_d },
        );
        // торцы комля и вершины: свежий спил светлой заболони
        b.rot(
            cyl,
            mid + axis * 1.2,
            Vec3::new(0.44, 0.05, 0.44),
            rot,
            c(214, 180, 130),
        );
        b.rot(
            cyl,
            mid - axis * 1.22,
            Vec3::new(0.44, 0.05, 0.44),
            rot,
            c(178, 146, 106),
        );
        // кора перетянута тёмными кольцами — иначе бревно выглядит пластиковым цилиндром
        for q in [-0.44f32, 0.42] {
            b.rot(
                cyl,
                mid + axis * q,
                Vec3::new(0.45, 0.09, 0.45),
                rot,
                c(56, 36, 22),
            );
        }
    }
    b.build()
}

fn fire_pit(
    commands: &mut Commands,
    art: &Art,
    pos: Vec3,
    scale: f32,
    generator: bool,
    rng: &mut Rng,
) {
    let r = 3.3 * scale;
    commands
        .spawn((Transform::from_translation(pos), Visibility::default()))
        .with_children(|p| {
            p.spawn((
                Mesh3d(art.m.fire_bed[if generator { 0 } else { 1 }].clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform::from_rotation(Quat::from_rotation_y(rng.f() * TAU))
                    .with_scale(Vec3::splat(scale)),
            ));
            p.spawn((
                Mesh3d(art.m.cyl.clone()),
                MeshMaterial3d(art.ember.clone()),
                Transform::from_xyz(0.0, 0.36 * scale, 0.0).with_scale(Vec3::new(
                    r * 1.45,
                    0.16 * scale,
                    r * 1.45,
                )),
                Core,
            ));
            let flames = if generator { 8 } else { 4 };
            for i in 0..flames {
                let a = TAU * i as f32 / flames as f32 + rng.f();
                let off = if i == 0 {
                    0.0
                } else {
                    rng.range(0.25, 1.05) * scale
                };
                let h = if i == 0 { 6.2 } else { rng.range(2.6, 4.4) } * scale;
                let w = if i == 0 { 2.5 } else { rng.range(1.0, 1.7) } * scale;
                p.spawn((
                    Mesh3d(art.m.flame.clone()),
                    MeshMaterial3d(if i % 3 == 0 {
                        art.flame_core.clone()
                    } else {
                        art.flame.clone()
                    }),
                    Transform::from_xyz(a.cos() * off, 0.45 * scale, a.sin() * off),
                    bevy::light::NotShadowCaster,
                    Flame {
                        phase: rng.f() * TAU,
                        base: w,
                        tall: h,
                    },
                ));
            }
            let (lumens, radius) = if generator {
                (240_000.0, 120.0)
            } else {
                (42_000.0, 34.0)
            };
            p.spawn((
                PointLight {
                    color: c(255, 168, 82),
                    intensity: lumens,
                    range: radius,
                    radius: 1.4 * scale,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 2.6 * scale, 0.0),
                FireLight {
                    base: lumens,
                    generator,
                },
            ));
        });
}

/// Машина генератора: тренога над костром, висящий котёл, стяжки, дымоход на фундаменте, бункер.
/// Собирается в один меш — одна отрисовка на всю конструкцию.
fn gen_machine(art: &Art, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    let mut b = MeshBuf::new();
    {
        let bm = meshes.get(&art.m.box_m).expect("box");
        let cyl = meshes.get(&art.m.cyl).expect("cyl");
        let cone = meshes.get(&art.m.flame).expect("cone");
        let ico = meshes.get(&art.m.rock).expect("ico");
        let disc = meshes.get(&art.m.disc).expect("disc");

        let iron = c(56, 52, 56);
        let steel = c(104, 100, 104);
        let rust = c(126, 84, 58);
        let brick = c(124, 72, 58);
        let copper = c(162, 118, 66);
        let snow = c(236, 244, 255);
        let coal = c(28, 26, 32);

        let rb = 5.2f32;
        let ra = 1.05f32;
        let yh = 9.4f32;
        let y0 = 0.15f32;
        let rr = |y: f32| rb + (ra - rb) * ((y - y0) / (yh - y0));
        let leg = |k: usize, y: f32| {
            let a = TAU * k as f32 / 3.0 + 0.4;
            let r = rr(y);
            Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        // ноги треноги уходят точно в ступицу — ничего не висит в воздухе
        for k in 0..3 {
            strut(&mut b, bm, leg(k, y0), leg(k, yh), 0.44, iron);
            b.add(
                cyl,
                Transform::from_translation(leg(k, y0)).with_scale(Vec3::new(1.5, 0.4, 1.5)),
                brick,
            );
        }
        // два пояска стяжек между ногами
        for y in [4.2f32, 7.4] {
            for k in 0..3 {
                strut(&mut b, bm, leg(k, y), leg((k + 1) % 3, y), 0.2, steel);
            }
        }
        // ступица на вершине
        b.add(
            cyl,
            Transform::from_xyz(0.0, yh + 0.18, 0.0).with_scale(Vec3::new(2.6, 0.72, 2.6)),
            iron,
        );
        b.add(
            cyl,
            Transform::from_xyz(0.0, yh + 0.62, 0.0).with_scale(Vec3::new(1.5, 0.2, 1.5)),
            copper,
        );
        b.sized(
            bm,
            Vec3::new(0.0, yh + 0.78, 0.0),
            Vec3::new(1.9, 0.16, 1.9),
            snow,
        );
        // подвес котла
        strut(
            &mut b,
            bm,
            Vec3::new(0.0, yh + 0.2, 0.0),
            Vec3::new(0.0, 7.75, 0.0),
            0.3,
            steel,
        );
        // котёл: корпус, дно, свод, два обхвата
        b.add(
            cyl,
            Transform::from_xyz(0.0, 6.55, 0.0).with_scale(Vec3::new(3.2, 2.5, 3.2)),
            rust,
        );
        b.add(
            cyl,
            Transform::from_xyz(0.0, 5.3, 0.0).with_scale(Vec3::new(2.7, 0.34, 2.7)),
            iron,
        );
        b.add(
            ico,
            Transform::from_xyz(0.0, 7.72, 0.0).with_scale(Vec3::new(3.2, 1.15, 3.2)),
            rust,
        );
        for y in [5.95f32, 7.15] {
            b.add(
                cyl,
                Transform::from_xyz(0.0, y, 0.0).with_scale(Vec3::new(3.42, 0.24, 3.42)),
                iron,
            );
        }
        b.add(
            cyl,
            Transform::from_xyz(0.0, 8.28, 0.0).with_scale(Vec3::new(1.5, 0.14, 1.5)),
            snow,
        );
        // лапы котла к ногам треноги
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.4;
            let from = Vec3::new(a.cos() * 1.55, 5.75, a.sin() * 1.55);
            strut(&mut b, bm, from, leg(k, 5.75), 0.28, steel);
        }
        // смотровое колесо на котле
        let wa = 0.4 + PI / 6.0;
        b.add(
            disc,
            Transform::from_xyz(wa.cos() * 1.78, 6.6, wa.sin() * 1.78)
                .with_rotation(Quat::from_axis_angle(
                    Vec3::new(-wa.sin(), 0.0, wa.cos()),
                    -PI / 2.0,
                ))
                .with_scale(Vec3::splat(1.15)),
            copper,
        );
        strut(
            &mut b,
            bm,
            Vec3::new(wa.cos() * 1.5, 6.6, wa.sin() * 1.5),
            Vec3::new(wa.cos() * 1.86, 6.6, wa.sin() * 1.86),
            0.22,
            iron,
        );
        // дымоход на собственном фундаменте, связан с котлом горизонтальной трубой
        let ca = 0.4 + PI / 3.0;
        let cr = 6.8f32;
        let cp = |y: f32, r: f32| Vec3::new(ca.cos() * r, y, ca.sin() * r);
        b.add(
            cyl,
            Transform::from_translation(cp(0.4, cr)).with_scale(Vec3::new(3.0, 0.8, 3.0)),
            brick,
        );
        b.add(
            cyl,
            Transform::from_translation(cp(5.4, cr)).with_scale(Vec3::new(1.5, 9.2, 1.5)),
            brick,
        );
        for y in [2.6f32, 6.2, 9.4] {
            b.add(
                cyl,
                Transform::from_translation(cp(y, cr)).with_scale(Vec3::new(1.78, 0.28, 1.78)),
                iron,
            );
        }
        b.add(
            cyl,
            Transform::from_translation(cp(10.15, cr)).with_scale(Vec3::new(2.3, 0.34, 2.3)),
            iron,
        );
        b.add(
            cone,
            Transform::from_translation(cp(10.32, cr)).with_scale(Vec3::new(2.1, 0.8, 2.1)),
            snow,
        );
        strut(&mut b, bm, cp(6.4, 1.5), cp(6.4, cr - 0.7), 0.62, steel);
        // бункер с углём и лоток подачи
        let ba = 0.4 + PI;
        let bp = |y: f32, r: f32| Vec3::new(ba.cos() * r, y, ba.sin() * r);
        b.sized(bm, bp(1.25, 6.2), Vec3::new(2.7, 2.5, 2.7), iron);
        b.add(
            cone,
            Transform::from_translation(bp(2.5, 6.2)).with_scale(Vec3::new(3.4, 1.1, 3.4)),
            rust,
        );
        b.add(
            ico,
            Transform::from_translation(bp(3.1, 6.2)).with_scale(Vec3::new(1.9, 0.8, 1.9)),
            coal,
        );
        b.sized(bm, bp(0.35, 4.5), Vec3::new(1.5, 0.7, 1.5), coal);
        strut(
            &mut b,
            bm,
            bp(1.0, 4.9),
            Vec3::new(ba.cos() * 3.5, 0.62, ba.sin() * 3.5),
            0.52,
            steel,
        );
        // лестница к котлу
        let la = 0.4 + 2.0 * PI / 3.0;
        for s in [-0.34f32, 0.34] {
            let off = Vec3::new(-la.sin() * s, 0.0, la.cos() * s);
            strut(
                &mut b,
                bm,
                Vec3::new(la.cos() * 4.9, 0.0, la.sin() * 4.9) + off,
                Vec3::new(la.cos() * 2.3, 5.4, la.sin() * 2.3) + off,
                0.16,
                steel,
            );
        }
        for i in 0..6 {
            let y = 0.7 + i as f32 * 0.92;
            let r = 4.9 + (2.3 - 4.9) * ((y - 0.7) / 4.7);
            let p0 = Vec3::new(la.cos() * r, y, la.sin() * r);
            strut(
                &mut b,
                bm,
                p0 + Vec3::new(-la.sin() * 0.34, 0.0, la.cos() * 0.34),
                p0 - Vec3::new(-la.sin() * 0.34, 0.0, la.cos() * 0.34),
                0.12,
                iron,
            );
        }
    }
    meshes.add(b.build())
}

pub fn spawn_fire(
    commands: &mut Commands,
    art: &Art,
    meshes: &mut Assets<Mesh>,
    blocks: &mut Blockers,
    rng: &mut Rng,
) {
    // тренога стоит прямо над кострищем — обходим её по кругу
    blocks.push(Vec2::ZERO, 5.8);
    fire_pit(commands, art, Vec3::ZERO, 0.55, true, rng);
    let machine = gen_machine(art, meshes);
    commands.spawn((
        Mesh3d(machine),
        MeshMaterial3d(art.solid.clone()),
        Transform::IDENTITY,
    ));
    for k in 0..3 {
        let p = campfire_pos(k);
        blocks.push(p, 2.4);
        fire_pit(commands, art, Vec3::new(p.x, 0.0, p.y), 0.42, false, rng);
    }

    let disc = art.m.disc.clone();
    let ring = art.m.ring.clone();
    commands.spawn((
        Mesh3d(disc),
        MeshMaterial3d(art.glow.clone()),
        Transform::from_xyz(0.0, 0.09, 0.0).with_scale(Vec3::splat(20.0)),
        bevy::light::NotShadowCaster,
        Glow(0, 20.0),
    ));
    commands.spawn((
        Mesh3d(ring.clone()),
        MeshMaterial3d(art.glow_ring.clone()),
        Transform::from_xyz(0.0, 0.11, 0.0).with_scale(Vec3::splat(24.0)),
        bevy::light::NotShadowCaster,
        Glow(1, 24.0),
    ));
    commands.spawn((
        Mesh3d(ring),
        MeshMaterial3d(art.glow_ring.clone()),
        Transform::from_xyz(0.0, 0.1, 0.0).with_scale(Vec3::splat(13.0)),
        bevy::light::NotShadowCaster,
        Glow(2, 13.0),
    ));
}

/// Кольцо слотов костров вокруг генератора: между кольцами участков (r=24.75),
/// ничего не строится и не растёт. Построенный костёр загорается; соседние костры
/// стакаются в цепочку, цепочка из трёх и больше выглядит крупнее — это лагерь.
pub fn spawn_fire_slots(commands: &mut Commands, art: &Art, rng: &mut Rng) {
    for i in 0..sim::FIRE_SLOTS {
        let at = fire_slot_pos(i);
        let p = Vec3::new(at.x, 0.0, at.y);
        let scale = 0.55;
        commands
            .spawn((
                Transform::from_translation(p),
                Visibility::Hidden,
                FireSlot(i),
            ))
            .with_children(|par| {
                par.spawn((
                    Mesh3d(art.m.fire_bed[1].clone()),
                    MeshMaterial3d(art.solid.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(rng.f() * TAU))
                        .with_scale(Vec3::splat(scale)),
                ));
                for k in 0..3 {
                    let fa = TAU * k as f32 / 3.0 + rng.f();
                    let off = if k == 0 {
                        0.0
                    } else {
                        rng.range(0.2, 0.8) * scale
                    };
                    let h = if k == 0 { 3.4 } else { rng.range(1.5, 2.4) } * scale;
                    let w = if k == 0 { 1.3 } else { rng.range(0.55, 0.95) } * scale;
                    par.spawn((
                        Mesh3d(art.m.flame.clone()),
                        MeshMaterial3d(if k % 2 == 0 {
                            art.flame_core.clone()
                        } else {
                            art.flame.clone()
                        }),
                        Transform::from_xyz(fa.cos() * off, 0.45 * scale, fa.sin() * off),
                        bevy::light::NotShadowCaster,
                        Camp,
                        Flame {
                            phase: rng.f() * TAU,
                            base: w,
                            tall: h,
                        },
                    ));
                }
                par.spawn((
                    PointLight {
                        color: c(255, 168, 82),
                        intensity: 26_000.0,
                        range: 26.0,
                        radius: 0.8,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 1.5 * scale, 0.0),
                    FireLight {
                        base: 26_000.0,
                        generator: false,
                    },
                    Camp,
                ));
            });
    }
}

/// Видимость и размер костров: построенный костёр горит сам по себе, цепочки из
/// трёх и больше раздуваются — лагерь видно сразу.
pub fn update_fire_slots(s: Res<Sess>, mut q: Query<(&FireSlot, &mut Visibility, &mut Transform)>) {
    let g = &s.game;
    for (slot, mut v, mut tr) in &mut q {
        let i = slot.0;
        let on = g.fires.get(i).copied().unwrap_or(false);
        *v = if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if on {
            let mut n = 0;
            let mut j = i;
            while n < sim::FIRE_SLOTS && g.fires.get(j) == Some(&true) {
                n += 1;
                j = (j + 1) % sim::FIRE_SLOTS;
            }
            let k = if n >= 3 {
                1.3 + 0.06 * (n - 3).min(3) as f32
            } else {
                1.0 + 0.12 * (n - 1) as f32
            };
            tr.scale = Vec3::splat(k);
        }
    }
}

pub fn update_fire(
    s: Res<Sess>,
    time: Res<Time>,
    mut flames: Query<(&Flame, &mut Transform, Option<&Camp>), Without<Glow>>,
    mut lights: Query<(&FireLight, &mut PointLight, Option<&Camp>)>,
    mut glow: Query<
        (
            &mut Glow,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Flame>,
    >,
    core: Query<&mut MeshMaterial3d<StandardMaterial>, (With<Core>, Without<Glow>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let g = &s.game;
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let lit = g.fuel_ok && g.heat > 0;
    let warm = ((g.t_in + 45.0) / 55.0).clamp(0.1, 1.0) as f32;
    let heat = g.heat as f32;

    for (f, mut tr, camp) in &mut flames {
        let flick =
            1.0 + 0.17 * (t * 8.5 + f.phase).sin() + 0.09 * (t * 19.0 + f.phase * 2.1).sin();
        let live = if lit || camp.is_some() { 1.0 } else { 0.0 };
        tr.scale = Vec3::new(
            f.base * flick * live,
            f.tall * flick * live,
            f.base * flick * live,
        );
        tr.rotation = Quat::from_rotation_y(t * 1.6 + f.phase);
        tr.translation.y = 0.45 + 0.06 * (t * 6.0 + f.phase).sin();
    }
    for (l, mut pl, camp) in &mut lights {
        let flick = 1.0 + 0.1 * (t * 7.3).sin() + 0.06 * (t * 17.1).sin();
        let k = if lit {
            if l.generator { 0.4 + heat * 0.3 } else { 1.0 }
        } else if camp.is_some() {
            1.0
        } else {
            0.004
        };
        pl.intensity = l.base * k * flick;
        pl.color = if lit || camp.is_some() {
            c(255, 168 - (heat * 8.0) as u8, 82)
        } else {
            c(120, 90, 70)
        };
    }
    let target = 11.0 + 15.0 * warm;
    for (mut gl, mut tr, mat) in &mut glow {
        if gl.0 < 2 {
            gl.1 += (target - gl.1) * (1.0 - (-3.0 * dt).exp());
        }
        let flick = 1.0 + 0.03 * (t * 9.0).sin();
        let r = if gl.0 == 2 {
            13.0 + heat * 1.2
        } else {
            gl.1 * flick
        };
        tr.scale = Vec3::splat(r);
        if let Some(mut m) = materials.get_mut(&mat.0) {
            // AlphaMode::Add игнорирует альфу — яркость зашита в RGB.
            let a = if lit { 1.0 } else { 0.0 };
            let (rgb, k) = match gl.0 {
                0 => ([1.0, 0.52, 0.18], (0.13 + 0.08 * warm) * a),
                1 => ([1.0, 0.71, 0.32], 0.12 * a),
                _ => ([1.0, 0.64, 0.28], 0.15 * a),
            };
            m.base_color = Color::linear_rgba(rgb[0] * k, rgb[1] * k, rgb[2] * k, 1.0);
        }
    }
    // Угли общие на все кострища: пока огонь не разожжён, они тёмные.
    if let Some(mat) = core.iter().next() {
        if let Some(mut m) = materials.get_mut(&mat.0) {
            let f = 1.0 + 0.12 * (t * 5.0).sin();
            m.emissive = if lit {
                LinearRgba::rgb(1.15 * f, 0.4 * f * (0.6 + heat * 0.16), 0.09 * f)
            } else {
                LinearRgba::rgb(0.02, 0.008, 0.004)
            };
        }
    }
}

// ---------- частицы ----------
pub fn puff(
    commands: &mut Commands,
    art: &Art,
    pos: Vec3,
    vel: Vec3,
    life: f32,
    size: f32,
    grow: f32,
    a0: f32,
    dark: bool,
    spark: bool,
) {
    let mat = if spark {
        art.spark.clone()
    } else if dark {
        art.dark[0].clone()
    } else {
        art.smoke[0].clone()
    };
    commands.spawn((
        Mesh3d(art.m.quad.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_scale(Vec3::splat(size)),
        bevy::light::NotShadowCaster,
        Particle {
            vel,
            life,
            max: life,
            grow,
            a0,
            size,
            dark,
            spark,
        },
        super::nature::Billboard,
    ));
}

/// Локальные коды дымоходов по типу здания.
fn chimney(kind: Kind) -> Option<Vec3> {
    match kind {
        Kind::B(0) => Some(Vec3::new(-2.3, 3.9, -1.0)),
        Kind::B(1) => Some(Vec3::new(1.9, 4.5, -1.9)),
        Kind::B(3) => Some(Vec3::new(2.9, 2.6, -1.0)),
        Kind::B(4) => Some(Vec3::new(2.0, 5.6, -1.4)),
        Kind::B(5) => Some(Vec3::new(-2.5, 2.8, -1.0)),
        _ => None,
    }
}

pub fn emit(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    s: Res<Sess>,
    hud: Res<Hud>,
    plots: Res<Plots>,
    roots: Query<(&BuildingRoot, &Transform)>,
    mut rng: ResMut<Rng>,
    mut acc: Local<f32>,
) {
    if hud.screen == Screen::Play && s.speed == 0 {
        return;
    }
    *acc += time.delta_secs();
    if *acc < 0.1 {
        return;
    }
    *acc = 0.0;
    let g = &s.game;
    let storm = sim::storm_at(g.hour / 24.0);
    let wind = if storm { 12.0 } else { 2.2 };
    if g.fuel_ok && g.heat > 0 {
        let heat = g.heat as f32;
        puff(
            &mut commands,
            &art,
            Vec3::new(rng.range(-0.3, 0.3), 10.1, rng.range(-0.3, 0.3)),
            Vec3::new(
                wind * 0.7 + rng.range(-0.7, 0.7),
                3.4 + heat * 0.9,
                rng.range(-0.5, 0.5),
            ),
            4.0,
            1.1,
            3.2,
            0.24 + 0.05 * heat,
            false,
            false,
        );
        if g.heat >= 2 && rng.f() < 0.75 {
            puff(
                &mut commands,
                &art,
                Vec3::new(rng.range(-1.0, 1.0), 1.4, rng.range(-1.0, 1.0)),
                Vec3::new(
                    rng.range(-1.6, 1.6) + wind * 0.2,
                    rng.range(4.0, 8.5),
                    rng.range(-1.6, 1.6),
                ),
                1.1,
                0.13,
                0.0,
                0.95,
                false,
                true,
            );
        }
    }
    for (root, tr) in &roots {
        let Some(Kind::B(b)) = plots.slots[root.0] else {
            continue;
        };
        if g.work[b] == 0 || rng.f() > 0.4 {
            continue;
        }
        let Some(local) = chimney(Kind::B(b)) else {
            continue;
        };
        let p = tr.transform_point(local);
        puff(
            &mut commands,
            &art,
            p,
            Vec3::new(wind * 0.5 + rng.range(-0.4, 0.4), 2.4, rng.range(-0.3, 0.3)),
            3.0,
            0.7,
            2.6,
            0.2,
            false,
            false,
        );
    }
    for k in 0..3 {
        if rng.f() < 0.35 {
            let a = TAU * k as f32 / 3.0 + 0.9;
            puff(
                &mut commands,
                &art,
                Vec3::new(
                    a.cos() * 16.5 + rng.range(-0.3, 0.3),
                    1.5,
                    a.sin() * 16.5 + rng.range(-0.3, 0.3),
                ),
                Vec3::new(wind * 0.4, rng.range(1.4, 2.6), 0.0),
                2.6,
                0.45,
                2.2,
                0.14,
                false,
                false,
            );
        }
    }
}

pub fn particles(
    mut commands: Commands,
    time: Res<Time>,
    hud: Res<Hud>,
    s: Res<Sess>,
    art: Res<Art>,
    mut q: Query<(
        Entity,
        &mut Particle,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = if hud.screen == Screen::Play && s.speed == 0 {
        0.0
    } else {
        time.delta_secs()
    };
    for (e, mut p, mut tr, mut mat) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y += if p.spark { -1.6 } else { 0.5 } * dt;
        tr.translation += p.vel * dt;
        let k = 1.0 - p.life / p.max;
        let sz = if p.spark {
            p.size * (1.0 - k * 0.75).max(0.1)
        } else {
            p.size * (1.0 + p.grow * k)
        };
        tr.scale = Vec3::splat(sz);
        if p.spark {
            continue;
        }
        let a = p.a0 * (p.life / p.max).min(1.0) * (k * 7.0).min(1.0);
        let (pal, steps, full) = if p.dark {
            (&art.dark, DARK_STEPS, DARK_A)
        } else {
            (&art.smoke, SMOKE_STEPS, SMOKE_A)
        };
        let idx = ((a / full) * steps as f32) as usize;
        mat.0 = pal[idx.min(steps - 1)].clone();
    }
}

pub fn smoke_palette(
    materials: &mut Assets<StandardMaterial>,
    tex: Option<Handle<Image>>,
) -> (Vec<Handle<StandardMaterial>>, Vec<Handle<StandardMaterial>>) {
    let mk = |m: &mut Assets<StandardMaterial>, col: [u8; 3], a: f32| {
        m.add(StandardMaterial {
            base_color: ca(col[0], col[1], col[2], a),
            base_color_texture: tex.clone(),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            double_sided: true,
            fog_enabled: true,
            ..default()
        })
    };
    let smoke = (0..SMOKE_STEPS)
        .map(|i| {
            mk(
                materials,
                [182, 188, 202],
                SMOKE_A * (i + 1) as f32 / SMOKE_STEPS as f32,
            )
        })
        .collect();
    let dark = (0..DARK_STEPS)
        .map(|i| {
            mk(
                materials,
                [22, 24, 32],
                DARK_A * (i + 1) as f32 / DARK_STEPS as f32,
            )
        })
        .collect();
    (smoke, dark)
}
