//! Рецепты звуковых эффектов: всё собирается из осцилляторов и шума, без файлов.



use super::synth::{BAND, HIGH, LOW, Noise, Shape, Sound, Tone, default, hz};

/// Короткий сухой тик интерфейса.
pub fn ui_click() -> Sound {
    let mut s = Sound::new(0.14);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.05,
        freq: hz(24.0),
        amp: 0.30,
        attack: 0.001,
        release: 0.03,
        decay: 40.0,
        lp: 6000.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 0.045,
        amp: 0.34,
        kind: HIGH,
        f0: 2600.0,
        q: 0.9,
        attack: 0.001,
        release: 0.03,
        seed: 21,
        ..default()
    });
    s.master(0.5);
    s
}

/// Едва слышный отклик на наведение.
pub fn ui_hover() -> Sound {
    let mut s = Sound::new(0.09);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.045,
        freq: hz(31.0),
        amp: 0.10,
        attack: 0.002,
        release: 0.035,
        decay: 30.0,
        ..default()
    });
    s.master(0.28);
    s
}

/// Отказ: действия нет (нет ресурсов, не тот участок).
pub fn ui_error() -> Sound {
    let mut s = Sound::new(0.34);
    for (i, f) in [hz(-15.0), hz(-14.0)].iter().enumerate() {
        s.tone(&Tone {
            at: 0.0,
            dur: 0.24,
            freq: *f,
            amp: 0.22,
            shape: Shape::Square,
            attack: 0.004,
            release: 0.14,
            decay: 7.0,
            lp: 900.0,
            pan: if i == 0 { -0.2 } else { 0.2 },
            ..default()
        });
    }
    s.master(0.42);
    s
}

/// Открытие панели: свист вверх плюс тик.
pub fn ui_open() -> Sound {
    let mut s = Sound::new(0.26);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.16,
        amp: 0.20,
        kind: BAND,
        f0: 700.0,
        f1: 3200.0,
        q: 1.6,
        attack: 0.03,
        release: 0.09,
        ..default()
    });
    s.mix(&ui_click(), 0.11, 0.7);
    s.master(0.4);
    s
}

/// Закрытие панели: свист вниз.
pub fn ui_close() -> Sound {
    let mut s = Sound::new(0.24);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.15,
        amp: 0.18,
        kind: BAND,
        f0: 2600.0,
        f1: 600.0,
        q: 1.5,
        attack: 0.01,
        release: 0.11,
        seed: 5,
        ..default()
    });
    s.tone(&Tone {
        at: 0.06,
        dur: 0.09,
        freq: hz(-3.0),
        amp: 0.16,
        attack: 0.003,
        release: 0.07,
        decay: 18.0,
        ..default()
    });
    s.master(0.38);
    s
}

/// Постановка постройки: два удара молотка по промёрзшему дереву.
pub fn build() -> Sound {
    let mut s = Sound::new(0.72);
    for (at, amp, pan) in [(0.0f32, 0.5f32, -0.15f32), (0.17, 0.34, 0.2)] {
        s.noise(&Noise {
            at,
            dur: 0.05,
            amp,
            kind: HIGH,
            f0: 1800.0,
            q: 0.7,
            attack: 0.001,
            release: 0.035,
            pan,
            seed: 3 + (at * 100.0) as u64,
            ..default()
        });
        s.tone(&Tone {
            at,
            dur: 0.16,
            freq: hz(-24.0),
            amp: amp * 0.5,
            shape: Shape::Tri,
            attack: 0.002,
            release: 0.13,
            decay: 16.0,
            lp: 2400.0,
            pan,
            ..default()
        });
        s.tone(&Tone {
            at,
            dur: 0.1,
            freq: hz(9.0),
            amp: amp * 0.16,
            attack: 0.001,
            release: 0.08,
            decay: 26.0,
            pan,
            ..default()
        });
    }
    // скрип доски
    s.noise(&Noise {
        at: 0.05,
        dur: 0.34,
        amp: 0.07,
        kind: BAND,
        f0: 420.0,
        f1: 560.0,
        q: 9.0,
        attack: 0.06,
        release: 0.2,
        am_rate: 26.0,
        am_depth: 0.5,
        seed: 77,
        ..default()
    });
    s.reverb(0.16, 0.22);
    s.master(0.62);
    s
}

