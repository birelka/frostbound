//! Слоистый снег: слой над землёй, который растёт от бури к буре, присыпает дома, утаптывается
//! в тропинки, хранит следы и расчищается жителями с лопатами.
//!
//! Высота слоя — функция точки: глубина свежего снега × шум × зона застройки × (1 − расчистка)
//! × (1 − утоптанность). Глубина зависит только от игрового времени (`depth_at`), поэтому у хоста
//! и гостя по сети она одинакова; расчистка и тропинки — локальный вид.
use super::chores::Job;
use super::folk::{Assembly, Citizen};
use super::geom::*;
use super::nature::{ground_tint, terrain_h};
use super::{Art, Blockers, N_PLOTS, Plots, RADII, plot_pos};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use frostbound::sim;
use std::collections::HashMap;
use std::f32::consts::TAU;

const CELL: f32 = 1.5;
const NC: usize = 78; // клеток по стороне
const NV: usize = NC + 1;
const HALF: f32 = NC as f32 * CELL / 2.0; // 58.5 м от центра до края слоя
const FRESH: [u8; 3] = [244, 249, 255];
const PACKED: [u8; 3] = [156, 168, 190];
const BARE: [u8; 3] = [136, 138, 148];

fn sstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mixc(a: [u8; 3], b: Color, t: f32) -> Color {
    Color::srgb_u8(a[0], a[1], a[2]).mix(&b, t)
}

pub use sim::snow_depth as depth_at;

#[derive(Resource)]
pub struct SnowLayer {
    /// Глубина свежего снега сейчас (м).
    pub depth: f32,
    clear: Vec<f32>,
    packed: Vec<f32>,
    /// Зоны застройки: центр, радиус, множитель высоты снега внутри.
    zones: Vec<(Vec2, f32, f32)>,
    zone_code: String,
    mesh: Handle<Mesh>,
    dirty: bool,
    built_depth: f32,
    timer: f32,
    last_hour: f64,
}

impl SnowLayer {
    pub fn new(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art) -> Self {
        let mut me = SnowLayer {
            depth: depth_at(0.0),
            clear: vec![0.0; NC * NC],
            packed: vec![0.0; NC * NC],
            zones: Vec::new(),
            zone_code: String::new(),
            mesh: Handle::default(),
            dirty: true,
            built_depth: -1.0,
            timer: 0.0,
            last_hour: 0.0,
        };
        me.reset();
        let mesh = me.build_mesh();
        me.mesh = meshes.add(mesh);
        commands.spawn((
            Mesh3d(me.mesh.clone()),
            MeshMaterial3d(art.layer.clone()),
            Transform::IDENTITY,
            bevy::light::NotShadowCaster,
            bevy::camera::visibility::NoFrustumCulling,
        ));
        me
    }

    /// Свежая партия: город расчищен, тропинок нет.
    pub fn reset(&mut self) {
        self.packed.fill(0.0);
        for iz in 0..NC {
            for ix in 0..NC {
                let x = -HALF + (ix as f32 + 0.5) * CELL;
                let z = -HALF + (iz as f32 + 0.5) * CELL;
                let r = (x * x + z * z).sqrt();
                self.clear[iz * NC + ix] = 1.0 - sstep((r - RADII[3] - 6.0) / 8.0);
            }
        }
        self.dirty = true;
    }

    fn frac(&self, x: f32, z: f32) -> Option<(usize, usize, f32, f32)> {
        let u = (x + HALF) / CELL - 0.5;
        let v = (z + HALF) / CELL - 0.5;
        if u < 0.0 || v < 0.0 || u >= (NC - 1) as f32 || v >= (NC - 1) as f32 {
            return None;
        }
        Some((u as usize, v as usize, u.fract(), v.fract()))
    }
    fn sample(&self, grid: &[f32], x: f32, z: f32) -> f32 {
        let Some((ix, iz, fx, fz)) = self.frac(x, z) else {
            return 0.0;
        };
        let g = |dx: usize, dz: usize| grid[(iz + dz) * NC + ix + dx];
        let a = g(0, 0) + (g(1, 0) - g(0, 0)) * fx;
        let b = g(0, 1) + (g(1, 1) - g(0, 1)) * fx;
        a + (b - a) * fz
    }
    pub fn cleared(&self, p: Vec2) -> f32 {
        self.sample(&self.clear, p.x, p.y)
    }
    pub fn trampled(&self, p: Vec2) -> f32 {
        self.sample(&self.packed, p.x, p.y)
    }

