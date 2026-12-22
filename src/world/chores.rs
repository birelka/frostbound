//! Прямые приказы рабочим: выбрать жителя мышью и послать рубить дерево, копать руду
//! или разведывать окрестности. Система идёт ПОСЛЕ `folk::citizens` и подменяет
//! `target` приказного жителя — сам бродить он перестаёт.
use super::folk::Citizen;
use super::nodes::{self, Nodes, ShakingTree};
use super::{Art, Blockers};
use crate::{Rng, Sess};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Род поручения. `u32` — стабильный id дерева или жилы.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum JobKind {
    Chop(u32),
    Mine(u32),
    Explore(Vec2),
    TargetChop,
    TargetMine,
    TargetExplore,
}

#[derive(Component)]
pub struct Job {
    pub kind: JobKind,
    /// Секунды, проведённые у цели.
    pub prog: f32,
    pub chop_started: bool,
}

/// Взять ближайшее дерево (0) / жилу (1) от точки `from`, либо отправить в разведку (2).
pub fn pick(nodes: &Nodes, from: Vec2, kind: u8, rng: &mut Rng) -> Option<Job> {
    let k = match kind {
        0 => nodes.nearest_tree(from, 320.0).map(JobKind::Chop),
        1 => nodes.nearest_ore(from, 320.0).map(JobKind::Mine),
        _ => {
            let a = rng.f() * TAU;
            let r = rng.range(86.0, 150.0);
            Some(JobKind::Explore(Vec2::new(a.cos(), a.sin()) * r))
        }
    };
    k.map(|kind| Job {
        kind,
        prog: 0.0,
        chop_started: false,
    })
}

/// Куда встать ради задания; None — цели больше нет.
fn head_to(kind: JobKind, nodes: &Nodes) -> Option<Vec2> {
    match kind {
        JobKind::Chop(id) => nodes.tree_at(id).map(|i| nodes.trees[i].pos),
        JobKind::Mine(id) => nodes.ore_at(id).map(|i| nodes.ores[i].pos),
        JobKind::Explore(p) => Some(p),
        JobKind::TargetChop | JobKind::TargetMine | JobKind::TargetExplore => None,
    }
}

/// С какой дистанции рабочий дотягивается до цели.
const NEED: f32 = 2.2;

pub fn jobs(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut blocks: ResMut<Blockers>,
    mut nodes: ResMut<Nodes>,
    mut s: ResMut<Sess>,
    mut rng: ResMut<Rng>,
    mut q: Query<(Entity, &mut Citizen, &mut Job, &Transform)>,
    mut idle: Query<&mut Citizen, Without<Job>>,
    mut shaking: Query<&mut ShakingTree>,
) {
    let dt = time.delta_secs();
    for mut c in &mut idle {
        c.chopping = false;
    }
    for (e, mut c, mut job, tr) in q.iter_mut() {
        let here = Vec2::new(tr.translation.x, tr.translation.z);
        if matches!(
            job.kind,
            JobKind::TargetChop | JobKind::TargetMine | JobKind::TargetExplore
        ) {
            c.chopping = false;
            continue;
        }
        let Some(dst) = head_to(job.kind, &nodes) else {
            c.chopping = false;
            commands.entity(e).remove::<Job>();
            continue;
        };
        if here.distance(dst) > NEED + 0.5 {
            // идём со своей стороны, чтобы не встать внутри пня или жилы
            c.target = dst + (here - dst).normalize_or_zero() * NEED;
            job.prog = 0.0;
            c.chopping = false;
            if job.chop_started {
                if let JobKind::Chop(id) = job.kind {
                    if let Some(tree_i) = nodes.tree_at(id) {
                        commands
                            .entity(nodes.trees[tree_i].ent)
                            .remove::<ShakingTree>();
                    }
                }
                job.chop_started = false;
            }
            continue;
        }
        c.target = here;
        job.prog += dt;
        match job.kind {
            JobKind::Chop(id) => {
                c.chopping = true;
                c.chop_phase = (c.chop_phase + dt * 7.5).rem_euclid(TAU);
                if let Some(tree_i) = nodes.tree_at(id) {
                    let tree = &nodes.trees[tree_i];
                    if !job.chop_started {
                        commands.entity(tree.ent).insert(ShakingTree {
                            phase: 0.0,
                            last_active: time.elapsed_secs(),
                            base_y: tree.base_y,
                            base_rotation: tree.base_rotation,
                        });
                        job.chop_started = true;
                    } else if let Ok(mut shake) = shaking.get_mut(tree.ent) {
                        shake.last_active = time.elapsed_secs();
                    }
                }
                if job.prog >= 3.2 {
                    let got = nodes::fell(&mut commands, &mut blocks, &mut nodes, id, &art);
                    s.game.res[1] += got;
                    s.game.gains.push((1, got));
                    s.game
                        .note("Срублено дерево: +{0} дерева", &[got.round().to_string()]);
                    c.chopping = false;
                    commands.entity(e).remove::<Job>();
                }
            }
            JobKind::Mine(id) => {
                c.chopping = false;
                if job.prog >= 2.4 {
                    job.prog = 0.0;
                    let empty = nodes::dig(&mut commands, &mut blocks, &mut nodes, id, 3.0);
                    s.game.res[3] += 3.0;
                    s.game.gains.push((3, 3.0));
                    if empty {
                        s.game.note("Жила выбита подчистую", &[]);
                        commands.entity(e).remove::<Job>();
                    }
                }
            }
            JobKind::Explore(_) => {
                c.chopping = false;
                if job.prog >= 5.0 {
                    let got = 4.0 + rng.range(0.0, 7.0) as f64;
                    s.game.res[2] += got;
                    s.game.gains.push((2, got));
                    s.game.hope = (s.game.hope + 0.7).min(100.0);
                    s.game
                        .note("Разведка принесла еду: +{0}", &[got.round().to_string()]);
                    commands.entity(e).remove::<Job>();
                }
            }
            JobKind::TargetChop | JobKind::TargetMine | JobKind::TargetExplore => {}
        }
    }
}

