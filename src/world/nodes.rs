//! Осязаемые ресурсы леса: деревья, которые можно рубить, и выходы руды, которые можно копать.
//! Реестр нужен системе прямых приказов — раньше позиции деревьев генерировались и терялись.
//! Приказы хранят стабильный `id`, потому что `swap_remove` при уборке сдвигает индексы.
use super::geom::*;
use super::nature::terrain_h;
use super::{Art, Blockers, CLEAR_R, FOREST_R};
use crate::Rng;
use bevy::prelude::*;
use std::f32::consts::TAU;

pub struct Tree {
    pub id: u32,
    pub pos: Vec2,
    pub s: f32,
    pub wood: f64,
    pub ent: Entity,
    pub base_y: f32,
    pub base_rotation: Quat,
}

pub struct Ore {
    pub id: u32,
    pub pos: Vec2,
    pub iron: f64,
    pub ent: Entity,
}

pub struct Gatherable {
    pub id: u32,
    pub pos: Vec2,
    pub food: f64,
    pub ent: Entity,
}

#[derive(Component)]
pub struct FallingTree {
    pub life: f32,
    pub angle: f32,
    pub base_y: f32,
    pub base_rotation: Quat,
}

#[derive(Component)]
pub struct ShakingTree {
    pub phase: f32,
    pub last_active: f32,
    pub base_y: f32,
    pub base_rotation: Quat,
}

pub fn update_falling_trees(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut FallingTree)>,
    mut shaking: Query<(Entity, &mut Transform, &mut ShakingTree), Without<FallingTree>>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    for (entity, mut tr, mut shake) in &mut shaking {
        if now - shake.last_active > 0.25 {
            tr.rotation = shake.base_rotation;
            tr.translation.y = shake.base_y;
            commands.entity(entity).remove::<ShakingTree>();
            continue;
        }
        shake.phase += dt * 13.0;
        let sway = shake.phase.sin() * 0.045;
        let rattle = (shake.phase * 1.7).cos() * 0.018;
        tr.rotation =
            shake.base_rotation * Quat::from_rotation_z(sway) * Quat::from_rotation_x(rattle);
        tr.translation.y = shake.base_y + (shake.phase * 1.4).sin() * 0.055;
    }
    for (entity, mut tr, mut falling) in &mut q {
        falling.life -= dt;
        falling.angle = (falling.angle + dt * 2.2).min(1.5);
        tr.rotation = falling.base_rotation * Quat::from_rotation_z(falling.angle);
        tr.translation.y = falling.base_y - (falling.angle / 1.5) * 0.3;
        if falling.life <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Resource, Default)]
pub struct Nodes {
    pub trees: Vec<Tree>,
    pub ores: Vec<Ore>,
    pub gatherables: Vec<Gatherable>,
    next: u32,
}

impl Nodes {
    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
    pub fn tree_at(&self, id: u32) -> Option<usize> {
        self.trees.iter().position(|t| t.id == id)
    }
    pub fn ore_at(&self, id: u32) -> Option<usize> {
        self.ores.iter().position(|o| o.id == id)
    }
    pub fn gatherable_at(&self, id: u32) -> Option<usize> {
        self.gatherables.iter().position(|n| n.id == id)
    }
    /// Ближайшее стоящее дерево не дальше `max` от `from`.
    pub fn nearest_tree(&self, from: Vec2, max: f32) -> Option<u32> {
        let mut best = None;
        let mut bd = max;
        for t in self.trees.iter() {
            let d = t.pos.distance(from);
            if d < bd {
                bd = d;
                best = Some(t.id);
            }
        }
        best
    }
    /// Ближайшая жила не дальше `max` от `from`.
    pub fn nearest_ore(&self, from: Vec2, max: f32) -> Option<u32> {
        let mut best = None;
        let mut bd = max;
        for o in self.ores.iter() {
            let d = o.pos.distance(from);
            if d < bd {
                bd = d;
                best = Some(o.id);
            }
        }
        best
    }
}

/// Каждое посаженное дерево заявляется сюда из `spawn_nature`.
pub fn note_tree(
    nodes: &mut Nodes,
    pos: Vec2,
    s: f32,
    ent: Entity,
    base_y: f32,
    base_rotation: Quat,
) {
    let id = nodes.fresh();
    nodes.trees.push(Tree {
        id,
        pos,
        s,
        wood: 2.2 + s as f64 * 2.6,
        ent,
        base_y,
        base_rotation,
    });
}

pub fn note_gatherable(nodes: &mut Nodes, pos: Vec2, ent: Entity) {
    let id = nodes.fresh();
    nodes.gatherables.push(Gatherable {
        id,
        pos,
        food: 4.0,
        ent,
    });
}

pub fn gather(commands: &mut Commands, blocks: &mut Blockers, nodes: &mut Nodes, id: u32) -> f64 {
    let Some(i) = nodes.gatherable_at(id) else {
        return 0.0;
    };
    let bush = nodes.gatherables.swap_remove(i);
    commands.entity(bush.ent).despawn();
    blocks.remove_near(bush.pos, 1.2);
    bush.food
}

