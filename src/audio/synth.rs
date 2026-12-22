//! Процедурный синтез звука: осцилляторы, шум, фильтры, огибающие, реверб, кодировщик WAV.
//! Ни одного внешнего аудиофайла — так же, как с графикой в этом проекте.

/// Частота дискретизации всех буферов.
pub const SR: usize = 44_100;

const TAU: f32 = core::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Sine,
    Tri,
    Saw,
    Square,
}

impl Shape {
    /// Фаза `p` — в радианах; доля цикла снимается делением на TAU.
    fn at(self, p: f32) -> f32 {
        let x = (p / TAU).fract();
        match self {
            Shape::Sine => (x * TAU).sin(),
            Shape::Tri => {
                if x < 0.25 {
                    4.0 * x
                } else if x < 0.75 {
                    2.0 - 4.0 * x
                } else {
                    4.0 * x - 4.0
                }
            }
            Shape::Saw => 1.0 - 2.0 * x,
            Shape::Square => {
                if x < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        }
    }
}

/// Быстрый детерминированный ГПСЧ (xorshift64*), чтобы озвучка была воспроизводимой.
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }

    /// Число в [-1, 1).
    pub fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) as f32
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (self.f() + 1.0) * 0.5 * (b - a)
    }
}

/// Биквадратный фильтр (RBJ). Состояние сохраняется при перенастройке частоты.
#[derive(Clone, Copy)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

const LP: u8 = 0;
const HP: u8 = 1;
const BP: u8 = 2;

