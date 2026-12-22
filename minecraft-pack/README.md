# Frostbound: The Last Hearth

Playable-scenario prototype for Minecraft Java 1.20.1 (Forge). It translates more of
Frostbound's survival loop into Minecraft: hireable worker jobs and guards, accelerated
days, scheduled three-day storms, night-time zombie invasions, procedural terrain, a
starter hearth kit, Create-gated technology, and calendar-locked furnace upgrades.

Minecraft remains first-person block survival: this is not a one-to-one port of the
original city-builder UI. Build your own settlement, recruit villagers, assign work
areas, and use worker professions such as farming, mining, fishing, crafting, storage,
and building. Recruits can also be organized as guards. This supplies a hands-on colony
loop without reproducing Frostbound's exact interface, economy, or construction rules.

## Scenario calendar

The datapack advances the world clock by four extra ticks each server tick. Together with
Minecraft's normal one-tick advance, that makes a full in-game day about four real
minutes. The tick function uses the accelerated Minecraft day counter for all unlocks.

- New players receive a furnace, coal, spruce logs, bread, and torches as a starting kit.
- Villager Workers adds job assignments and build-area progress; Villager Recruits adds
  recruitable villagers, ownership/faction mechanics, and combat groups.
- Recruit villagers, assign the matching profession, and place a work area. Workers use
  nearby storage for supplies and output; the Builder profession exposes construction
  progress for player-defined build areas.
- Storms begin on days 8, 18, 28, 38, and 48; each lasts three accelerated in-game days.
- The Hordes mod supplies night-time zombie invasions.
- Create's workshop advancement awards the Frost Core. The first furnace upgrade requires
  that core and the Day 3 permit; later tiers require the prior furnace and the matching
  calendar reward.

## Progression

The Create quest is a single advancement checklist: obtain a Mechanical Press,
Mechanical Mixer, Brass Casing, and Blaze Burner. Completing it awards one Frost Core.
The core and the Day 3 Survey Permit are both required ingredients for the first Iron
Furnaces tier, so the upgrade cannot be crafted before completing the Create progression
and reaching the first milestone.

World-age milestones grant one-use upgrade materials:

| Minecraft day | Unlock |
|---|---|
| 3 | Survey Permit; unlocks the first furnace recipe |
| 7 | Permafrost Shard; Copper -> Iron furnace |
| 14 | Aurora Core; Iron -> Gold furnace |
| 21 | Stormglass; Gold -> Diamond furnace |
| 30 | Frozen Heart; Diamond -> Emerald furnace |
| 45 | Ember Heart; Emerald -> Obsidian furnace |
| 60 | Last Hearth Core; Obsidian -> Crystal furnace |
| Ender Dragon defeated | Dragonforged Core; Crystal -> Netherite furnace |

The recipe overrides remove the normal Iron Furnaces recipes for these tiers. The new
recipes require both the previous furnace and that milestone's reward, so skipping the
Create progression or the calendar unlocks blocks the intended upgrade path.

## Procedural world and climate

- Terralith replaces vanilla Overworld terrain/biome generation with a seed-driven,
  varied set of biomes and structures. Create a **new world**; do not add it to an
  existing save.
- Cold Sweat makes biome, weather, altitude, and nearby blocks matter for temperature.
- Serene Seasons changes temperatures, weather, and crop behavior as the calendar turns.
- Create provides the industrial quest line; Iron Furnaces provides actual faster
  furnace tiers. KubeJS registers the named quest materials and replaces the tier recipes.

Each world uses its own random Minecraft seed. Terralith changes the procedurally
generated terrain; the pack does not force every spawn into a snowy biome or generate a
pre-built settlement.

## Mod list

The Modrinth pack index pins Minecraft 1.20.1 / Forge and official Modrinth-hosted files
for Create, Iron Furnaces, KubeJS, Rhino, Architectury API, Cold Sweat, Serene Seasons,
GlitchCore, Terralith, Atlas Lib, The Hordes, Villager Recruits, and Villager Workers.
The pack does not redistribute mod jars; the launcher fetches the pinned files from
Modrinth.

## Install / test

Open `Frostbound-The-Last-Hearth.mrpack` with a Modrinth-compatible launcher, create a
new world with a random seed, and allow cheats or commands only if you want to inspect
advancement functions during testing. The included KubeJS scripts and datapack content
are source files under `overrides/kubejs`.

This is an early scenario prototype, not a fully balanced or one-to-one remake. The
datapack and KubeJS scripts have not yet been smoke-tested in a launched Minecraft
client; verify the starter advancement, clock speed, storm schedule, mod loading,
recipes, and milestone rewards in-game before sharing it.