    fn zone(&self, p: Vec2) -> f32 {
        let mut f = 1.0f32;
        for &(c, r, k) in &self.zones {
            let d = p.distance(c);
            if d < r + 3.0 {
                f = f.min(k + (1.0 - k) * sstep((d - r) / 2.6));
            }
        }
        f
    }

    /// Высота слоя снега над землёй в точке (м).
    pub fn h_at(&self, x: f32, z: f32) -> f32 {
        let r = (x * x + z * z).sqrt();
        if r >= HALF - 0.4 {
            return 0.0;
        }
        let edge = 1.0 - sstep((r - 44.0) / 14.0);
        let zf = self.zone(Vec2::new(x, z));
        let noise = 0.8 + 0.4 * fbm(x * 0.07 + 3.0, z * 0.07 + 8.0);
        let noise = 1.0 + (noise - 1.0) * zf; // у построек поверхность ровнее
        let c = self.sample(&self.clear, x, z);
        let t = self.sample(&self.packed, x, z);
        let cover = 0.03 + 0.05 * sstep((r - 46.0) / 6.0); // запас над хордами крупной сетки земли
        cover + self.depth * noise * zf * edge * (1.0 - 0.93 * c) * (1.0 - 0.55 * t)
    }

    /// Расчистить круг: клетки в радиусе плавно становятся чистыми.
    pub fn clear_area(&mut self, at: Vec2, radius: f32, amount: f32) {
        let r = (radius / CELL).ceil() as i32 + 1;
        let cx = ((at.x + HALF) / CELL) as i32;
        let cz = ((at.y + HALF) / CELL) as i32;
        for dz in -r..=r {
            for dx in -r..=r {
                let (ix, iz) = (cx + dx, cz + dz);
                if ix < 0 || iz < 0 || ix >= NC as i32 || iz >= NC as i32 {
                    continue;
                }
                let p = Vec2::new(
                    -HALF + (ix as f32 + 0.5) * CELL,
                    -HALF + (iz as f32 + 0.5) * CELL,
                );
                let k = 1.0 - (p.distance(at) / radius).clamp(0.0, 1.0);
                if k > 0.0 {
                    let i = iz as usize * NC + ix as usize;
                    self.clear[i] = (self.clear[i] + amount * k).min(1.0);
                    self.packed[i] *= 1.0 - 0.5 * k;
                }
            }
        }
        self.dirty = true;
    }

    fn pack_at(&mut self, p: Vec2, amount: f32) {
        let ix = ((p.x + HALF) / CELL) as i32;
        let iz = ((p.y + HALF) / CELL) as i32;
        for (dx, dz, w) in [
            (0, 0, 1.0f32),
            (1, 0, 0.35),
            (-1, 0, 0.35),
            (0, 1, 0.35),
            (0, -1, 0.35),
        ] {
            let (x, z) = (ix + dx, iz + dz);
            if x < 0 || z < 0 || x >= NC as i32 || z >= NC as i32 {
                continue;
            }
            let i = z as usize * NC + x as usize;
            // утаптывается медленнее там, где расчищено: на голой земле тропы не нужны
            let need = 1.0 - self.clear[i] * 0.8;
            self.packed[i] = (self.packed[i] + amount * w * need).min(1.0);
        }
        self.dirty = true;
    }

    fn build_mesh(&self) -> Mesh {
        let mut pos = Vec::with_capacity(NV * NV);
        let mut ys = vec![0.0f32; NV * NV];
        let mut uv = Vec::with_capacity(NV * NV);
        for iz in 0..NV {
            for ix in 0..NV {
                let x = -HALF + ix as f32 * CELL;
                let z = -HALF + iz as f32 * CELL;
                let y = terrain_h(x, z) + self.h_at(x, z);
                ys[iz * NV + ix] = y;
                pos.push([x, y, z]);
                uv.push([x / 9.0, z / 9.0]);
            }
        }
        let mut nor = Vec::with_capacity(NV * NV);
        let mut col = Vec::with_capacity(NV * NV);
        for iz in 0..NV {
            for ix in 0..NV {
                let y = |dx: i32, dz: i32| {
                    let x = (ix as i32 + dx).clamp(0, NV as i32 - 1) as usize;
                    let z = (iz as i32 + dz).clamp(0, NV as i32 - 1) as usize;
                    ys[z * NV + x]
                };
                let n = Vec3::new(y(-1, 0) - y(1, 0), 2.0 * CELL, y(0, -1) - y(0, 1)).normalize();
                nor.push(n.to_array());
                let (x, z) = (-HALF + ix as f32 * CELL, -HALF + iz as f32 * CELL);
                let h = self.h_at(x, z);
                let cl = self.sample(&self.clear, x, z);
                let tr = self.sample(&self.packed, x, z);
                let mut base = ground_tint(x, z);
                base = mixc(FRESH, base, 1.0 - sstep(h / 0.45) * 0.9); // толще слой — белее и свежее
                base = base.mix(&Color::srgb_u8(PACKED[0], PACKED[1], PACKED[2]), tr * 0.65);
                base = base.mix(&Color::srgb_u8(BARE[0], BARE[1], BARE[2]), cl * 0.45);
                let s = base.to_srgba();
                col.push([s.red, s.green, s.blue, 1.0]);
            }
        }
        let mut idx = Vec::with_capacity(NC * NC * 6);
        for iz in 0..NC as u32 {
            for ix in 0..NC as u32 {
                let a = iz * NV as u32 + ix;
                let b = a + 1;
                let d = a + NV as u32;
                let e = d + 1;
                idx.extend_from_slice(&[a, d, b, b, d, e]);
            }
        }
        let mut m = Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        );
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        m.insert_indices(bevy::mesh::Indices::U32(idx));
        m
    }
}