impl Biquad {
    fn coeffs(&mut self, kind: u8, f: f32, q: f32) {
        let w = TAU * f.clamp(20.0, (SR / 2 - 400) as f32) / SR as f32;
        let (cw, sw) = (w.cos(), w.sin());
        let al = sw / (2.0 * q.max(0.3));
        let (b0, b1, b2, a0, a1, a2) = match kind {
            LP => (
                (1.0 - cw) / 2.0,
                1.0 - cw,
                (1.0 - cw) / 2.0,
                1.0 + al,
                -2.0 * cw,
                1.0 - al,
            ),
            HP => (
                (1.0 + cw) / 2.0,
                -(1.0 + cw),
                (1.0 + cw) / 2.0,
                1.0 + al,
                -2.0 * cw,
                1.0 - al,
            ),
            _ => (al, 0.0, -al, 1.0 + al, -2.0 * cw, 1.0 - al),
        };
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    fn new(kind: u8, f: f32, q: f32) -> Self {
        let mut b = Biquad {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        b.coeffs(kind, f, q);
        b
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Параметры одного тона. Собирается литералом с `..Tone::default()`.
pub struct Tone {
    pub at: f32,
    pub dur: f32,
    pub freq: f32,
    pub amp: f32,
    pub shape: Shape,
    /// Скольжение высоты в полутонах за время ноты.
    pub glide: f32,
    pub attack: f32,
    pub release: f32,
    /// Экспоненциальный хвост: 0 — выключено, больше — быстрее затухание.
    pub decay: f32,
    pub pan: f32,
    pub vib_rate: f32,
    pub vib_cents: f32,
    /// Расстройка второй копии в полутонах: ширина и фазовая биенировка.
    pub chorus: f32,
    /// Доли гармоник: [основная, 2-я, 3-я, 4-я].
    pub harm: [f32; 4],
    /// Сглаживающий ФНЧ (Гц); 0 — выключен.
    pub lp: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Tone {
            at: 0.0,
            dur: 0.2,
            freq: 440.0,
            amp: 0.2,
            shape: Shape::Sine,
            glide: 0.0,
            attack: 0.004,
            release: 0.06,
            decay: 0.0,
            pan: 0.0,
            vib_rate: 0.0,
            vib_cents: 0.0,
            chorus: 0.0,
            harm: [1.0, 0.0, 0.0, 0.0],
            lp: 0.0,
        }
    }
}

/// Параметры шумовой вспышки или подложки.
pub struct Noise {
    pub at: f32,
    pub dur: f32,
    pub amp: f32,
    pub kind: u8,
    pub f0: f32,
    /// Конечная частота развёртки; 0 — частота постоянная.
    pub f1: f32,
    pub q: f32,
    pub attack: f32,
    pub release: f32,
    pub pan: f32,
    pub am_rate: f32,
    pub am_depth: f32,
    pub seed: u64,
}

impl Default for Noise {
    fn default() -> Self {
        Noise {
            at: 0.0,
            dur: 0.2,
            amp: 0.2,
            kind: LP,
            f0: 1000.0,
            f1: 0.0,
            q: 0.8,
            attack: 0.005,
            release: 0.08,
            pan: 0.0,
            am_rate: 0.0,
            am_depth: 0.0,
            seed: 7,
        }
    }
}

pub const LOW: u8 = LP;
pub const HIGH: u8 = HP;
pub const BAND: u8 = BP;

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// Свободный `default()`, как в bevy_utils: рецептуры пишутся короче (`..default()`).
pub fn default<T: Default>() -> T {
    T::default()
}

/// Интерлеавированный стерео-буфер с методами синтеза.
pub struct Sound {
    pub d: Vec<f32>,
}

impl Sound {
    pub fn new(seconds: f32) -> Self {
        Sound {
            d: vec![0.0; (seconds * SR as f32) as usize * 2],
        }
    }

    pub fn seconds(&self) -> f32 {
        self.d.len() as f32 / 2.0 / SR as f32
    }

    fn add(&mut self, i: usize, l: f32, r: f32) {
        let j = i * 2;
        if j + 1 < self.d.len() {
            self.d[j] += l;
            self.d[j + 1] += r;
        }
    }

    /// Нота: осциллятор с огибающей, глиссандо, вибрато, гармониками и хором.
    pub fn tone(&mut self, t: &Tone) {
        let a0 = (t.at * SR as f32) as usize;
        let n = (t.dur * SR as f32) as usize;
        let lg = (0.5 - t.pan * 0.5).max(0.0).sqrt();
        let rg = (0.5 + t.pan * 0.5).max(0.0).sqrt();
        let lp_alpha = if t.lp > 0.0 {
            1.0 - (-TAU * t.lp / SR as f32).exp()
        } else {
            1.0
        };
        let mut pl = 0.0f32;
        let mut pr = 0.0f32;
        let mut ph = [0.0f32; 4];
        let mut ch = 0.0f32;
        for k in 0..n {
            let tt = k as f32 / SR as f32;
            let env =
                clamp01(tt / t.attack.max(0.0005)) * clamp01((t.dur - tt) / t.release.max(0.0005));
            let env = env * env;
            let env = if t.decay > 0.0 {
                env * (-tt * t.decay).exp()
            } else {
                env
            };
            let vib = if t.vib_rate > 0.0 {
                (tt * t.vib_rate * TAU).sin() * t.vib_cents / 1200.0
            } else {
                0.0
            };
            let ratio = 2f32.powf(t.glide * (1.0 - tt / t.dur) + vib);
            let f = t.freq * ratio;
            let mut s = 0.0f32;
            for h in 0..4 {
                if t.harm[h] == 0.0 {
                    continue;
                }
                // приращение всегда меньше TAU (f < NYQUIST), поэтому фаза снимается
                // одним вычитанием: без этого счётчик за 9-секундную петлю дорастает
                // до 1e5 радиан и f32 начинает округлять шаг — появляется дребезг
                ph[h] += TAU * f * (h as f32 + 1.0) / SR as f32;
                if ph[h] >= TAU {
                    ph[h] -= TAU;
                }
                s += t.shape.at(ph[h]) * t.harm[h];
            }
            ch += TAU * f * 2f32.powf(t.chorus / 1200.0) / SR as f32;
            if ch >= TAU {
                ch -= TAU;
            }
            let c = Shape::Sine.at(ch) * 0.45;
            let x = (s + c) * env * t.amp;
            pl += (x * lg - pl) * lp_alpha;
            pr += (x * rg - pr) * lp_alpha;
            self.add(a0 + k, pl, pr);
        }
    }

    /// Шум с фильтром, развёрткой частоты и амплитудной модуляцией.
    pub fn noise(&mut self, o: &Noise) {
        let a0 = (o.at * SR as f32) as usize;
        let n = (o.dur * SR as f32) as usize;
        let lg = (0.5 - o.pan * 0.5).max(0.0).sqrt();
        let rg = (0.5 + o.pan * 0.5).max(0.0).sqrt();
        let mut rng = Rng::new(o.seed);
        let mut fl = Biquad::new(o.kind, o.f0, o.q);
        let mut fr = Biquad::new(o.kind, o.f0, o.q);
        for k in 0..n {
            let tt = k as f32 / SR as f32;
            let env =
                clamp01(tt / o.attack.max(0.0005)) * clamp01((o.dur - tt) / o.release.max(0.0005));
            let am = if o.am_rate > 0.0 {
                1.0 - o.am_depth * 0.5 * (1.0 + (tt * o.am_rate * TAU).sin())
            } else {
                1.0
            };
            if o.f1 > 0.0 {
                let m = tt / o.dur;
                let f = o.f0 * (1.0 - m) + o.f1 * m;
                fl.coeffs(o.kind, f, o.q);
                fr.coeffs(o.kind, f, o.q);
            }
            let x = rng.f() * env * env * am * o.amp;
            let l = fl.run(x * lg);
            let r = fr.run(x * rg);
            self.add(a0 + k, l, r);
        }
    }

    /// Хвост Шрёдера (гребёнки + allpass) поверх готового сигнала.
    pub fn reverb(&mut self, wet: f32, seconds: f32) {
        let base = (seconds * SR as f32) as usize;
        if base < 16 {
            return;
        }
        let combs = [base, base * 3 / 4, base * 5 / 8, base / 2];
        let frames = self.d.len() / 2;
        let mut out = vec![0.0f32; self.d.len()];
        for (ci, &len) in combs.iter().enumerate() {
            let len = len.max(16);
            let fb = 0.76 - ci as f32 * 0.06;
            for ch in 0..2 {
                let mut buf = vec![0.0f32; len];
                let mut idx = 0usize;
                for i in 0..frames {
                    let x = self.d[i * 2 + ch];
                    let y = buf[idx];
                    out[i * 2 + ch] += y * 0.25;
                    buf[idx] = x * (1.0 - fb * 0.35) + y * fb;
                    idx = (idx + 1) % len;
                }
            }
        }
        for len in [base / 3 + 7, base / 5 + 11] {
            for ch in 0..2 {
                let mut buf = vec![0.0f32; len];
                let mut idx = 0usize;
                for i in 0..frames {
                    let x = out[i * 2 + ch];
                    let b = buf[idx];
                    out[i * 2 + ch] = -0.5 * x + b;
                    buf[idx] = x * 0.5 + b;
                    idx = (idx + 1) % len;
                }
            }
        }
        for i in 0..self.d.len() {
            self.d[i] += out[i] * wet;
        }
    }

    /// Бесшовная петля: голова подмешивается в хвост equal-power кроссфейдом.
    pub fn loop_xfade(&mut self, xf_seconds: f32) {
        let xf = (xf_seconds * SR as f32) as usize;
        let frames = self.d.len() / 2;
        if xf < 4 || xf * 2 >= frames {
            return;
        }
        let tail = frames - xf;
        for k in 0..xf {
            let m = k as f32 / xf as f32 * core::f32::consts::FRAC_PI_2;
            let (go, gc) = (m.cos(), m.sin());
            for ch in 0..2 {
                let head = self.d[k * 2 + ch];
                let body = self.d[(tail + k) * 2 + ch];
                self.d[(tail + k) * 2 + ch] = body * go + head * gc;
            }
        }
        self.d.truncate(tail * 2);
    }

    /// Нарастание в начале и затухание в конце (секунды).
    pub fn fade(&mut self, in_s: f32, out_s: f32) {
        let frames = self.d.len() / 2;
        let fi = ((in_s * SR as f32) as usize).min(frames);
        let fo = ((out_s * SR as f32) as usize).min(frames);
        for k in 0..fi {
            let g = k as f32 / fi.max(1) as f32;
            for ch in 0..2 {
                self.d[k * 2 + ch] *= g;
            }
        }
        for k in 0..fo {
            let g = k as f32 / fo.max(1) as f32;
            let i = frames - fo + k;
            for ch in 0..2 {
                self.d[i * 2 + ch] *= g;
            }
        }
    }

    /// Нормализация к пику с мягким ограничителем выше 0.7.
    pub fn master(&mut self, peak: f32) {
        let mut mx = 1e-6f32;
        for &x in &self.d {
            mx = mx.max(x.abs());
        }
        let g = peak / mx;
        for x in self.d.iter_mut() {
            let y = *x * g;
            *x = if y.abs() > 0.7 {
                y.signum() * (0.7 + (y.abs() - 0.7) * 0.3 / (1.0 + y.abs() - 0.7))
            } else {
                y
            };
        }
    }

    /// Смешать другой звук поверх.
    pub fn mix(&mut self, other: &Sound, at: f32, gain: f32) {
        let a0 = (at * SR as f32) as usize;
        let frames = other.d.len() / 2;
        for k in 0..frames {
            let i = a0 + k;
            if i * 2 + 1 >= self.d.len() {
                break;
            }
            self.d[i * 2] += other.d[k * 2] * gain;
            self.d[i * 2 + 1] += other.d[k * 2 + 1] * gain;
        }
    }

    /// PCM16 WAV — формат, который rodio декодирует без внешних файлов.
    pub fn wav(&self) -> Vec<u8> {
        let frames = self.d.len() / 2;
        let bytes = frames * 4;
        let mut w = Vec::with_capacity(44 + bytes);
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + bytes as u32).to_le_bytes());
        w.extend_from_slice(b"WAVE");
        w.extend_from_slice(b"fmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&1u16.to_le_bytes());
        w.extend_from_slice(&2u16.to_le_bytes());
        w.extend_from_slice(&(SR as u32).to_le_bytes());
        w.extend_from_slice(&((SR * 4) as u32).to_le_bytes());
        w.extend_from_slice(&4u16.to_le_bytes());
        w.extend_from_slice(&16u16.to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&(bytes as u32).to_le_bytes());
        for &x in &self.d {
            let v = (x.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            w.extend_from_slice(&v.to_le_bytes());
        }
        w
    }
}

/// Высота по полутонам от A4 (440 Гц).
pub fn hz(semis: f32) -> f32 {
    440.0 * 2f32.powf(semis / 12.0)
}