/// Замах рабочего: корпус раскачивается, пока prog растёт у цели. Система идёт после `jobs`
/// и дописывает поворот корпуса поверх кивка folk; на паузе не работает, чтобы не копить наклон.
pub fn swing(
    s: Res<Sess>,
    hud: Res<crate::Hud>,
    mut bodies: Query<&mut Transform>,
    q: Query<(&Citizen, &Job)>,
) {
    if hud.screen == crate::Screen::Play && s.speed == 0 {
        return;
    }
    for (c, job) in q.iter() {
        // рубку анимирует удар руки и тряска дерева — корпус здесь не трогаем
        if job.prog <= 0.0 || matches!(job.kind, JobKind::Chop(_)) {
            continue;
        }
        if let Ok(mut bt) = bodies.get_mut(c.body) {
            bt.rotation *= Quat::from_rotation_x((job.prog * 7.0).sin() * 0.5);
        }
    }
}

/// Снять приказ с одного жителя.
pub fn release(commands: &mut Commands, ent: Entity) {
    commands.entity(ent).remove::<Job>();
}

/// FB_WORK="0|1|2" — хук съёмки: первому жителю сразу выдать приказ, телепортировать к цели
/// и навести камеру, чтобы один кадр показал замах и попап прихода.
pub fn dev_work(
    mut done: Local<bool>,
    mut hud: ResMut<crate::Hud>,
    mut q: Query<(Entity, &mut Transform, &mut Citizen), (With<Citizen>, Without<Job>)>,
    mut commands: Commands,
    nodes: Res<Nodes>,
    mut rng: ResMut<Rng>,
) {
    if *done {
        return;
    }
    let Ok(kind) = std::env::var("FB_WORK").map(|v| v.trim().parse::<u8>().unwrap_or(1)) else {
        return;
    };
    let Some((e, mut tr, _)) = q.iter_mut().next() else {
        return;
    };
    let Some(job) = pick(&nodes, Vec2::new(tr.translation.x, tr.translation.z), kind, &mut rng) else {
        *done = true;
        return;
    };
    let Some(dst) = head_to(job.kind, &nodes) else {
        *done = true;
        return;
    };
    tr.translation.x = dst.x;
    tr.translation.z = dst.y;
    commands.entity(e).insert(job);
    hud.target = dst;
    hud.dist = 34.0;
    hud.pitch = 0.95;
    *done = true;
}

/// Выбранный мышью житель.
#[derive(Resource, Default)]
pub struct Sel(pub Option<Entity>);

#[derive(Component)]
pub struct Mark;

/// Единственное кольцо-подсветка: прячется, когда никто не выбран.
pub fn spawn_marker(commands: &mut Commands, art: &Art) {
    commands.spawn((
        Mesh3d(art.m.ring.clone()),
        MeshMaterial3d(art.glow_ring.clone()),
        Transform::from_xyz(0.0, -50.0, 0.0).with_scale(Vec3::splat(1.5)),
        Mark,
        Visibility::Hidden,
    ));
}

/// Кольцо следует за выбранным жителем и гаснет, если тот умер или приказ снят.
pub fn move_marker(
    sel: Res<Sel>,
    q: Query<&Transform, With<Citizen>>,
    mut m: Single<(&mut Transform, &mut Visibility), (With<Mark>, Without<Citizen>)>,
) {
    let (tr, vis) = &mut *m;
    match sel.0.and_then(|e| q.get(e).ok()) {
        Some(ct) => {
            tr.translation = Vec3::new(ct.translation.x, ct.translation.y + 0.09, ct.translation.z);
            **vis = Visibility::Visible;
        }
        None => {
            tr.translation.y = -50.0;
            **vis = Visibility::Hidden;
        }
    }
}