/// Обновление слоя: глубина по игровому времени, оседание расчистки и троп, утаптывание шагами.
pub fn snow_layer(
    time: Res<Time>,
    s: Res<Sess>,
    hud: Res<Hud>,
    plots: Res<Plots>,
    mut layer: ResMut<SnowLayer>,
    mut meshes: ResMut<Assets<Mesh>>,
    citizens: Query<&Transform, With<Citizen>>,
) {
    let g = &s.game;
    if g.hour + 1.0 < layer.last_hour {
        layer.reset(); // новая партия
    }
    let dh = (g.hour - layer.last_hour).max(0.0) as f32;
    layer.last_hour = g.hour;
    layer.depth = depth_at(g.hour / 24.0);

    // зоны застройки пересчитываются, только когда раскладка поменялась
    let code = plots.encode();
    if code != layer.zone_code {
        layer.zone_code = code;
        let mut z = vec![(Vec2::ZERO, 5.4, 0.05)];
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.9;
            z.push((Vec2::new(a.cos(), a.sin()) * 16.5, 2.8, 0.12));
        }
        for i in 0..14 {
            let a = TAU * i as f32 / 14.0 + 0.2;
            z.push((Vec2::new(a.cos(), a.sin()) * 9.4, 2.1, 0.45));
        }
        for i in 0..N_PLOTS {
            if plots.slots[i].is_some() {
                z.push((plot_pos(i), 4.0, 0.55));
            }
        }
        layer.zones = z;
        layer.dirty = true;
    }

    if dh > 0.0 {
        let ramp = sim::storm_ramp(g.hour / 24.0) as f32;
        let (dc, dp) = (dh * (0.010 + 0.09 * ramp), dh * (0.004 + 0.05 * ramp));
        for v in layer.clear.iter_mut() {
            *v = (*v - dc).max(0.0);
        }
        for v in layer.packed.iter_mut() {
            *v = (*v - dp).max(0.0);
        }
        layer.dirty = true;
    }

    let paused = hud.screen == Screen::Play && s.speed == 0;
    let dt = if paused {
        0.0
    } else {
        time.delta_secs().min(0.1)
    };
    if dt > 0.0 {
        for tr in &citizens {
            let p = Vec2::new(tr.translation.x, tr.translation.z);
            if p.length() < HALF - 1.0 {
                layer.pack_at(p, 0.5 * dt);
            }
        }
    }

    layer.timer += time.delta_secs();
    if layer.timer >= 0.35 && (layer.dirty || (layer.depth - layer.built_depth).abs() > 0.003) {
        layer.timer = 0.0;
        layer.dirty = false;
        layer.built_depth = layer.depth;
        let m = layer.build_mesh();
        if let Some(mut dst) = meshes.get_mut(&layer.mesh) {
            if let Some(v) = m.attribute(Mesh::ATTRIBUTE_POSITION) {
                dst.insert_attribute(Mesh::ATTRIBUTE_POSITION, v.clone());
            }
            if let Some(v) = m.attribute(Mesh::ATTRIBUTE_NORMAL) {
                dst.insert_attribute(Mesh::ATTRIBUTE_NORMAL, v.clone());
            }
            if let Some(v) = m.attribute(Mesh::ATTRIBUTE_COLOR) {
                dst.insert_attribute(Mesh::ATTRIBUTE_COLOR, v.clone());
            }
        }
    }
}

// ---------- следы ----------
#[derive(Component)]
pub struct Print;

