//! Четыре бесшовных слоя музыки. Слои играют одновременно, а режиссёр в `mod.rs`
//! плавно меняет их громкость по состоянию города — так буря становится эпичной.

use super::synth::{HIGH, LOW, Noise, Shape, Sound, Tone, default, hz};

const BAR: f32 = 4.0;
const BARS: usize = 8;
pub const LOOP: f32 = BAR * BARS as f32;

fn arp_note(bar: usize, step: usize, seq: &[f32]) -> f32 {
    let idx = (bar * 8 + step) % seq.len();
    seq[idx]
}

/// Холст: тихий холодный дрон и далёкие колокольчики.
pub fn base() -> Sound {
    let mut s = Sound::new(LOOP);
    // A1 — тоническая педаль, D2 в 5-й такт
    for bar in 0..BARS {
        let root = if bar == 4 || bar == 5 {
            hz(-9.0)
        } else {
            hz(-21.0)
        };
        s.tone(&Tone {
            at: bar as f32 * BAR,
            dur: BAR + 0.6,
            freq: root,
            amp: 0.17,
            shape: Shape::Sine,
            attack: 1.4,
            release: 1.6,
            chorus: 3.0,
            lp: 700.0,
            pan: -0.12,
            ..default()
        });
        s.tone(&Tone {
            at: bar as f32 * BAR,
            dur: BAR + 0.4,
            freq: root * 2.0,
            amp: 0.05,
            shape: Shape::Tri,
            attack: 1.8,
            release: 1.8,
            lp: 900.0,
            pan: 0.18,
            ..default()
        });
    }
    // подклад: E3/A3/C4 минорное дыхание
    let pad = [hz(3.0), hz(15.0), hz(27.0), hz(22.0)];
    for bar in 0..BARS {
        for (i, f) in pad.iter().enumerate() {
            let shift = if bar % 4 == 3 { hz(2.0) } else { 0.0 };
            s.tone(&Tone {
                at: bar as f32 * BAR,
                dur: BAR + 0.3,
                freq: *f + shift,
                amp: if i == 3 { 0.030 } else { 0.045 },
                shape: Shape::Tri,
                attack: 1.6,
                release: 1.9,
                chorus: 5.0 + i as f32 * 2.0,
                vib_rate: 0.24,
                vib_cents: 12.0,
                lp: 1500.0,
                pan: (i as f32 - 1.5) * 0.42,
                ..default()
            });
        }
    }
    // редкие пицикато-колокольчики
    let bells = [hz(27.0), hz(39.0), hz(34.0), hz(45.0), hz(31.0), hz(50.0)];
    for bar in 1..BARS {
        let t = bar as f32 * BAR + if bar % 2 == 0 { 2.0 } else { 0.75 };
        let f = arp_note(bar, 0, &bells);
        s.tone(&Tone {
            at: t,
            dur: 1.7,
            freq: f,
            amp: 0.075,
            attack: 0.005,
            release: 1.4,
            decay: 4.0,
            harm: [1.0, 0.25, 0.12, 0.05],
            pan: if bar % 2 == 0 { -0.4 } else { 0.4 },
            ..default()
        });
    }
    // дыхательный штиль сверху
    for bar in (0..BARS).step_by(2) {
        s.noise(&Noise {
            at: bar as f32 * BAR,
            dur: BAR * 2.0,
            amp: 0.05,
            kind: LOW,
            f0: 1500.0,
            q: 0.4,
            attack: 1.6,
            release: 1.6,
            am_rate: 0.19,
            am_depth: 0.45,
            seed: 100 + bar as u64,
            ..default()
        });
    }
    s.reverb(0.38, 1.9);
    s.loop_xfade(2.0);
    s.master(0.42);
    s
}

