//! Процедурная геометрия: сборка мешей из примитивов с вершинными цветами, шум, текстуры.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{ConeAnchor, Indices, PrimitiveTopology, SphereKind, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub fn c(r: u8, g: u8, b: u8) -> Color {
    Color::srgb_u8(r, g, b)
}
pub fn ca(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::srgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
fn smooth(x: f32, y: f32, per: i32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let w = |v: i32| if per > 0 { v.rem_euclid(per) } else { v };
    let (x0, x1, y0, y1) = (w(xi), w(xi + 1), w(yi), w(yi + 1));
    let top = hash(x0, y0) + (hash(x1, y0) - hash(x0, y0)) * sx;
    let bot = hash(x0, y1) + (hash(x1, y1) - hash(x0, y1)) * sx;
    top + (bot - top) * sy
}
pub fn fbm(x: f32, y: f32) -> f32 {
    let (mut a, mut f, mut s) = (0.5, 1.0, 0.0);
    for _ in 0..4 {
        s += a * smooth(x * f, y * f, 0);
        a *= 0.5;
        f *= 2.0;
    }
    s / 0.9375
}
/// Периодический шум — для бесшовной текстуры снега.
fn tile_fbm(x: f32, y: f32, per: i32) -> f32 {
    let (mut a, mut f, mut s) = (0.5, 1.0, 0.0);
    for _ in 0..4 {
        s += a * smooth(x * f, y * f, per * f as i32);
        a *= 0.5;
        f *= 2.0;
    }
    s / 0.9375
}

/// Накопитель геометрии: примитивы и треугольники сливаются в один меш с вершинными цветами.
#[derive(Default)]
pub struct MeshBuf {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    pub uv: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
}

impl MeshBuf {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, src: &Mesh, tf: Transform, color: Color) {
        let base = self.pos.len() as u32;
        let Some(VertexAttributeValues::Float32x3(p)) = src.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return;
        };
        let normals = match src.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(n)) => Some(n),
            _ => None,
        };
        let uvs = match src.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(u)) => Some(u),
            _ => None,
        };
        let m = tf.to_matrix();
        let nm = Mat3::from_mat4(m.inverse().transpose());
        let s = color.to_srgba();
        let cv = [s.red, s.green, s.blue, s.alpha];
        for (i, v) in p.iter().enumerate() {
            self.pos
                .push(m.transform_point3(Vec3::from_array(*v)).to_array());
            let n = match normals {
                Some(n) => (nm * Vec3::from_array(n[i])).normalize_or_zero(),
                None => Vec3::Y,
            };
            self.nor.push(n.to_array());
            self.col.push(cv);
            self.uv.push(match uvs {
                Some(u) => u[i],
                None => [0.0, 0.0],
            });
        }
        match src.indices() {
            Some(Indices::U16(ix)) => self.idx.extend(ix.iter().map(|&i| base + i as u32)),
            Some(Indices::U32(ix)) => self.idx.extend(ix.iter().map(|&i| base + i)),
            None => self.idx.extend((0..p.len() as u32).map(|i| base + i)),
        }
    }

    pub fn at(&mut self, src: &Mesh, pos: Vec3, color: Color) {
        self.add(src, Transform::from_translation(pos), color);
    }
    pub fn sized(&mut self, src: &Mesh, pos: Vec3, size: Vec3, color: Color) {
        self.add(
            src,
            Transform::from_translation(pos).with_scale(size),
            color,
        );
    }
    pub fn rot(&mut self, src: &Mesh, pos: Vec3, size: Vec3, rot: Quat, color: Color) {
        self.add(
            src,
            Transform {
                translation: pos,
                rotation: rot,
                scale: size,
            },
            color,
        );
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, d: Vec3, color: Color) {
        let n = (b - a).cross(d - a).normalize_or_zero();
        let s = color.to_srgba();
        let cv = [s.red, s.green, s.blue, s.alpha];
        let base = self.pos.len() as u32;
        for p in [a, b, d] {
            self.pos.push(p.to_array());
            self.nor.push(n.to_array());
            self.col.push(cv);
            self.uv.push([p.x * 0.1, p.z * 0.1]);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, d: Vec3, e: Vec3, color: Color) {
        self.tri(a, b, d, color);
        self.tri(a, d, e, color);
    }

    pub fn build(self) -> Mesh {
        let mut m = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        m.insert_indices(Indices::U32(self.idx));
        m
    }
}

pub fn make_image(w: u32, h: u32, f: impl Fn(f32, f32) -> [u8; 4]) -> Image {
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            data.extend_from_slice(&f(x as f32 / w as f32, y as f32 / h as f32));
        }
    }
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Бесшовная текстура наста: крупинки, синеватые тени, редкие блёстки.
pub fn snow_texture() -> Image {
    make_image(256, 256, |u, v| {
        let n = tile_fbm(u * 8.0, v * 8.0, 8);
        let g = tile_fbm(u * 32.0 + 3.0, v * 32.0 + 7.0, 32);
        let t = (n * 0.6 + g * 0.4).clamp(0.0, 1.0);
        let spark = if hash((u * 255.0) as i32, (v * 255.0) as i32) > 0.995 {
            46.0
        } else {
            0.0
        };
        let l = |a: f32, b: f32| (a + (b - a) * t + spark).clamp(0.0, 255.0) as u8;
        [l(196.0, 252.0), l(208.0, 253.0), l(228.0, 255.0), 255]
    })
}

