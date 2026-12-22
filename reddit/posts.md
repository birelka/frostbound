# Черновики постов для Reddit

Публиковать с личного аккаунта. У многих сабреддитов свои правила про саморекламу: где-то нужен
формат «Showcase» и ссылка на исходники, где-то — картинка/видео в самом посте. Прикрепляйте
вертикальный ролик `shots/shorts/shorts_frostbound.mp4` или скриншоты `itch/shot*.png`.

---

## Newest post — for 0.3.1-beta (English only)

Media to attach: the English cover `reddit/cover_1920x1080.png` (night city, no HUD text, English
title block) for image posts; the 45 s trailer `frostbound-trailer-en.mp4` (re-rendered audio, English
subs burned in) — https://github.com/birelka/frostbound/releases/tag/v0.3.1-beta — for video posts;
or 3–4 shots from `itch/shot*.png` (those still show the Russian HUD, so prefer the cover for the
top post). Lead with the r/rust variant: the bug story gets more replies than the feature list.

### r/rust

**Title:** My zero-asset Rust + Bevy city-builder was inaudible for weeks — the oscillator was 6.28× sharp

**Body:**
Frostbound is a 3D survival city-builder in Rust + Bevy: sixty people, one generator, sixty days and five
worsening blizzards. The rule I set for myself is that there are no asset files at all — no textures, no
models, no audio. Meshes are baked from primitives into vertex-coloured buffers at startup, and every sound
is synthesized in memory into a PCM16 WAV that rodio then decodes: 31 effect recipes, four seamless music
layers that cross-fade with the city's state, plus wind and fire beds. The whole audio bank renders in
about 1.8 seconds.

It shipped a bug worth writing up. My oscillator took the fractional part of the phase like this:

```rust
let x = p - (p / TAU).floor();   // p is in radians
```

`floor()` returns the number of whole cycles, but here it is subtracted as if it were radians. The phase
that reaches `sin()` therefore advances about 2π times too fast: every tone landed roughly six times above
its written frequency, and the upper harmonics folded back over Nyquist into a metallic squeak. Two things
it caused: an "annoying squeal" in every sound, and a player review saying "I could not hear sound", because
the tonal part of the bank (bell, wind, UI cues) had moved up into 8–22 kHz where laptop speakers simply do
not play. One line fixed it: `let x = (p / TAU).fract();`.

A second one was quieter: on a 9-second wind loop the phase accumulator grew toward 1e5 radians, where the
step starts losing f32 precision and you hear a buzz. Wrapping with a single subtraction per sample
(increment is always below TAU for f < SR/2) keeps it exact.

How I checked it without ears: an offline renderer (`fbsound`, std-only, builds without Bevy) turns the same
recipes into a WAV, and a small Goertzel pass over 0.35 s windows reports tonal energy above 2 kHz per cue.
Wind went from 45–62% of energy above 2 kHz to 9–13%, and the loudest narrow peak from 0.11–0.14 of RMS to
0.007–0.012. The bell now shows its written partials at 260/390/560/730 Hz instead of 820/1640/2450/3490.

MIT source: https://github.com/birelka/frostbound · free beta (Windows/Linux): https://birelka.itch.io/frostbound
Happy to answer anything about procedural meshing, feature-gating the renderer for headless tests, or
synthesizing audio without a single file.

### r/bevy

**Title:** Frostbound on Bevy 0.20 — zero assets: procedural meshes, synthesized audio, headless sim, 4-player LAN

**Body:**
Continuing work on my Bevy city-builder where nothing is loaded from disk. Bevy-specific notes from the
last two releases:

- meshes: a small `MeshBuf` merges primitives with vertex colours into one mesh, one shared
  `StandardMaterial`, GPU instancing — houses, people, animals, mountains, all code;
- audio: Bevy's `AudioSource { bytes }` takes an in-memory WAV, so the entire bank is synthesized at
  startup (31 SFX + 4 adaptive music layers + wind/fire beds) — no `wav` assets, and `loop_xfade()` gives
  seamless 9-second beds;
- headless sim split behind a `gui` feature: `cargo test --no-default-features` runs 60 in-game days in
  milliseconds without a GPU;
- `bevy_egui` drives the whole HUD, including a custom-painted world map and a settings menu that applies
  volume/fullscreen/vsync in the same frame, no restart;
- LAN co-op for four: host hands out slots, participant cursors are colour-coded, joining mid-game works.

Free beta with Windows and Linux builds: https://birelka.itch.io/frostbound · MIT source:
https://github.com/birelka/frostbound

### r/gamedev / r/IndieGaming

**Title:** Frostbound — free beta of a zero-asset 3D survival city-builder: 60 days, 5 blizzards, everything drawn and synthesized by code

**Body:**
A frozen forest, one generator, sixty survivors, sixty days. You start with a cold generator and have to
light the fire yourself. Residents choose their own trades, argue, vote; snow piles up after each storm and
workers shovel it; scouts find 24 locations with their own loot and danger; raids come every seven days.

No artists and no asset store — every mesh is generated by code, and so is every sound, including four
music layers that get denser when a storm or a raid starts. Interface in English, Russian, German and
Ukrainian. Native Windows and Linux builds, free while in beta.