/// Напряжение: пульсирующий остинато-бас, трещотки, малая диссонансная секунда.
pub fn tension() -> Sound {
    let mut s = Sound::new(LOOP);
    // восьмые A1/A2 с акцентом
    for bar in 0..BARS {
        let root = if bar >= 5 { hz(-12.0) } else { hz(-21.0) };
        for step in 0..8 {
            let at = bar as f32 * BAR + step as f32 * 0.5;
            let acc = if step % 2 == 0 { 1.0 } else { 0.5 };
            s.tone(&Tone {
                at,
                dur: 0.34,
                freq: root * if step == 6 { 1.335 } else { 1.0 },
                amp: 0.13 * acc,
                shape: Shape::Tri,
                attack: 0.006,
                release: 0.2,
                decay: 9.0,
                lp: 1800.0,
                pan: if step < 4 { -0.22 } else { 0.22 },
                ..default()
            });
        }
        // диссонансная секунда на слабой доле
        s.tone(&Tone {
            at: bar as f32 * BAR + 2.5,
            dur: 1.3,
            freq: hz(2.0),
            amp: 0.045,
            shape: Shape::Saw,
            attack: 0.4,
            release: 0.9,
            lp: 800.0,
            pan: 0.3,
            ..default()
        });
    }
    // струнный кластер, растущий к концу фразы
    for bar in 2..BARS {
        for (i, f) in [hz(15.0), hz(16.0), hz(27.0)].iter().enumerate() {
            s.tone(&Tone {
                at: bar as f32 * BAR,
                dur: BAR,
                freq: *f,
                amp: 0.05,
                shape: Shape::Saw,
                attack: 1.2,
                release: 1.4,
                chorus: 8.0 + i as f32 * 3.0,
                lp: 1200.0,
                pan: (i as f32 - 1.0) * 0.5,
                ..default()
            });
        }
    }
    // трещотки: сухой шум на слабые доли
    for bar in 0..BARS {
        for step in [1usize, 3, 5, 7] {
            s.noise(&Noise {
                at: bar as f32 * BAR + step as f32 * 0.5,
                dur: 0.09,
                amp: 0.09,
                kind: HIGH,
                f0: 3200.0,
                q: 1.2,
                attack: 0.002,
                release: 0.07,
                pan: if step % 4 == 1 { -0.35 } else { 0.35 },
                seed: 500 + (bar * 8 + step) as u64,
                ..default()
            });
        }
    }
    // литавровый пульс в последних тактах
    for bar in 5..BARS {
        s.tone(&Tone {
            at: bar as f32 * BAR,
            dur: 0.7,
            freq: 62.0,
            amp: 0.30,
            glide: -3.0,
            attack: 0.005,
            release: 0.6,
            decay: 6.0,
            ..default()
        });
    }
    s.reverb(0.30, 1.2);
    s.loop_xfade(1.6);
    s.master(0.46);
    s
}

