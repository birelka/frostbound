//! Зимняя природа: снежный рельеф, хвойный лес, кусты, камни, трава, небо, снегопад и суточный свет.
use super::geom::*;
use super::{Art, CLEAR_R, FOREST_R, RADII};
use crate::{Hud, Rng, Sess};
use bevy::mesh::SphereKind;
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use frostbound::sim;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub const GROUND_SIZE: f32 = 640.0;
const SNOW_HI: [u8; 3] = [236, 243, 253];
const SNOW_LO: [u8; 3] = [150, 176, 210];
const PACKED: [u8; 3] = [142, 152, 170];
const ROCK: [u8; 3] = [86, 94, 112];

fn sstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix3(a: [u8; 3], b: [u8; 3], t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::srgb(
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) / 255.0,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) / 255.0,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) / 255.0,
    )
}

/// Мировое семя: каждое приложение стартует с новым рельефом и новым лесом.
pub fn world_seed() -> u64 {
    static S: OnceLock<u64> = OnceLock::new();
    *S.get_or_init(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        nanos.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x2545_F491_4F6C_DD1D | 1
    })
}

/// Смещения шумового поля и размах рельефа от мирового семени: у каждой партии свои дюны и гряды.
fn relief() -> (f32, f32, f32) {
    static R: OnceLock<(f32, f32, f32)> = OnceLock::new();
    *R.get_or_init(|| {
        let s = world_seed();
        let f = |k: u32| ((s >> k) & 0xFFF) as f32 / 4096.0;
        (f(0) * 130.0, f(11) * 130.0, 0.78 + f(23) * 0.55)
    })
}

/// Высота наста: площадка города плоско, за ней — дюны, гряды, широкие валуны и ложбины.
pub fn terrain_h(x: f32, z: f32) -> f32 {
    let (ox, oz, amp) = relief();
    let r = ops::hypot(x, z);
    let t = sstep((r - CLEAR_R) / 26.0);
    let dune = (fbm(x * 0.0085 + 11.0 + ox, z * 0.0085 + 5.0 + oz) - 0.5) * 12.0 * amp;
    let ridge = 1.0 - (fbm(x * 0.016 + 31.0 + oz, z * 0.016 + 17.0 + ox) - 0.5).abs() * 2.0;
    let swell = (fbm(x * 0.0038 + 53.0 + ox, z * 0.0038 + 29.0 + oz) - 0.5) * 8.5 * amp;
    let drift = (fbm(x * 0.05 + 2.0, z * 0.05 + 9.0) - 0.5) * 2.2;
    (dune + ridge * ridge * 7.0 * amp + swell - 1.6 + drift) * t
}

fn within_location_clearing(p: Vec2, radius: f32) -> bool {
    (0..sim::LOC_COUNT).any(|index| p.distance(super::locations::position(index)) < radius)
}

/// Цвет земли в точке без учёта склона: нужен слою снега, чтобы по краю он сливался с землёй.
pub fn ground_tint(x: f32, z: f32) -> Color {
    let (ox, oz, _) = relief();
    let r = ops::hypot(x, z);
    let grain = fbm(x * 0.06 + 4.0 + ox, z * 0.06 + 1.0 + oz);
    let base = mix3(SNOW_LO, SNOW_HI, grain * 0.85 + 0.15);
    let town = 1.0 - sstep((r - 26.0) / 24.0);
    let mut road = 0.0f32;
    for k in 0..4 {
        let d = (r - RADII[k]) / 2.4;
        road = road.max((-d * d).exp());
    }
    let radial = ((ops::atan2(z, x) * 5.0).sin().abs() - 0.86).max(0.0) / 0.14;
    let pack = (town * 0.3 + road * 0.45 + radial * town * 0.3).clamp(0.0, 0.8);
    base.mix(&mix3(PACKED, SNOW_LO, 0.25), pack)
}

