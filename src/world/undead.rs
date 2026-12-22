use super::geom::*;
use super::nature::terrain_h;
use super::Art;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use crate::Sess;
use frostbound::sim;

const MAX_UNDEAD: usize = 12;

#[derive(Component)]
pub struct Undead {
    index: usize,
    phase: f32,
}

fn undead_mesh() -> Mesh {
    let capsule = capsule_mesh();
    let sphere = sphere_mesh(12);
    let mut b = MeshBuf::new();
    let flesh = c(62, 78, 64);
    let dark_flesh = c(42, 52, 48);
    let cloth = c(48, 45, 50);
    let rag = c(78, 54, 48);

    b.sized(&capsule, Vec3::new(0.0, 1.05, 0.0), Vec3::new(0.66, 0.96, 0.44), cloth);
    b.sized(&sphere, Vec3::new(0.0, 1.94, 0.0), Vec3::splat(0.72), flesh);
    b.sized(&sphere, Vec3::new(0.0, 0.83, -0.02), Vec3::new(0.68, 0.16, 0.48), rag);
    for side in [-1.0, 1.0] {
        b.rot(
            &capsule,
            Vec3::new(side * 0.43, 1.25, 0.0),
            Vec3::new(0.22, 0.76, 0.22),
            Quat::from_rotation_z(-side * 0.32),
            flesh,
        );
        b.sized(
            &capsule,
            Vec3::new(side * 0.19, 0.34, 0.0),
            Vec3::new(0.24, 0.66, 0.25),
            dark_flesh,
        );
        b.sized(
            &sphere,
            Vec3::new(side * 0.15, 2.0, -0.28),
            Vec3::splat(0.085),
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
    mut mesh: Local<Option<Handle<Mesh>>>,
) {
    let game = &sess.game;
    let count = game.undead.min(MAX_UNDEAD as u32) as usize;
    if count == 0 {
        for (_, _, _, mut visibility) in &mut entities {
            *visibility = Visibility::Hidden;
        }
        return;
    }

    let mesh_handle = mesh.get_or_insert_with(|| meshes.add(undead_mesh())).clone();
    let mut present = [false; MAX_UNDEAD];
    for (_, undead, _, _) in &mut entities {
        if undead.index < MAX_UNDEAD {
            present[undead.index] = true;
        }
    }
    for (index, exists) in present.iter().enumerate().take(count) {
        if !exists {
            commands.spawn((
                Mesh3d(mesh_handle.clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                NotShadowCaster,
                Undead { index, phase: index as f32 * 0.71 },
            ));
        }
    }

    let progress = game.undead_progress.clamp(0.0, 1.35) as f32;
    for (_, undead, mut transform, mut visibility) in &mut entities {
        if undead.index >= count {
            *visibility = Visibility::Hidden;
            continue;
        }
        let site = if undead.index % 2 == 0 { sim::MAIN_MINE } else { sim::MAIN_CAVE };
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
        transform.scale = Vec3::splat(0.92 + (undead.index % 3) as f32 * 0.06);
        transform.rotation = Transform::from_translation(position)
            .looking_at(Vec3::ZERO, Vec3::Y)
            .rotation
            * Quat::from_rotation_z((time.elapsed_secs() * 2.0 + undead.phase).sin() * 0.035);
        *visibility = if lit { Visibility::Visible } else { Visibility::Hidden };
    }
}
