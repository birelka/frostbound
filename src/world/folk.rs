//! Жители: всё население городка — от младенцев до стариков, в разной одежде и с инструментом.
//! Не ходят сквозь огонь и постройки, разговаривают, стоят на сходе и голосуют.
//! Один образ = один меш в art.m.person; ноги, кисти и маркеры — дети-сущности с компонентом Part.
use super::fire::puff;
use super::geom::*;
use super::nature::terrain_h;
use super::{Art, Blockers, Kind, N_PLOTS, Plots, RADII, plot_pos};
use crate::{Hud, Rng, Screen, Sess};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Ткани тулупов и кафтанов — приглушённая зимняя гамма города.
pub const COATS: [[u8; 3]; 10] = [
    [176, 84, 60],
    [78, 112, 176],
    [126, 132, 146],
    [198, 152, 72],
    [78, 132, 98],
    [120, 86, 62],
    [92, 96, 112],
    [170, 160, 138],
    [106, 66, 78],
    [66, 92, 84],
];
const SKIN: [[u8; 3]; 4] = [
    [226, 186, 152],
    [208, 164, 132],
    [176, 130, 100],
    [238, 208, 178],
];
const HAIR: [[u8; 3]; 5] = [
    [86, 60, 44],
    [40, 33, 31],
    [152, 112, 66],
    [198, 196, 190],
    [118, 92, 70],
];
const HAT: [[u8; 3]; 6] = [
    [58, 52, 62],
    [96, 66, 48],
    [128, 112, 94],
    [54, 66, 92],
    [132, 74, 66],
    [84, 84, 74],
];
const SCARF: [[u8; 3]; 6] = [
    [214, 178, 96],
    [198, 96, 84],
    [122, 164, 204],
    [216, 214, 222],
    [150, 116, 156],
    [96, 132, 116],
];
const BOOT: [[u8; 3]; 4] = [[44, 38, 36], [86, 58, 40], [112, 106, 112], [58, 64, 74]];
const FUR: [[u8; 3]; 2] = [[238, 232, 220], [186, 172, 150]];
const ACCENT: [[u8; 3]; 2] = [[224, 96, 74], [74, 168, 182]];
const SICK: [u8; 3] = [150, 186, 104];
const WOOD: [u8; 3] = [126, 90, 56];
const STEEL: [u8; 3] = [150, 158, 172];
const LINEN: [u8; 3] = [212, 204, 182];
const BASKET: [u8; 3] = [170, 138, 84];
const BRASS: [u8; 3] = [222, 186, 96];
const ROSE: [u8; 3] = [238, 160, 142];
const INK: [u8; 3] = [30, 26, 28];

const F_TRIM: u8 = 1; // меховая опушка подола, воротника и манжет
const F_APR: u8 = 2; // фартук
const F_SKIRT: u8 = 4; // светлая кайма подола
const F_BABY: u8 = 8; // несёт младенца на бедре
const F_HAIR: u8 = 16; // коса ниже пояса
const F_BEARD: u8 = 32; // борода (у стариков — седая)
const F_PATCH: u8 = 64; // латка и сумка на бедре: признак работяги

/// Классы возраста: младенец, малыш, ребёнок, подросток, взрослый, старик.
const BANDS: [u32; 6] = [40, 78, 215, 330, 915, 1000];
#[derive(Clone, Copy)]
struct Fit {
    h: f32,
    bulk: f32,
    stride: f32,
    spd: f32,
    lean: f32,
    head: f32,
}
/// Доли взрослого роста и пропорции: младенец 0.35, малыш 0.55, ребёнок 0.76, подросток 0.90,
/// взрослый 1.0, старик 0.94 с сутулостью (lean) и коротким шагом.
const FITS: [Fit; 6] = [
    Fit {
        h: 0.35,
        bulk: 0.95,
        stride: 0.0,
        spd: 0.55,
        lean: 0.0,
        head: 1.45,
    },
    Fit {
        h: 0.55,
        bulk: 0.98,
        stride: 0.55,
        spd: 0.62,
        lean: 0.04,
        head: 1.28,
    },
    Fit {
        h: 0.76,
        bulk: 0.93,
        stride: 0.78,
        spd: 0.82,
        lean: 0.0,
        head: 1.14,
    },
    Fit {
        h: 0.90,
        bulk: 0.92,
        stride: 0.90,
        spd: 0.92,
        lean: 0.02,
        head: 1.05,
    },
    Fit {
        h: 1.00,
        bulk: 1.00,
        stride: 1.00,
        spd: 1.00,
        lean: 0.0,
        head: 1.0,
    },
    Fit {
        h: 0.94,
        bulk: 1.02,
        stride: 0.70,
        spd: 0.66,
        lean: 0.2,
        head: 1.02,
    },
];

/// Образ: возраст, ткань, шапка, крой, сумка, инструмент, обувь, шарф, флаги.
#[derive(Clone, Copy)]
struct Spec {
    age: u8,
    coat: u8,
    hat: u8,
    cut: u8,
    pack: u8,
    tool: u8,
    boot: u8,
    scarf: u8,
    fl: u8,
}
const fn sp(
    age: u8,
    coat: u8,
    hat: u8,
    cut: u8,
    pack: u8,
    tool: u8,
    boot: u8,
    scarf: u8,
    fl: u8,
) -> Spec {
    Spec {
        age,
        coat,
        hat,
        cut,
        pack,
        tool,
        boot,
        scarf,
        fl,
    }
}

// крой: 0 тулуп, 1 куртка, 2 сарафан;  шапка: 0 ушанка, 1 капюшон, 2 меховая, 3 вязаная, 4 платок, 5 без шапки
// сумка: 0 нет, 1 через плечо, 2 рюкзак;  инструмент: 0 топор, 1 кирка, 2 лопата, 3 фонарь, 4 прялка, 5 ведро, 6 лукошко, 7 посох
const N_FIG: usize = 21;
const SICK_ADULT: usize = 21;
const SICK_CHILD: usize = 22;
const AGE_BASE: [usize; 6] = [0, 1, 3, 6, 9, 18];
const AGE_N: [usize; 6] = [1, 2, 3, 3, 9, 3];
const N_LEG: usize = 4;
/// Варианты обуви идут после фигур: art.m.person[LEG_BASE + v].
const LEG_BASE: usize = 23;

const SPEC: [Spec; 23] = [
    sp(0, 3, 2, 0, 0, 7, 0, 0, F_TRIM), // младенец в пелёнках
    sp(1, 7, 3, 0, 0, 7, 0, 1, F_TRIM), // малыши
    sp(1, 2, 1, 0, 0, 7, 1, 2, 0),
    sp(2, 4, 3, 0, 1, 6, 0, 0, 0), // дети
    sp(2, 1, 0, 0, 2, 7, 2, 3, F_TRIM),
    sp(2, 9, 4, 2, 0, 5, 3, 4, F_SKIRT),
    sp(3, 6, 0, 0, 1, 0, 0, 1, 0), // подростки
    sp(3, 8, 4, 2, 0, 4, 1, 3, F_HAIR | F_SKIRT),
    sp(3, 8, 1, 1, 2, 2, 2, 0, F_TRIM),
    sp(4, 0, 0, 0, 1, 0, 0, 0, F_TRIM | F_BEARD | F_PATCH), // взрослые — разные ремёсла
    sp(4, 5, 3, 1, 2, 1, 1, 1, F_BEARD | F_PATCH),
    sp(4, 6, 1, 1, 0, 2, 2, 2, F_PATCH),
    sp(4, 7, 5, 2, 1, 4, 0, 3, F_APR | F_SKIRT | F_HAIR),
    sp(4, 1, 0, 0, 2, 6, 1, 4, F_BEARD),
    sp(4, 4, 2, 1, 1, 5, 2, 0, F_TRIM | F_APR | F_PATCH),
    sp(4, 2, 1, 0, 0, 3, 0, 1, F_TRIM | F_BEARD),
    sp(4, 9, 4, 2, 1, 4, 1, 5, F_APR | F_SKIRT | F_HAIR | F_BABY),
    sp(4, 8, 0, 0, 2, 7, 2, 2, F_TRIM | F_BABY | F_PATCH),
    sp(5, 2, 2, 0, 0, 7, 0, 3, F_TRIM | F_BEARD), // старики
    sp(5, 5, 4, 2, 1, 7, 1, 0, F_SKIRT | F_HAIR),
    sp(5, 6, 0, 0, 2, 7, 2, 2, F_TRIM | F_BEARD),
    sp(4, 2, 5, 1, 0, 7, 0, 0, F_BEARD), // больной взрослый
    sp(2, 2, 5, 0, 0, 7, 0, 0, 0),       // больной ребёнок
];