pub fn box_mesh() -> Mesh {
    Cuboid::new(1.0, 1.0, 1.0).mesh().build()
}
pub fn sphere_mesh(res: u32) -> Mesh {
    Sphere::new(0.5)
        .mesh()
        .kind(SphereKind::Uv {
            sectors: res,
            stacks: res / 2,
        })
        .build()
}
/// Гранёный шар — для камней и снежных комьев.
pub fn ico_mesh(subdiv: u32) -> Mesh {
    Sphere::new(0.5)
        .mesh()
        .ico(subdiv)
        .expect("ico subdivisions")
}
pub fn cone_mesh(res: u32) -> Mesh {
    Cone::new(0.5, 1.0)
        .mesh()
        .resolution(res)
        .anchor(ConeAnchor::Base)
        .build()
}
pub fn cyl_mesh(res: u32) -> Mesh {
    Cylinder::new(0.5, 1.0).mesh().resolution(res).build()
}
pub fn capsule_mesh() -> Mesh {
    Capsule3d::new(0.5, 1.0).mesh().build()
}
/// Квадрат 1×1 в плоскости XY, нормаль +Z — для билбордов.
pub fn quad_mesh() -> Mesh {
    Plane3d::new(Vec3::Z, Vec2::splat(0.5)).mesh().build()
}

/// Плоское кольцо в XZ (нормаль +Y).
pub fn ring_mesh(inner: f32, outer: f32, segs: u32) -> Mesh {
    let mut b = MeshBuf::new();
    for i in 0..segs {
        let a0 = std::f32::consts::TAU * i as f32 / segs as f32;
        let a1 = std::f32::consts::TAU * (i + 1) as f32 / segs as f32;
        let (s0, c0) = (a0.sin(), a0.cos());
        let (s1, c1) = (a1.sin(), a1.cos());
        let p = |r: f32, s: f32, cc: f32| Vec3::new(cc * r, 0.0, s * r);
        b.quad(
            p(inner, s0, c0),
            p(inner, s1, c1),
            p(outer, s1, c1),
            p(outer, s0, c0),
            Color::WHITE,
        );
    }
    b.build()
}

/// Плоский круг в XZ (нормаль +Y).
pub fn disc_mesh(segs: u32) -> Mesh {
    let mut b = MeshBuf::new();
    for i in 0..segs {
        let a0 = std::f32::consts::TAU * i as f32 / segs as f32;
        let a1 = std::f32::consts::TAU * (i + 1) as f32 / segs as f32;
        b.tri(
            Vec3::ZERO,
            Vec3::new(a1.cos(), 0.0, a1.sin()),
            Vec3::new(a0.cos(), 0.0, a0.sin()),
            Color::WHITE,
        );
    }
    b.build()
}