/// Мягкая установка в снег / снятие объекта.
pub fn place() -> Sound {
    let mut s = Sound::new(0.4);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.2,
        freq: 74.0,
        amp: 0.4,
        glide: -3.0,
        attack: 0.003,
        release: 0.16,
        decay: 9.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.01,
        dur: 0.26,
        amp: 0.22,
        kind: LOW,
        f0: 900.0,
        f1: 300.0,
        q: 0.6,
        attack: 0.05,
        release: 0.18,
        seed: 31,
        ..default()
    });
    s.master(0.5);
    s
}

/// Уголь: тяжёлый осыпающийся рокот.
pub fn coal() -> Sound {
    let mut s = Sound::new(0.5);
    let mut rng = super::synth::Rng::new(1301);
    for k in 0..5 {
        let at = k as f32 * 0.055 + rng.between(0.0, 0.03);
        s.noise(&Noise {
            at,
            dur: 0.09,
            amp: 0.30,
            kind: BAND,
            f0: rng.between(180.0, 420.0),
            q: 3.2,
            attack: 0.002,
            release: 0.07,
            pan: rng.between(-0.4, 0.4),
            seed: rng.0,
            ..default()
        });
    }
    s.tone(&Tone {
        at: 0.0,
        dur: 0.3,
        freq: 52.0,
        amp: 0.26,
        attack: 0.006,
        release: 0.24,
        decay: 8.0,
        ..default()
    });
    s.master(0.5);
    s
}

/// Дерево: сухой стук чурки о чурку.
pub fn wood() -> Sound {
    let mut s = Sound::new(0.34);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.1,
        freq: hz(-19.0),
        amp: 0.34,
        shape: Shape::Tri,
        attack: 0.001,
        release: 0.08,
        decay: 22.0,
        lp: 3000.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 0.07,
        amp: 0.26,
        kind: BAND,
        f0: 1100.0,
        q: 4.5,
        attack: 0.001,
        release: 0.05,
        seed: 91,
        ..default()
    });
    s.master(0.46);
    s
}

/// Еда: тёплый короткий блип.
pub fn food() -> Sound {
    let mut s = Sound::new(0.3);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.14,
        freq: hz(7.0),
        amp: 0.24,
        attack: 0.004,
        release: 0.11,
        decay: 12.0,
        harm: [1.0, 0.25, 0.0, 0.0],
        ..default()
    });
    s.tone(&Tone {
        at: 0.02,
        dur: 0.12,
        freq: hz(19.0),
        amp: 0.10,
        attack: 0.005,
        release: 0.1,
        decay: 14.0,
        pan: 0.25,
        ..default()
    });
    s.master(0.4);
    s
}

/// Пила: короткий протяжный скрежет.
pub fn saw() -> Sound {
    let mut s = Sound::new(0.6);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.46,
        amp: 0.3,
        kind: BAND,
        f0: 1400.0,
        f1: 2700.0,
        q: 5.5,
        attack: 0.04,
        release: 0.2,
        am_rate: 42.0,
        am_depth: 0.7,
        seed: 17,
        ..default()
    });
    s.tone(&Tone {
        at: 0.0,
        dur: 0.4,
        freq: hz(-28.0),
        amp: 0.14,
        shape: Shape::Saw,
        attack: 0.03,
        release: 0.2,
        lp: 700.0,
        ..default()
    });
    s.master(0.42);
    s
}