/// Возраст считается только из id, чтобы не changing на ходу.
pub fn age_class(id: usize) -> usize {
    let v = (hash(id as i32, 71) * 1000.0) as u32;
    BANDS.iter().position(|&b| v < b).unwrap_or(4)
}
/// Индекс образа жителя в art.m.person.
pub fn look_for(id: usize) -> usize {
    let a = age_class(id);
    let mut x = (id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 29;
    x ^= x >> 13;
    AGE_BASE[a] + (x as usize % AGE_N[a])
}
fn rgb(a: [u8; 3]) -> Color {
    c(a[0], a[1], a[2])
}
/// Образ жильца внутри дома: (индекс тела, индекс ноги, рост). Взрослые разной одежды.
pub fn resident_look(n: usize) -> (usize, usize, f32) {
    (
        AGE_BASE[4] + (n * 2) % AGE_N[4],
        LEG_BASE + n % N_LEG,
        FITS[4].h,
    )
}
/// Рост меши: нужен, чтобы подогнать под возраст при подмене на больного.
fn spec_h(i: usize) -> f32 {
    FITS[SPEC.get(i).map_or(4, |s| s.age as usize).min(5)].h
}

/// Специальности, которые жители выбирают себе сами: игрок их не назначает.
pub const SPECS: [&str; 6] = [
    "Шахтёр",
    "Лесоруб",
    "Охотник",
    "Лекарь",
    "Разведчик",
    "Оборонщик",
];
pub const NO_SPEC: u8 = 255;

/// Житель выбирает специальность сам — по характеру (id), возрасту и обличью.
/// Дети ещё не определились, пожилые чаще идут в лекари.
fn pick_spec(id: usize, age: usize, look: usize) -> u8 {
    if age < 3 {
        return NO_SPEC;
    }
    let mut h = (id as u32).wrapping_mul(2_654_435_761) ^ (look as u32).wrapping_mul(40_503);
    h ^= h >> 15;
    let mut s = (h % SPECS.len() as u32) as u8;
    if age >= 5 && (h >> 8) % 3 == 0 {
        s = 3;
    }
    s
}

#[derive(Component)]
pub struct Citizen {
    pub id: usize,
    pub target: Vec2,
    pub wait: f32,
    pub spd: f32,
    pub phase: f32,
    pub legs: [Entity; 2],
    pub body: Entity,
    pub frost: Entity,
    pub hands: [Entity; 2],
    pub age: usize,
    pub look: usize,
    pub h: f32,
    pub talk: f32,
    pub face: Vec2,
    pub gest: f32,
    pub word: f32,
    pub retry: f32,
    pub vote: Option<Entity>,
    pub chopping: bool,
    pub chop_phase: f32,
    /// Болен ли сейчас: выставляет `citizens`, читают соседние системы.
    pub sick: bool,
    /// Выбранная самим жителем специальность (индекс в SPECS или NO_SPEC).
    pub spec: u8,
    /// Мастерство в своей специальности, 0..1: растёт со временем.
    pub skill: f32,
}
#[derive(Component)]
pub struct Leg;
#[derive(Component)]
pub struct Body;
#[derive(Component)]
pub struct Frost;
#[derive(Component)]
pub struct NightMarker;
#[derive(Component)]
pub struct SelectionMarker(pub Entity);
/// Любая деталь жителя: одна выборка на ноги, тело, иней, кисти и маркеры.
#[derive(Component)]
pub struct Part {
    pub kind: u8,
    pub t: f32,
    pub a: f32,
}
const K_LEG: u8 = 1;
const K_BODY: u8 = 2;
const K_FROST: u8 = 3;
const K_HAND: u8 = 4;
const K_WORD: u8 = 5;
const K_VOTE: u8 = 6;
/// Базовая частота жестов: кратные ей фазы дают согласованный цикл без скачков.
const WB: f32 = TAU / 16.0;

/// Сходка: только вид, симуляцию этот файл не трогает. until>0 — народ идёт на площадь.
#[derive(Resource)]
pub struct Assembly {
    pub at: Vec2,
    pub until: f32,
    pub topic: u8,
    pub voting: bool,
    pub yes: usize,
    pub no: usize,
}
impl Default for Assembly {
    fn default() -> Self {
        Assembly {
            at: Vec2::ZERO,
            until: 0.0,
            topic: 0,
            voting: false,
            yes: 0,
            no: 0,
        }
    }
}

/// Костры закрыты для жителей даже при пустом Blockers: тот заполняет другая система.
const PIT_R: f32 = 4.6;
const CAMP_R: f32 = 2.2;
const TOWN_R: f32 = RADII[3] + 12.0;

fn camp(k: usize) -> Vec2 {
    let a = TAU * k as f32 / 3.0 + 0.9;
    Vec2::new(a.cos(), a.sin()) * 16.5
}
fn in_fire(p: Vec2) -> bool {
    if p.length_squared() < PIT_R * PIT_R {
        return true;
    }
    (0..3).any(|k| p.distance_squared(camp(k)) < CAMP_R * CAMP_R)
}
/// Выталкивание из кругов огня — наружу по радиусу.
fn leave_fire(p: Vec2) -> Vec2 {
    let mut o = p;
    if o.length_squared() < PIT_R * PIT_R {
        o = if o.length_squared() < 1e-6 {
            Vec2::X * PIT_R
        } else {
            o.normalize() * (PIT_R + 0.02)
        };
    }
    for k in 0..3 {
        let at = camp(k);
        let d = o - at;
        let l = d.length();
        if l < CAMP_R {
            o = at
                + if l < 1e-4 {
                    Vec2::X * CAMP_R
                } else {
                    d * ((CAMP_R + 0.02) / l)
                };
        }
    }
    o
}
/// Свободная от огня точка рядом с `p` — для целей.
fn nudge_fire(p: Vec2) -> Vec2 {
    if !in_fire(p) {
        return p;
    }
    for k in 1..12 {
        let a = TAU * k as f32 / 12.0;
        for r in [1.6f32, 3.2, 5.0] {
            let q = p + Vec2::new(a.cos(), a.sin()) * r;
            if !in_fire(q) {
                return q;
            }
        }
    }
    leave_fire(p)
}
fn rota(d: Vec2, a: f32) -> Vec2 {
    let (s, cc) = a.sin_cos();
    Vec2::new(d.x * cc - d.y * s, d.x * s + d.y * cc)
}
/// Куда сделать шаг: прямо, потом всё сильнее вбок — получается дуга вокруг костра.
fn slide(pos: Vec2, d: Vec2) -> Vec2 {
    let p = leave_fire(pos);
    if !in_fire(p + d * 0.8) && !in_fire(p + d * 1.9) {
        return d;
    }
    for k in 1..6 {
        let a = k as f32 * 0.45;
        for side in [1.0f32, -1.0] {
            let c = rota(d, a * side);
            if !in_fire(p + c * 0.8) && !in_fire(p + c * 1.9) {
                return c;
            }
        }
    }
    if p.length_squared() < 1e-4 {
        Vec2::X
    } else {
        p.normalize()
    }
}
/// Место в толпе: кольцо 0 вокруг оратора, дальше колец больше.
fn ring_of(r: usize) -> (usize, usize) {
    let mut left = r;
    let mut k = 0usize;
    loop {
        let seats = 7 + k * 5;
        if left < seats || k == 6 {
            return (k, left % seats);
        }
        left -= seats;
        k += 1;
    }
}
/// Место в кольце схода: угол и радиус подбираются так, чтобы не на костре.
fn stand_spot(at: Vec2, a: f32, base: f32) -> Option<Vec2> {
    for ri in 0..3 {
        let r = base + ri as f32 * 2.3;
        for k in 0..9 {
            let da = (if k % 2 == 0 { k / 2 } else { -(k / 2 + 1) }) as f32 * 0.34;
            let (s, cc) = (a + da).sin_cos();
            let p = at + Vec2::new(cc, s) * r;
            if !in_fire(p) {
                return Some(p);
            }
        }
    }
    None
}
fn pick(rng: &mut Rng, v: &[Vec2]) -> Vec2 {
    if v.is_empty() {
        return Vec2::ZERO;
    }
    let k = (rng.f() * v.len() as f32) as usize % v.len();
    v[k]
}
/// Новая цель: роль 0 — своё дело, 1 — к медпункту, 2 — на работу.
fn pick_target(
    rng: &mut Rng,
    age: usize,
    role: usize,
    homes: &[Vec2],
    sites: &[Vec2],
    clinics: &[Vec2],
    cold: bool,
    out: bool,
) -> Vec2 {
    let a = rng.f() * TAU;
    let ring = Vec2::new(a.cos(), a.sin());
    let mut p = match role {
        1 if !clinics.is_empty() => {
            let h = pick(rng, clinics);
            let o = h.normalize_or_zero();
            h + o * 3.0 + Vec2::new(-o.y, o.x) * rng.range(-2.2, 2.2)
        }
        2 if !sites.is_empty() => {
            let w = pick(rng, sites);
            let o = w.normalize_or_zero();
            w + o * 3.4 + Vec2::new(-o.y, o.x) * rng.range(-2.4, 2.4)
        }
        _ => {
            if !out {
                ring * rng.range(4.0, 7.2)
            } else if age <= 1 && !homes.is_empty() {
                let h = pick(rng, homes);
                h + h.normalize_or_zero() * rng.range(1.2, 2.6)
            } else if cold {
                ring * rng.range(4.6, 7.4)
            } else if rng.f() < 0.3 && !homes.is_empty() {
                let h = pick(rng, homes);
                let o = h.normalize_or_zero();
                h + o * rng.range(1.8, 3.4) + Vec2::new(-o.y, o.x) * rng.range(-2.6, 2.6)
            } else {
                ring * rng.range(6.4, 11.5) + Vec2::new(rng.range(-2.0, 2.0), rng.range(-2.0, 2.0))
            }
        }
    };
    p = nudge_fire(p);
    if p.length() > TOWN_R - 1.0 {
        p = p.normalize() * (TOWN_R - 1.0);
    }
    p
}
fn ring_point(rng: &mut Rng, r0: f32, r1: f32) -> Vec2 {
    let a = rng.f() * TAU;
    let r = rng.range(r0, r1);
    Vec2::new(a.cos(), a.sin()) * r
}

fn figure(sp: &Spec, sick: bool, bm: &Mesh, sph: &Mesh, cap: &Mesh, cyl: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    let a = sp.age as usize;
    let f = FITS[a.min(5)];
    let h = f.h;
    let bw = h * f.bulk;
    let p3 = |x: f32, y: f32, z: f32| Vec3::new(x * bw, y * h, z * bw);
    let s3 = |x: f32, y: f32, z: f32| Vec3::new(x * bw, y * h, z * bw);
    let vm = |v: Vec3| Vec3::new(v.x * bw, v.y * h, v.z * bw);
    let coat = if sick {
        rgb(SICK)
    } else {
        rgb(COATS[sp.coat as usize % COATS.len()])
    };
    let dark = coat.mix(&Color::BLACK, 0.35);
    let light = coat.mix(&Color::WHITE, 0.18);
    let trim = rgb(FUR[sp.boot as usize % FUR.len()]);
    let skin0 = rgb(SKIN[(sp.boot as usize + sp.scarf as usize) % SKIN.len()]);
    let skin = if sick {
        skin0.mix(&rgb(SICK), 0.4)
    } else {
        skin0
    };
    let hair = rgb(HAIR[(sp.coat as usize + sp.hat as usize) % HAIR.len()]);
    let hatc = rgb(HAT[sp.hat as usize % HAT.len()]);
    let scf = rgb(SCARF[sp.scarf as usize % SCARF.len()]);
    let belt = c(46, 36, 32);
    let ink = rgb(INK);
    let furw = rgb(FUR[0]);
    let hd = 0.4 * f.head;
    let hr = hd * 0.5;
    let hy = 1.62 + hr;
    if a == 0 {
        // колыбель на полозьях, младенец лежит головой к +Z
        let wood = rgb(WOOD);
        let wood2 = wood.mix(&Color::BLACK, 0.3);
        for sx in [-1.0f32, 1.0] {
            b.rot(
                bm,
                Vec3::new(sx * 0.19, 0.02, 0.0),
                Vec3::new(0.05, 0.045, 0.9),
                Quat::IDENTITY,
                wood2,
            );
        }
        b.rot(
            cyl,
            Vec3::new(0.0, 0.17, -0.04),
            Vec3::new(0.44, 0.66, 0.32),
            Quat::from_rotation_x(PI / 2.0),
            wood,
        );
        b.rot(
            bm,
            Vec3::new(0.0, 0.3, 0.27),
            Vec3::new(0.46, 0.12, 0.16),
            Quat::from_rotation_x(-0.18),
            rgb(LINEN),
        );
        b.rot(
            cyl,
            Vec3::new(0.0, 0.26, -0.11),
            Vec3::new(0.34, 0.5, 0.3),
            Quat::from_rotation_x(PI / 2.0),
            coat,
        );
        b.rot(
            bm,
            Vec3::new(0.0, 0.3, -0.05),
            Vec3::new(0.36, 0.11, 0.28),
            Quat::from_rotation_x(PI / 2.0),
            trim,
        );
        b.sized(sph, Vec3::new(0.0, 0.32, 0.21), Vec3::splat(0.2), skin);
        for sx in [-1.0f32, 1.0] {
            b.sized(
                sph,
                Vec3::new(sx * 0.045, 0.34, 0.29),
                Vec3::splat(0.03),
                ink,
            );
        }
        b.sized(
            cyl,
            Vec3::new(0.0, 0.38, 0.2),
            Vec3::new(0.2, 0.11, 0.2),
            trim,
        );
        return b.build();
    }
    // стан и нижний край одежды
    b.sized(cap, p3(0.0, 1.16, 0.0), s3(0.58, 0.48, 0.46), coat);
    b.sized(cyl, p3(0.0, 0.84, 0.0), s3(0.72, 0.34, 0.56), coat);
    match sp.cut {
        0 => {
            b.sized(cyl, p3(0.0, 0.6, 0.0), s3(0.82, 0.52, 0.66), coat);
            b.sized(cyl, p3(0.0, 0.38, 0.0), s3(0.86, 0.07, 0.7), trim);
            b.sized(cyl, p3(0.0, 0.5, 0.0), s3(0.83, 0.06, 0.67), dark);
        }
        1 => {
            b.sized(cyl, p3(0.0, 0.8, 0.0), s3(0.8, 0.34, 0.64), coat);
            if sp.fl & F_TRIM != 0 {
                b.sized(cyl, p3(0.0, 0.66, 0.0), s3(0.84, 0.07, 0.68), trim);
            }
            b.sized(cyl, p3(0.0, 0.655, 0.0), s3(0.81, 0.05, 0.65), dark);
        }
        _ => {
            b.sized(cyl, p3(0.0, 0.62, 0.0), s3(0.9, 0.56, 0.8), coat);
            if sp.fl & F_SKIRT != 0 {
                b.sized(cyl, p3(0.0, 0.36, 0.0), s3(1.02, 0.1, 0.9), light);
            }
            b.sized(cyl, p3(0.0, 0.46, 0.0), s3(0.92, 0.06, 0.82), dark);
        }
    }
    b.sized(bm, p3(0.0, 1.0, 0.0), s3(0.62, 0.07, 0.48), belt);
    b.sized(bm, p3(0.0, 1.0, 0.235), s3(0.1, 0.09, 0.04), rgb(BRASS));
    b.sized(bm, p3(0.0, 1.18, 0.23), s3(0.025, 0.4, 0.02), dark);
    if sp.fl & F_APR != 0 {
        b.sized(bm, p3(0.0, 0.8, 0.31), s3(0.46, 0.48, 0.06), rgb(LINEN));
        b.sized(bm, p3(0.0, 0.57, 0.315), s3(0.47, 0.05, 0.05), dark);
    }
    // кокетка на тон темнее отделяет руки от туловища: без неё силуэт — один ком
    b.sized(bm, p3(0.0, 1.29, 0.0), s3(0.72, 0.055, 0.49), dark);
    if sp.cut != 2 {
        // застёжка — единственная читаемая с дистанции вертикаль на одежде
        b.sized(bm, p3(0.0, 0.86, 0.288), s3(0.07, 0.5, 0.05), dark);
        b.sized(
            sph,
            p3(0.0, 1.02, 0.312),
            s3(0.042, 0.042, 0.042),
            rgb(BRASS),
        );
        b.sized(sph, p3(0.0, 0.84, 0.316), s3(0.042, 0.042, 0.042), trim);
    } else {
        b.sized(bm, p3(0.0, 1.3, 0.2), s3(0.42, 0.06, 0.06), scf);
    }
    if sp.fl & F_PATCH != 0 {
        // ремень через плечо и подсумок у бедра: работяга узнаваем и со спины
        strut(
            &mut b,
            bm,
            p3(-0.26, 1.33, 0.08),
            p3(0.26, 0.99, -0.08),
            0.045,
            belt,
        );
        b.sized(bm, p3(-0.34, 0.9, 0.02), s3(0.17, 0.21, 0.15), belt);
        b.sized(bm, p3(-0.34, 1.0, 0.02), s3(0.18, 0.04, 0.16), dark);
        b.sized(bm, p3(0.3, 0.74, 0.22), s3(0.15, 0.17, 0.04), light);
    }
    // руки: правая согнута под ношу
    for sx in [-1.0f32, 1.0] {
        let hold = sx > 0.0 && sp.tool != 7;
        let q = Quat::from_rotation_y(sx * 0.12)
            * Quat::from_rotation_x(if hold { -0.62 } else { -0.16 });
        let sh = p3(sx * 0.35, 1.18, 0.0);
        let mid = sh + vm(q * Vec3::new(0.0, -0.28, 0.0));
        b.rot(bm, mid, s3(0.16, 0.56, 0.18), q, light);
        // плечевой шов и манжета: рука должна читаться отдельно от станa
        b.rot(
            bm,
            sh + vm(q * Vec3::new(0.0, -0.05, 0.0)),
            s3(0.17, 0.05, 0.19),
            q,
            dark,
        );
        let cuff = if sp.fl & F_TRIM != 0 {
            trim
        } else {
            coat.mix(&Color::BLACK, 0.28)
        };
        b.rot(
            cyl,
            sh + vm(q * Vec3::new(0.0, -0.46, 0.0)),
            s3(0.2, 0.09, 0.2),
            q,
            cuff,
        );
        b.sized(
            sph,
            sh + vm(q * Vec3::new(0.0, -0.56, 0.0)),
            s3(0.18, 0.18, 0.18),
            c(78, 62, 52),
        );
    }
    // инструмент — узнаваемые силуэты
    match sp.tool {
        0 => {
            b.rot(
                bm,
                p3(0.42, 0.86, 0.36),
                s3(0.06, 0.62, 0.06),
                Quat::from_rotation_x(0.14),
                rgb(WOOD),
            );
            b.rot(
                bm,
                p3(0.44, 1.12, 0.4),
                s3(0.2, 0.22, 0.06),
                Quat::from_rotation_x(0.14),
                rgb(STEEL),
            );
        }
        1 => {
            b.rot(
                bm,
                p3(0.42, 0.86, 0.34),
                s3(0.06, 0.66, 0.06),
                Quat::from_rotation_x(0.1),
                rgb(WOOD),
            );
            b.rot(
                bm,
                p3(0.42, 1.18, 0.36),
                s3(0.52, 0.08, 0.09),
                Quat::from_rotation_z(0.06),
                rgb(STEEL),
            );
        }
        2 => {
            b.rot(
                bm,
                p3(0.44, 0.86, 0.36),
                s3(0.07, 0.8, 0.07),
                Quat::from_rotation_x(0.18),
                rgb(WOOD),
            );
            b.rot(
                bm,
                p3(0.46, 0.44, 0.5),
                s3(0.28, 0.32, 0.06),
                Quat::from_rotation_x(0.72),
                rgb(STEEL),
            );
        }
        3 => {
            b.rot(
                bm,
                p3(0.42, 0.96, 0.34),
                s3(0.05, 0.6, 0.05),
                Quat::IDENTITY,
                rgb(WOOD),
            );
            b.sized(bm, p3(0.42, 1.3, 0.36), s3(0.17, 0.2, 0.17), rgb(BRASS));
            b.sized(
                sph,
                p3(0.42, 1.3, 0.45),
                s3(0.11, 0.13, 0.08),
                c(255, 214, 130),
            );
        }
        4 => {
            b.rot(
                bm,
                p3(0.4, 0.9, 0.3),
                s3(0.05, 0.5, 0.05),
                Quat::from_rotation_x(0.24),
                rgb(WOOD),
            );
            b.sized(bm, p3(0.4, 1.14, 0.38), s3(0.26, 0.05, 0.05), rgb(WOOD));
            b.sized(sph, p3(0.4, 1.14, 0.46), s3(0.09, 0.09, 0.09), rgb(LINEN));
        }
        5 => {
            b.sized(cyl, p3(0.42, 0.44, 0.36), s3(0.26, 0.3, 0.26), rgb(STEEL));
        }
        6 => {
            b.sized(cyl, p3(0.44, 0.52, 0.34), s3(0.3, 0.26, 0.3), rgb(BASKET));
            b.rot(
                bm,
                p3(0.44, 0.68, 0.34),
                s3(0.34, 0.05, 0.05),
                Quat::from_rotation_z(0.4),
                rgb(WOOD),
            );
        }
        _ => {
            if a == 5 || sp.pack == 0 {
                b.rot(
                    bm,
                    p3(0.46, 0.86, 0.3),
                    s3(0.05, 1.05, 0.05),
                    Quat::from_rotation_x(0.05),
                    rgb(WOOD),
                );
            }
        }
    }
    // воротник, шарф
    b.sized(
        cyl,
        p3(0.0, hy - hr * 1.1, 0.0),
        s3(0.5, 0.14, 0.44),
        if sp.fl & F_TRIM != 0 { furw } else { dark },
    );
    b.sized(bm, p3(0.0, hy - hr * 1.02, 0.17), s3(0.34, 0.1, 0.12), scf);
    b.rot(
        bm,
        p3(0.16, hy - hr * 2.6, 0.22),
        s3(0.12, 0.36, 0.05),
        Quat::from_rotation_z(0.08),
        scf,
    );
    // лицо
    b.sized(sph, p3(0.0, hy, 0.0), s3(hd, hd, hd), skin);
    for sx in [-1.0f32, 1.0] {
        b.sized(
            sph,
            p3(sx * 0.075, hy + 0.03, hr * 0.84),
            s3(0.05, 0.05, 0.05),
            ink,
        );
        b.sized(
            sph,
            p3(sx * 0.12, hy - 0.03, hr * 0.8),
            s3(0.07, 0.07, 0.07),
            rgb(ROSE),
        );
    }
    b.sized(
        sph,
        p3(0.0, hy - 0.02, hr * 0.94),
        s3(0.06, 0.06, 0.06),
        skin0.mix(&Color::BLACK, 0.12),
    );
    b.sized(sph, p3(0.0, hy + 0.02, -0.06), s3(0.39, 0.36, 0.34), hair);
    if sp.fl & F_HAIR != 0 {
        b.sized(cyl, p3(0.0, hy - 0.34, -0.2), s3(0.42, 0.62, 0.3), hair);
    }
    if sp.fl & F_BEARD != 0 {
        // у стариков борода седая, у взрослых — в тон волосам
        let br = if a == 5 {
            hair.mix(&Color::WHITE, 0.62)
        } else {
            hair.mix(&Color::BLACK, 0.1)
        };
        b.sized(
            cap,
            p3(0.0, hy - hr * 0.62, hr * 0.62),
            s3(hd * 0.58, hd * 0.62, hd * 0.46),
            br,
        );
        b.sized(
            bm,
            p3(0.0, hy - hr * 0.16, hr * 0.9),
            s3(hd * 0.52, hd * 0.14, hd * 0.18),
            br,
        );
    }
    for sx in [-1.0f32, 1.0] {
        b.sized(
            bm,
            p3(sx * 0.078, hy + hr * 0.36, hr * 0.9),
            s3(0.075, 0.026, 0.06),
            hair,
        );
    }
    // полоса тени по краю шапки: без неё лицо и головной убор читаются одним пятном
    b.sized(
        cyl,
        p3(0.0, hy + hr * 0.52, hr * 0.06),
        s3(hd * 1.02, hd * 0.12, hd * 0.98),
        skin0.mix(&Color::BLACK, 0.34),
    );
    match sp.hat {
        0 => {
            // ушанка: тулья, меховой верх, наушники, назатыник
            b.sized(
                cyl,
                p3(0.0, hy + hr * 0.7, 0.0),
                s3(hd * 1.06, hd * 0.62, hd * 1.0),
                hatc,
            );
            b.sized(
                cyl,
                p3(0.0, hy + hr * 1.16, 0.0),
                s3(hd * 0.86, hd * 0.24, hd * 0.86),
                furw,
            );
            for sx in [-1.0f32, 1.0] {
                b.sized(
                    cyl,
                    p3(sx * hd * 0.52, hy - hr * 0.12, -hd * 0.04),
                    s3(hd * 0.32, hd * 0.85, hd * 0.3),
                    hatc,
                );
            }
            b.sized(
                bm,
                p3(0.0, hy + hr * 0.32, hd * 0.44),
                s3(hd * 0.8, hd * 0.3, hd * 0.2),
                furw,
            );
        }
        1 => {
            // капюшон: задняя половина + меховые дужки у лица
            b.sized(
                sph,
                p3(0.0, hy + hr * 0.3, -hr * 0.52),
                s3(hd * 1.24, hd * 1.2, hd * 1.06),
                light,
            );
            b.sized(
                cyl,
                p3(0.0, hy + hr * 1.0, -hr * 0.18),
                s3(hd * 1.3, hd * 0.3, hd * 1.2),
                light,
            );
            for sx in [-1.0f32, 1.0] {
                b.sized(
                    cyl,
                    p3(sx * hr * 0.84, hy + hr * 0.1, hr * 0.26),
                    s3(hd * 0.26, hd * 1.1, hd * 0.26),
                    furw,
                );
            }
        }
        2 => {
            b.sized(
                sph,
                p3(0.0, hy + hr * 0.44, -hr * 0.14),
                s3(hd * 1.12, hd * 1.0, hd * 1.06),
                trim,
            );
        }
        3 => {
            b.sized(
                cyl,
                p3(0.0, hy + hr * 0.62, 0.0),
                s3(hd * 1.04, hd * 0.72, hd * 1.0),
                hatc,
            );
            b.sized(
                cyl,
                p3(0.0, hy + hr * 0.26, 0.0),
                s3(hd * 1.1, hd * 0.26, hd * 1.06),
                rgb(ACCENT[sp.boot as usize % ACCENT.len()]),
            );
            b.sized(
                sph,
                p3(0.0, hy + hr * 1.24, 0.0),
                s3(hd * 0.3, hd * 0.3, hd * 0.3),
                furw,
            );
        }
        4 => {
            // платок: верх, узел надо лбом, концы сзади
            b.sized(
                sph,
                p3(0.0, hy + hr * 0.24, -hr * 0.28),
                s3(hd * 1.1, hd * 1.02, hd * 1.0),
                scf,
            );
            b.sized(
                bm,
                p3(0.0, hy + hr * 0.5, hr * 0.66),
                s3(hd * 0.3, hd * 0.24, hd * 0.2),
                scf,
            );
            b.sized(
                bm,
                p3(0.0, hy - hr * 0.9, -hd * 0.48),
                s3(hd * 0.7, hd * 0.6, hd * 0.2),
                scf,
            );
        }
        _ => {
            b.sized(
                sph,
                p3(0.0, hy + hr * 0.3, -hr * 0.1),
                s3(hd * 1.14, hd * 1.02, hd * 1.1),
                hair,
            );
        }
    }
    if sp.hat != 1 {
        // капюшон спущен на спину: вид сзади перестаёт быть плоским
        b.sized(
            sph,
            p3(0.0, 1.16, -0.26),
            s3(0.5, 0.44, 0.3),
            coat.mix(&Color::BLACK, 0.22),
        );
        b.sized(bm, p3(0.0, 1.34, -0.2), s3(0.36, 0.08, 0.24), dark);
    }
    match sp.pack {
        1 => {
            strut(
                &mut b,
                bm,
                p3(-0.3, 1.4, 0.12),
                p3(0.3, 1.0, -0.12),
                0.05,
                belt,
            );
            b.sized(bm, p3(0.34, 0.92, -0.06), s3(0.3, 0.26, 0.16), rgb(BASKET));
            b.sized(bm, p3(0.35, 1.04, -0.05), s3(0.28, 0.06, 0.18), dark);
        }
        2 => {
            b.sized(bm, p3(0.0, 1.24, -0.28), s3(0.34, 0.42, 0.18), dark);
            b.sized(bm, p3(0.0, 1.4, -0.28), s3(0.3, 0.08, 0.2), belt);
        }
        _ => {}
    }
    if sp.fl & F_BABY != 0 {
        // младенец на бедре, лицом к матери
        let baby = rgb(SKIN[(sp.coat as usize) % SKIN.len()]);
        b.sized(cap, p3(-0.4, 0.94, 0.16), s3(0.24, 0.34, 0.22), rgb(LINEN));
        b.sized(bm, p3(-0.4, 0.82, 0.16), s3(0.28, 0.08, 0.26), trim);
        b.sized(sph, p3(-0.4, 1.2, 0.19), s3(0.17, 0.17, 0.17), baby);
        b.sized(
            cyl,
            p3(-0.4, 1.25, 0.18),
            s3(0.17, 0.09, 0.17),
            rgb(COATS[sp.scarf as usize % COATS.len()]),
        );
    }
    b.build()
}

/// Ноги одной формы, но разной обуви.
fn leg_variant(bm: &Mesh, tone: [u8; 3], cuff: [u8; 3]) -> Mesh {
    let mut b = MeshBuf::new();
    let hide = c(52, 48, 56);
    b.sized(
        bm,
        Vec3::new(0.0, -0.36, 0.0),
        Vec3::new(0.18, 0.72, 0.2),
        hide,
    );
    // складка на колене светлее: нога перестаёт быть палкой
    b.sized(
        bm,
        Vec3::new(0.0, -0.34, 0.101),
        Vec3::new(0.15, 0.1, 0.02),
        hide.mix(&Color::WHITE, 0.18),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.62, 0.03),
        Vec3::new(0.21, 0.2, 0.3),
        rgb(tone),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.24, 0.07, 0.28),
        rgb(cuff),
    );
    // подошва шире голенища и в тон снежной тени: валенок не должен висеть над землёй
    b.sized(
        bm,
        Vec3::new(0.0, -0.702, 0.05),
        Vec3::new(0.24, 0.036, 0.34),
        c(26, 24, 28),
    );
    b.build()
}

