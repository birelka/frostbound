//! Визуальный слой 3D: мир, лес, город, огонь, жители и погода.
pub mod border;
pub mod chores;
pub mod eggs;
pub mod fauna;
pub mod fire;
pub mod folk;
pub mod geom;
pub mod insects;
pub mod interior;
pub mod layer;
pub mod locations;
pub mod nature;
pub mod nodes;
pub mod town;
pub mod undead;

pub use border::{update_mist, update_walls};
pub use eggs::update_eggs;
pub use fauna::animals;
pub use fire::{emit, particles, update_fire, update_fire_slots};
pub use folk::{Assembly, assemblies, citizens};
pub use insects::insects;
pub use layer::{cleaners, footprints, snow_layer};
pub use nature::{billboards, sky_light, snow, window_lights};
pub use town::{
    house_life, obstacles, reconcile, sync_buildings, update_alerts, update_levels, update_peer,
    update_pips, update_plots, update_tents,
};
pub use undead::update_undead;

use crate::Rng;
use bevy::prelude::*;
use fire::smoke_palette;
use folk::leg_mesh;
use geom::*;
use nature::{ground_mesh, spawn_nature, spawn_sky, spawn_snow};
use town::{building_mesh, plot_palette, spawn_plots, spawn_tents, tent_mesh};

/// Радиусы колец застройки в метрах.
pub const RADII: [f32; 4] = [12.0, 20.5, 29.0, 37.5];
pub const N_PLOTS: usize = 48;
pub const PLOT_R: f32 = 4.2;
pub const CLEAR_R: f32 = 46.0;
pub const FOREST_R: f32 = 235.0;

const GENERATOR_WARM_RADIUS: f32 = 15.0;
const CAMPFIRE_WARM_RADIUS: f32 = 10.5;
const FIRE_SLOT_WARM_RADIUS: f32 = 14.5;

pub fn campfire_pos(i: usize) -> Vec2 {
    let a = std::f32::consts::TAU * i as f32 / 3.0 + 0.9;
    Vec2::new(a.cos(), a.sin()) * 16.5
}

pub fn fire_slot_pos(i: usize) -> Vec2 {
    let a = std::f32::consts::TAU * i as f32 / frostbound::sim::FIRE_SLOTS as f32 + 0.39;
    Vec2::new(a.cos(), a.sin()) * 24.75
}

pub fn warm_at(g: &frostbound::sim::Game, pos: Vec2) -> bool {
    (g.fuel_ok
        && g.heat > 0
        && pos.length_squared() <= GENERATOR_WARM_RADIUS * GENERATOR_WARM_RADIUS)
        || (0..3).any(|i| {
            pos.distance_squared(campfire_pos(i)) <= CAMPFIRE_WARM_RADIUS * CAMPFIRE_WARM_RADIUS
        })
        || g.fires.iter().enumerate().any(|(i, lit)| {
            *lit && pos.distance_squared(fire_slot_pos(i))
                <= FIRE_SLOT_WARM_RADIUS * FIRE_SLOT_WARM_RADIUS
        })
}

pub fn plot_warm(g: &frostbound::sim::Game, i: usize) -> bool {
    i < N_PLOTS && warm_at(g, plot_pos(i))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    B(usize),
    Chapel,
    Store,
    Barn,
}
pub fn kind_name(k: Kind) -> &'static str {
    let name = match k {
        Kind::B(b) => frostbound::sim::BLD[b],
        Kind::Chapel => "Часовня",
        Kind::Store => "Склад",
        Kind::Barn => "Амбар",
    };
    frostbound::i18n::tr(name)
}
pub fn kind_cost(g: &frostbound::sim::Game, k: Kind) -> (f64, f64) {
    match k {
        Kind::B(b) => g.build_cost(b),
        Kind::Chapel => g.chapel_cost(),
        Kind::Store => g.store_cost(),
        Kind::Barn => g.barn_cost(),
    }
}
pub fn kind_rgb(k: Kind) -> [u8; 3] {
    match k {
        Kind::B(0) => [110, 115, 135],
        Kind::B(1) => [180, 130, 85],
        Kind::B(2) => [165, 110, 75],
        Kind::B(3) => [90, 200, 120],
        Kind::B(4) => [90, 115, 165],
        Kind::B(_) => [230, 235, 240],
        Kind::Chapel => [240, 215, 130],
        Kind::Store => [128, 150, 176],
        Kind::Barn => [198, 108, 78],
    }
}