/// Выстрел/лука на охоте: щелчок струны и отдалённый грохот.
pub fn hunt() -> Sound {
    let mut s = Sound::new(0.6);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.16,
        freq: hz(-10.0),
        amp: 0.3,
        shape: Shape::Saw,
        glide: -8.0,
        attack: 0.001,
        release: 0.13,
        decay: 20.0,
        lp: 2600.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 0.06,
        amp: 0.34,
        kind: HIGH,
        f0: 3000.0,
        q: 0.7,
        attack: 0.001,
        release: 0.05,
        seed: 55,
        ..default()
    });
    s.noise(&Noise {
        at: 0.05,
        dur: 0.34,
        amp: 0.12,
        kind: LOW,
        f0: 260.0,
        f1: 120.0,
        q: 0.6,
        attack: 0.02,
        release: 0.3,
        seed: 71,
        ..default()
    });
    s.reverb(0.2, 0.4);
    s.master(0.5);
    s
}

/// Волчий вой: скользящий тон с вибрато и двумя формантами.
pub fn wolf() -> Sound {
    let mut s = Sound::new(2.6);
    let base = hz(15.0);
    for (mul, amp, pan) in [(1.0f32, 0.30f32, -0.1f32), (2.02, 0.09, 0.15), (3.01, 0.04, 0.0)] {
        s.tone(&Tone {
            at: 0.15,
            dur: 1.9,
            freq: base * mul,
            amp,
            shape: if mul == 1.0 { Shape::Sine } else { Shape::Tri },
            glide: 7.0,
            attack: 0.3,
            release: 0.7,
            vib_rate: 5.4,
            vib_cents: 26.0,
            lp: 3200.0,
            pan,
            ..default()
        });
    }
    // дыхание и рычание в начале
    s.noise(&Noise {
        at: 0.1,
        dur: 1.9,
        amp: 0.07,
        kind: BAND,
        f0: 900.0,
        f1: 1500.0,
        q: 6.0,
        attack: 0.3,
        release: 0.6,
        am_rate: 5.4,
        am_depth: 0.4,
        seed: 404,
        ..default()
    });
    s.reverb(0.42, 1.1);
    s.fade(0.05, 0.5);
    s.master(0.42);
    s
}

/// Медвежье рычание: низкий шум с дрожанием.
pub fn bear() -> Sound {
    let mut s = Sound::new(1.6);
    s.tone(&Tone {
        at: 0.05,
        dur: 1.2,
        freq: hz(-27.0),
        amp: 0.30,
        shape: Shape::Saw,
        glide: -2.0,
        attack: 0.12,
        release: 0.5,
        lp: 420.0,
        vib_rate: 21.0,
        vib_cents: 60.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 1.3,
        amp: 0.24,
        kind: LOW,
        f0: 300.0,
        f1: 200.0,
        q: 0.9,
        attack: 0.1,
        release: 0.5,
        am_rate: 24.0,
        am_depth: 0.6,
        seed: 909,
        ..default()
    });
    s.reverb(0.24, 0.5);
    s.master(0.45);
    s
}

/// Раскат грома: треск, три удара и долгий рокот.
pub fn thunder() -> Sound {
    let mut s = Sound::new(4.2);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.12,
        amp: 0.34,
        kind: HIGH,
        f0: 2200.0,
        q: 0.6,
        attack: 0.001,
        release: 0.1,
        seed: 1234,
        ..default()
    });
    let mut rng = super::synth::Rng::new(88);
    for k in 0..3 {
        let at = 0.05 + k as f32 * 0.42 + rng.between(0.0, 0.12);
        s.tone(&Tone {
            at,
            dur: 1.6,
            freq: rng.between(34.0, 62.0),
            amp: 0.42 - k as f32 * 0.09,
            attack: 0.02,
            release: 1.4,
            decay: 2.2,
            pan: rng.between(-0.5, 0.5),
            ..default()
        });
    }
    s.noise(&Noise {
        at: 0.08,
        dur: 3.6,
        amp: 0.34,
        kind: LOW,
        f0: 240.0,
        f1: 90.0,
        q: 0.7,
        attack: 0.25,
        release: 2.4,
        am_rate: 6.5,
        am_depth: 0.55,
        seed: 4321,
        ..default()
    });
    s.reverb(0.34, 1.6);
    s.master(0.6);
    s
}

