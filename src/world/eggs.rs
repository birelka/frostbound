//! Пасхалки: маленькие редкости, спрятанные по острову — указатель, корабелька, истукан,
//! стоянка, тотем, ящик, обсерватория и обелиск. Пропы мелкие и стоят на полянах среди
//! ёлок, поэтому найти их можно, только наклонив камеру сверху или подойдя вплотную.
use super::Art;
use super::geom::*;
use super::nature::terrain_h;
use crate::Rng;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Пасхалка: номер вида для записи в журнал, признак найденного и огонёк-маркер находки.
#[derive(Component)]
pub struct Egg {
    pub kind: u8,
    pub found: bool,
    pub marker: Option<Entity>,
}

/// Записи в журнал при находке: свои для каждого вида.
const LORE: [&str; 8] = [
    "Указатель у тропы: «до города — 0 шагов». Кто-то явно мерил шагами и сдался.",
    "Корабелька стоит на суше: балласт — камни, парус — лоскут от одеяла.",
    "Истукан из трёх камней, лица нет — только две монеты в глазницах: кто-то оставил плату.",
    "Стоянка без огня: три камня полукругом, жестянка со спичками. Не разжигать.",
    "Тотем из четырёх брёвен: лица по сторонам света, а четвёртое — без рта, ему нечего сказать.",
    "Ящик с надписью «не открывать». Внутри ещё один ящик с надписью «не открывать». Так и оставили.",
    "Обсерватория из двух жердей и кресла: трубу настроили вниз, на кроны — кто-то искал не звёзды, а свет в лесу.",
    "Обелиск с высеченной датой: последний камень стёрло ветром, дата не читается.",
];

/// Вид пасхалки: угол на острове и радиус. Город — три, лес — три, каменный край — две.
/// Вокруг каждой точки лесной генератор оставляет поляну: иначе крона ёлки
/// закрывает проп с любого игрового ракурса и находка остаётся только записью в журнале.
pub const SPOTS: [(f32, f32); 8] = [
    (1.1, 50.0),
    (3.4, 64.0),
    (5.6, 57.0),
    (2.2, 105.0),
    (4.4, 118.0),
    (0.3, 127.0),
    (2.9, 124.0),
    (5.0, 120.0),
];