pub fn plot_ring(i: usize) -> usize {
    let mut s = 0;
    for r in 0..4 {
        s += frostbound::sim::RINGS[r].0;
        if i < s {
            return r;
        }
    }
    3
}
pub fn plot_pos(i: usize) -> Vec2 {
    let r = plot_ring(i);
    let start: usize = frostbound::sim::RINGS[..r].iter().map(|x| x.0).sum();
    let a = std::f32::consts::TAU * (i - start) as f32 / frostbound::sim::RINGS[r].0 as f32
        + r as f32 * 0.45
        + 0.3;
    Vec2::new(a.cos(), a.sin()) * RADII[r]
}
pub fn ring_unlocked(g: &frostbound::sim::Game, ring: usize) -> bool {
    g.insul >= frostbound::sim::RINGS[ring].1 || g.camps >= ring as u32
}

pub fn kind_code(k: Kind) -> usize {
    match k {
        Kind::B(b) => b,
        Kind::Chapel => 6,
        Kind::Store => 7,
        Kind::Barn => 8,
    }
}
pub fn kind_from_code(c: usize) -> Option<Kind> {
    match c {
        0..=5 => Some(Kind::B(c)),
        6 => Some(Kind::Chapel),
        7 => Some(Kind::Store),
        8 => Some(Kind::Barn),
        _ => None,
    }
}
/// Построить здание на участке (общая логика для локального клика и команды по сети).
pub fn try_place(g: &mut frostbound::sim::Game, plots: &mut Plots, kind: Kind, i: usize) -> bool {
    if i >= N_PLOTS
        || plots.slots[i].is_some()
        || !ring_unlocked(g, plot_ring(i))
        || !plot_warm(g, i)
    {
        return false;
    }
    let code = kind_code(kind);
    let before = g.construction.len();
    g.apply(frostbound::sim::Cmd::BuildAt(code, i));
    if g.construction.len() != before {
        plots.slots[i] = Some(kind);
        true
    } else {
        false
    }
}

#[derive(Resource)]
pub struct Plots {
    pub slots: Vec<Option<Kind>>,
    shown: Vec<Option<Kind>>,
    ents: Vec<Option<Entity>>,
}
impl Plots {
    pub fn new() -> Self {
        Plots {
            slots: vec![None; N_PLOTS],
            shown: vec![None; N_PLOTS],
            ents: vec![None; N_PLOTS],
        }
    }
    /// Раскладка участков одной строкой: '.' — пусто, 0..5 — здание, 6 — часовня, 7 — склад, 8 — амбар.
    pub fn encode(&self) -> String {
        self.slots
            .iter()
            .map(|s| {
                s.map(|k| char::from(b'0' + kind_code(k) as u8))
                    .unwrap_or('.')
            })
            .collect()
    }
    pub fn decode(&mut self, s: &str) {
        for (i, ch) in s.chars().enumerate().take(N_PLOTS) {
            self.slots[i] = ch.to_digit(10).and_then(|d| kind_from_code(d as usize));
        }
    }
    pub fn reset(&mut self) {
        self.slots = Plots::new().slots;
    }
    pub fn count(&self, k: Kind) -> usize {
        self.slots.iter().filter(|s| **s == Some(k)).count()
    }
    pub fn first_free(&self, g: &frostbound::sim::Game) -> Option<usize> {
        (0..N_PLOTS)
            .find(|&i| self.slots[i].is_none() && ring_unlocked(g, plot_ring(i)) && plot_warm(g, i))
    }
}