/// Нарастание бури: ветер разгоняется снизу вверх.
pub fn storm_rise() -> Sound {
    let mut s = Sound::new(3.4);
    s.noise(&Noise {
        at: 0.0,
        dur: 3.2,
        amp: 0.5,
        kind: BAND,
        f0: 260.0,
        f1: 1700.0,
        q: 1.1,
        attack: 2.4,
        release: 0.6,
        seed: 606,
        ..default()
    });
    s.tone(&Tone {
        at: 0.0,
        dur: 3.2,
        freq: hz(-33.0),
        amp: 0.26,
        glide: -4.0,
        attack: 1.6,
        release: 0.8,
        ..default()
    });
    s.mix(&thunder(), 1.9, 0.7);
    s.master(0.66);
    s
}

/// Бесшовная петля ветра для зимней подложки.
pub fn wind_loop() -> Sound {
    let mut s = Sound::new(9.0);
    s.noise(&Noise {
        at: 0.0,
        dur: 9.0,
        amp: 0.42,
        kind: LOW,
        f0: 620.0,
        q: 0.55,
        attack: 0.01,
        release: 0.01,
        am_rate: 0.13,
        am_depth: 0.55,
        seed: 11,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 9.0,
        amp: 0.16,
        kind: BAND,
        f0: 1500.0,
        q: 3.0,
        attack: 0.01,
        release: 0.01,
        am_rate: 0.07,
        am_depth: 0.7,
        pan: 0.3,
        seed: 22,
        ..default()
    });
    // далёкий свист в проводах
    s.tone(&Tone {
        at: 0.0,
        dur: 9.0,
        freq: hz(26.0),
        amp: 0.035,
        attack: 1.0,
        release: 1.0,
        vib_rate: 0.19,
        vib_cents: 180.0,
        pan: -0.35,
        ..default()
    });
    s.loop_xfade(1.4);
    s.master(0.5);
    s
}

/// Бесшовный треск генератора-костра.
pub fn fire_loop() -> Sound {
    let mut s = Sound::new(8.0);
    // низкий гул пламени
    s.noise(&Noise {
        at: 0.0,
        dur: 8.0,
        amp: 0.3,
        kind: LOW,
        f0: 210.0,
        q: 0.6,
        attack: 0.02,
        release: 0.02,
        am_rate: 0.31,
        am_depth: 0.35,
        seed: 303,
        ..default()
    });
    let mut rng = super::synth::Rng::new(2024);
    let mut t = 0.0f32;
    while t < 8.0 {
        t += rng.between(0.03, 0.22);
        let amp = rng.between(0.10, 0.42);
        s.noise(&Noise {
            at: t,
            dur: rng.between(0.02, 0.07),
            amp,
            kind: BAND,
            f0: rng.between(1200.0, 4200.0),
            q: rng.between(1.4, 5.0),
            attack: 0.001,
            release: 0.04,
            pan: rng.between(-0.6, 0.6),
            seed: rng.0,
            ..default()
        });
    }
    s.loop_xfade(0.9);
    s.master(0.5);
    s
}

/// Тревога налёта: двухтонный сигнал с металлическим звоном.
pub fn raid_alarm() -> Sound {
    let mut s = Sound::new(2.2);
    for k in 0..4 {
        let at = k as f32 * 0.5;
        for (j, f) in [hz(3.0), hz(-6.0)].iter().enumerate() {
            s.tone(&Tone {
                at: at + j as f32 * 0.22,
                dur: 0.2,
                freq: *f,
                amp: 0.26,
                shape: Shape::Square,
                attack: 0.008,
                release: 0.1,
                lp: 1900.0,
                pan: if j == 0 { -0.25 } else { 0.25 },
                ..default()
            });
        }
        s.tone(&Tone {
            at,
            dur: 0.5,
            freq: hz(27.0),
            amp: 0.09,
            attack: 0.002,
            release: 0.45,
            decay: 6.0,
            harm: [1.0, 0.4, 0.25, 0.1],
            ..default()
        });
    }
    s.reverb(0.26, 0.6);
    s.master(0.55);
    s
}