/// Пул следов: кольцевой буфер сущностей. Последний шаг каждого жителя хранится отдельно.
#[derive(Default)]
pub struct Prints {
    pool: Vec<Entity>,
    next: usize,
    last: HashMap<Entity, (Vec2, bool)>,
    hidden: bool,
}

const POOL: usize = 360;

pub fn footprints(
    mut commands: Commands,
    art: Res<Art>,
    s: Res<Sess>,
    hud: Res<Hud>,
    layer: Res<SnowLayer>,
    mut st: Local<Prints>,
    people: Query<(Entity, &Citizen, &Transform), Without<Print>>,
    mut marks: Query<(&mut Transform, &mut Visibility), (With<Print>, Without<Citizen>)>,
) {
    if st.pool.is_empty() {
        for _ in 0..POOL {
            let e = commands
                .spawn((
                    Mesh3d(art.m.disc.clone()),
                    MeshMaterial3d(art.print.clone()),
                    Transform::from_xyz(0.0, -50.0, 0.0),
                    Visibility::Hidden,
                    bevy::light::NotShadowCaster,
                    Print,
                ))
                .id();
            st.pool.push(e);
        }
        return;
    }
    if hud.screen != Screen::Play || s.speed == 0 {
        return;
    }
    // в буре следы заметает: прячем все и не рисуем новые
    let ramp = sim::storm_ramp(s.game.hour / 24.0);
    if ramp > 0.25 {
        if !st.hidden {
            st.hidden = true;
            st.last.clear();
            for (_, mut v) in &mut marks {
                *v = Visibility::Hidden;
            }
        }
        return;
    }
    st.hidden = false;
    if layer.depth < 0.1 {
        return;
    }
    if st.last.len() > 600 {
        st.last.clear();
    }
    for (e, c, tr) in &people {
        let pos = Vec2::new(tr.translation.x, tr.translation.z);
        if pos.distance(hud.target) > 80.0 || c.age == 0 {
            continue;
        }
        let entry = st.last.entry(e).or_insert((pos, false));
        let d = pos - entry.0;
        let stride = 0.8 + 0.3 * c.h;
        if d.length() < stride {
            continue;
        }
        let dir = d.normalize();
        let side = if entry.1 { 1.0 } else { -1.0 };
        entry.0 = pos;
        entry.1 = !entry.1;
        let at = pos + Vec2::new(-dir.y, dir.x) * 0.1 * side * c.h;
        let h = layer.h_at(at.x, at.y);
        let y = terrain_h(at.x, at.y) + h + 0.045;
        let idx = st.next;
        st.next = (idx + 1) % POOL;
        let ent = st.pool[idx];
        if let Ok((mut t, mut v)) = marks.get_mut(ent) {
            t.translation = Vec3::new(at.x, y, at.y);
            t.rotation = Quat::from_rotation_y(dir.x.atan2(dir.y));
            t.scale = Vec3::new(0.1 * c.h.max(0.5), 1.0, 0.19 * c.h.max(0.5));
            *v = Visibility::Visible;
        }
    }
}

// ---------- чистильщики ----------
#[derive(Component)]
pub struct Cleaner {
    target: Vec2,
    prog: f32,
    puff: f32,
    shovel: Entity,
}
#[derive(Component)]
pub struct Shovel;

pub fn shovel_mesh(bm: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    b.sized(
        bm,
        Vec3::new(0.0, -0.3, 0.0),
        Vec3::new(0.05, 1.15, 0.05),
        c(126, 90, 56),
    );
    b.sized(
        bm,
        Vec3::new(0.0, 0.3, 0.0),
        Vec3::new(0.2, 0.05, 0.05),
        c(126, 90, 56),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.98, 0.04),
        Vec3::new(0.3, 0.34, 0.035),
        c(150, 158, 172),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.8, 0.02),
        Vec3::new(0.1, 0.1, 0.05),
        c(100, 106, 120),
    );
    b.build()
}

/// Сколько чистильщиков нужно при такой глубине: 0 пока снега мало, до 5 в самые глубокие зимы.
fn want_cleaners(depth: f32) -> usize {
    if depth < 0.16 {
        0
    } else {
        (1.0 + depth / 0.3).floor().min(5.0) as usize
    }
}

/// Лучшее место для расчистки среди нескольких случайных: захламлённое, утоптанное, у построек.
fn pick_spot(rng: &mut Rng, layer: &SnowLayer, blocks: &Blockers) -> Vec2 {
    let mut best = (Vec2::ZERO, -1.0f32);
    for _ in 0..12 {
        let a = rng.f() * TAU;
        let r = 6.0 + rng.f() * (RADII[3] + 4.0);
        let p = Vec2::new(a.cos(), a.sin()) * r;
        let near_home = layer
            .zones
            .iter()
            .any(|(c, _, k)| *k > 0.5 && c.distance(p) < 7.5);
        let score = (1.0 - layer.cleared(p))
            * (0.7 + 0.8 * layer.trampled(p) + if near_home { 0.6 } else { 0.0 })
            + rng.f() * 0.15;
        if score > best.1 {
            best = (p, score);
        }
    }
    blocks.push_out(best.0, 0.7)
}