/// Буря: эпичный слой — быстрые шестнадцатые, томы, медные стаккато, хор, свеллы.
pub fn storm() -> Sound {
    let mut s = Sound::new(LOOP);
    // шестнадцатые в октаве A: A1/A2, на 4-й такт F, на 6-й G, на 7-й E
    for bar in 0..BARS {
        let root = if bar == 3 || bar == 4 {
            hz(-26.0)
        } else if bar == 5 || bar == 6 {
            hz(-24.0)
        } else if bar == 7 {
            hz(-19.0)
        } else {
            hz(-21.0)
        };
        for step in 0..16 {
            let at = bar as f32 * BAR + step as f32 * 0.25;
            let up = matches!(step % 8, 3 | 7 | 11 | 15);
            let f = if up { root * 2.0 } else { root };
            s.tone(&Tone {
                at,
                dur: 0.2,
                freq: f,
                amp: if step % 4 == 0 { 0.15 } else { 0.095 },
                shape: Shape::Saw,
                attack: 0.004,
                release: 0.12,
                decay: 12.0,
                lp: 2200.0,
                pan: if step % 2 == 0 { -0.18 } else { 0.18 },
                ..default()
            });
        }
        // низкий суб-удар на долю 1
        s.tone(&Tone {
            at: bar as f32 * BAR,
            dur: 0.55,
            freq: 46.0,
            amp: 0.42,
            glide: -5.0,
            attack: 0.004,
            release: 0.45,
            decay: 7.0,
            ..default()
        });
    }
    // медные стаккато: минорное трезвучие, ритм 1 — 2.5 — 3.5
    let brass = [hz(-9.0), hz(3.0), hz(8.0), hz(15.0)];
    for bar in 0..BARS {
        let off = if bar % 2 == 0 { 0.0 } else { 0.5 };
        for (k, t) in [0.0f32, 1.5, 2.5].iter().enumerate() {
            for (i, f) in brass.iter().enumerate() {
                let shift = if (bar + k) % 4 == 3 { hz(1.0) } else { 0.0 };
                s.tone(&Tone {
                    at: bar as f32 * BAR + t + off,
                    dur: if k == 2 { 1.1 } else { 0.42 },
                    freq: *f + shift + if bar == 7 { hz(2.0) } else { 0.0 },
                    amp: if k == 0 { 0.09 } else { 0.07 },
                    shape: Shape::Saw,
                    attack: 0.03,
                    release: 0.24,
                    chorus: 6.0 + i as f32 * 2.5,
                    lp: 2000.0,
                    pan: (i as f32 - 1.5) * 0.5,
                    ..default()
                });
            }
        }
    }
    // хор: a-e-a-c'
    for bar in (0..BARS).step_by(2) {
        for (i, f) in [hz(-21.0), hz(-9.0), hz(3.0), hz(15.0)].iter().enumerate() {
            s.tone(&Tone {
                at: bar as f32 * BAR,
                dur: BAR * 2.0,
                freq: *f,
                amp: 0.055,
                shape: Shape::Tri,
                attack: 1.4,
                release: 1.8,
                chorus: 11.0 + i as f32 * 4.0,
                vib_rate: 0.9,
                vib_cents: 16.0,
                lp: 2400.0,
                pan: (i as f32 - 1.5) * 0.6,
                ..default()
            });
        }
    }
    // томы: рисунок 1 . 2 . 3 . 3.5 4 .
    for bar in 0..BARS {
        for (step, amp) in [
            (0.0f32, 0.30f32),
            (1.0, 0.20),
            (2.0, 0.26),
            (2.75, 0.16),
            (3.0, 0.22),
            (3.5, 0.18),
        ] {
            let at = bar as f32 * BAR + step;
            s.tone(&Tone {
                at,
                dur: 0.42,
                freq: 118.0 - step * 9.0,
                amp,
                glide: -6.0,
                attack: 0.005,
                release: 0.36,
                decay: 7.0,
                pan: (step - 1.75) * 0.16,
                ..default()
            });
        }
        // тарелка на 1-ю долю чётных тактов
        if bar % 2 == 0 {
            s.noise(&Noise {
                at: bar as f32 * BAR,
                dur: 1.1,
                amp: 0.09,
                kind: HIGH,
                f0: 5200.0,
                f1: 3000.0,
                q: 0.6,
                attack: 0.004,
                release: 1.0,
                seed: 900 + bar as u64,
                ..default()
            });
        }
    }
    // свеллы бури внутри музыки
    for bar in [1usize, 5] {
        s.noise(&Noise {
            at: bar as f32 * BAR,
            dur: BAR * 1.5,
            amp: 0.20,
            kind: LOW,
            f0: 300.0,
            f1: 2400.0,
            q: 1.0,
            attack: BAR * 1.2,
            release: 0.9,
            seed: 1400 + bar as u64,
            ..default()
        });
    }
    s.reverb(0.30, 1.6);
    s.loop_xfade(1.8);
    s.master(0.5);
    s
}