/// Удар по укреплениям.
pub fn raid_hit() -> Sound {
    let mut s = Sound::new(0.7);
    s.tone(&Tone {
        at: 0.0,
        dur: 0.3,
        freq: 58.0,
        amp: 0.5,
        glide: -6.0,
        attack: 0.002,
        release: 0.26,
        decay: 9.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 0.1,
        amp: 0.4,
        kind: BAND,
        f0: 1700.0,
        q: 2.2,
        attack: 0.001,
        release: 0.09,
        seed: 61,
        ..default()
    });
    s.tone(&Tone {
        at: 0.01,
        dur: 0.4,
        freq: hz(28.0),
        amp: 0.1,
        attack: 0.001,
        release: 0.36,
        decay: 8.0,
        harm: [1.0, 0.6, 0.4, 0.2],
        pan: 0.3,
        ..default()
    });
    s.reverb(0.18, 0.35);
    s.master(0.6);
    s
}

/// Смена дня: глухой колокол на морозе.
pub fn day_bell() -> Sound {
    let mut s = Sound::new(2.6);
    let f = hz(-21.0);
    for (mul, amp, dec) in [
        (1.0f32, 0.30f32, 3.0f32),
        (2.0, 0.14, 4.5),
        (2.98, 0.09, 6.0),
        (4.24, 0.05, 8.0),
        (5.6, 0.03, 10.0),
    ] {
        s.tone(&Tone {
            at: 0.0,
            dur: 2.3,
            freq: f * mul,
            amp,
            attack: 0.004,
            release: 1.6,
            decay: dec,
            lp: 2600.0,
            ..default()
        });
    }
    s.reverb(0.34, 0.9);
    s.master(0.44);
    s
}

/// Предупреждение о стуже: ледяной скрип и дрожащий верх.
pub fn cold_warn() -> Sound {
    let mut s = Sound::new(1.5);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.9,
        amp: 0.24,
        kind: BAND,
        f0: 1700.0,
        f1: 900.0,
        q: 11.0,
        attack: 0.02,
        release: 0.5,
        am_rate: 34.0,
        am_depth: 0.6,
        seed: 42,
        ..default()
    });
    for (i, f) in [hz(36.0), hz(43.0)].iter().enumerate() {
        s.tone(&Tone {
            at: 0.05 + i as f32 * 0.18,
            dur: 0.9,
            freq: *f,
            amp: 0.07,
            attack: 0.15,
            release: 0.6,
            vib_rate: 7.0,
            vib_cents: 40.0,
            pan: if i == 0 { -0.3 } else { 0.3 },
            ..default()
        });
    }
    s.reverb(0.3, 0.7);
    s.master(0.4);
    s
}

/// Потеря человека: приглушённый низкий звон поверх ветра.
pub fn death() -> Sound {
    let mut s = Sound::new(3.2);
    for (mul, amp) in [(1.0f32, 0.26f32), (1.5, 0.10), (2.02, 0.05)] {
        s.tone(&Tone {
            at: 0.0,
            dur: 2.8,
            freq: hz(-33.0) * mul,
            amp,
            attack: 0.02,
            release: 2.4,
            decay: 2.2,
            lp: 900.0,
            ..default()
        });
    }
    s.noise(&Noise {
        at: 0.0,
        dur: 2.6,
        amp: 0.14,
        kind: LOW,
        f0: 520.0,
        f1: 200.0,
        q: 0.6,
        attack: 0.6,
        release: 1.6,
        seed: 515,
        ..default()
    });
    s.reverb(0.4, 1.4);
    s.master(0.42);
    s
}

/// Надежда подросла: восходящая трель.
pub fn hope_up() -> Sound {
    let mut s = Sound::new(1.0);
    for (i, semi) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
        s.tone(&Tone {
            at: i as f32 * 0.09,
            dur: 0.5 - i as f32 * 0.06,
            freq: hz(12.0 + *semi),
            amp: 0.16,
            shape: Shape::Tri,
            attack: 0.006,
            release: 0.34,
            decay: 5.0,
            harm: [1.0, 0.3, 0.1, 0.0],
            pan: (i as f32 - 1.5) * 0.2,
            ..default()
        });
    }
    s.reverb(0.3, 0.5);
    s.master(0.42);
    s
}