/// Круг в XZ с UV 0..1 — под мягкую радиальную текстуру.
pub fn disc_uv_mesh(segs: u32) -> Mesh {
    let mut pos = vec![[0.0f32, 0.0, 0.0]];
    let mut nor = vec![[0.0f32, 1.0, 0.0]];
    let mut col = vec![[1.0f32, 1.0, 1.0, 1.0]];
    let mut uv = vec![[0.5f32, 0.5]];
    let mut idx = Vec::new();
    for i in 0..=segs {
        let a = std::f32::consts::TAU * i as f32 / segs as f32;
        let (s, cc) = (a.sin(), a.cos());
        pos.push([cc, 0.0, s]);
        nor.push([0.0, 1.0, 0.0]);
        col.push([1.0, 1.0, 1.0, 1.0]);
        uv.push([cc * 0.5 + 0.5, s * 0.5 + 0.5]);
    }
    for i in 1..=segs {
        idx.extend_from_slice(&[0, i + 1, i]);
    }
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

/// Мягкое радиальное пятно: белое ядро, прозрачный край (для Blend).
pub fn soft_texture() -> Image {
    make_image(128, 128, |u, v| {
        let d = ((u - 0.5).hypot(v - 0.5) * 2.0).clamp(0.0, 1.0);
        let a = (1.0 - d).powf(1.8);
        [255, 255, 255, (a * 255.0) as u8]
    })
}

/// То же пятно, но затухание в RGB (для Add, где альфа не участвует).
pub fn soft_add_texture() -> Image {
    make_image(128, 128, |u, v| {
        let d = ((u - 0.5).hypot(v - 0.5) * 2.0).clamp(0.0, 1.0);
        let a = (1.0 - d).powf(1.8);
        let l = (a * 255.0) as u8;
        [l, l, l, 255]
    })
}

/// Стержень между двумя точками: брус сечения `w`, вытянутый от `from` до `to`.
pub fn strut(b: &mut MeshBuf, m: &Mesh, from: Vec3, to: Vec3, w: f32, col: Color) {
    let d = to - from;
    let len = d.length();
    if len < 1e-4 {
        return;
    }
    let dir = d / len;
    let axis = Vec3::Y.cross(dir);
    let rot = if axis.length_squared() < 1e-9 {
        if dir.y > 0.0 {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_x(std::f32::consts::PI)
        }
    } else {
        Quat::from_axis_angle(axis.normalize(), dir.dot(Vec3::Y).clamp(-1.0, 1.0).acos())
    };
    b.rot(m, (from + to) * 0.5, Vec3::new(w, len, w), rot, col);
}

/// Двускатная крыша: конёк вдоль X, основание на y=0, конёк на y=h.
pub fn prism_mesh(w: f32, d: f32, h: f32) -> Mesh {
    let mut b = MeshBuf::new();
    let v = [
        Vec3::new(-w / 2.0, 0.0, -d / 2.0),
        Vec3::new(w / 2.0, 0.0, -d / 2.0),
        Vec3::new(w / 2.0, 0.0, d / 2.0),
        Vec3::new(-w / 2.0, 0.0, d / 2.0),
        Vec3::new(-w / 2.0, h, 0.0),
        Vec3::new(w / 2.0, h, 0.0),
    ];
    b.quad(v[0], v[1], v[2], v[3], Color::WHITE);
    b.quad(v[3], v[2], v[5], v[4], Color::WHITE);
    b.quad(v[0], v[4], v[5], v[1], Color::WHITE);
    b.tri(v[0], v[3], v[4], Color::WHITE);
    b.tri(v[1], v[5], v[2], Color::WHITE);
    b.build()
}

/// Снежная шапка на двух скатах крыши.
pub fn roof_snow(
    buf: &mut MeshBuf,
    box_m: &Mesh,
    w: f32,
    d: f32,
    h: f32,
    y: f32,
    x: f32,
    z: f32,
    col: Color,
) {
    let ang = ops::atan2(h, d / 2.0);
    let (ca, sa) = (ang.cos(), ang.sin());
    let slope = ops::hypot(h, d / 2.0);
    let shade = col.mix(&c(142, 168, 212), 0.42);
    let grip = hash(x as i32 * 7 + z as i32 * 11, w as i32 * 3 + d as i32);
    for (k, side) in [-1.0f32, 1.0].iter().enumerate() {
        let lee = k == 1;
        let th =
            (if lee { 0.26 } else { 0.12 }) * (0.82 + hash(k as i32, grip as i32 * 997) * 0.36);
        let t = if lee { 0.52 } else { 0.46 };
        let reach = if lee { 1.14 } else { 0.94 };
        let rot = Quat::from_rotation_x(ang * side);
        // центр пласта поднят вдоль нормали ската (0, cos, side*sin) на половину толщины
        let lift = th * 0.5 + 0.015;
        let cy = y + h * t + lift * ca;
        let cz = side * (d / 2.0) * (1.0 - t) + lift * side * sa;
        buf.rot(
            box_m,
            Vec3::new(x, cy, cz),
            Vec3::new(w * 1.03, th, slope * reach),
            rot,
            col,
        );
        // карниз: торец пласта свисает со стены тёмной полосой — без него край сливается со стеной
        let lp = t - reach / 2.0;
        buf.rot(
            box_m,
            Vec3::new(x, y + h * lp - 0.02, side * (d / 2.0) * (1.0 - lp)),
            Vec3::new(w * 1.05, th * 0.8, 0.15),
            rot,
            shade,
        );
    }
    // мягкий гребень конька: два ската сходятся не встык, а под тонкой снежной подушкой
    buf.sized(
        box_m,
        Vec3::new(x, y + h + 0.02, z),
        Vec3::new(w * 1.02, 0.08, 0.22 + grip * 0.14),
        col,
    );
}

/// Снег на горизонтальной полке: светлая плита и холодная тень под её краем.
pub fn shelf_snow(buf: &mut MeshBuf, box_m: &Mesh, pos: Vec3, size: Vec3, col: Color) {
    buf.sized(box_m, pos, size, col);
    let shade = col.mix(&c(142, 168, 212), 0.5);
    buf.sized(
        box_m,
        pos + Vec3::new(0.0, -size.y * 0.5 - 0.012, 0.0),
        Vec3::new(size.x * 1.03, 0.035, size.z * 1.03),
        shade,
    );
}

/// Пространственная решётка для рассадки леса без наложений.
pub struct Scatter {
    cell: f32,
    min: f32,
    map: std::collections::HashMap<(i32, i32), Vec<Vec2>>,
}
impl Scatter {
    pub fn new(cell: f32, min: f32) -> Self {
        Self {
            cell,
            min,
            map: Default::default(),
        }
    }
    pub fn insert(&mut self, p: Vec2) -> bool {
        let cx = (p.x / self.cell).floor() as i32;
        let cy = (p.y / self.cell).floor() as i32;
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(v) = self.map.get(&(cx + dx, cy + dy)) {
                    if v.iter().any(|q| q.distance(p) < self.min) {
                        return false;
                    }
                }
            }
        }
        self.map.entry((cx, cy)).or_default().push(p);
        true
    }
}
