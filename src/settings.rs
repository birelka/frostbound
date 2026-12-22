//! Настройки игры: звук, картинка и ссылки на страницы проекта.
//!
//! Лежат в `frostbound_settings.txt` рядом с exe — по строке `ключ=значение`, без внешних
//! крейтов. Всё применяется на лету: ползунок громкости слышно в том же кадре, а не после
//! перезапуска. Переменные окружения (`FB_VOLUME`, `FB_FULLSCREEN`) перебивают файл — иначе
//! съёмка кадров и CI перестали бы быть воспроизводимыми.
use bevy::audio::{GlobalVolume, Volume};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};

/// Что можно крутить. Значения по умолчанию — те, что были зашиты до появления меню настроек.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Общая громкость, 0..1.
    pub master: f32,
    /// Музыка и подложки (ветер, огонь) поверх общей громкости.
    pub music: f32,
    /// Разовые эффекты поверх общей громкости.
    pub sfx: f32,
    pub fullscreen: bool,
    /// Вертикальная синхронизация: выключена — больше кадров, но картинка рвётся.
    pub vsync: bool,
    /// Сила свечения огня и ламп (`Bloom::intensity`).
    pub glow: f32,
    /// Короткие наезды камеры на постройку, улучшение и открытие.
    pub cutscenes: bool,
    /// Показывать пролог перед новой партией. Выключено — игра сразу начинается.
    pub prologue: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            master: 0.6,
            music: 1.0,
            sfx: 1.0,
            fullscreen: false,
            vsync: true,
            glow: 0.3,
            cutscenes: true,
            prologue: true,
        }
    }
}

fn path() -> std::path::PathBuf {
    crate::data_dir().join("frostbound_settings.txt")
}

fn num(text: &str, def: f32, lo: f32, hi: f32) -> f32 {
    text.trim()
        .parse::<f32>()
        .map(|v| v.clamp(lo, hi))
        .unwrap_or(def)
}

fn flag(text: &str, def: bool) -> bool {
    match text.trim() {
        "1" | "true" | "on" | "yes" => true,
        "0" | "false" | "off" | "no" => false,
        _ => def,
    }
}

impl Settings {
    /// Файл рядом с игрой, поверх — переменные окружения.
    pub fn load() -> Settings {
        let mut st = Settings::default();
        if let Ok(text) = std::fs::read_to_string(path()) {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                match k.trim() {
                    "master" => st.master = num(v, st.master, 0.0, 1.0),
                    "music" => st.music = num(v, st.music, 0.0, 1.0),
                    "sfx" => st.sfx = num(v, st.sfx, 0.0, 1.0),
                    "fullscreen" => st.fullscreen = flag(v, st.fullscreen),
                    "vsync" => st.vsync = flag(v, st.vsync),
                    "glow" => st.glow = num(v, st.glow, 0.0, 0.6),
                    "cutscenes" => st.cutscenes = flag(v, st.cutscenes),
                    "prologue" => st.prologue = flag(v, st.prologue),
                    _ => {}
                }
            }
        }
        if let Ok(v) = std::env::var("FB_VOLUME") {
            st.master = num(&v, st.master, 0.0, 1.0);
        }
        if std::env::var("FB_FULLSCREEN").is_ok() {
            st.fullscreen = true;
        }
        st
    }

    pub fn save(&self) {
        let text = format!(
            "master={:.3}\nmusic={:.3}\nsfx={:.3}\nfullscreen={}\nvsync={}\nglow={:.3}\ncutscenes={}\nprologue={}\n",
            self.master,
            self.music,
            self.sfx,
            self.fullscreen as u8,
            self.vsync as u8,
            self.glow,
            self.cutscenes as u8,
            self.prologue as u8,
        );
        let _ = std::fs::write(path(), text);
    }
}

/// Страница проекта во вкладке «Соцсети». Надписи — русские ключи, переводит их `i18n`.
pub struct Link {
    pub name: &'static str,
    pub note: &'static str,
    pub url: &'static str,
}

pub const REPO: &str = "https://github.com/birelka/frostbound";

pub const LINKS: [Link; 5] = [
    Link {
        name: "GitHub",
        note: "исходники, лицензия MIT, история изменений",
        url: REPO,
    },
    Link {
        name: "Релизы",
        note: "готовый .exe для Windows и сборка для Linux",
        url: "https://github.com/birelka/frostbound/releases",
    },
    Link {
        name: "Тре́йлер",
        note: "45 секунд живой игры",
        url: "https://github.com/birelka/frostbound/releases/download/v0.3.0-beta/frostbound-trailer-en.mp4",
    },
    Link {
        name: "Сообщить об ошибке",
        note: "завести issue на GitHub",
        url: "https://github.com/birelka/frostbound/issues/new",
    },
    Link {
        name: "itch.io",
        note: "страница игры и новости",
        url: "https://birelka.itch.io/frostbound",
    },
];

/// Открыть ссылку в браузере игрока. Зависимость ради этого не заводим — зовём штатный
/// открыватель системы. Аргумент всегда одна из констант `LINKS`, подставить в него ничего нельзя.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    let mut cmd = {
        let mut c = std::process::Command::new("explorer");
        c.arg(url);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url);
        c
    };
    let _ = cmd.spawn();
}

/// Довести окно, свечение и громкость до текущих настроек — только когда они менялись.
pub fn apply(
    st: Res<Settings>,
    mut vol: ResMut<GlobalVolume>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut glow: Query<&mut Bloom>,
    mut last: Local<Option<Settings>>,
) {
    if last.as_ref() == Some(&st) {
        return;
    }
    *last = Some(*st);
    vol.volume = Volume::Linear(st.master);
    if let Ok(mut win) = windows.single_mut() {
        win.mode = if st.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        };
        win.present_mode = if st.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
    }
    if let Ok(mut b) = glow.single_mut() {
        b.intensity = st.glow;
    }
}