/// Мало топлива: два тревожных сигнала с падающей интонацией.
pub fn fuel_low() -> Sound {
    let mut s = Sound::new(1.4);
    for (i, f) in [hz(-2.0), hz(-7.0)].iter().enumerate() {
        s.tone(&Tone {
            at: i as f32 * 0.42,
            dur: 0.3,
            freq: *f,
            amp: 0.24,
            shape: Shape::Tri,
            attack: 0.006,
            release: 0.2,
            decay: 6.0,
            lp: 1600.0,
            harm: [1.0, 0.35, 0.15, 0.0],
            ..default()
        });
    }
    s.master(0.44);
    s
}

/// Кашель больного: две короткие толчка шума.
pub fn sick() -> Sound {
    let mut s = Sound::new(0.6);
    for (at, amp) in [(0.0f32, 0.3f32), (0.2, 0.2)] {
        s.noise(&Noise {
            at,
            dur: 0.11,
            amp,
            kind: BAND,
            f0: 620.0,
            f1: 380.0,
            q: 2.4,
            attack: 0.008,
            release: 0.09,
            seed: 7 + (at * 100.0) as u64,
            ..default()
        });
    }
    s.master(0.3);
    s
}

/// Победа: восходящее мажорное нарастание с ударом.
pub fn victory() -> Sound {
    let mut s = Sound::new(5.0);
    let chord = [hz(-21.0), hz(-9.0), hz(-2.0), hz(3.0), hz(8.0)];
    for (i, f) in chord.iter().enumerate() {
        s.tone(&Tone {
            at: 0.0,
            dur: 4.0,
            freq: *f,
            amp: 0.16,
            shape: Shape::Saw,
            attack: 1.2,
            release: 1.8,
            chorus: 4.0 + i as f32,
            lp: 1400.0,
            pan: (i as f32 - 2.0) * 0.24,
            ..default()
        });
    }
    s.tone(&Tone {
        at: 1.2,
        dur: 0.6,
        freq: 62.0,
        amp: 0.5,
        glide: -8.0,
        attack: 0.004,
        release: 0.5,
        decay: 6.0,
        ..default()
    });
    s.noise(&Noise {
        at: 1.2,
        dur: 1.6,
        amp: 0.16,
        kind: HIGH,
        f0: 4200.0,
        q: 0.7,
        attack: 0.01,
        release: 1.5,
        seed: 777,
        ..default()
    });
    s.reverb(0.42, 1.8);
    s.fade(0.02, 1.2);
    s.master(0.66);
    s
}

/// Поражение: минорное нисхождение и затухающий ветер.
pub fn defeat() -> Sound {
    let mut s = Sound::new(5.6);
    for (i, f) in [hz(-4.0), hz(-9.0), hz(-16.0), hz(-21.0)].iter().enumerate() {
        s.tone(&Tone {
            at: i as f32 * 0.62,
            dur: 2.6,
            freq: *f,
            amp: 0.2,
            shape: Shape::Tri,
            attack: 0.3,
            release: 1.9,
            decay: 1.2,
            chorus: 6.0,
            lp: 1100.0,
            pan: (i as f32 - 1.5) * 0.2,
            ..default()
        });
    }
    s.tone(&Tone {
        at: 0.0,
        dur: 5.2,
        freq: hz(-33.0),
        amp: 0.26,
        attack: 0.6,
        release: 2.6,
        lp: 400.0,
        ..default()
    });
    s.noise(&Noise {
        at: 0.0,
        dur: 5.2,
        amp: 0.2,
        kind: LOW,
        f0: 700.0,
        f1: 240.0,
        q: 0.6,
        attack: 1.6,
        release: 2.4,
        seed: 88,
        ..default()
    });
    s.reverb(0.4, 2.0);
    s.fade(0.02, 1.8);
    s.master(0.6);
    s
}

