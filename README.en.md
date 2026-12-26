# FrostBound Remake 2.0

[Русский](README.md) · **English** · [Deutsch](README.de.md) · [Українська](README.uk.md)

**Winter survival city builder · Windows x64 · Single player**

The pass opens in 60 days. Two survivors reach a clearing with 40 boards. You can light a fire right now, but that leaves too little wood for a sawmill. What will you build first?

[Download 2.0.0](https://github.com/birelka/frostbound/releases/tag/remake-2.0.0) · [What changed](docs/remake/changes.en.md) · [itch.io](https://birelka.itch.io/frostbound) · [Version 0.7.0](https://github.com/birelka/frostbound/releases/tag/v0.7.0)

![Northern capital, day 33](screenshots/remake/capital.jpg)

[Trailer · MP4 · 0:26](https://github.com/birelka/frostbound/releases/download/remake-2.0.0/FrostBound-Remake-2.0-EN-Shorts.mp4) · [Subtitles · SRT](https://raw.githubusercontent.com/birelka/frostbound/remake-2.0.0/docs/remake/shorts/FrostBound-EN.srt)

## Installation and language

For Windows 10/11 x64 with DirectX 12. Run `FrostBound-Remake-2.0.0-Setup.exe` or extract the entire `FrostBound-Remake-2.0.0-Win64.zip` and launch `frostbound.exe`. Keep the `Engine` and `frostbound_ue` folders beside it. You can play without installing Unreal Editor.

The installer is unsigned. To verify a GitHub download, run `Get-FileHash` on the downloaded file in PowerShell and compare the result with `SHA256SUMS.txt` in the release assets. If they differ, do not run the file.

Select **RU / EN / DE / UK** in the upper right of the menu or open **F1 → Language**. The game remembers your choice. Menus, the prologue, the tutorial and past journal entries switch immediately. To set a language on launch, add `-FrostLang=en` (also accepts `ru`, `de`, `uk`).

## Your first night

Choose **Tutorial**. In the text prologue, `Enter` turns the page and `←` goes back. Select **Skip prologue** to go straight to the clearing. The tutorial takes you through 18 steps in a regular settlement. A highlighted control shows what to do. Time pauses when you need to make a decision.

1. Open **Jobs** (`J`) and click `+` next to Builders. You have one free worker. Each builder adds 50% to construction speed across town. A full crew of five builds at ×3.5.
2. Press `F` and click the number of an empty plot. A sawmill costs 25 wood. Press `C` and resume time to watch your builder clear snow, raise the frame and fit the boards. With one builder, this takes 3.4 game hours instead of five.
3. In `J`, click `−` next to Builders and `+` next to Sawmill. Admit the people waiting at the gate in the morning. They bring wood and food.
4. Build a coal mine for 30 wood (`Q`) and a hunters’ lodge for 25 (`E`). Staff both buildings. Save another 30 wood to light the fire (`G`). It needs coal to keep burning.
5. In `M`, send a free patrol into the fog up to 95 m from the fire. The scout reveals a trail. Opening a route costs 20 food. A gathering trip costs 25. Read expedition reports in the journal (`N`).
6. Build a workshop for 50 wood (`T`) and assign a worker to produce steel and weapons. In `L`, build a wall segment for 20 wood and 6 steel. In `H`, upgrade the central fire for 20 wood and 15 steel. The town gets 4 °C warmer and another ring of plots opens.
7. Save your game or skip this step to keep your previous manual save. Continue with the same settlement. You can end the tutorial or turn it back on in the menu.

![Tutorial: choosing a plot for the sawmill](screenshots/remake/tutorial-en.jpg)

| ![Clearing snow in the square](screenshots/remake/builder.jpg) | ![Building a sawmill](screenshots/remake/sawmill.jpg) | ![The scout at the mine](screenshots/remake/scout.jpg) |
|---|---|---|
| Clearing snow in the square | Building a sawmill | The scout at the mine |

## Surviving five blizzards

Stock up on coal and food before each storm. Hunting yields less in a blizzard, and greenhouses need heat and coal. Keep hope up and staff an infirmary to treat the sick. You lose if hope drops to zero, discontent reaches 100% or the town loses its last resident.

Start with six plots around the fire. Insulation levels 1, 3 and 5 or camps formed by adjacent small fires unlock further rings, up to 48 plots in all. Upgrading a building type improves every building of that type.

![In the blizzard, day 9](screenshots/remake/storm.jpg)

## Controls

| Keys | Action |
|---|---|
| Left / right click | Select an object or plot / cancel selection |
| `Space`, `1` / `2` / `3` | Pause or resume, speed ×1 / ×3 / ×8 |
| `WASD`, `Z` / `X`, wheel | Move, rotate, zoom |
| `Home` / `End` | Return to the fire / see the whole town |
| `B` · `Q F E R T Y U I O` | Build · mine, sawmill, hunters’ lodge, greenhouse, workshop, infirmary, chapel, warehouse, granary |
| `J` / `K` | Assign workers / auto-assign while retaining builders |
| `G` / `H` / `L` | Light the fire / heat and insulation / development and defense |
| `M` / `N` | Expeditions / journal |
| `C` / `F3` | Follow a resident or builder / follow the scout |
| `F1` / `F2` | Language, audio and controls / browse all 50 building and fire designs |
| `Tab` / `V` / `Esc` | Collapse the panel / hide the interface / close a panel or open the menu |
| `F5` / `F9` | Write / load your manual save |

## Four scenarios

- **Wolf tracks**, day 6. Press Space and follow the scout toward the mine.
- **In the blizzard**, day 9. You have enough supplies for four fire upgrades. Check that you have hunters.
- **After the storm**, day 16. Replenish supplies in a settlement with 16 occupied plots.
- **Northern capital**, day 33. Visit 31 buildings and a central fire, all at level V.

## Saves and help

Paste `%LOCALAPPDATA%\frostbound_ue\Saved\SaveGames` into the File Explorer address bar. The installed and portable versions share this folder. It appears after your first save.

`Winter.fbt` is your manual save (`F5` / `F9`). `WinterAuto.fbt` updates at the start of each day. Choose **Load last dawn** in the menu to restore it. Loading pauses the game.

To move a town, close the game and back up your saves. Copy the **FBT1** files with their matching `.fbt.guide` files if present. Without a matching file, the town loads with tutorial prompts turned off. Saves containing builder or patrol orders require a version that supports them.

If you hear nothing, press `F1`, turn up the master and effects volumes and select **Test sound**. You should hear a bell.

If the game fails to start, check that you extracted both folders and update your graphics driver. The installers for [Microsoft Visual C++ x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) and GameInput are in `Engine\Extras\Redist\en-us`. When [reporting an issue](https://github.com/birelka/frostbound/issues), include the version, language, in-game day and steps to reproduce it.

## The original game

Version 2.0 uses Unreal Engine 5.9 for rendering and Rust for simulation. The Rust and Bevy sources at the repository root belong to the original game. For Linux or LAN co-op, see [release 0.7.0](https://github.com/birelka/frostbound/releases/tag/v0.7.0). [Original guide in Russian](README.classic.ru.md) · [Source license](LICENSE).