fn egg_mesh(kind: u8, boxm: &Mesh, cylm: &Mesh, conem: &Mesh, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let wood = c(118, 84, 54);
    let wood_d = c(88, 62, 40);
    let stone = c(122, 126, 136);
    let stone_d = c(94, 98, 110);
    let metal = c(96, 100, 108);
    let snow = c(230, 240, 252);
    match kind {
        0 => {
            b.add(
                cylm,
                Transform::from_xyz(0.0, 0.8, 0.0).with_scale(Vec3::new(0.16, 1.6, 0.16)),
                wood_d,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.35, 1.35, 0.0)
                    .with_rotation(Quat::from_rotation_z(-0.06))
                    .with_scale(Vec3::new(1.5, 0.42, 0.1)),
                wood,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.35, 1.0, 0.0)
                    .with_rotation(Quat::from_rotation_z(0.1))
                    .with_scale(Vec3::new(1.1, 0.3, 0.1)),
                wood_d,
            );
            b.add(
                conem,
                Transform::from_xyz(1.25, 1.35, 0.0)
                    .with_rotation(Quat::from_rotation_z(-FRAC_PI_2))
                    .with_scale(Vec3::new(0.3, 0.4, 0.3)),
                snow,
            );
        }
        1 => {
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.35, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.4))
                    .with_scale(Vec3::new(2.6, 0.7, 1.0)),
                wood,
            );
            b.add(
                cylm,
                Transform::from_xyz(-0.2, 1.5, 0.0).with_scale(Vec3::new(0.1, 2.2, 0.1)),
                wood_d,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.35, 1.7, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.4))
                    .with_scale(Vec3::new(0.05, 1.3, 0.9)),
                snow,
            );
            b.add(
                ico,
                Transform::from_xyz(1.4, 0.2, 0.6).with_scale(Vec3::splat(0.5)),
                stone,
            );
            b.add(
                ico,
                Transform::from_xyz(-1.5, 0.18, -0.5).with_scale(Vec3::splat(0.4)),
                stone_d,
            );
        }
        2 => {
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.5, 0.0).with_scale(Vec3::new(1.2, 1.0, 0.8)),
                stone,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 1.35, 0.0).with_scale(Vec3::new(0.9, 0.8, 0.7)),
                stone_d,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 1.95, 0.0).with_scale(Vec3::new(0.6, 0.5, 0.5)),
                stone,
            );
            for side in [-1.0f32, 1.0f32] {
                b.add(
                    cylm,
                    Transform::from_xyz(side * 0.18, 1.4, 0.36)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                        .with_scale(Vec3::new(0.14, 0.06, 0.14)),
                    metal,
                );
            }
        }
        3 => {
            for (i, a) in [0.0f32, 2.1, 4.2].into_iter().enumerate() {
                let x = a.cos() * 0.8;
                let z = a.sin() * 0.8;
                b.add(
                    cylm,
                    Transform::from_xyz(x, 0.22, z).with_scale(Vec3::new(0.55, 0.45, 0.55)),
                    if i % 2 == 0 { stone } else { stone_d },
                );
            }
            b.add(
                cylm,
                Transform::from_xyz(0.0, 0.3, 0.0).with_scale(Vec3::new(0.3, 0.36, 0.3)),
                metal,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.5, 0.12, 0.3)
                    .with_rotation(Quat::from_rotation_y(0.7))
                    .with_scale(Vec3::new(0.34, 0.07, 0.22)),
                wood,
            );
        }
        4 => {
            let hs = [0.9f32, 0.8, 0.7, 0.6];
            let mut y = 0.0;
            for (i, h) in hs.into_iter().enumerate() {
                b.add(
                    cylm,
                    Transform::from_xyz(0.0, y + h * 0.5, 0.0).with_scale(Vec3::new(0.7, h, 0.7)),
                    if i % 2 == 0 { wood } else { wood_d },
                );
                y += h;
            }
            b.add(
                boxm,
                Transform::from_xyz(0.36, y - 0.3, 0.0).with_scale(Vec3::new(0.16, 0.3, 0.34)),
                stone,
            );
            shelf_snow(
                &mut b,
                boxm,
                Vec3::new(0.0, y + 0.05, 0.0),
                Vec3::new(0.75, 0.1, 0.75),
                snow,
            );
        }
        5 => {
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.45, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.3))
                    .with_scale(Vec3::new(1.1, 0.9, 0.9)),
                wood,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.94, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.3))
                    .with_scale(Vec3::new(1.18, 0.12, 0.98)),
                wood_d,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.45, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.3))
                    .with_scale(Vec3::new(1.14, 0.14, 0.14)),
                metal,
            );
        }
        6 => {
            strut(
                &mut b,
                cylm,
                Vec3::new(-0.7, 0.0, 0.0),
                Vec3::new(-0.4, 1.7, 0.0),
                0.14,
                wood_d,
            );
            strut(
                &mut b,
                cylm,
                Vec3::new(0.7, 0.0, 0.0),
                Vec3::new(0.4, 1.7, 0.0),
                0.14,
                wood_d,
            );
            b.add(
                cylm,
                Transform::from_xyz(0.0, 1.8, 0.0)
                    .with_rotation(Quat::from_rotation_x(0.9))
                    .with_scale(Vec3::new(0.22, 1.5, 0.22)),
                metal,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.35, 0.5).with_scale(Vec3::new(0.6, 0.12, 0.6)),
                wood,
            );
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.6, 0.78).with_scale(Vec3::new(0.6, 0.6, 0.1)),
                wood,
            );
        }
        _ => {
            b.add(
                boxm,
                Transform::from_xyz(0.0, 0.2, 0.0).with_scale(Vec3::new(1.2, 0.4, 1.2)),
                stone_d,
            );
            b.add(
                conem,
                Transform::from_xyz(0.0, 0.4, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.4))
                    .with_scale(Vec3::new(0.7, 3.2, 0.7)),
                stone,
            );
            b.add(
                conem,
                Transform::from_xyz(0.0, 3.3, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.4))
                    .with_scale(Vec3::new(0.28, 0.5, 0.28)),
                snow,
            );
        }
    }
    b.build()
}

