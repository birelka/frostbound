use super::geom::*;
use super::nature::terrain_h;
use crate::Sess;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use frostbound::sim;

const MAX_UNDEAD: usize = 12;

#[derive(Component)]
pub struct Undead {
    index: usize,
    phase: f32,
    kind: u8,
}

fn undead_mesh(kind: u8) -> Mesh {
    let capsule = capsule_mesh();
    let sphere = sphere_mesh(12);
    let box_m = box_mesh();
    let mut b = MeshBuf::new();
    let (flesh, dark_flesh, cloth, rag) = match kind {
        1 => (c(96, 104, 78), c(48, 58, 46), c(62, 38, 36), c(94, 68, 48)),
        2 => (c(74, 82, 66), c(34, 42, 38), c(36, 39, 44), c(54, 48, 52)),
        3 => (c(122, 76, 72), c(42, 35, 38), c(54, 43, 48), c(96, 55, 48)),
        _ => (c(62, 78, 64), c(42, 52, 48), c(48, 45, 50), c(78, 54, 48)),
    };
    let body_scale = if kind == 3 {
        1.58
    } else if kind == 2 {
        1.18
    } else if kind == 1 {
        0.86
    } else {
        1.0
    };
    let leg_scale = if kind == 3 {
        1.5
    } else if kind == 2 {
        1.12
    } else {
        1.0
    };

    b.sized(
        &capsule,
        Vec3::new(0.0, 1.05 * body_scale, 0.0),
        Vec3::new(0.66 * body_scale, 0.96 * body_scale, 0.44 * body_scale),
        cloth,
    );
    b.sized(
        &sphere,
        Vec3::new(0.0, 1.94 * body_scale, 0.0),
        Vec3::splat(
            (if kind == 3 {
                1.0
            } else if kind == 2 {
                0.82
            } else {
                0.72
            }) * body_scale,
        ),
        flesh,
    );
    b.sized(
        &sphere,
        Vec3::new(0.0, 0.83 * body_scale, -0.02),
        Vec3::new(0.68 * body_scale, 0.16 * body_scale, 0.48 * body_scale),
        rag,
    );
    b.sized(
        &box_m,
        Vec3::new(0.0, 1.96 * body_scale, -0.62 * body_scale),
        Vec3::new(0.5 * body_scale, 0.18 * body_scale, 0.16),
        dark_flesh,
    );
    for side in [-1.0, 1.0] {
        b.sized(
            &sphere,
            Vec3::new(
                side * 0.24 * body_scale,
                1.98 * body_scale,
                -0.61 * body_scale,
            ),
            Vec3::splat(0.08 * body_scale),
            c(190, 42, 34),
        );
    }
    for side in [-1.0, 1.0] {
        b.rot(
            &capsule,
            Vec3::new(
                side * (0.43 + if kind == 2 { 0.12 } else { 0.0 }) * body_scale,
                1.25 * body_scale,
                0.0,
            ),
            Vec3::new(
                0.22 * body_scale,
                (if kind == 1 { 0.92 } else { 0.76 }) * body_scale,
                0.22 * body_scale,
            ),
            Quat::from_rotation_z(-side * if kind == 1 { 0.58 } else { 0.32 }),
            flesh,
        );
        b.sized(
            &capsule,
            Vec3::new(side * 0.19 * leg_scale, 0.34 * leg_scale, 0.0),
            Vec3::new(0.24 * leg_scale, 0.66 * leg_scale, 0.25 * leg_scale),
            dark_flesh,
        );
        b.sized(
            &sphere,
            Vec3::new(
                side * 0.15 * body_scale,
                2.0 * body_scale,
                -0.28 * body_scale,
            ),
            Vec3::splat(0.085 * body_scale),
            c(164, 54, 40),
        );
    }
    b.build()
}

pub fn update_undead(
    mut commands: Commands,
    sess: Res<Sess>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut entities: Query<(
        Entity,
        &mut Undead,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
    )>,
    mut meshes_local: Local<Option<[Handle<Mesh>; 4]>>,
    mut material_local: Local<Option<Handle<StandardMaterial>>>,
) {
    let game = &sess.game;
    let count = game.undead.min(MAX_UNDEAD as u32) as usize;
    if count == 0 {
        for (_, _, _, mut visibility, _) in &mut entities {
            *visibility = Visibility::Hidden;
        }
        return;
    }

    let handles = meshes_local.get_or_insert_with(|| {
        [
            meshes.add(undead_mesh(0)),
            meshes.add(undead_mesh(1)),
            meshes.add(undead_mesh(2)),
            meshes.add(undead_mesh(3)),
        ]
    });
    let undead_material = material_local.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            unlit: true,
            ..default()
        })
    });
    let mut present = [false; MAX_UNDEAD];
    for (_, undead, _, _, _) in &mut entities {
        if undead.index < MAX_UNDEAD {
            present[undead.index] = true;
        }
    }
    for (index, exists) in present.iter().enumerate().take(count) {
        if !exists {
            let kind = if game.undead_boss_active() && index == 0 {
                3
            } else {
                (index % 3) as u8
            };
            commands.spawn((
                Mesh3d(handles[kind as usize].clone()),
                MeshMaterial3d(undead_material.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                NotShadowCaster,
                Undead {
                    index,
                    phase: index as f32 * 0.71,
                    kind,
                },
            ));
        }
    }

    let progress = game.undead_progress.clamp(0.0, 1.35) as f32;
    let fire_target = game
        .fires
        .iter()
        .position(|lit| *lit)
        .map(super::fire_slot_pos)
        .unwrap_or(Vec2::ZERO);
    for (_, mut undead, mut transform, mut visibility, mut mesh) in &mut entities {
        if undead.index >= count {
            *visibility = Visibility::Hidden;
            continue;
        }
        let boss = game.undead_boss_active() && undead.index == 0;
        let kind = if boss { 3 } else { (undead.index % 3) as u8 };
        if undead.kind != kind {
            undead.kind = kind;
            mesh.0 = handles[kind as usize].clone();
        }
        let site = if undead.index % 2 == 0 {
            sim::MAIN_MINE
        } else {
            sim::MAIN_CAVE
        };
        let source = Vec2::new(sim::LOCS[site].angle.cos(), sim::LOCS[site].angle.sin()) * 132.0;
        let offset = Vec2::new(
            (undead.index as f32 * 2.399).cos(),
            (undead.index as f32 * 2.399).sin(),
        ) * (1.0 + (undead.index % 3) as f32 * 0.8);
        let arrival = (progress - undead.index as f32 * 0.018).clamp(0.0, 1.0);
        let target = fire_target + offset;
        let p = source.lerp(target, arrival);
        let (x, z) = (p.x, p.y);
        let position = Vec3::new(x, terrain_h(x, z) + 0.05, z);
        transform.translation = position;
        let speed = if undead.kind == 1 {
            4.8
        } else if undead.kind == 2 {
            1.8
        } else {
            2.8
        };
        let gait = (time.elapsed_secs() * speed + undead.phase).sin();
        let base_scale = match undead.kind {
            1 => 0.88,
            2 => 1.16,
            3 => 1.04,
            _ => 0.98,
        };
        transform.translation.y += gait.abs() * if undead.kind == 1 { 0.08 } else { 0.035 };
        transform.scale = Vec3::splat(base_scale + (undead.index % 3) as f32 * 0.025);
        transform.rotation = Transform::from_translation(position)
            .looking_at(Vec3::ZERO, Vec3::Y)
            .rotation
            * Quat::from_rotation_z(gait * if undead.kind == 1 { 0.075 } else { 0.035 });
        *visibility = Visibility::Visible;
    }
}