pub fn ground_mesh() -> Mesh {
    let segs = 156u32;
    let (ox, oz, _) = relief();
    let half = GROUND_SIZE / 2.0;
    let step = GROUND_SIZE / segs as f32;
    let n = (segs + 1) as usize;
    let mut pos = Vec::with_capacity(n * n);
    let mut nor = Vec::with_capacity(n * n);
    let mut col = Vec::with_capacity(n * n);
    let mut uv = Vec::with_capacity(n * n);
    let mut idx = Vec::with_capacity(segs as usize * segs as usize * 6);
    for iz in 0..=segs {
        for ix in 0..=segs {
            let x = -half + ix as f32 * step;
            let z = -half + iz as f32 * step;
            let y = terrain_h(x, z);
            let e = 1.2;
            let nx = terrain_h(x - e, z) - terrain_h(x + e, z);
            let nz = terrain_h(x, z - e) - terrain_h(x, z + e);
            let nrm = Vec3::new(nx, 2.0 * e, nz).normalize();
            pos.push([x, y, z]);
            nor.push(nrm.to_array());
            uv.push([x / 9.0, z / 9.0]);

            let r = ops::hypot(x, z);
            let grain = fbm(x * 0.06 + 4.0 + ox, z * 0.06 + 1.0 + oz);
            let mut base = mix3(SNOW_LO, SNOW_HI, grain * 0.85 + 0.15);
            let town = 1.0 - sstep((r - 26.0) / 24.0);
            let mut road = 0.0f32;
            for k in 0..4 {
                let d = (r - RADII[k]) / 2.4;
                road = road.max((-d * d).exp());
            }
            let radial = ((ops::atan2(z, x) * 5.0).sin().abs() - 0.86).max(0.0) / 0.14;
            let pack = (town * 0.3 + road * 0.45 + radial * town * 0.3).clamp(0.0, 0.8);
            base = base.mix(&mix3(PACKED, SNOW_LO, 0.25), pack);
            // на крутых склонах снег сходит и проступает камень, в ложбинах — синий наст
            let steep = sstep((0.965 - nrm.y) / 0.11);
            if steep > 0.0 {
                let patch = 0.55 + 0.45 * fbm(x * 0.09 + 21.0, z * 0.09 + 7.0);
                base = base.mix(
                    &mix3(ROCK, SNOW_LO, 0.25 * (1.0 - patch)),
                    steep * patch * 0.9,
                );
            }
            let hollow = sstep((-y - 1.2) / 5.0) * (1.0 - town);
            base = base.mix(&Color::srgb_u8(132, 158, 200), hollow * 0.4);
            if hash(ix as i32 * 7, iz as i32 * 13) > 0.985 {
                base = base.mix(&Color::WHITE, 0.5);
            }
            let s = base.to_srgba();
            col.push([s.red, s.green, s.blue, 1.0]);
        }
    }
    for iz in 0..segs {
        for ix in 0..segs {
            let a = iz * (segs + 1) + ix;
            let b = a + 1;
            let d = a + segs + 1;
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

// ---------- деревья ----------
// Хвоя зимой выцветает в сизый: без серо-зелёной базы лес выглядит летним пластилином.
const NEEDLE: [[u8; 3]; 4] = [[22, 46, 42], [28, 56, 50], [18, 40, 38], [34, 62, 52]];
const TRUNK: [u8; 3] = [56, 44, 38];
const TREE_SNOW: [u8; 3] = [238, 245, 254];

/// Ель: ярусы конусов с настоящими ветками-лапами на нижних ярусах и снежными шапками.
pub fn spruce_mesh(variant: usize, cone: &Mesh, cyl: &Mesh, box_m: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let needle = mix3(NEEDLE[variant % 4], NEEDLE[(variant + 1) % 4], 0.35);
    let dark = needle.mix(&c(8, 16, 15), 0.4);
    let snow = c(TREE_SNOW[0], TREE_SNOW[1], TREE_SNOW[2]);
    let trunk = c(TRUNK[0], TRUNK[1], TRUNK[2]);
    let tiers: &[(f32, f32, f32)] = match variant {
        0 => &[
            (2.7, 3.3, 1.5),
            (2.2, 3.0, 3.1),
            (1.7, 2.8, 4.7),
            (1.15, 2.5, 6.2),
            (0.6, 1.9, 7.6),
        ],
        1 => &[
            (2.4, 3.0, 2.0),
            (1.9, 2.8, 3.8),
            (1.4, 2.6, 5.4),
            (0.85, 2.3, 6.9),
        ],
        2 => &[
            (3.0, 2.7, 1.2),
            (2.5, 2.6, 2.6),
            (2.0, 2.5, 3.9),
            (1.5, 2.4, 5.2),
            (1.0, 2.2, 6.4),
            (0.5, 1.7, 7.5),
        ],
        _ => &[
            (2.0, 3.6, 2.6),
            (1.6, 3.2, 4.6),
            (1.2, 2.9, 6.4),
            (0.7, 2.4, 8.0),
        ],
    };
    let top = tiers.last().map(|t| t.2 + t.1).unwrap_or(8.0);
    b.add(
        cyl,
        Transform::from_xyz(0.0, top * 0.28, 0.0).with_scale(Vec3::new(0.46, top * 0.56, 0.46)),
        trunk,
    );
    // снег наметает с подветренной стороны: у чётных вариантов шапки съезжают в одну сторону, у нечётных — в другую
    let lean = if variant % 2 == 0 { 1.0 } else { -1.0 };
    let snow_d = snow.mix(&c(150, 178, 214), 0.35);
    for (k, &(r, h, y)) in tiers.iter().enumerate() {
        b.add(
            cone,
            Transform::from_xyz(0.0, y, 0.0).with_scale(Vec3::new(r * 2.0, h, r * 2.0)),
            needle,
        );
        // нижние ярусы читаются только если у них есть ветки: конус сам по себе выглядит гладким
        if k < 3 {
            let n = 5 + (hash(k as i32 * 3 + 1, variant as i32 * 13 + 7) * 2.0) as usize;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32
                    + variant as f32 * 0.7
                    + k as f32 * 0.31
                    + hash(i as i32 * 7 + 3, variant as i32 * 31 + k as i32) * 0.55;
                let droop = 0.8 + hash(k as i32 * 11 + i as i32, variant as i32 * 17 + 5) * 0.45;
                let w = r * 0.13 + 0.045;
                let root = Vec3::new(a.cos() * r * 0.18, y + h * 0.3, a.sin() * r * 0.18);
                let tip = Vec3::new(a.cos() * r * 1.24, y - h * 0.2 * droop, a.sin() * r * 1.24);
                strut(&mut b, box_m, root, tip, w, dark);
                // снег ложится на верхнюю грань лапы
                strut(
                    &mut b,
                    box_m,
                    root + Vec3::new(0.0, w * 0.55, 0.0),
                    tip + Vec3::new(0.0, w * 0.6, 0.0),
                    w * 0.55,
                    snow,
                );
            }
        }
        let last = k + 1 == tiers.len();
        // нижние лапы горизонтальнее верхних, поэтому держат пласт толще
        let hold =
            (1.0 - k as f32 * 0.16) * (0.78 + hash(k as i32, variant as i32 * 13 + 5) * 0.44);
        let sr = r * 0.67 * (0.86 + hold * 0.3);
        let off = lean * r * 0.18 * hold;
        b.add(
            cone,
            Transform::from_xyz(off, y + h * (0.58 + 0.1 * hold), 0.0).with_scale(Vec3::new(
                sr * 2.0,
                h * 0.4 * hold,
                sr * 2.0,
            )),
            snow,
        );
        if !last {
            // холодный ободок по нижнему краю пласта: без него шапка читается как белое пятно
            b.add(
                cone,
                Transform::from_xyz(off * 1.12, y + h * 0.55, 0.0).with_scale(Vec3::new(
                    sr * 2.18,
                    h * 0.07,
                    sr * 2.18,
                )),
                snow_d,
            );
        }
    }
    b.build()
}

/// Пнёк целиком в одном меше: кора рёбрами, спил заболони с годичными кольцами,
/// шапка снега на грани и наметённый у основания валик.
pub fn stump_mesh(cyl: &Mesh, disc: &Mesh, box_m: &Mesh, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let bark = c(TRUNK[0] + 10, TRUNK[1] + 8, TRUNK[2] + 6);
    let ridge = c(TRUNK[0] - 14, TRUNK[1] - 12, TRUNK[2] - 10);
    let sap = c(198, 160, 112);
    let ring = c(146, 112, 74);
    let snow = c(TREE_SNOW[0], TREE_SNOW[1], TREE_SNOW[2]);
    b.sized(cyl, Vec3::ZERO, Vec3::ONE, bark);
    for i in 0..7 {
        let a = TAU * i as f32 / 7.0 + 0.31;
        b.rot(
            box_m,
            Vec3::new(a.cos() * 0.5, 0.0, a.sin() * 0.5),
            Vec3::new(0.09, 1.0, 0.15),
            Quat::from_rotation_y(-a),
            if i % 2 == 0 {
                ridge
            } else {
                sap.mix(&bark, 0.62)
            },
        );
    }
    // плоский спил поверх торца цилиндра: слои идут друг над другом, чтобы не сливались в z-buffer
    b.sized(
        disc,
        Vec3::new(0.0, 0.51, 0.0),
        Vec3::new(0.96, 1.0, 0.96),
        sap,
    );
    b.sized(
        disc,
        Vec3::new(0.0, 0.522, 0.0),
        Vec3::new(0.64, 1.0, 0.64),
        ring,
    );
    b.sized(
        disc,
        Vec3::new(0.0, 0.534, 0.0),
        Vec3::new(0.32, 1.0, 0.32),
        sap,
    );
    // снежная заплатка держится не по центру, а с одной стороны грани
    b.rot(
        ico,
        Vec3::new(-0.15, 0.55, 0.07),
        Vec3::new(0.72, 0.3, 0.66),
        Quat::from_rotation_y(0.7),
        snow,
    );
    // валик наста у комля
    b.rot(
        ico,
        Vec3::new(0.06, -0.42, -0.04),
        Vec3::new(1.5, 0.5, 1.42),
        Quat::from_rotation_y(1.1),
        snow,
    );
    b.build()
}

/// Куст: снежные комья, из которых торят веточки; третий вариант — ягодный.
pub fn bush_mesh(variant: usize, ico: &Mesh, box_m: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let twig = match variant {
        0 => c(58, 62, 54),
        1 => c(74, 62, 50),
        _ => c(66, 52, 44),
    };
    let dark = twig.mix(&c(30, 26, 22), 0.4);
    let snow = c(TREE_SNOW[0], TREE_SNOW[1], TREE_SNOW[2]);
    let berry = c(178, 52, 46);
    let blobs: &[(f32, f32, f32, f32)] = if variant == 0 {
        &[
            (0.0, 0.45, 0.0, 1.05),
            (0.62, 0.34, 0.24, 0.78),
            (-0.55, 0.36, -0.3, 0.82),
            (0.1, 0.3, -0.62, 0.66),
        ]
    } else if variant == 1 {
        &[
            (0.0, 0.36, 0.0, 0.9),
            (-0.5, 0.3, 0.35, 0.7),
            (0.5, 0.28, -0.3, 0.68),
        ]
    } else {
        &[
            (0.0, 0.4, 0.0, 0.85),
            (0.55, 0.3, 0.3, 0.66),
            (-0.5, 0.28, -0.25, 0.62),
            (0.15, 0.26, -0.55, 0.55),
        ]
    };
    for (bi, &(x, y, z, s)) in blobs.iter().enumerate() {
        let at = Vec3::new(x, y, z);
        b.add(
            ico,
            Transform::from_xyz(x, y, z).with_scale(Vec3::splat(s * 1.9)),
            twig,
        );
        // веточки прошивают снежную шапку и торчат в стороны
        let n = 4 + bi % 2;
        for i in 0..n {
            let a = TAU * i as f32 / n as f32
                + hash(bi as i32 * 7 + i as i32, variant as i32 * 19 + 3) * 1.3;
            let el = 0.5 + hash(i as i32 * 11 + 5, bi as i32 * 23 + variant as i32) * 0.8;
            let dir = Vec3::new(a.cos(), el, a.sin()).normalize_or_zero();
            strut(
                &mut b,
                box_m,
                at,
                at + dir * s * 1.4,
                0.045 + s * 0.04,
                dark,
            );
        }
        if variant == 2 {
            // ягоды сидят по краю кроны, снег на ягодном кусте тоньше
            for i in 0..7 {
                let a = TAU * i as f32 / 7.0
                    + hash(i as i32 * 13 + bi as i32, variant as i32 * 29) * 0.9;
                let el = -0.25 + hash(i as i32 * 17 + 3, bi as i32 * 31 + 7) * 1.0;
                let dir = Vec3::new(a.cos(), el, a.sin()).normalize_or_zero();
                let br = 0.11 + hash(i as i32 * 19, bi as i32 * 3 + 1) * 0.07;
                b.rot(
                    ico,
                    at + dir * s * 1.0 + Vec3::new(0.0, s * 0.12, 0.0),
                    Vec3::splat(br),
                    Quat::IDENTITY,
                    if i % 3 == 0 {
                        berry.mix(&dark, 0.35)
                    } else {
                        berry
                    },
                );
            }
            b.add(
                ico,
                Transform::from_xyz(x, y + s * 0.34, z).with_scale(Vec3::new(
                    s * 1.45,
                    s * 0.72,
                    s * 1.45,
                )),
                snow,
            );
        } else {
            b.add(
                ico,
                Transform::from_xyz(x, y + s * 0.42, z).with_scale(Vec3::new(
                    s * 1.75,
                    s * 1.05,
                    s * 1.75,
                )),
                snow,
            );
        }
    }
    b.build()
}

/// Камешки: мелкие угловатые валуны с инеевой пылью — россыпь по поляне и краю леса.
pub fn pebble_mesh(variant: usize, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let stones: [[u8; 3]; 3] = [[104, 110, 122], [84, 90, 102], [118, 121, 130]];
    let st = stones[variant % 3];
    let snow = c(TREE_SNOW[0], TREE_SNOW[1], TREE_SNOW[2]);
    let n = 2 + variant % 2;
    for i in 0..n {
        let h1 = hash(i as i32 * 11 + variant as i32 * 7, 91);
        let h2 = hash(i as i32 * 13 + 5, variant as i32 * 3 + 17);
        let s = 0.55 + h1 * 0.75;
        let p = Vec3::new((h1 - 0.5) * 1.15, 0.1 + h2 * 0.12, (h2 - 0.5) * 1.15);
        b.rot(
            ico,
            p,
            Vec3::new(s * 1.7, s * 1.05, s * 1.45),
            Quat::from_euler(EulerRot::YXZ, h1 * TAU, h2 * 0.5, h1 * 0.3),
            c(st[0], st[1], st[2]),
        );
        if i == 0 {
            b.rot(
                ico,
                p + Vec3::new(0.0, s * 0.4, 0.0),
                Vec3::new(s * 1.25, s * 0.5, s * 1.05),
                Quat::from_euler(EulerRot::YXZ, h2 * TAU, 0.0, 0.0),
                snow,
            );
        }
    }
    b.build()
}

/// Зимняя трава: сухие соломенные стебли, пробивающиеся сквозь наст, курчиной.
pub fn grass_mesh(variant: usize, box_m: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let straw: [[u8; 3]; 3] = [[168, 143, 92], [150, 131, 90], [184, 168, 122]];
    let base = straw[variant % 3];
    let frost = c(226, 234, 246);
    let n = 6 + variant as usize * 2;
    for i in 0..n {
        let h1 = hash(i as i32 * 7 + 3, variant as i32 * 17 + 5);
        let h2 = hash(i as i32 * 11 + 1, variant as i32 * 29 + 9);
        let a = TAU * i as f32 / n as f32 + h1 * 1.4;
        let lean = 0.22 + h2 * 0.5;
        let len = 0.45 + h1 * 0.5;
        let from = Vec3::new(a.cos() * 0.07, -0.06, a.sin() * 0.07);
        let to = from + Vec3::new(a.cos() * lean * len, len, a.sin() * lean * len);
        let col = c(base[0], base[1], base[2]).mix(&frost, h2 * 0.3);
        strut(&mut b, box_m, from, to, 0.03 + h2 * 0.02, col);
    }
    b.build()
}

pub fn rock_mesh(variant: usize, ico: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let stone = if variant == 0 {
        c(104, 110, 122)
    } else {
        c(84, 90, 102)
    };
    let snow = c(TREE_SNOW[0], TREE_SNOW[1], TREE_SNOW[2]);
    let blobs: &[(f32, f32, f32, f32, f32)] = if variant == 0 {
        &[(0.0, 0.3, 0.0, 1.5, 0.85), (0.9, 0.2, 0.4, 0.9, 0.6)]
    } else {
        &[
            (0.0, 0.24, 0.0, 1.2, 0.7),
            (-0.8, 0.18, -0.35, 0.8, 0.5),
            (0.55, 0.16, -0.7, 0.7, 0.45),
        ]
    };
    for &(x, y, z, s, flat) in blobs {
        b.add(
            ico,
            Transform::from_xyz(x, y, z).with_scale(Vec3::new(s * 2.0, s * 2.0 * flat, s * 1.8)),
            stone,
        );
        b.add(
            ico,
            Transform::from_xyz(x, y + s * flat * 0.62, z).with_scale(Vec3::new(
                s * 1.85,
                s * flat * 1.1,
                s * 1.7,
            )),
            snow,
        );
    }
    b.build()
}

// ---------- небо ----------
pub fn sky_mesh() -> Mesh {
    let m = Sphere::new(900.0)
        .mesh()
        .kind(SphereKind::Uv {
            sectors: 32,
            stacks: 20,
        })
        .build();
    let mut b = MeshBuf::new();
    b.add(&m, Transform::IDENTITY, Color::WHITE);
    let zenith = c(36, 70, 130);
    let horizon = c(206, 220, 238);
    for i in 0..b.pos.len() {
        let t = (b.pos[i][1] / 900.0).clamp(-1.0, 1.0);
        let k = sstep((t + 0.12) / 0.72);
        let col = horizon.mix(&zenith, k);
        let s = col.to_srgba();
        b.col[i] = [s.red, s.green, s.blue, 1.0];
    }
    b.build()
}

pub fn star_mesh(rng: &mut Rng) -> Mesh {
    let mut b = MeshBuf::new();
    for _ in 0..260 {
        let a = rng.f() * TAU;
        let y = 0.06 + rng.f() * 0.94;
        let r = ops::sqrt(1.0 - y * y);
        let d = Vec3::new(a.cos() * r, y, a.sin() * r) * 850.0;
        let s = 1.1 + rng.f() * 2.4;
        let right = Vec3::new(-d.z, 0.0, d.x).normalize_or_zero() * s;
        let up = Vec3::Y * s;
        b.quad(
            d - right - up,
            d + right - up,
            d + right + up,
            d - right + up,
            Color::WHITE,
        );
    }
    b.build()
}

fn cloud_mesh(ico: &Mesh, variant: usize) -> Mesh {
    let mut b = MeshBuf::new();
    b.add(
        ico,
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(42.0, 13.0, 28.0)),
        Color::WHITE,
    );
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0 + variant as f32 * 0.37;
        let r = 9.0 + ((variant * 11 + k * 7) % 10) as f32;
        let s = 17.0 + ((variant * 13 + k * 9) % 11) as f32;
        b.add(
            ico,
            Transform::from_xyz(a.cos() * r, 3.0 + (k % 2) as f32 * 2.0, a.sin() * r)
                .with_scale(Vec3::new(s, s * 0.62, s * 0.8)),
            Color::WHITE,
        );
    }
    b.build()
}