/// Свалить дерево: меш уходит, препятствие снимается, на пне остаётся пенёк.
pub fn fell(
    commands: &mut Commands,
    blocks: &mut Blockers,
    nodes: &mut Nodes,
    id: u32,
    art: &Art,
) -> f64 {
    let Some(i) = nodes.tree_at(id) else {
        return 0.0;
    };
    let t = nodes.trees.swap_remove(i);
    commands
        .entity(t.ent)
        .insert(FallingTree {
            life: 1.4,
            angle: 0.0,
            base_y: t.base_y,
            base_rotation: t.base_rotation,
        })
        .remove::<ShakingTree>();
    blocks.remove_near(t.pos, t.s + 0.8);
    commands.spawn((
        Mesh3d(art.m.stump.clone()),
        MeshMaterial3d(art.solid.clone()),
        Transform {
            translation: Vec3::new(t.pos.x, terrain_h(t.pos.x, t.pos.y) + t.s * 0.2, t.pos.y),
            rotation: Quat::from_rotation_y(t.pos.x * 3.1),
            scale: Vec3::new(t.s * 0.6, t.s * 0.4, t.s * 0.6),
        },
        bevy::light::NotShadowCaster,
    ));
    if t.pos.length() <= 42.0 {
        let site_y = terrain_h(t.pos.x, t.pos.y) + 0.8;
        for (dx, dz) in [(-2.6f32, -2.2f32), (2.6, -2.2), (-2.6, 2.2), (2.6, 2.2)] {
            commands.spawn((
                Mesh3d(art.m.pip.clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform::from_xyz(t.pos.x + dx, site_y - 0.25, t.pos.y + dz)
                    .with_scale(Vec3::new(0.14, 1.8, 0.14)),
                bevy::light::NotShadowCaster,
            ));
        }
        for z in [-2.2f32, 2.2] {
            commands.spawn((
                Mesh3d(art.m.box_m.clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform::from_xyz(t.pos.x, site_y + 0.85, t.pos.y + z)
                    .with_scale(Vec3::new(5.4, 0.12, 0.12)),
                bevy::light::NotShadowCaster,
            ));
        }
    }
    t.wood
}

/// Выбрать руду: истощённая жила исчезает вместе с препятствием.
pub fn dig(
    commands: &mut Commands,
    blocks: &mut Blockers,
    nodes: &mut Nodes,
    id: u32,
    amount: f64,
) -> bool {
    let Some(i) = nodes.ore_at(id) else {
        return true;
    };
    nodes.ores[i].iron -= amount;
    if nodes.ores[i].iron > 0.0 {
        return false;
    }
    let o = nodes.ores.swap_remove(i);
    commands.entity(o.ent).despawn();
    blocks.remove_near(o.pos, 3.2);
    true
}

/// Каменные выходы с медистой прожилкой в дальней чаще.
pub fn spawn_ores(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    art: &Art,
    blocks: &mut Blockers,
    rng: &mut Rng,
    nodes: &mut Nodes,
) {
    let rock = meshes.get(&art.m.rock).expect("rock mesh").clone();
    let pip = meshes.get(&art.m.pip).expect("pip mesh").clone();
    let lump = {
        let mut b = MeshBuf::new();
        let stone = Color::srgb_u8(96, 104, 122);
        let dark = Color::srgb_u8(64, 70, 86);
        let vein = Color::srgb_u8(186, 138, 86);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.4;
            let s = 1.5 - k as f32 * 0.34;
            b.rot(
                &rock,
                Vec3::new(a.cos() * 1.1, s * 0.5, a.sin() * 1.1),
                Vec3::new(s * 1.6, s * 1.3, s * 1.6),
                Quat::from_euler(
                    EulerRot::YXZ,
                    a,
                    rng.range(-0.2, 0.2),
                    rng.range(-0.15, 0.15),
                ),
                if k == 0 { stone } else { dark },
            );
        }
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0 + 0.9;
            b.rot(
                &pip,
                Vec3::new(
                    a.cos() * 1.05,
                    0.5 + (k as f32 * 0.37).fract() * 0.9,
                    a.sin() * 1.05,
                ),
                Vec3::splat(0.6),
                Quat::from_rotation_y(a),
                vein,
            );
        }
        meshes.add(b.build())
    };

    let mut scatter = Scatter::new(30.0, 24.0);
    let mut placed = 0usize;
    for _ in 0..4000 {
        if placed >= 22 {
            break;
        }
        let a = rng.f() * TAU;
        let r = CLEAR_R + 26.0 + (FOREST_R - CLEAR_R - 52.0) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = rng.range(0.85, 1.45);
        blocks.push(p, 2.2 * s);
        let e = commands
            .spawn((
                Mesh3d(lump.clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform {
                    translation: Vec3::new(p.x, terrain_h(p.x, p.y) - 0.3, p.y),
                    rotation: Quat::from_rotation_y(rng.f() * TAU),
                    scale: Vec3::splat(s),
                },
            ))
            .id();
        let id = nodes.fresh();
        nodes.ores.push(Ore {
            id,
            pos: p,
            iron: 14.0 + s as f64 * 18.0,
            ent: e,
        });
    }
}