pub fn leg_mesh(bm: &Mesh) -> Mesh {
    let mut b = MeshBuf::new();
    b.sized(
        bm,
        Vec3::new(0.0, -0.36, 0.0),
        Vec3::new(0.18, 0.72, 0.2),
        c(52, 48, 56),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.68, 0.05),
        Vec3::new(0.21, 0.16, 0.3),
        rgb(BOOT[0]),
    );
    b.sized(
        bm,
        Vec3::new(0.0, -0.702, 0.05),
        Vec3::new(0.24, 0.036, 0.34),
        c(26, 24, 28),
    );
    b.build()
}

/// 23 образа + 4 варианта обуви = 27 мешей; дальше все жители переиспользуют Handle.
pub fn person_mesh_list(bm: &Mesh, sph: &Mesh, cap: &Mesh, cyl: &Mesh) -> Vec<Mesh> {
    let mut v: Vec<Mesh> = Vec::with_capacity(LEG_BASE + N_LEG);
    for (i, s) in SPEC.iter().enumerate() {
        v.push(figure(s, i >= N_FIG, bm, sph, cap, cyl));
    }
    for k in 0..N_LEG {
        let cuff = if k % 2 == 0 { FUR[0] } else { LINEN };
        v.push(leg_variant(bm, BOOT[k % BOOT.len()], cuff));
    }
    v
}