// ---------- компоненты ----------
#[derive(Component)]
pub struct Flake {
    pub u: Vec3,
    pub v: f32,
    pub s: f32,
    pub sway: f32,
}
#[derive(Component)]
pub struct Sky;
#[derive(Component)]
pub struct Stars;
#[derive(Component)]
pub struct Celestial(pub bool);
#[derive(Component)]
pub struct Sun;
#[derive(Component)]
pub struct Billboard;
#[derive(Component)]
pub struct Cloud {
    origin: Vec3,
    phase: f32,
    scale: f32,
    drift: f32,
}

pub fn spawn_sky(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    rng: &mut Rng,
) {
    let sky_mat = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        cull_mode: Some(Face::Front),
        base_color: Color::WHITE,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(sky_mesh())),
        MeshMaterial3d(sky_mat),
        Transform::IDENTITY,
        bevy::light::NotShadowCaster,
        bevy::light::NotShadowReceiver,
        Sky,
    ));

    let star_mat = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        double_sided: true,
        alpha_mode: AlphaMode::Blend,
        base_color: ca(255, 255, 255, 0.0),
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(star_mesh(rng))),
        MeshMaterial3d(star_mat),
        Transform::IDENTITY,
        bevy::light::NotShadowCaster,
        Stars,
    ));

    let mut cel_buf = MeshBuf::new();
    cel_buf.add(
        &disc_mesh(28),
        Transform::from_rotation(Quat::from_rotation_x(PI / 2.0)),
        Color::WHITE,
    );
    let cel_mesh = meshes.add(cel_buf.build());
    for sun in [true, false] {
        let mat = materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            double_sided: true,
            alpha_mode: AlphaMode::Blend,
            base_color: if sun {
                ca(255, 236, 190, 0.0)
            } else {
                ca(226, 236, 255, 0.0)
            },
            ..default()
        });
        commands.spawn((
            Mesh3d(cel_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_scale(Vec3::splat(if sun { 52.0 } else { 34.0 })),
            bevy::light::NotShadowCaster,
            Celestial(sun),
            Billboard,
        ));
    }

    let ico = sphere_mesh(20);
    let cloud_meshes: Vec<Handle<Mesh>> = (0..4).map(|v| meshes.add(cloud_mesh(&ico, v))).collect();
    for i in 0..24 {
        let a = TAU * i as f32 / 24.0;
        let radius = 470.0 + ((i * 37) % 120) as f32;
        let origin = Vec3::new(
            a.cos() * radius,
            76.0 + ((i * 29) % 24) as f32,
            a.sin() * radius,
        );
        let scale = 0.72 + (i % 5) as f32 * 0.08;
        let mat = materials.add(StandardMaterial {
            base_color: c(218, 228, 242),
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(cloud_meshes[i % cloud_meshes.len()].clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(origin).with_scale(Vec3::splat(scale)),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
            Cloud {
                origin,
                phase: i as f32 * 1.71,
                scale,
                drift: 8.0 + (i % 4) as f32 * 3.0,
            },
        ));
    }
}

