use super::Art;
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
        _ => (c(62, 78, 64), c(42, 52, 48), c(48, 45, 50), c(78, 54, 48)),
    };
    let body_scale = if kind == 2 {
        1.18
    } else if kind == 1 {
        0.86
    } else {
        1.0
    };
    let leg_scale = if kind == 2 { 1.12 } else { 1.0 };

    b.sized(
        &capsule,
        Vec3::new(0.0, 1.05 * body_scale, 0.0),
        Vec3::new(0.66 * body_scale, 0.96 * body_scale, 0.44 * body_scale),
        cloth,
    );
    b.sized(
        &sphere,
        Vec3::new(0.0, 1.94 * body_scale, 0.0),
        Vec3::splat((if kind == 2 { 0.82 } else { 0.72 }) * body_scale),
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
    art: Res<Art>,
    mut meshes: ResMut<Assets<Mesh>>,
    lights: Query<(&PointLight, &GlobalTransform), Without<Undead>>,
    mut entities: Query<(Entity, &Undead, &mut Transform, &mut Visibility)>,
    mut meshes_local: Local<Option<[Handle<Mesh>; 3]>>,
) {
    let game = &sess.game;
    let count = game.undead.min(MAX_UNDEAD as u32) as usize;
    if count == 0 {
        for (_, _, _, mut visibility) in &mut entities {
            *visibility = Visibility::Hidden;
        }
        return;
    }

    let handles = meshes_local.get_or_insert_with(|| {
        [
            meshes.add(undead_mesh(0)),
            meshes.add(undead_mesh(1)),
            meshes.add(undead_mesh(2)),
        ]
    });
    let mut present = [false; MAX_UNDEAD];
    for (_, undead, _, _) in &mut entities {
        if undead.index < MAX_UNDEAD {
            present[undead.index] = true;
        }
    }
    for (index, exists) in present.iter().enumerate().take(count) {
        if !exists {
            let kind = (index % 3) as u8;
            commands.spawn((
                Mesh3d(handles[kind as usize].clone()),
                MeshMaterial3d(art.solid.clone()),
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
    for (_, undead, mut transform, mut visibility) in &mut entities {
        if undead.index >= count {
            *visibility = Visibility::Hidden;
            continue;
        }
        let site = if undead.index % 2 == 0 {
            sim::MAIN_MINE
        } else {
            sim::MAIN_CAVE
        };
        let angle = sim::LOCS[site].angle + (undead.index as f32 * 2.399).sin() * 0.17;
        let radius = (132.0 - progress * 86.0 + (undead.index % 3) as f32 * 2.5).max(22.0);
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        let position = Vec3::new(x, terrain_h(x, z) + 0.05, z);
        let lit = lights.iter().any(|(light, light_transform)| {
            light.intensity > 1_000.0
                && light_transform.translation().distance(position) < light.range
        });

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
            _ => 0.98,
        };
        transform.translation.y += gait.abs() * if undead.kind == 1 { 0.08 } else { 0.035 };
        transform.scale = Vec3::splat(base_scale + (undead.index % 3) as f32 * 0.025);
        transform.rotation = Transform::from_translation(position)
            .looking_at(Vec3::ZERO, Vec3::Y)
            .rotation
            * Quat::from_rotation_z(gait * if undead.kind == 1 { 0.075 } else { 0.035 });
        *visibility = if lit {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