fn part(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
    hidden: bool,
    kind: u8,
    a: f32,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            tf,
            if hidden {
                Visibility::Hidden
            } else {
                Visibility::Visible
            },
            Part { kind, t: 0.0, a },
        ))
        .id()
}

pub fn spawn_citizen(
    commands: &mut Commands,
    art: &Art,
    rng: &mut Rng,
    id: usize,
    pos: Vec2,
) -> Entity {
    let look = look_for(id);
    let sp = SPEC[look];
    let f = FITS[sp.age as usize];
    let h = f.h;
    let root = commands
        .spawn((
            Transform::from_xyz(pos.x, terrain_h(pos.x, pos.y), pos.y),
            Visibility::default(),
        ))
        .id();
    let body = art
        .m
        .person
        .get(look)
        .cloned()
        .unwrap_or_else(|| art.m.leg.clone());
    let body = part(
        commands,
        body,
        art.solid.clone(),
        Transform::IDENTITY,
        false,
        K_BODY,
        1.0,
    );
    // младенец спелёнут: ноги и кисти есть, но скрыты — так проще с иерархией
    let mut legs = [Entity::PLACEHOLDER; 2];
    let mut hands = [Entity::PLACEHOLDER; 2];
    let ls = 0.98 * h;
    for (k, sx) in [-1.0f32, 1.0].iter().enumerate() {
        let mesh = art
            .m
            .person
            .get(LEG_BASE + (id + k) % N_LEG)
            .cloned()
            .unwrap_or_else(|| art.m.leg.clone());
        legs[k] = part(
            commands,
            mesh,
            art.solid.clone(),
            Transform::from_xyz(sx * 0.14 * h, 0.72 * h, 0.0).with_scale(Vec3::splat(ls)),
            sp.age == 0,
            K_LEG,
            ls,
        );
        hands[k] = part(
            commands,
            art.m.pip.clone(),
            art.solid.clone(),
            Transform::from_xyz(sx * 0.3 * h, 0.9 * h, 0.14 * h).with_scale(Vec3::splat(0.17 * h)),
            true,
            K_HAND,
            h,
        );
    }
    let frost = part(
        commands,
        art.m.frost.clone(),
        art.frost.clone(),
        Transform::from_xyz(0.0, 1.1 * h, 0.0).with_scale(Vec3::new(0.8 * h, 1.05 * h, 0.66 * h)),
        sp.age == 0,
        K_FROST,
        h,
    );
    let night_marker = commands
        .spawn((
            Mesh3d(art.m.ring.clone()),
            MeshMaterial3d(art.glow_ring.clone()),
            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(0.78)),
            Visibility::Hidden,
            NightMarker,
            bevy::light::NotShadowCaster,
        ))
        .id();
    let selection_marker = commands
        .spawn((
            Mesh3d(art.m.ring.clone()),
            MeshMaterial3d(art.glow_ring.clone()),
            Transform::from_xyz(0.0, 0.1, 0.0).with_scale(Vec3::splat(1.55)),
            Visibility::Hidden,
            SelectionMarker(root),
            bevy::light::NotShadowCaster,
        ))
        .id();
    commands.entity(root).add_children(&[
        body,
        legs[0],
        legs[1],
        hands[0],
        hands[1],
        frost,
        night_marker,
        selection_marker,
    ]);
    // маркеры для внешних систем: ноги, тело и иней различимы и без Part
    commands.entity(body).insert(Body);
    commands.entity(frost).insert(Frost);
    for l in legs {
        commands.entity(l).insert(Leg);
    }
    let a = rng.f() * TAU;
    commands.entity(root).insert(Citizen {
        id,
        // у младенца wait<0 означает «ещё не пристроен в колыбель»
        target: if sp.age == 0 {
            pos
        } else {
            pos + Vec2::new(a.cos(), a.sin()) * rng.range(1.5, 4.0)
        },
        wait: if sp.age == 0 {
            -1.0
        } else {
            rng.range(0.0, 3.0)
        },
        spd: 3.4 + (id % 7) as f32 * 0.3,
        phase: rng.f() * TAU,
        legs,
        body,
        frost,
        hands,
        age: sp.age as usize,
        look,
        h,
        talk: 0.0,
        face: Vec2::ZERO,
        gest: rng.f() * 60.0,
        word: rng.f(),
        retry: 4.0,
        vote: None,
        chopping: false,
        chop_phase: 0.0,
        sick: false,
        spec: pick_spec(id, sp.age as usize, look),
        skill: 0.12 + rng.f() * 0.22,
    });
    root
}