/// Налёт: короткая злая петля с тритоном и маршевым бойтом.
pub fn raid() -> Sound {
    let mut s = Sound::new(16.0);
    for bar in 0..4 {
        // маршевый бойт
        for (step, amp) in [
            (0.0f32, 0.42f32),
            (0.75, 0.20),
            (1.5, 0.34),
            (2.25, 0.20),
            (3.0, 0.34),
        ] {
            let at = bar as f32 * BAR + step;
            s.tone(&Tone {
                at,
                dur: 0.4,
                freq: 70.0,
                amp,
                glide: -9.0,
                attack: 0.004,
                release: 0.34,
                decay: 8.0,
                ..default()
            });
        }
        // тритоновый рифф D1 + A1#
        for (i, f) in [hz(-15.0), hz(-3.0)].iter().enumerate() {
            for step in 0..4 {
                s.tone(&Tone {
                    at: bar as f32 * BAR + step as f32 * 0.5 + i as f32 * 0.25,
                    dur: 0.26,
                    freq: *f * if step == 3 { 1.122 } else { 1.0 },
                    amp: 0.11,
                    shape: Shape::Saw,
                    attack: 0.006,
                    release: 0.18,
                    decay: 10.0,
                    lp: 1600.0,
                    pan: if i == 0 { -0.3 } else { 0.3 },
                    ..default()
                });
            }
        }
        // атакующие медные возгласы
        s.tone(&Tone {
            at: bar as f32 * BAR + 3.0,
            dur: 0.9,
            freq: hz(15.0),
            amp: 0.1,
            shape: Shape::Square,
            attack: 0.02,
            release: 0.5,
            lp: 1700.0,
            chorus: 9.0,
            ..default()
        });
        // хэт
        for step in 0..8 {
            s.noise(&Noise {
                at: bar as f32 * BAR + step as f32 * 0.5,
                dur: 0.05,
                amp: if step % 2 == 0 { 0.07 } else { 0.05 },
                kind: HIGH,
                f0: 4000.0,
                q: 1.0,
                attack: 0.001,
                release: 0.04,
                seed: 2100 + (bar * 8 + step) as u64,
                ..default()
            });
        }
    }
    s.reverb(0.22, 0.9);
    s.loop_xfade(1.0);
    s.master(0.48);
    s
}

/// Финальная победа: мажорный гибрид поверх тёплого реверба.
pub fn fanfare() -> Sound {
    let mut s = Sound::new(12.0);
    let chord = [hz(-21.0), hz(-9.0), hz(3.0), hz(8.0), hz(12.0)];
    for (i, f) in chord.iter().enumerate() {
        s.tone(&Tone {
            at: 0.0,
            dur: 9.0,
            freq: *f,
            amp: if i < 2 { 0.14 } else { 0.07 },
            shape: Shape::Tri,
            attack: 1.0 + i as f32 * 0.25,
            release: 3.0,
            chorus: 6.0 + i as f32,
            lp: 2200.0,
            pan: (i as f32 - 2.0) * 0.4,
            ..default()
        });
    }
    for (t, f) in [
        (0.0, hz(27.0)),
        (0.6, hz(31.0)),
        (1.2, hz(36.0)),
        (2.0, hz(43.0)),
    ] {
        s.tone(&Tone {
            at: t,
            dur: 2.4,
            freq: f,
            amp: 0.09,
            attack: 0.008,
            release: 2.0,
            decay: 3.0,
            harm: [1.0, 0.3, 0.14, 0.06],
            ..default()
        });
    }
    s.noise(&Noise {
        at: 0.0,
        dur: 4.0,
        amp: 0.12,
        kind: HIGH,
        f0: 5000.0,
        f1: 2000.0,
        q: 0.6,
        attack: 0.02,
        release: 3.6,
        seed: 3300,
        ..default()
    });
    s.reverb(0.5, 2.6);
    s.fade(0.05, 3.0);
    s.master(0.56);
    s
}