/// Кто-то вышел на разведку / вернулся: короткий свист ветра и шаг.
pub fn scout() -> Sound {
    let mut s = Sound::new(0.9);
    s.noise(&Noise {
        at: 0.0,
        dur: 0.5,
        amp: 0.2,
        kind: BAND,
        f0: 500.0,
        f1: 1500.0,
        q: 2.0,
        attack: 0.12,
        release: 0.3,
        seed: 66,
        ..default()
    });
    s.tone(&Tone {
        at: 0.24,
        dur: 0.16,
        freq: hz(-17.0),
        amp: 0.22,
        shape: Shape::Tri,
        attack: 0.004,
        release: 0.13,
        decay: 12.0,
        ..default()
    });
    s.master(0.4);
    s
}

/// Генератор разожжён: маховик разгоняется, пар срывается, гул остаётся.
pub fn ignite() -> Sound {
    let mut s = Sound::new(2.8);
    s.tone(&Tone {
        at: 0.0,
        dur: 1.5,
        freq: 58.0,
        amp: 0.30,
        shape: Shape::Saw,
        glide: 9.0,
        attack: 0.05,
        release: 0.5,
        lp: 900.0,
        ..default()
    });
    s.tone(&Tone {
        at: 0.35,
        dur: 2.2,
        freq: 92.0,
        amp: 0.22,
        shape: Shape::Tri,
        glide: 4.0,
        attack: 0.35,
        release: 0.9,
        chorus: 7.0,
        lp: 1400.0,
        pan: -0.15,
        ..default()
    });
    // пар из-под клапана
    s.noise(&Noise {
        at: 0.6,
        dur: 2.1,
        amp: 0.17,
        kind: HIGH,
        f0: 2600.0,
        f1: 4200.0,
        q: 0.7,
        attack: 0.5,
        release: 1.1,
        am_rate: 6.5,
        am_depth: 0.35,
        seed: 780,
        ..default()
    });
    // удар огня в топке
    s.noise(&Noise {
        at: 0.1,
        dur: 0.5,
        amp: 0.30,
        kind: LOW,
        f0: 300.0,
        f1: 90.0,
        q: 0.8,
        attack: 0.01,
        release: 0.42,
        seed: 781,
        ..default()
    });
    s.reverb(0.18, 1.1);
    s.master(0.58);
    s
}

/// Мастерская выковала сталь: два звонких удара молота и шипение закалки.
pub fn steel() -> Sound {
    let mut s = Sound::new(1.5);
    for (at, amp, f) in [(0.0f32, 0.30f32, 214.0f32), (0.19, 0.19, 268.0)] {
        s.tone(&Tone {
            at,
            dur: 0.5,
            freq: f,
            amp,
            shape: Shape::Square,
            glide: -4.0,
            attack: 0.002,
            release: 0.42,
            decay: 7.0,
            harm: [1.0, 0.35, 0.22, 0.1],
            lp: 2600.0,
            ..default()
        });
        // звон верхних мод наковальни
        s.tone(&Tone {
            at,
            dur: 0.6,
            freq: f * 5.4,
            amp: amp * 0.35,
            attack: 0.001,
            release: 0.55,
            decay: 9.0,
            pan: if at == 0.0 { -0.2 } else { 0.2 },
            ..default()
        });
        s.noise(&Noise {
            at,
            dur: 0.1,
            amp: 0.2,
            kind: BAND,
            f0: 3000.0,
            q: 1.6,
            attack: 0.001,
            release: 0.08,
            seed: 820 + (at * 100.0) as u64,
            ..default()
        });
    }
    s.noise(&Noise {
        at: 0.5,
        dur: 0.9,
        amp: 0.14,
        kind: HIGH,
        f0: 3400.0,
        f1: 1500.0,
        q: 0.6,
        attack: 0.03,
        release: 0.8,
        am_rate: 11.0,
        am_depth: 0.4,
        seed: 833,
        ..default()
    });
    s.reverb(0.16, 0.8);
    s.master(0.46);
    s
}
