//! Саундтрек: восемь треков, встроенные в исполняемый файл как ogg (`include_bytes!`),
//! как и вся графика, без внешних ассетов. Плейлист идёт по кругу и в главном меню,
//! и в игре; синтезированный слой `Base` на это время уступает им место (`score`).
//!
//! Треки пересобраны из исходных mp3 через `ffmpeg -c:a libvorbis -q:a 4` (см. CHANGELOG);
//! поправка громкости на трек — из замеров volumedetect, выровненных к среднему ≈ −14.5 dB.

use std::sync::Arc;

use bevy::audio::{AudioPlayer, AudioSink, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

use super::Audio;

/// (имя, встроенные байты, поправка громкости). Порядок — чередование длинных и коротких.
const TRACKS: &[(&str, &[u8], f32)] = &[
    (
        "field_grass",
        include_bytes!("../../assets/music/01_field_grass.ogg"),
        1.02,
    ),
    (
        "dark_documentary",
        include_bytes!("../../assets/music/02_dark_documentary.ogg"),
        0.92,
    ),
    (
        "a_long_way",
        include_bytes!("../../assets/music/03_a_long_way.ogg"),
        0.94,
    ),
    (
        "meditative",
        include_bytes!("../../assets/music/04_meditative.ogg"),
        1.08,
    ),
    (
        "stranger_things",
        include_bytes!("../../assets/music/05_stranger_things.ogg"),
        0.85,
    ),
    (
        "synthwave",
        include_bytes!("../../assets/music/06_synthwave.ogg"),
        0.85,
    ),
    (
        "dramatic",
        include_bytes!("../../assets/music/07_dramatic.ogg"),
        1.12,
    ),
    (
        "modern_beats",
        include_bytes!("../../assets/music/08_modern_beats.ogg"),
        0.99,
    ),
];

/// Громкость всей постели относительно мастера.
const BED_GAIN: f32 = 0.5;
/// Пауза между треками, сек.
const GAP: f32 = 1.2;
/// Скорость плавного набора/затухания, 1/сек.
const RATE: f32 = 0.35;

/// Состояние музыкальной постели. Ресурс создаётся в `audio::setup`.
#[derive(Resource)]
pub struct Bed {
    pub idx: usize,
    /// Хендл на трек: ogg-байты копируются в ассет-хранилище один раз и переиспользуются.
    pub handles: Vec<Option<Handle<AudioSource>>>,
    pub ent: Option<Entity>,
    pub gain: f32,
    pub target: f32,
    pub gap: f32,
    /// Сколько секунд играет текущий трек: страховка от ложного `empty()` до старта вывода.
    pub since: f32,
}

impl Default for Bed {
    fn default() -> Self {
        Self {
            idx: 0,
            handles: vec![None; TRACKS.len()],
            ent: None,
            gain: 0.0,
            target: 0.0,
            gap: 0.0,
            since: 0.0,
        }
    }
}

/// Плейлист в меню и в игре: один трек за раз, по окончании — следующий через `GAP`.
pub fn bed(
    mut commands: Commands,
    mut assets: ResMut<Assets<AudioSource>>,
    mut bed: ResMut<Bed>,
    audio: Res<Audio>,
    mut sinks: Query<&mut AudioSink>,
    time: Res<Time>,
    conf: Res<crate::settings::Settings>,
) {
    let dt = time.delta_secs().min(0.25);
    bed.target = if audio.off || conf.music <= 0.005 {
        0.0
    } else {
        BED_GAIN * conf.music
    };
    bed.gain += (bed.target - bed.gain) * (1.0 - (-dt * RATE).exp());

    if bed.gain < 0.002 && bed.target < 0.002 {
        bed.gain = 0.0;
        if let Some(e) = bed.ent.take() {
            commands.entity(e).despawn();
        }
        return;
    }

    if bed.gap > 0.0 {
        bed.gap -= dt;
        return;
    }

    let Some(ent) = bed.ent else {
        let cached = bed.handles[bed.idx].clone();
        let h = match cached {
            Some(h) => h,
            None => {
                let i = bed.idx;
                let bytes = TRACKS[i].1;
                let h = assets.add(AudioSource {
                    bytes: Arc::from(&bytes[..]),
                });
                bed.handles[i] = Some(h.clone());
                h
            }
        };
        let name = TRACKS[bed.idx].0;
        let e = commands
            .spawn((
                // REMOVE, а не DESPAWN: сущность живёт до смены трека, как у эффектов в `play`.
                AudioPlayer::new(h),
                PlaybackSettings::REMOVE.with_volume(Volume::Linear(bed.gain.max(0.004))),
            ))
            .id();
        bed.ent = Some(e);
        bed.since = 0.0;
        info!("музыка: трек {} — {}", bed.idx + 1, name);
        return;
    };

    bed.since += dt;
    let done = bed.since > 3.0 && sinks.get(ent).map(|s| s.empty()).unwrap_or(true);
    if done {
        commands.entity(ent).despawn();
        bed.ent = None;
        bed.idx = (bed.idx + 1) % TRACKS.len();
        bed.gap = GAP;
        return;
    }
    if let Ok(mut sink) = sinks.get_mut(ent) {
        sink.set_volume(Volume::Linear(bed.gain * TRACKS[bed.idx].2 * conf.master));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_tracks_are_valid_ogg() {
        assert_eq!(TRACKS.len(), 8);
        for (name, bytes, gain) in TRACKS {
            assert!(bytes.len() > 100_000, "{name}: слишком короткий файл");
            assert_eq!(&bytes[..4], b"OggS", "{name}: не ogg");
            assert!(
                *gain > 0.5 && *gain < 1.5,
                "{name}: дикая поправка громкости"
            );
        }
    }
}
