//! Офлайн-рендер звуковой дорожки игры в WAV — теми же рецептами, что звучат в бою.
//!
//! Нужен для роликов: на машине без петлёвого входа (Stereo Mix / VB-CABLE) захват экрана
//! пишет картинку без звука игры, а этот рендер собирает дорожку по таймлайну секунда в секунду.
//!
//! ```text
//! cargo run --release --bin fbsound -- trailer.timeline frostbound-trailer-audio.wav
//! ```
//!
//! Формат таймлайна — строки, разделённые пробелом, `#` — комментарий:
//!
//! ```text
//! loop wind   0    45.1  0.55   # подложка: имя, старт, конец, громкость
//! loop base   0    45.1  0.5
//! hit  bell   1.2  0.9          # разовый эффект: имя, момент, громкость
//! ```

// синт/эффекты/музыка общие с игрой; сюда они приезжают целыми модулями,
// поэтому половина их публичных функций здесь не вызывается намеренно
#![allow(dead_code)]

#[path = "../audio/music.rs"]
mod music;
#[path = "../audio/sfx.rs"]
mod sfx;
#[path = "../audio/synth.rs"]
mod synth;

use synth::Sound;

/// Границы слоя, чтобы старт и финал не щёлкали.
const FADE_IN: f32 = 0.5;
const FADE_OUT: f32 = 1.1;

/// Итоговая громкость: нормируем пики, монтажник дотянет сам.
const PEAK: f32 = 0.9;

/// Разовые эффекты — те же рецепты, что в `audio::Cue::sound`.
fn hit(name: &str) -> Option<Sound> {
    Some(match name {
        "click" => sfx::ui_click(),
        "hover" => sfx::ui_hover(),
        "error" => sfx::ui_error(),
        "open" => sfx::ui_open(),
        "close" => sfx::ui_close(),
        "build" => sfx::build(),
        "place" => sfx::place(),
        "ignite" => sfx::ignite(),
        "coal" => sfx::coal(),
        "wood" => sfx::wood(),
        "food" => sfx::food(),
        "steel" => sfx::steel(),
        "saw" => sfx::saw(),
        "hunt" => sfx::hunt(),
        "scout" => sfx::scout(),
        "wolf" => sfx::wolf(),
        "bear" => sfx::bear(),
        "thunder" => sfx::thunder(),
        "storm" => sfx::storm_rise(),
        "bell" => sfx::day_bell(),
        "cold" => sfx::cold_warn(),
        "death" => sfx::death(),
        "hope" => sfx::hope_up(),
        "fuel" => sfx::fuel_low(),
        "sick" => sfx::sick(),
        "alarm" => sfx::raid_alarm(),
        "raid-hit" => sfx::raid_hit(),
        "victory" => {
            let mut s = music::fanfare();
            s.mix(&sfx::victory(), 0.0, 0.85);
            s
        }
        "defeat" => sfx::defeat(),
        _ => return None,
    })
}

/// Зацикленные подложки: ветер, огонь и четыре музыкальных слоя.
fn looped(name: &str) -> Option<Sound> {
    Some(match name {
        "wind" => sfx::wind_loop(),
        "fire" => sfx::fire_loop(),
        "base" => music::base(),
        "tension" => music::tension(),
        "storm" => music::storm(),
        "raid" => music::raid(),
        "fanfare" => music::fanfare(),
        _ => return None,
    })
}

enum Event {
    /// Эффект в момент `at`.
    Hit(String, f32, f32),
    /// Подложка от `from` до `to`.
    Bed(String, f32, f32, f32),
}

impl Event {
    fn end(&self) -> f32 {
        match self {
            Event::Hit(_, at, _) => *at,
            Event::Bed(_, _, to, _) => *to,
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(src), Some(dst)) = (args.next(), args.next()) else {
        eprintln!("нужно два пути: fbsound timeline.txt out.wav");
        std::process::exit(2);
    };
    let text = match std::fs::read_to_string(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{src}: {e}");
            std::process::exit(1);
        }
    };
    let (events, bad) = parse(&text);
    if !bad.is_empty() {
        for b in &bad {
            eprintln!("{b}");
        }
        std::process::exit(1);
    }
    if events.is_empty() {
        eprintln!("в {src} нет ни одного события");
        std::process::exit(1);
    }
    let len = events.iter().map(Event::end).fold(0.0f32, f32::max) + 0.5;
    let mut out = Sound::new(len);
    for ev in &events {
        match ev {
            Event::Hit(name, at, gain) => {
                if let Some(s) = hit(name) {
                    out.mix(&s, *at, *gain);
                }
            }
            Event::Bed(name, from, to, gain) => {
                if let Some(s) = looped(name) {
                    out.mix(&span(&s, to - from, *gain), *from, 1.0);
                }
            }
        }
    }
    out.master(PEAK);
    let wav = out.wav();
    if let Err(e) = std::fs::write(&dst, &wav) {
        eprintln!("{dst}: {e}");
        std::process::exit(1);
    }
    println!(
        "{} c, {} событий -> {dst} ({} МБ)",
        (len * 10.0).round() / 10.0,
        events.len(),
        wav.len() / 1_048_576
    );
}

/// Нарезать слой длиной `span` из зацикленного источника, с его громкостью и мягкими краями.
fn span(src: &Sound, span: f32, gain: f32) -> Sound {
    let mut out = Sound::new(span);
    let step = src.seconds().max(0.1);
    let mut at = 0.0;
    while at < span {
        out.mix(src, at, gain);
        at += step;
    }
    let edge = span * 0.4;
    out.fade(FADE_IN.min(edge), FADE_OUT.min(edge));
    out
}

/// Разобрать таймлайн; плохие строки не роняют рендер, а собираются в отчёт.
fn parse(text: &str) -> (Vec<Event>, Vec<String>) {
    let mut events = Vec::new();
    let mut bad = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let v: Vec<&str> = line.split_whitespace().collect();
        let num = |s: &str| s.parse::<f32>().ok().filter(|x| *x >= 0.0);
        let event = match v.as_slice() {
            ["hit", name, at, gain] => num(at)
                .zip(num(gain))
                .filter(|_| hit(name).is_some())
                .map(|(at, gain)| Event::Hit(name.to_string(), at, gain)),
            ["loop", name, from, to, gain] => num(from)
                .zip(num(to))
                .zip(num(gain))
                .filter(|_| looped(name).is_some())
                .map(|((from, to), gain)| Event::Bed(name.to_string(), from, to, gain)),
            _ => None,
        };
        match event {
            Some(e) => events.push(e),
            None => bad.push(format!(
                "строка {}: {line} — имя или число не подошли",
                n + 1
            )),
        }
    }
    (events, bad)
}