pub fn cleaners(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    s: Res<Sess>,
    hud: Res<Hud>,
    asm: Res<Assembly>,
    blocks: Res<Blockers>,
    mut layer: ResMut<SnowLayer>,
    mut rng: ResMut<Rng>,
    mut q: Query<(Entity, &mut Citizen, &Transform, Option<&mut Cleaner>), Without<Job>>,
    mut tools: Query<&mut Transform, (With<Shovel>, Without<Citizen>)>,
    busy: Query<(Entity, &Cleaner), With<Job>>,
) {
    // получил личный приказ — лопату в сторону
    for (e, cl) in &busy {
        commands.entity(cl.shovel).despawn();
        commands.entity(e).remove::<Cleaner>();
    }
    let paused = hud.screen == Screen::Play && s.speed == 0;
    let dt = if paused {
        0.0
    } else {
        time.delta_secs().min(0.1)
    };
    let need = want_cleaners(layer.depth);
    let have = q.iter().filter(|(_, _, _, c)| c.is_some()).count();
    let t = time.elapsed_secs();
    let gather = asm.until > 0.0;
    let mut recruit = need.saturating_sub(have);
    let mut cleared_here: Vec<(Vec2, f32)> = Vec::new();

    for (e, mut c, tr, cl) in q.iter_mut() {
        let here = Vec2::new(tr.translation.x, tr.translation.z);
        match cl {
            Some(mut cl) => {
                let drop = c.sick || gather || have > need.max(1) && (c.id % 7 == 0) && need < have;
                if drop {
                    commands.entity(cl.shovel).despawn();
                    commands.entity(e).remove::<Cleaner>();
                    continue;
                }
                if here.distance(cl.target) > 1.5 {
                    c.target = cl.target;
                    cl.prog = 0.0;
                    if let Ok(mut st) = tools.get_mut(cl.shovel) {
                        st.rotation = Quat::from_rotation_x(-0.5);
                    }
                    continue;
                }
                if dt == 0.0 {
                    continue;
                }
                c.target = here;
                cl.prog += dt;
                cl.puff -= dt;
                if let Ok(mut st) = tools.get_mut(cl.shovel) {
                    let sw = (cl.prog * 6.5).sin();
                    st.rotation = Quat::from_rotation_x(0.2 + 0.85 * sw);
                }
                cleared_here.push((cl.target, 0.9 * dt));
                if cl.puff <= 0.0 {
                    cl.puff = 0.4;
                    let p = Vec3::new(here.x + 0.5, tr.translation.y + 0.5, here.y + 0.4);
                    super::fire::puff(
                        &mut commands,
                        &art,
                        p,
                        Vec3::new(rng.range(-0.6, 0.6), 1.6, rng.range(-0.6, 0.6)),
                        1.1,
                        0.5,
                        1.4,
                        0.55,
                        false,
                        false,
                    );
                }
                if cl.prog > 3.4 {
                    cl.target = pick_spot(&mut rng, &layer, &blocks);
                    cl.prog = 0.0;
                }
            }
            None => {
                // набор: взрослые и подростки, не больные и не на сходе
                if recruit == 0 || c.sick || gather || !(c.age == 3 || c.age == 4) {
                    continue;
                }
                if (c.id + (t as usize / 20)) % 5 != 0 {
                    continue;
                }
                recruit -= 1;
                let h = c.h;
                let shovel = commands
                    .spawn((
                        Mesh3d(art.m.shovel.clone()),
                        MeshMaterial3d(art.solid.clone()),
                        Transform::from_xyz(0.34 * h, 0.95 * h, 0.32 * h)
                            .with_rotation(Quat::from_rotation_x(-0.5))
                            .with_scale(Vec3::splat(h)),
                        Shovel,
                    ))
                    .id();
                commands.entity(e).add_child(shovel);
                let target = pick_spot(&mut rng, &layer, &blocks);
                commands.entity(e).insert(Cleaner {
                    target,
                    prog: 0.0,
                    puff: 0.3,
                    shovel,
                });
            }
        }
    }
    for (at, amt) in cleared_here {
        layer.clear_area(at, 3.4, amt);
    }
}