pub fn spawn_eggs(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, rng: &mut Rng) {
    let boxm = box_mesh();
    let cylm = cyl_mesh(7);
    let conem = cone_mesh(6);
    let ico = ico_mesh(1);
    for (kind, (a, r)) in SPOTS.into_iter().enumerate() {
        let x = a.cos() * r + rng.range(-3.0, 3.0);
        let z = a.sin() * r + rng.range(-3.0, 3.0);
        let mesh = meshes.add(egg_mesh(kind as u8, &boxm, &cylm, &conem, &ico));
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(art.solid.clone()),
            Transform::from_xyz(x, terrain_h(x, z) - 0.1, z)
                .with_rotation(Quat::from_rotation_y(rng.f() * TAU)),
            Egg {
                kind: kind as u8,
                found: false,
                marker: None,
            },
        ));
    }
}

/// Находка пасхалки: центр обзора навёл на проп и приблизил камер — запись в журнал,
/// немного надежды и огонёк-маркер над пропом, чтобы найденное не потерялось снова.
/// Пороги по центру обзора, а не по позиции камеры: колесо не подпускает ближе 20,
/// и позиция камеры вплотную к пропу в игре недостижима.
pub fn update_eggs(
    mut s: ResMut<crate::Sess>,
    mut hud: ResMut<crate::Hud>,
    art: Res<Art>,
    mut commands: Commands,
    mut q: Query<(&mut Egg, &Transform)>,
) {
    hud.egg_near = false;
    for (mut e, tr) in &mut q {
        let p = tr.translation;
        let near = (p.x - hud.target.x).hypot(p.z - hud.target.y) < 12.0;
        if e.found {
            hud.egg_near = near;
            continue;
        }
        if hud.dist >= 42.0 || !near {
            continue;
        }
        e.found = true;
        s.game.note(LORE[e.kind as usize], &[]);
        s.game.hope = (s.game.hope + 2.0).min(100.0);
        let m = commands
            .spawn((
                Mesh3d(art.m.quad.clone()),
                MeshMaterial3d(art.glow.clone()),
                Transform::from_translation(p + Vec3::new(0.0, 2.6, 0.0)).with_scale(Vec3::splat(1.3)),
                super::nature::Billboard,
                bevy::light::NotShadowCaster,
                bevy::light::NotShadowReceiver,
            ))
            .id();
        e.marker = Some(m);
    }
}

/// Забрать найденную пасхалку клавишей F: проп и огонёк исчезают, находка уходит в статистику базы.
pub fn take_eggs(
    mut s: ResMut<crate::Sess>,
    mut hud: ResMut<crate::Hud>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Egg, &Transform)>,
) {
    let press = hud.take_egg || hud.dev_take;
    hud.take_egg = false;
    if !press || hud.screen != crate::Screen::Play {
        return;
    }
    for (e, egg, tr) in &mut q {
        if !egg.found {
            continue;
        }
        let p = tr.translation;
        if (p.x - hud.target.x).hypot(p.z - hud.target.y) >= 12.0 {
            continue;
        }
        hud.eggs = hud.eggs.saturating_add(1);
        hud.egg_near = false;
        s.game.note("Пасхалка забрана и записана в статистику", &[]);
        commands.entity(e).despawn();
        if let Some(m) = egg.marker {
            commands.entity(m).despawn();
        }
    }
}