/// Круглые препятствия для обхода: здания, костры, деревья, камни.
/// Статика (лес, камни, кострища) кладётся один раз; постройки пересобираются при изменении застройки.
#[derive(Resource, Default)]
pub struct Blockers {
    cell: f32,
    map: std::collections::HashMap<(i32, i32), Vec<(Vec2, f32)>>,
    statics: Vec<(Vec2, f32)>,
    dyns: Vec<(Vec2, f32)>,
}
impl Blockers {
    /// Неподвижное препятствие: дерево, камень, кострище.
    pub fn push(&mut self, p: Vec2, r: f32) {
        self.statics.push((p, r));
        self.add(p, r);
    }
    /// Живые препятствия (участки застройки). Пересборка сетки — только когда раскладка поменялась.
    pub fn set_dynamic(&mut self, d: Vec<(Vec2, f32)>) {
        self.dyns = d;
        self.rebuild();
    }
    /// Снять неподвижное препятствие (срубленное дерево, выбранная руда) и пересобрать сетку.
    pub fn remove_near(&mut self, p: Vec2, r: f32) {
        let before = self.statics.len();
        self.statics
            .retain(|(q, _)| *q != p && q.distance(p) > r * 0.5);
        if self.statics.len() != before {
            self.rebuild();
        }
    }
    pub fn rebuild(&mut self) {
        self.map.clear();
        self.cell = 0.0;
        let all: Vec<(Vec2, f32)> = self
            .statics
            .iter()
            .chain(self.dyns.iter())
            .copied()
            .collect();
        for (p, r) in all {
            self.add(p, r);
        }
    }
    pub fn add(&mut self, p: Vec2, r: f32) {
        let cell = 9.0;
        if self.cell == 0.0 {
            self.cell = cell;
        }
        self.map
            .entry(((p.x / cell).floor() as i32, (p.y / cell).floor() as i32))
            .or_default()
            .push((p, r));
    }
    /// Все круги, чьи центры попали в окрестность точки `p`.
    pub fn near(&self, p: Vec2, reach: f32) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        let cell = self.cell.max(1.0);
        let (cx, cy) = ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);
        let span = (reach / cell).ceil() as i32;
        (cx - span..=cx + span).flat_map(move |ix| {
            (cy - span..=cy + span).flat_map(move |iy| {
                self.map
                    .get(&(ix, iy))
                    .into_iter()
                    .flat_map(|v| v.iter().copied())
            })
        })
    }
    /// Точка, в которую стоит идти из `p` к `to`, огибая круги телом радиуса `rad`.
    pub fn avoid(&self, p: Vec2, to: Vec2, rad: f32) -> Vec2 {
        let d = to - p;
        let len = d.length();
        if len < 0.05 {
            return to;
        }
        let dir = d / len;
        let nrm = Vec2::new(-dir.y, dir.x);
        let mut off = 0.0f32;
        for (c, r) in self.near(p, len + 6.0 + rad) {
            let rel = c - p;
            let along = rel.dot(dir);
            if along <= 0.0 || along >= len {
                continue;
            }
            let side = rel.dot(nrm);
            let want = r + rad + 0.4;
            if side.abs() < want {
                let push = if side >= 0.0 {
                    -(want - side)
                } else {
                    want - side
                };
                off = if push.abs() > off.abs() { push } else { off };
            }
        }
        to + nrm * off
    }
    /// Выталкивание из пересечения: куда сдвинуть точку, чтобы выйти из ближайшего круга.
    pub fn push_out(&self, p: Vec2, rad: f32) -> Vec2 {
        let mut out = p;
        for _ in 0..3 {
            let mut hit = None;
            for (c, r) in self.near(p, 6.0 + rad) {
                let d = out - c;
                let need = r + rad;
                let l = d.length();
                if l < need {
                    let pen = need - l;
                    let v = if l < 1e-4 { Vec2::X } else { d / l };
                    hit = Some(hit.map_or(v * pen, |o: Vec2| o + v * pen));
                }
            }

            match hit {
                Some(v) => out += v,
                None => break,
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_sites_require_reachable_heat() {
        let mut game = frostbound::sim::Game::new();
        assert!(
            plot_warm(&game, 0),
            "inner plots are within the campfire ring"
        );
        assert!(!plot_warm(&game, N_PLOTS - 1), "outer plots start cold");

        let mut plots = Plots::new();
        assert!(try_place(&mut game, &mut plots, Kind::B(0), 0));
        assert!(!try_place(&mut game, &mut plots, Kind::B(0), N_PLOTS - 1));
        assert_eq!(plots.first_free(&game), Some(1));

        game.fires[0] = true;
        assert!(warm_at(&game, fire_slot_pos(0)));
        game.fires[0] = false;

        game.fuel_ok = true;
        game.heat = 1;
        assert!(warm_at(&game, Vec2::ZERO));
        assert!(!plot_warm(&game, N_PLOTS - 1));
    }
}

pub struct Meshes {
    pub box_m: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub quad: Handle<Mesh>,
    pub disc: Handle<Mesh>,
    pub ring: Handle<Mesh>,
    pub flame: Handle<Mesh>,
    pub pip: Handle<Mesh>,
    pub rock: Handle<Mesh>,
    pub frost: Handle<Mesh>,
    pub leg: Handle<Mesh>,
    /// Кострище одним мешем: [генератор, малый костёр].
    pub fire_bed: [Handle<Mesh>; 2],
    pub stump: Handle<Mesh>,
    pub building: Vec<Handle<Mesh>>,
    pub interior: Vec<Handle<Mesh>>,
    pub gear: Vec<Handle<Mesh>>,
    pub shovel: Handle<Mesh>,
    pub tent: Handle<Mesh>,
    pub person: Vec<Handle<Mesh>>,
}

#[derive(Resource)]
pub struct Art {
    pub solid: Handle<StandardMaterial>,
    pub snow_drift: Handle<StandardMaterial>,
    pub flake: Handle<StandardMaterial>,
    /// Мягкие клубы мглы у подножия гор: цвет и плотность каждый кадр идут из тумана камеры.
    pub mist: Handle<StandardMaterial>,
    pub glass: Handle<StandardMaterial>,
    pub window: Handle<StandardMaterial>,
    pub window_off: Handle<StandardMaterial>,
    pub shell_xray: Handle<StandardMaterial>,
    pub layer: Handle<StandardMaterial>,
    pub print: Handle<StandardMaterial>,
    pub alert: Handle<StandardMaterial>,
    pub ember: Handle<StandardMaterial>,
    pub flame: Handle<StandardMaterial>,
    pub flame_core: Handle<StandardMaterial>,
    pub spark: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    pub glow_ring: Handle<StandardMaterial>,
    pub ghost_ok: Handle<StandardMaterial>,
    pub ghost_bad: Handle<StandardMaterial>,
    /// Кольца чужих курсоров — по цвету на каждый слот локальной игры.
    pub peer: [Handle<StandardMaterial>; crate::net::SLOTS],
    pub frost: Handle<StandardMaterial>,
    pub smoke: Vec<Handle<StandardMaterial>>,
    pub dark: Vec<Handle<StandardMaterial>>,
    pub plot: town::PlotPalette,
    pub m: Meshes,
}

fn unlit_blend(
    materials: &mut Assets<StandardMaterial>,
    col: Color,
    emissive: LinearRgba,
    add: bool,
    tex: Option<Handle<Image>>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: col,
        base_color_texture: tex,
        emissive,
        unlit: true,
        alpha_mode: if add {
            AlphaMode::Add
        } else {
            AlphaMode::Blend
        },
        cull_mode: None,
        double_sided: true,
        ..default()
    })
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<Rng>,
) {
    let box_raw = box_mesh();
    let sphere_raw = sphere_mesh(18);
    let ico_raw = ico_mesh(1);
    let cone_raw = cone_mesh(12);
    let cyl_raw = cyl_mesh(14);
    let quad_raw = quad_mesh();
    let disc_raw = disc_uv_mesh(48);
    let ring_raw = ring_mesh(0.955, 1.0, 72);
    let flame_raw = cone_mesh(10);
    let pip_raw = sphere_mesh(10);
    let frost_raw = capsule_mesh();
    let leg_raw = leg_mesh(&box_raw);

    let mut building_raw = Vec::new();
    for k in 0..9 {
        let kind = kind_from_code(k).unwrap_or(Kind::B(0));
        for level in 1..=5 {
            building_raw.push(building_mesh(
                kind, level, &box_raw, &cone_raw, &cyl_raw, &ico_raw,
            ));
        }
    }
    let mut interior_raw = Vec::new();
    for k in 0..9 {
        let kind = kind_from_code(k).unwrap_or(Kind::B(0));
        for level in 1..=5 {
            interior_raw.push(interior::interior_mesh(
                kind, level, &box_raw, &cyl_raw, &ico_raw,
            ));
        }
    }
    let shovel_raw = layer::shovel_mesh(&box_raw);
    let gear_raw: Vec<Mesh> = (2..=5)
        .map(|lv| town::gear_mesh(lv, &box_raw, &cyl_raw))
        .collect();
    let tent_raw = tent_mesh(&box_raw, &cone_raw);
    let person_raw = folk::person_mesh_list(&box_raw, &sphere_raw, &frost_raw, &cyl_raw);
    let fire_big_raw = fire::fire_bed_mesh(8, 16, &cyl_raw, &ico_raw);
    let fire_small_raw = fire::fire_bed_mesh(5, 9, &cyl_raw, &ico_raw);
    let stump_raw = nature::stump_mesh(&cyl_raw, &disc_raw, &box_raw, &ico_raw);

    let box_m = meshes.add(box_raw);
    let cyl = meshes.add(cyl_raw);
    let quad = meshes.add(quad_raw);
    let disc = meshes.add(disc_raw);
    let ring = meshes.add(ring_raw);
    let flame = meshes.add(flame_raw);
    let pip = meshes.add(pip_raw);
    let rock = meshes.add(ico_mesh(1));
    let frost = meshes.add(frost_raw);
    let leg = meshes.add(leg_raw);
    let fire_bed = [meshes.add(fire_big_raw), meshes.add(fire_small_raw)];
    let stump = meshes.add(stump_raw);
    let building: Vec<Handle<Mesh>> = building_raw.into_iter().map(|m| meshes.add(m)).collect();
    let tent = meshes.add(tent_raw);
    let interior: Vec<Handle<Mesh>> = interior_raw.into_iter().map(|m| meshes.add(m)).collect();
    let shovel = meshes.add(shovel_raw);
    let gear: Vec<Handle<Mesh>> = gear_raw.into_iter().map(|m| meshes.add(m)).collect();
    let person: Vec<Handle<Mesh>> = person_raw.into_iter().map(|m| meshes.add(m)).collect();

    let solid = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.88,
        metallic: 0.0,
        reflectance: 0.26,
        ..default()
    });
    let snow_drift = materials.add(StandardMaterial {
        base_color: c(232, 241, 252),
        perceptual_roughness: 0.8,
        reflectance: 0.3,
        ..default()
    });
    let soft_tex = images.add(soft_texture());
    let soft_add = images.add(soft_add_texture());
    // мгла у гор: мягкие клубы поверх дальнего плана; цвет и альфу каждый кадр ставит border::update_mist
    let mist_m = materials.add(StandardMaterial {
        base_color: ca(206, 220, 240, 0.16),
        base_color_texture: Some(soft_tex.clone()),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });
    let flake = unlit_blend(
        &mut materials,
        ca(255, 255, 255, 0.8),
        LinearRgba::rgb(0.35, 0.4, 0.5),
        false,
        Some(soft_tex.clone()),
    );
    let glass = materials.add(StandardMaterial {
        base_color: ca(150, 232, 182, 0.34),
        emissive: LinearRgba::rgb(0.1, 0.36, 0.18),
        perceptual_roughness: 0.12,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let window = materials.add(StandardMaterial {
        base_color: c(58, 42, 24),
        emissive: LinearRgba::rgb(1.9, 1.1, 0.4),
        ..default()
    });
    let window_off = materials.add(StandardMaterial {
        base_color: c(34, 38, 48),
        emissive: LinearRgba::rgb(0.02, 0.03, 0.05),
        perceptual_roughness: 0.3,
        ..default()
    });
    // оболочка дома в режиме «разреза»: почти прозрачная, чтобы был виден интерьер
    let shell_xray = materials.add(StandardMaterial {
        base_color: ca(255, 255, 255, 0.17),
        perceptual_roughness: 0.85,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let print = unlit_blend(
        &mut materials,
        ca(52, 66, 96, 0.42),
        LinearRgba::BLACK,
        false,
        None,
    );
    let alert = materials.add(StandardMaterial {
        base_color: c(58, 16, 14),
        emissive: LinearRgba::rgb(1.4, 0.22, 0.15),
        ..default()
    });
    let ember = materials.add(StandardMaterial {
        base_color: c(40, 18, 10),
        emissive: LinearRgba::rgb(1.15, 0.4, 0.09),
        perceptual_roughness: 0.9,
        ..default()
    });
    let flame_m = unlit_blend(
        &mut materials,
        ca(255, 118, 26, 0.62),
        LinearRgba::rgb(1.05, 0.36, 0.07),
        true,
        None,
    );
    let flame_core = unlit_blend(
        &mut materials,
        ca(255, 226, 150, 0.7),
        LinearRgba::rgb(1.9, 1.15, 0.4),
        true,
        None,
    );
    let spark = unlit_blend(
        &mut materials,
        ca(255, 206, 120, 1.0),
        LinearRgba::rgb(2.2, 1.1, 0.28),
        true,
        Some(soft_add.clone()),
    );
    let glow = unlit_blend(
        &mut materials,
        ca(255, 150, 62, 1.0),
        LinearRgba::BLACK,
        true,
        Some(soft_add.clone()),
    );
    let glow_ring = unlit_blend(
        &mut materials,
        ca(255, 198, 120, 1.0),
        LinearRgba::BLACK,
        true,
        None,
    );
    let ghost_ok = unlit_blend(
        &mut materials,
        ca(120, 232, 152, 0.42),
        LinearRgba::rgb(0.1, 0.3, 0.14),
        false,
        None,
    );
    let ghost_bad = unlit_blend(
        &mut materials,
        ca(236, 82, 66, 0.42),
        LinearRgba::rgb(0.3, 0.05, 0.03),
        false,
        None,
    );
    // цвета колец по слотам: 0 — хост, дальше гости
    let peer = [
        unlit_blend(
            &mut materials,
            ca(255, 196, 92, 0.72),
            LinearRgba::rgb(0.42, 0.3, 0.1),
            false,
            None,
        ),
        unlit_blend(
            &mut materials,
            ca(120, 232, 152, 0.72),
            LinearRgba::rgb(0.1, 0.34, 0.16),
            false,
            None,
        ),
        unlit_blend(
            &mut materials,
            ca(108, 208, 255, 0.72),
            LinearRgba::rgb(0.1, 0.26, 0.38),
            false,
            None,
        ),
        unlit_blend(
            &mut materials,
            ca(214, 138, 255, 0.72),
            LinearRgba::rgb(0.3, 0.14, 0.4),
            false,
            None,
        ),
    ];
    let frost_m = materials.add(StandardMaterial {
        base_color: ca(172, 212, 255, 0.3),
        perceptual_roughness: 0.25,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let (smoke, dark) = smoke_palette(&mut materials, Some(soft_tex.clone()));
    let plot = plot_palette(&mut materials, Some(soft_tex));

    let snow_tex = images.add(snow_texture());
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(snow_tex.clone()),
        perceptual_roughness: 0.66,
        metallic: 0.0,
        reflectance: 0.5,
        ..default()
    });
    let layer_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(snow_tex.clone()),
        perceptual_roughness: 0.62,
        metallic: 0.0,
        reflectance: 0.5,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(ground_mesh())),
        MeshMaterial3d(ground_mat),
        Transform::IDENTITY,
    ));

    let art = Art {
        solid,
        snow_drift,
        flake,
        mist: mist_m,
        glass,
        window,
        window_off,
        shell_xray,
        layer: layer_mat,
        print,
        alert,
        ember,
        flame: flame_m,
        flame_core,
        spark,
        glow,
        glow_ring,
        ghost_ok,
        ghost_bad,
        peer,
        frost: frost_m,
        smoke,
        dark,
        plot,
        m: Meshes {
            box_m,
            cyl,
            quad,
            disc,
            ring,
            flame,
            pip,
            rock,
            frost,
            leg,
            fire_bed,
            stump,
            building,
            interior,
            gear,
            shovel,
            tent,
            person,
        },
    };

    let mut blocks = Blockers::default();
    let mut world_nodes = nodes::Nodes::default();
    spawn_sky(&mut commands, &mut meshes, &mut materials, &mut rng);
    spawn_nature(
        &mut commands,
        &mut meshes,
        &art,
        &mut rng,
        &mut blocks,
        Some(&mut world_nodes),
    );
    spawn_snow(&mut commands, &mut meshes, &art, &mut rng);
    fire::spawn_fire(&mut commands, &art, &mut meshes, &mut blocks, &mut rng);
    fire::spawn_fire_slots(&mut commands, &art, &mut rng);
    nodes::spawn_ores(
        &mut commands,
        &mut meshes,
        &art,
        &mut blocks,
        &mut rng,
        &mut world_nodes,
    );
    fauna::spawn_fauna(&mut commands, &mut meshes, &art, &mut rng);
    insects::spawn_insects(&mut commands, &mut meshes, &art, &mut rng);
    border::spawn_border(&mut commands, &mut meshes, &art, &mut rng);
    commands.insert_resource(blocks);
    commands.insert_resource(world_nodes);
    commands.init_resource::<chores::Sel>();
    commands.init_resource::<Assembly>();
    border::spawn_walls(&mut commands, &mut meshes, &art, &mut rng);
    eggs::spawn_eggs(&mut commands, &mut meshes, &art, &mut rng);
    locations::spawn(&mut commands, &mut meshes, &art);
    let snow_layer = layer::SnowLayer::new(&mut commands, &mut meshes, &art);
    commands.insert_resource(snow_layer);
    chores::spawn_marker(&mut commands, &art);
    chores::spawn_target_marker(&mut commands, &art);
    spawn_plots(&mut commands, &art);
    spawn_tents(&mut commands, &art);

    commands.spawn((
        DirectionalLight {
            color: c(214, 228, 255),
            illuminance: 1500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(40.0, 80.0, -40.0).looking_at(Vec3::ZERO, Vec3::Y),
        nature::Sun,
        bevy::light::Cascades::default(),
        bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.5,
            first_cascade_far_bound: 18.0,
            maximum_distance: 220.0,
            ..default()
        }
        .build(),
    ));

    commands.insert_resource(art);
}