pub fn night_markers(sess: Res<Sess>, mut q: Query<&mut Visibility, With<NightMarker>>) {
    let hour = sess.game.hour.rem_euclid(24.0);
    let visible = hour >= 19.0 || hour < 6.0;
    for mut visibility in &mut q {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn selected_markers(
    sel: Res<super::chores::Sel>,
    mut q: Query<(&SelectionMarker, &mut Visibility)>,
) {
    for (marker, mut visibility) in &mut q {
        *visibility = if sel.1.contains(&marker.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn citizens(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    s: Res<Sess>,
    mut hud: ResMut<Hud>,
    plots: Res<Plots>,
    blockers: Res<Blockers>,
    asm: Res<Assembly>,
    layer: Res<super::layer::SnowLayer>,
    mut rng: ResMut<Rng>,
    mut q: Query<(Entity, &mut Citizen, &mut Transform), Without<Part>>,
    mut parts: Query<
        (
            Entity,
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut Part,
        ),
        With<Part>,
    >,
    mut last_dead: Local<usize>,
    mut next_id: Local<usize>,
) {
    let g = &s.game;
    let paused = hud.screen == Screen::Play && s.speed == 0;
    let dt = if paused { 0.0 } else { time.delta_secs() };
    let dt = dt.min(0.12); // редкий длинный кадр не должен «протащить» сквозь костёр
    let t = time.elapsed_secs();
    let want = (g.total().round() as usize).min(80);
    let have = q.iter().count();
    let dead_now = g.dead as usize;
    if dead_now < *last_dead {
        *last_dead = dead_now;
    }
    let mut new_dead = dead_now - *last_dead;
    *last_dead = dead_now;

    if have > want {
        let mut ents: Vec<(Entity, Vec3)> =
            q.iter().map(|(e, _, tr)| (e, tr.translation)).collect();
        for _ in 0..(have - want) {
            if ents.is_empty() {
                break;
            }
            let k = (rng.f() * ents.len() as f32) as usize % ents.len();
            let (e, p) = ents.swap_remove(k);
            commands.entity(e).despawn();
            if new_dead > 0 {
                new_dead -= 1;
                puff(
                    &mut commands,
                    &art,
                    p,
                    Vec3::ZERO,
                    45.0,
                    1.1,
                    0.0,
                    0.8,
                    true,
                    false,
                );
                puff(
                    &mut commands,
                    &art,
                    p + Vec3::Y * 0.6,
                    Vec3::new(0.0, 1.2, 0.0),
                    4.0,
                    1.6,
                    1.6,
                    0.4,
                    false,
                    false,
                );
            }
        }
    }
    if have < want {
        for _ in 0..2.min(want - have) {
            // рождаются в городе, но не на костре
            let pos = nudge_fire(ring_point(&mut rng, 20.0, 34.0));
            let id = *next_id;
            *next_id += 1;
            spawn_citizen(&mut commands, &art, &mut rng, id, pos);
        }
    }

    let cnt = have.max(1) as f32;
    let tot = g.total().max(1.0) as f32;
    let sick_n = (((g.sick as f32 / tot) * cnt).round() as usize).min(have);
    let work_n = (((g.assigned() as f32 / tot) * cnt).round() as usize).min(have - sick_n);
    let mut work_sites: Vec<Vec2> = vec![];
    let mut clinics: Vec<Vec2> = vec![];
    let mut homes: Vec<Vec2> = vec![];
    for (i, &slot) in plots.slots.iter().enumerate().take(N_PLOTS) {
        if let Some(Kind::B(b)) = slot {
            let pp = plot_pos(i);
            homes.push(pp);
            if g.work[b] > 0 {
                let w = ((g.work[b] as f32 / g.count[b].max(1) as f32).round() as usize).max(1);
                for _ in 0..w {
                    work_sites.push(pp);
                }
            }
            if b == 5 {
                clinics.push(pp);
            }
        }
    }
    let cold2 = g.cold_level() == 2;
    let (storm, _) = g.storm_info();
    let night = g.hour < 5.5 || g.hour > 21.0;
    let out = !storm && !night;
    let gather = asm.until > 0.0 && asm.at.length() < TOWN_R;

    // снимок позиций до движения: пары для разговора и порядок в кольце схода
    let n = have;
    let mut ps: Vec<Vec2> = Vec::with_capacity(n);
    let mut idle: Vec<bool> = Vec::with_capacity(n);
    let mut talk0: Vec<f32> = Vec::with_capacity(n);
    let mut attend: Vec<bool> = Vec::with_capacity(n);
    let mut ages: Vec<usize> = Vec::with_capacity(n);
    for (i, (_, c_, tr)) in q.iter().enumerate() {
        ps.push(Vec2::new(tr.translation.x, tr.translation.z));
        idle.push(i >= sick_n && (i >= sick_n + work_n || work_sites.is_empty()));
        talk0.push(c_.talk);
        ages.push(c_.age);
        // больные (первые sick_n) на сходку не идут
        attend.push(c_.age >= 2 && i >= sick_n);
    }
    let mut buckets = [0usize; 6];
    for &a in &ages {
        buckets[a.min(5)] += 1;
    }
    hud.live_pop = have;
    hud.ages = buckets;
    hud.sick_live = sick_n;
    hud.work_live = work_n;
    // взрослые во внутренних кольцах, дети сзади
    let mut order: Vec<usize> = Vec::with_capacity(n);
    for band in 0..2 {
        for i in 0..n {
            if attend[i] && (ages[i] >= 3) == (band == 0) {
                order.push(i);
            }
        }
    }
    let mut rank = vec![usize::MAX; n];
    for (r, &i) in order.iter().enumerate() {
        rank[i] = r;
    }
    let mut pair: Vec<Option<usize>> = vec![None; n];
    if !gather && dt > 0.0 {
        let mut busy = vec![false; n];
        for i in 0..n {
            if busy[i] || !idle[i] || talk0[i] > 0.0 || !attend[i] {
                continue;
            }
            let mut best: Option<(usize, f32)> = None;
            for j in (i + 1)..n {
                if busy[j] || !idle[j] || talk0[j] > 0.0 || !attend[j] {
                    continue;
                }
                let d = ps[i].distance(ps[j]);
                if d < 1.6 && best.map_or(true, |b| d < b.1) {
                    best = Some((j, d));
                }
            }
            if let Some((j, _)) = best {
                pair[i] = Some(j);
                pair[j] = Some(i);
                busy[i] = true;
                busy[j] = true;
            }
        }
        // к паре подваливает третий: разговор на троих у забора
        for i in 0..n {
            let Some(j) = pair[i] else { continue };
            if j < i {
                continue;
            }
            for k in 0..n {
                if pair[k].is_some() || !idle[k] || talk0[k] > 0.0 || !attend[k] {
                    continue;
                }
                let di = ps[k].distance(ps[i]);
                let dj = ps[k].distance(ps[j]);
                if di < 1.6 || dj < 1.6 {
                    pair[k] = Some(if di <= dj { i } else { j });
                    break;
                }
            }
        }
    }

    for (idx, (ent, mut c_, mut tr)) in q.iter_mut().enumerate() {
        let f = FITS[c_.age.min(5)];
        let sick = idx < sick_n && c_.age >= 2;
        c_.sick = sick;
        if c_.spec != NO_SPEC && !sick {
            c_.skill = (c_.skill + dt * 0.0035).min(1.0);
        }
        let working = !sick && idx < sick_n + work_n && !work_sites.is_empty();
        let role = if sick {
            1
        } else if working {
            2
        } else {
            0
        };
        let pos = Vec2::new(tr.translation.x, tr.translation.z);
        c_.gest += dt;
        // все фазы кратны WB, цикл укладывается в 16 единиц без скачка
        if c_.gest > 16.0 {
            c_.gest -= 16.0;
        }

        // младенцу один раз выделяется колыбель у порога — дальше он лежит
        if c_.age == 0 && c_.wait < 0.0 {
            c_.wait = 0.0;
            let base = if homes.is_empty() {
                ring_point(&mut rng, 5.0, 7.5)
            } else {
                pick(&mut rng, &homes)
            };
            let o = base.normalize_or_zero();
            let mut spot = nudge_fire(
                base + o * 1.5 + Vec2::new(-o.y, o.x) * ((c_.id % 5) as f32 - 2.0) * 0.6,
            );
            spot = leave_fire(blockers.push_out(spot, 0.34));
            c_.target = spot;
            tr.translation.x = spot.x;
            tr.translation.z = spot.y;
            tr.rotation = Quat::from_rotation_y(ops::atan2(-o.x, -o.y)); // изголовьем к дому
        }

        // сходка: своё место в кольце, взрослые ближе к оратору
        let mut stand: Option<Vec2> = None;
        if gather && idx < n {
            let r = rank[idx];
            if r != usize::MAX {
                let (ring, seat) = ring_of(r);
                let a = TAU * seat as f32 / (7 + ring * 5) as f32 + ring as f32 * 0.42;
                stand = stand_spot(asm.at, a, 2.8 + ring as f32 * 2.3);
            }
        }

        // разговор: стоят, смотрят друг на друга, жестикулируют
        let mut talking = false;
        if c_.age > 0 {
            if c_.talk > 0.0 {
                c_.talk -= dt;
                talking = c_.talk > 0.0;
            } else if let Some(j) = pair.get(idx).copied().flatten() {
                c_.talk = rng.range(5.0, 9.0);
                c_.face = ps[j] - pos;
                talking = true;
            }
        }
        let voting = gather && asm.voting && stand.is_some() && c_.age >= 3;
        let raise = voting && (c_.gest * 3.0 * WB + c_.phase).sin() > 0.1;

        let tgt = stand.unwrap_or(c_.target);
        let stop_r = if stand.is_some() { 0.32 } else { 0.5 };
        let mut dir = Vec2::ZERO;
        let mut walking = false;
        let dl = tgt.distance(pos);
        if c_.age == 0 {
            // колыбель стоит: младенец не ходит
        } else if talking {
            c_.wait = c_.wait.max(0.5);
        } else if dl > stop_r && dt > 0.0 {
            let goal = blockers.avoid(pos, tgt, 0.32);
            let mut v = goal - pos;
            let l = v.length();
            if l > 0.03 {
                v /= l;
                dir = slide(pos, v);
                walking = true;
            }
        }
        if !walking && c_.age > 0 && !talking {
            if c_.wait <= 0.0 {
                // цель не должна лежать внутри круга постройки или дерева — иначе житель у стены дёргается
                c_.target = blockers.push_out(
                    pick_target(
                        &mut rng,
                        c_.age,
                        role,
                        &homes,
                        &work_sites,
                        &clinics,
                        cold2,
                        out,
                    ),
                    0.45,
                );
                c_.wait = rng.range(2.0, 6.0);
                c_.retry = 4.0;
            } else {
                c_.wait -= dt;
            }
        }

        let mut np = pos;
        if walking && dt > 0.0 {
            let speed =
                c_.spd * f.spd * if sick { 0.55 } else { 1.0 } * if cold2 { 0.85 } else { 1.0 };
            let step = (speed * dt).min(dl);
            np += dir * step;
            np = leave_fire(np);
            np = leave_fire(blockers.push_out(np, 0.30));
            let r = np.length();
            if r > TOWN_R {
                np *= TOWN_R / r;
            }
            // стоим у препятствия — меняем цель быстрее, чем в обычном режиме
            if stand.is_none() {
                if tgt.distance(np) < dl - step * 0.5 {
                    c_.retry -= dt;
                } else {
                    c_.retry -= dt * 3.0;
                }
                if c_.retry <= 0.0 {
                    c_.target = blockers.push_out(
                        pick_target(
                            &mut rng,
                            c_.age,
                            role,
                            &homes,
                            &work_sites,
                            &clinics,
                            cold2,
                            out,
                        ),
                        0.45,
                    );
                    c_.retry = 4.0;
                }
            }
            tr.translation.x = np.x;
            tr.translation.z = np.y;
        }
        // в глубоком снегу ноги проваливаются; на тропинках и расчищенном — нет
        tr.translation.y = terrain_h(tr.translation.x, tr.translation.z)
            + 0.55 * layer.h_at(tr.translation.x, tr.translation.z);

        let gait = t * 9.0 + c_.phase;
        if dt > 0.0 {
            tr.translation.y += if walking {
                0.055 * gait.sin().abs() * f.h
            } else {
                0.0
            } + if raise {
                0.05 * f.h * (c_.gest * 8.0 * WB).sin().abs()
            } else {
                0.0
            };

            let cur = tr.rotation.to_euler(EulerRot::YXZ).0;
            let to_face = if talking {
                c_.face
            } else if stand.is_some() {
                asm.at - np
            } else if walking {
                dir
            } else {
                Vec2::ZERO
            };
            if to_face.length_squared() > 1e-4 {
                let want_yaw = ops::atan2(to_face.x, to_face.y);
                let dy = (want_yaw - cur + PI).rem_euclid(TAU) - PI;
                tr.rotation = Quat::from_rotation_y(cur + dy.clamp(-7.0 * dt, 7.0 * dt));
            }

            for (k, le) in c_.legs.iter().enumerate() {
                if let Ok((_, mut ltf, _, _, _)) = parts.get_mut(*le) {
                    let swing = f.stride * 0.55 * (gait + k as f32 * PI).sin();
                    ltf.rotation = Quat::from_rotation_x(swing);
                }
            }
            // кисти: качаются в споре, обе вверх при голосовании
            for (k, he) in c_.hands.iter().enumerate() {
                if let Ok((_, mut htf, mut hv, _, _)) = parts.get_mut(*he) {
                    if c_.chopping && k == 1 {
                        let strike = 0.5 - 0.5 * (c_.chop_phase.cos());
                        htf.translation = Vec3::new(
                            0.42 * c_.h,
                            (1.08 + 0.48 * strike) * c_.h,
                            (0.27 + 0.2 * strike) * c_.h,
                        );
                        htf.rotation = Quat::from_rotation_x(-1.05 + 1.35 * strike);
                        *hv = Visibility::Visible;
                    } else if talking || raise {
                        let sx = if k == 0 { -1.0 } else { 1.0 };
                        let w = if raise {
                            1.0
                        } else {
                            (c_.gest * 7.0 * WB + k as f32 * 1.3).sin() * 0.5 + 0.5
                        };
                        htf.translation = Vec3::new(
                            sx * (0.3 + 0.12 * w) * c_.h,
                            (0.95 + 0.85 * w) * c_.h,
                            (0.16 + 0.12 * w) * c_.h,
                        );
                        *hv = Visibility::Visible;
                    } else {
                        *hv = Visibility::Hidden;
                    }
                }
            }
            // «слова» над говорящим
            if talking {
                c_.word -= dt;
                if c_.word <= 0.0 {
                    c_.word = rng.range(0.5, 1.1);
                    let e = commands
                        .spawn((
                            Mesh3d(art.m.pip.clone()),
                            MeshMaterial3d(if rng.f() < 0.5 {
                                art.window.clone()
                            } else {
                                art.glass.clone()
                            }),
                            Transform::from_xyz(
                                rng.range(-0.25, 0.25) * c_.h,
                                (2.1 + rng.range(0.0, 0.3)) * c_.h,
                                rng.range(0.0, 0.25) * c_.h,
                            )
                            .with_scale(Vec3::splat(0.06 * c_.h)),
                            bevy::light::NotShadowCaster,
                            Visibility::Visible,
                            Part {
                                kind: K_WORD,
                                t: 1.1,
                                a: c_.h,
                            },
                        ))
                        .id();
                    commands.entity(ent).add_child(e);
                }
            }
        }

        // тело: образ, сутулость, кивок в разговоре
        let lk = if sick {
            if c_.age <= 2 { SICK_CHILD } else { SICK_ADULT }
        } else {
            c_.look
        };
        if let Ok((_, mut btf, _, mut bmesh, _)) = parts.get_mut(c_.body) {
            if let Some(m) = art.m.person.get(lk) {
                if bmesh.0 != *m {
                    bmesh.0 = m.clone();
                }
            }
            let sc = c_.h / spec_h(lk);
            if btf.scale.x != sc {
                btf.scale = Vec3::splat(sc);
            }
        }
        if dt > 0.0 {
            if let Ok((_, mut btf, _, _, _)) = parts.get_mut(c_.body) {
                if c_.age == 0 {
                    // колыбель качается
                    btf.rotation =
                        Quat::from_rotation_z(0.06 * (c_.gest * 5.0 * WB + c_.phase).sin());
                } else {
                    let mut nod =
                        f.lean + if sick { 0.14 } else { 0.0 } - if raise { 0.07 } else { 0.0 };
                    let mut tilt = 0.0;
                    if talking {
                        tilt = 0.09 * (c_.gest * 4.0 * WB).sin();
                        nod += 0.05 * (c_.gest * 6.0 * WB).sin();
                    }
                    if c_.chopping {
                        let swing = c_.chop_phase.sin();
                        nod += 0.06 * swing;
                        tilt += 0.05 * swing;
                    }
                    btf.rotation = Quat::from_rotation_x(nod) * Quat::from_rotation_z(tilt);
                }
            }
        }
        if let Ok((_, _, mut fv, _, _)) = parts.get_mut(c_.frost) {
            *fv = if cold2 && c_.age > 0 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }

        // знак голоса: зелёный/красный по id — раскол толпы стабилен
        let want_mark = voting && (c_.gest * 3.0 * WB + c_.phase).sin() > -0.4;
        if let Some(v) = c_.vote {
            if !want_mark {
                commands.entity(v).despawn();
                c_.vote = None;
            } else if let Ok((_, mut vtf, _, _, _)) = parts.get_mut(v) {
                vtf.translation =
                    Vec3::new(0.0, (2.5 + 0.12 * (c_.gest * 4.0 * WB).sin()) * c_.h, 0.0);
            }
        } else if want_mark {
            let yes = hash(c_.id as i32, 91) > 0.42;
            let e = commands
                .spawn((
                    Mesh3d(art.m.pip.clone()),
                    MeshMaterial3d(if yes {
                        art.glass.clone()
                    } else {
                        art.alert.clone()
                    }),
                    Transform::from_xyz(0.0, 2.5 * c_.h, 0.0).with_scale(Vec3::splat(0.34 * c_.h)),
                    bevy::light::NotShadowCaster,
                    Visibility::Visible,
                    Part {
                        kind: K_VOTE,
                        t: 0.0,
                        a: c_.h,
                    },
                ))
                .id();
            commands.entity(ent).add_child(e);
            c_.vote = Some(e);
        }
    }

    // слова всплыли, увеличились и исчезли
    for (e, mut tf, mut vis, _, mut p) in parts.iter_mut() {
        if p.kind != K_WORD {
            continue;
        }
        if p.t <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.t -= dt;
        let k = (1.1 - p.t).clamp(0.0, 1.0);
        tf.translation.y += dt * 0.35 * p.a;
        tf.scale = Vec3::splat((0.06 + k * 0.07).min(0.15) * p.a);
        if p.t <= 0.0 {
            *vis = Visibility::Hidden;
        }
    }
}

/// Поводы для схода — город сам выбирает, что обсуждать.
pub const TOPICS: [&str; 3] = [
    "Топить генератор в полную силу",
    "Не пускать детей на мороз",
    "Ставить часовню",
];

/// Площадь для схода: дорога между первым и вторым кольцом, между кострами.
fn plaza() -> Vec2 {
    let a = 0.9 + TAU / 6.0;
    Vec2::new(a.cos(), a.sin()) * 16.5
}

/// Единственный источник правды для `Assembly`: собирает народ, объявляет голосование,
/// считает голоса по тому же правилу, что и поднятые руки у жителей, и применяет итог.
pub fn assemblies(
    time: Res<Time>,
    mut s: ResMut<Sess>,
    hud: Res<Hud>,
    mut asm: ResMut<Assembly>,
    mut at: Local<f32>,
    mut ticks: Local<u64>,
    q: Query<&Citizen>,
) {
    let t = time.elapsed_secs();
    if s.game.ticks < *ticks {
        // новая игра посреди схода: не донести старый итог в свежий город
        asm.until = 0.0;
        asm.voting = false;
        *at = t + 45.0;
    }
    *ticks = s.game.ticks;
    if hud.screen != Screen::Play || s.speed == 0 || s.game.state != frostbound::sim::State::Play {
        return;
    }
    if *at <= 0.0 {
        *at = t + 45.0;
    }
    if asm.until > 0.0 {
        if !asm.voting && t >= asm.until - 13.0 {
            asm.voting = true;
            let mut yes = 0;
            let mut no = 0;
            for c in q.iter() {
                if c.age < 3 {
                    continue;
                }
                if hash(c.id as i32, 91) > 0.42 {
                    yes += 1;
                } else {
                    no += 1;
                }
            }
            asm.yes = yes;
            asm.no = no;
        }
        if t < asm.until {
            return;
        }
        let topic = TOPICS[(asm.topic as usize).min(TOPICS.len() - 1)];
        let g = &mut s.game;
        if asm.yes > asm.no {
            g.hope = (g.hope + 5.0).clamp(0.0, 100.0);
            g.disc = (g.disc - 3.0).clamp(0.0, 100.0);
            g.note(
                "Сход: {0} за, {1} против. Решили — {2}",
                &[asm.yes.to_string(), asm.no.to_string(), topic.to_string()],
            );
        } else {
            g.disc = (g.disc + 4.0).clamp(0.0, 100.0);
            g.note(
                "Сход: {0} за, {1} против. Отвергли «{2}», народ ропщет",
                &[asm.yes.to_string(), asm.no.to_string(), topic.to_string()],
            );
        }
        asm.until = 0.0;
        asm.voting = false;
        *at = t + 95.0;
        return;
    }
    if t < *at {
        return;
    }
    let g = &s.game;
    let topic = if g.starving || g.hope < 35.0 {
        2
    } else if g.disc > 55.0 {
        1
    } else {
        0
    };
    asm.at = plaza();
    asm.topic = topic;
    asm.voting = false;
    asm.yes = 0;
    asm.no = 0;
    asm.until = t + 34.0;
    s.game.note(
        "Народ идёт на площадь: {0}",
        &[TOPICS[topic as usize].to_string()],
    );
}