Play: https://birelka.itch.io/frostbound · Source (MIT): https://github.com/birelka/frostbound

Latest patch fixed the audio: an oscillator bug had pushed the whole sound bank up by roughly two and a
half octaves, which is why some of you heard a squeal — or nothing at all. If you tried an earlier build,
the new one is worth a minute.

---

## Архивные черновики (0.2.0-beta)

## r/rust

**Title:** Frostbound: a zero-asset 3D city-builder in Rust + Bevy — every mesh is generated by code at startup

**Body:**
Over the last months I've been building Frostbound — a 3D winter city-builder written in Rust + Bevy (0.20): sixty people, one generator, sixty days and five worsening storms.

The constraint that made it fun: no assets at all. No textures, no models, no sounds — every mesh is built procedurally at startup from primitives merged into vertex-coloured meshes (MeshBuf), one shared material, GPU instancing. Even the people, houses, interiors and mountains are code.

What's in the current beta (0.2.0-beta):
- cold open: you start with a cold generator and have to light the fire;
- living town: house interiors, lit windows, layered snow, footprints, workers clearing drifts;
- wildlife and insects, scouts, 24 locations with loot and danger, a global map, mountain border;
- building levels 1–10 with visual growth, base stats, palisade defence and periodic enemy attacks;
- residents pick their own specialty; LAN co-op for two;
- UI in RU / EN / DE / UK (i18n module included).

Headless simulation is split from rendering (sim crate module), so the whole logic is testable without a GPU: cargo test --no-default-features.

Code is MIT: https://birelka.itch.io/frostbound · https://github.com/birelka/frostbound — builds for Windows/Linux are on the Releases page. Would love feedback on the architecture (bevy system ordering, procedural meshing).

---

## r/bevy

**Title:** Frostbound — a zero-asset 3D city-builder on Bevy 0.20 (procedural meshes, egui HUD, LAN co-op)

**Body:**
Sharing my Bevy project: Frostbound, a 3D survival city-builder where the entire visual world is
generated from code — no image or model files.

Some Bevy-specific things I learned along the way:
- building every mesh with a small `MeshBuf` that bakes primitives + vertex colours into one mesh and
  reuses a single `StandardMaterial` (instancing-friendly);
- `bevy_egui` for the whole HUD + a custom-painted global map;
- headless sim separated from the Bevy binary (feature-gated `gui`) → tests run in milliseconds;
- chained tuples max out at 20 systems — the rest lives in an unordered set with `.after()` edges.

Beta 0.2.0-beta includes a cold open, cutscenes, house interiors, layered snow, wildlife incl. insects,
scouts and 24 locations, building levels 1–10, and i18n (RU/EN/DE/UK).

Source (MIT): https://birelka.itch.io/frostbound · https://github.com/birelka/frostbound. Feedback very welcome!

---

## r/gamedev (Showcase / Feedback)

**Title:** Zero-asset 3D survival city-builder made in Rust — beta is out, looking for feedback

**Body:**
Hi! I made Frostbound: you keep a handful of survivors alive around the last generator for 60 days
through five blizzards. It's a mix of Frostpunk's heat/coal tension with a small living town: people talk,
vote, pick their own jobs; snow piles up after storms; scouts explore 24 locations around the city
(lakes, mines, caves, dungeons) on a world map.

Everything is drawn procedurally — no asset store, no artists, just code.

Free beta (Windows/Linux, EN/RU/DE/UK UI): https://birelka.itch.io/frostbound · https://birelka.itch.io/frostbound · https://github.com/birelka/frostbound
Video: [attach vertical clip or the 16:9 promo]

What I'd love to hear: does the cold start feel fair? Is the 10-minute loop readable from the screenshots?

---

## r/IndieGaming / r/IndieDev

**Title:** Frostbound — survive 60 days around the last generator (procedural 3D city-builder, free beta)

**Body:**
A frozen forest, one generator, sixty people and sixty days. No textures or models — the whole world is
generated by code. Beta 0.2.0-beta is out and free (Windows / Linux): https://birelka.itch.io/frostbound · https://github.com/birelka/frostbound

[attach `shots/shorts/shorts_frostbound.mp4` or 3–4 screenshots]

---

## r/pcgaming или r/linux_gaming (вариант)

**Title:** Frostbound — free beta of a procedural 3D survival city-builder (Windows & Linux, native Linux build)

**Body:**
Frostbound is a survival city-builder in Rust where you hold out around the last generator for 60 days.
Native builds for Windows and Linux are on GitHub Releases: https://birelka.itch.io/frostbound · https://github.com/birelka/frostbound
UI: English, Russian, German, Ukrainian. Would appreciate any feedback!

---

## Советы по публикации
- Сначала r/rust или r/bevy (технический интерес) — там проще всего получить отклик на бесплатный проект.
- r/gamedev и r/IndieGaming любят медиа: прикрепляйте ролик/скриншоты прямо в пост.
- В каждом сабреддите своя мода по флаерам: ищите `Showcase`, `Feedback`, `Self-promotion`.
- Ссылку на itch.io добавляйте после публикации страницы (см. `itch/page.md`), чтобы пост вёл на площадку.