pub fn spawn_nature(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    art: &Art,
    rng: &mut Rng,
    blocks: &mut super::Blockers,
    mut nodes: Option<&mut super::nodes::Nodes>,
) {
    let cone = cone_mesh(9);
    let cyl = cyl_mesh(7);
    let ico = ico_mesh(1);
    let box_m = box_mesh();
    let trees: Vec<Handle<Mesh>> = (0..4)
        .map(|v| meshes.add(spruce_mesh(v, &cone, &cyl, &box_m)))
        .collect();
    let bushes: Vec<Handle<Mesh>> = (0..3)
        .map(|v| meshes.add(bush_mesh(v, &ico, &box_m)))
        .collect();
    let rocks: Vec<Handle<Mesh>> = (0..2).map(|v| meshes.add(rock_mesh(v, &ico))).collect();
    let pebbles: Vec<Handle<Mesh>> = (0..3).map(|v| meshes.add(pebble_mesh(v, &ico))).collect();
    let grass: Vec<Handle<Mesh>> = (0..3).map(|v| meshes.add(grass_mesh(v, &box_m))).collect();
    let drift = meshes.add(ico_mesh(2));

    let mut scatter = Scatter::new(6.0, 4.6);
    let mut placed = 0usize;
    for _ in 0..26000 {
        if placed >= 1550 {
            break;
        }
        let a = rng.f() * TAU;
        let r = CLEAR_R + 2.0 + (FOREST_R - CLEAR_R) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        let clump = fbm(p.x * 0.011 + 31.0, p.y * 0.011 + 17.0);
        if rng.f() > clump * 1.55 + 0.12 {
            continue;
        }
        // поляны под пасхалками: крона ёлки рядом с пропом закрывает его с любого ракурса
        if super::eggs::SPOTS
            .iter()
            .any(|(a, r)| (p.x - a.cos() * r).hypot(p.y - a.sin() * r) < 10.0)
        {
            continue;
        }
        if within_location_clearing(p, 20.0) {
            continue;
        }
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = 0.62 + rng.f() * 0.95 + clump * 0.3;
        blocks.push(p, s * 0.85 + 0.3);
        let tilt = Quat::from_euler(
            EulerRot::YXZ,
            rng.f() * TAU,
            rng.range(-0.05, 0.05),
            rng.range(-0.05, 0.05),
        );
        let tv = (rng.f() * 4.0) as usize % 4;
        let v = rng.range(0.9, 1.25);
        let base_y = terrain_h(p.x, p.y) - 0.25;
        let e = commands
            .spawn((
                Mesh3d(trees[tv].clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform {
                    translation: Vec3::new(p.x, base_y, p.y),
                    rotation: tilt,
                    scale: Vec3::new(s, s * v, s),
                },
            ))
            .id();
        if let Some(t) = nodes.as_mut() {
            super::nodes::note_tree(t, p, s, e, base_y, tilt);
        }
    }

    let mut scatter = Scatter::new(4.0, 2.6);
    let mut placed = 0usize;
    for _ in 0..9000 {
        if placed >= 470 {
            break;
        }
        let a = rng.f() * TAU;
        let r = CLEAR_R - 5.0 + (FOREST_R - CLEAR_R + 5.0) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        if within_location_clearing(p, 18.0) {
            continue;
        }
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = rng.range(0.7, 1.7);
        blocks.push(p, s * 0.6 + 0.25);
        let variant = (rng.f() * 3.0) as usize % 3;
        let bush = commands
            .spawn((
                Mesh3d(bushes[variant].clone()),
                MeshMaterial3d(art.solid.clone()),
                Transform {
                    translation: Vec3::new(p.x, terrain_h(p.x, p.y) - 0.1, p.y),
                    rotation: Quat::from_rotation_y(rng.f() * TAU),
                    scale: Vec3::splat(s),
                },
            ))
            .id();
        if variant == 2 {
            if let Some(nodes) = nodes.as_mut() {
                super::nodes::note_gatherable(nodes, p, bush);
            }
        }
    }

    let mut scatter = Scatter::new(7.0, 5.0);
    let mut placed = 0usize;
    for _ in 0..6000 {
        if placed >= 210 {
            break;
        }
        let a = rng.f() * TAU;
        let r = CLEAR_R - 8.0 + (FOREST_R - CLEAR_R + 8.0) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        if within_location_clearing(p, 15.0) {
            continue;
        }
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = rng.range(0.6, 2.1);
        blocks.push(p, s * 0.75 + 0.25);
        commands.spawn((
            Mesh3d(rocks[(rng.f() * 2.0) as usize % 2].clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform {
                translation: Vec3::new(p.x, terrain_h(p.x, p.y) - 0.2, p.y),
                rotation: Quat::from_rotation_y(rng.f() * TAU),
                scale: Vec3::new(s, s * rng.range(0.6, 1.0), s),
            },
        ));
    }

    // сухая трава курчиной: в городе реже, чтобы не спорить с постройками и тропами
    let mut scatter = Scatter::new(1.2, 0.8);
    let mut placed = 0usize;
    for _ in 0..14000 {
        if placed >= 780 {
            break;
        }
        let a = rng.f() * TAU;
        let r = 5.0 + (FOREST_R + 15.0 - 5.0) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        let clump = fbm(p.x * 0.018 + 71.0, p.y * 0.018 + 3.0);
        if rng.f() > clump * 1.45 + 0.1 {
            continue;
        }
        if r < CLEAR_R && rng.f() < 0.5 {
            continue;
        }
        if within_location_clearing(p, 13.0) {
            continue;
        }
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = rng.range(0.75, 1.8);
        commands.spawn((
            Mesh3d(grass[(rng.f() * 3.0) as usize % 3].clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform {
                translation: Vec3::new(p.x, terrain_h(p.x, p.y) - 0.06, p.y),
                rotation: Quat::from_rotation_y(rng.f() * TAU),
                scale: Vec3::new(s, s * rng.range(0.85, 1.35), s),
            },
        ));
    }

    // камешки-валуны: россыпь по всей окружности города, коллизию не занимает
    let mut scatter = Scatter::new(2.6, 1.6);
    let mut placed = 0usize;
    for _ in 0..6000 {
        if placed >= 440 {
            break;
        }
        let a = rng.f() * TAU;
        let r = CLEAR_R - 12.0 + (FOREST_R - CLEAR_R + 12.0) * ops::sqrt(rng.f());
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        if within_location_clearing(p, 10.0) {
            continue;
        }
        if !scatter.insert(p) {
            continue;
        }
        placed += 1;
        let s = rng.range(0.2, 0.65);
        commands.spawn((
            Mesh3d(pebbles[(rng.f() * 3.0) as usize % 3].clone()),
            MeshMaterial3d(art.solid.clone()),
            Transform {
                translation: Vec3::new(p.x, terrain_h(p.x, p.y) - 0.12 * s, p.y),
                rotation: Quat::from_rotation_y(rng.f() * TAU),
                scale: Vec3::new(s, s * rng.range(0.7, 1.0), s),
            },
        ));
    }

    for _ in 0..170 {
        let a = rng.f() * TAU;
        let r = 20.0 + (FOREST_R - 20.0) * ops::sqrt(rng.f());
        let (x, z) = (a.cos() * r, a.sin() * r);
        if within_location_clearing(Vec2::new(x, z), 14.0) {
            continue;
        }
        let s = rng.range(3.0, 11.0);
        commands.spawn((
            Mesh3d(drift.clone()),
            MeshMaterial3d(art.snow_drift.clone()),
            Transform {
                translation: Vec3::new(x, terrain_h(x, z) - s * 0.16, z),
                rotation: Quat::from_rotation_y(rng.f() * TAU),
                scale: Vec3::new(s, s * 0.3, s * rng.range(0.6, 1.0)),
            },
        ));
    }
}

pub fn spawn_snow(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art, rng: &mut Rng) {
    let quad = meshes.add(quad_mesh());
    for _ in 0..950 {
        commands.spawn((
            Mesh3d(quad.clone()),
            MeshMaterial3d(art.flake.clone()),
            Transform::from_scale(Vec3::splat(0.2)),
            bevy::light::NotShadowCaster,
            Flake {
                u: Vec3::new(rng.f(), rng.f(), rng.f()),
                v: rng.range(2.2, 5.4),
                s: rng.range(0.09, 0.24),
                sway: rng.f() * TAU,
            },
            Billboard,
        ));
    }
}

// ---------- системы ----------
pub fn billboards(
    cam: Query<&Transform, With<Camera3d>>,
    mut q: Query<&mut Transform, (With<Billboard>, Without<Camera3d>)>,
) {
    let Ok(c) = cam.single() else { return };
    for mut t in &mut q {
        t.rotation = c.rotation;
    }
}

pub fn snow(
    time: Res<Time>,
    s: Res<Sess>,
    hud: Res<Hud>,
    mut q: Query<(&mut Flake, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let ramp = sim::storm_ramp(s.game.hour / 24.0) as f32;
    let center = Vec3::new(hud.target.x, 26.0, hud.target.y);
    let vol = Vec3::new(190.0, 78.0, 190.0);
    for (mut f, mut tr) in &mut q {
        f.u.y -= (f.v + ramp * 9.0) / vol.y * dt;
        f.u.x += ((t * 0.8 + f.sway).sin() * 0.35 + 0.5 + ramp * 13.0) / vol.x * dt;
        f.u.z += ((t * 0.6 + f.sway * 1.7).cos() * 0.3 + ramp * 3.0) / vol.z * dt;
        f.u = Vec3::new(
            f.u.x.rem_euclid(1.0),
            f.u.y.rem_euclid(1.0),
            f.u.z.rem_euclid(1.0),
        );
        tr.translation = center + (f.u - Vec3::splat(0.5)) * vol;
        let sz = f.s * (1.0 + ramp * 0.4);
        tr.scale = Vec3::new(sz * (1.0 + ramp * 2.6), sz, sz);
    }
}

fn storm_flash(hour: f64) -> f32 {
    let slot = (hour / 2.0).floor() as u64;
    let mut seed = slot.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    seed ^= seed >> 29;
    if seed % 7 != 0 {
        return 0.0;
    }
    (1.0 - ((hour.rem_euclid(2.0) - 0.22).abs() / 0.045)).clamp(0.0, 1.0) as f32
}

/// Солнце, луна, ambient, туман и небо по игровому часу и буре.
pub fn sky_light(
    s: Res<Sess>,
    mut sun_q: Query<&mut Transform, (With<Sun>, Without<Celestial>, Without<Cloud>)>,
    mut light: Query<&mut DirectionalLight, With<Sun>>,
    mut amb: Query<&mut AmbientLight, With<Camera3d>>,
    mut fog: Query<&mut DistanceFog, With<Camera3d>>,
    mut clear: ResMut<ClearColor>,
    mut sky: Query<&mut MeshMaterial3d<StandardMaterial>, (With<Sky>, Without<Cloud>)>,
    mut stars: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<Stars>, Without<Sky>, Without<Cloud>),
    >,
    mut celest: Query<
        (
            &Celestial,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<Sky>, Without<Stars>, Without<Sun>, Without<Cloud>),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cam: Query<
        &Transform,
        (
            With<Camera3d>,
            Without<Sun>,
            Without<Celestial>,
            Without<Cloud>,
        ),
    >,
    mut clouds: Query<
        (&Cloud, &mut Transform, &MeshMaterial3d<StandardMaterial>),
        (With<Cloud>, Without<Camera3d>),
    >,
) {
    let g = &s.game;
    let h = (g.hour % 24.0) as f32;
    let ang = (h - 6.0) / 12.0 * PI;
    let elev = ang.sin();
    let day = (elev * 2.4).clamp(0.0, 1.0);
    let dusk = ((elev.abs() * 5.0).clamp(0.0, 1.0) - 1.0).abs() * (1.0 - day);
    let ramp = sim::storm_ramp(g.hour / 24.0) as f32;
    let flash = storm_flash(g.hour) * ramp;
    let sun_dir = Vec3::new(ang.cos(), elev * 0.85, -0.45).normalize_or_zero();

    if let Ok(mut tr) = sun_q.single_mut() {
        *tr = Transform::from_translation(sun_dir * 120.0).looking_at(Vec3::ZERO, Vec3::Y);
    }
    if let Ok(mut l) = light.single_mut() {
        let warm = c(255, 152, 86);
        let noon = c(216, 230, 252);
        let moon = c(96, 128, 206);
        l.color = if day > 0.02 {
            noon.mix(&warm, (dusk * 1.25).min(1.0))
        } else {
            moon
        };
        // сумерки дают свет сами по себе: солнце у горизонта не освещает верхние грани,
        // и без этой добавки рассвет и закат выглядят как глубокая ночь
        l.illuminance =
            130.0 + (day + dusk * 0.7).min(1.0) * 2100.0 * (1.0 - ramp * 0.5) + flash * 24_000.0;
    }
    let night_amb = c(52, 74, 124);
    let day_amb = c(158, 182, 222);
    if let Ok(mut a) = amb.single_mut() {
        a.color = night_amb
            .mix(&day_amb, day)
            .mix(&c(150, 168, 196), ramp * 0.7);
        a.brightness = 13.0 + day * 24.0 + dusk * 15.0 + ramp * 7.0;
    }

    let horizon_day = c(176, 196, 224);
    let horizon_night = c(12, 19, 40);
    let storm_col = c(150, 166, 188);
    let dusk_col = c(240, 146, 108);
    let fog_col = horizon_night
        .mix(&horizon_day, day)
        .mix(&dusk_col, (dusk * 0.55).min(0.55) * (1.0 - ramp))
        .mix(&storm_col, ramp * 0.85);
    if let Ok(mut f) = fog.single_mut() {
        f.color = fog_col;
        f.falloff = FogFalloff::ExponentialSquared {
            density: 0.0042 + ramp * 0.0038,
        };
    }
    clear.0 = fog_col;

    let cloud_day = c(78, 91, 116).mix(&c(235, 242, 250), day);
    let cloud_storm = cloud_day
        .mix(&c(42, 52, 70), ramp * 0.92)
        .mix(&Color::WHITE, flash * 0.9);
    for (cloud, mut tr, material) in &mut clouds {
        let wind = g.hour as f32 * 0.045 + cloud.phase;
        tr.translation = cloud.origin
            + Vec3::new(
                wind.sin() * cloud.drift * ramp,
                -ramp * 14.0,
                (wind * 0.7).cos() * cloud.drift * 0.45 * ramp,
            );
        tr.scale = Vec3::splat(cloud.scale);
        if let Some(mut mat) = materials.get_mut(&material.0) {
            mat.base_color = cloud_storm;
        }
    }

    if let Ok(m) = sky.single_mut() {
        if let Some(mut mat) = materials.get_mut(&m.0) {
            // на закате небо тянет в тёплую полосу у горизонта, иначе сумерки выходят серыми
            let tint = c(22, 32, 64)
                .mix(&Color::WHITE, day)
                .mix(&c(226, 158, 122), (dusk * 0.55).min(0.55))
                .mix(&c(166, 180, 200), ramp * 0.85);
            mat.base_color = tint;
        }
    }
    if let Ok(m) = stars.single_mut() {
        if let Some(mut mat) = materials.get_mut(&m.0) {
            mat.base_color = ca(255, 255, 255, (1.0 - day) * (1.0 - ramp) * 0.85);
        }
    }
    let Ok(cam_tr) = cam.single() else { return };
    for (cel, mut tr, m) in &mut celest {
        let dir = if cel.0 { sun_dir } else { -sun_dir };
        tr.translation = cam_tr.translation + dir * 820.0;
        let up = if dir.y > -0.02 { 1.0 } else { 0.0 };
        if let Some(mut mat) = materials.get_mut(&m.0) {
            let a = if cel.0 {
                day * (1.0 - ramp * 0.9)
            } else {
                (1.0 - day) * (1.0 - ramp)
            };
            mat.base_color = if cel.0 {
                ca(255, 240, 200, a * up)
            } else {
                ca(228, 238, 255, a * up * 0.9)
            };
        }
    }
}

/// Яркость дня 0..1 по игровому часу.
pub fn daylight(hour: f64) -> f32 {
    let h = (hour % 24.0) as f32;
    ((h - 6.0) / 12.0 * PI)
        .sin()
        .mul_add(2.4, 0.0)
        .clamp(0.0, 1.0)
}

/// Окна и фонари: днём почти не светятся, ночью и в бурю горят тёплым светом.
pub fn window_lights(
    s: Res<Sess>,
    art: Res<Art>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lamps: Query<&mut PointLight, With<super::town::LampLight>>,
    mut last: Local<f32>,
) {
    let g = &s.game;
    let ramp = sim::storm_ramp(g.hour / 24.0) as f32;
    let dark = (1.0 - daylight(g.hour) * (1.0 - ramp * 0.6)).clamp(0.0, 1.0);
    if (dark - *last).abs() < 0.01 {
        return;
    }
    *last = dark;
    if let Some(mut m) = materials.get_mut(&art.window) {
        let k = 0.16 + 0.84 * dark;
        m.emissive = LinearRgba::rgb(1.9 * k, 1.1 * k, 0.4 * k);
    }
    for mut l in &mut lamps {
        l.intensity = 13_000.0 * dark * dark;
    }
}
