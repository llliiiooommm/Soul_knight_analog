# Gunpowder Crypt

**Gunpowder Crypt** is a top-down action roguelite dungeon shooter built with
Rust and Bevy. It has a 15-floor campaign, procedural rooms, bosses, four heroes,
weapon progression, achievements, a minimap and persistent runs.

![Main menu](docs/screenshots/menu.png)
![Gameplay](docs/screenshots/gameplay_start.png)

## Features

- 15 floors in five acts, with a boss at the end of each act.
- Three dungeon biomes, connected procedural rooms and a floor minimap.
- 14 weapons, 19 enemy types, five bosses, traps, chests and upgrades.
- Four playable heroes, dash invulnerability, two weapon slots and mouse aiming.
- Dash and heavy attacks show a brief warning before they become dangerous; mimics reveal themselves before dealing contact damage.
- Pixel-art sprites and frame metadata from the local Larchrow packs; nearest-neighbor sampling.
- Menu, town/shop, dungeon, combat and boss music; dungeon ambience; separate saved volume controls for master, music, SFX, ambience and UI.
- Save data in the XDG data directory. Existing save files remain readable; new audio fields get defaults.

## Controls

| Action | Key |
|---|---|
| Move | WASD |
| Aim / fire | Mouse / left button |
| Hero ability | F or right mouse button |
| Dash | Space |
| Interact | E |
| Swap weapon | Q / mouse wheel |
| Pause | Esc or the HUD button |
| Toggle minimap | M |
| Confirm menu choice | Enter / left button |
| Save screenshot | F12 |

## Run from the repository

```bash
./Copy_soul_knight
```

The launcher builds the release executable if needed and works from any current
directory. It forwards game arguments such as `--seed N`, `--auto`, `--floor N`
and `--quit-after S`.

## Build and verify

Requirements: Linux x86_64, Rust stable, ALSA development libraries and working
graphics drivers. Bevy 0.16 uses the `wav` and `vorbis` audio decoders.

```bash
cargo build --release
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

Create a curated Linux folder with the executable and only the runtime assets:

```bash
python3 tools/package_linux.py
```

The package script keeps the full downloaded packs out of the bundle, includes
only files loaded at runtime, and writes license notices beside the executable.
The launcher inside the package resolves the sibling `assets/` directory, so it
does not depend on the caller’s working directory.

## Saves and settings

Saves live at `$XDG_DATA_HOME/gunpowder_crypt/save.json`, falling back to
`~/.local/share/gunpowder_crypt/save.json`. Audio sliders save immediately.
Save schema version 2 already supplied defaults for new settings fields, so no
version bump or save deletion is required.

## Assets and credits

The runtime uses Larchrow’s character, dungeon, cave, effects and icon packs;
AystarGames’ CC0 weapon sheet; GTORAVERSE achievement icons; the chunkcraft UI
kit; GGBot’s Public Pixel Font; Chris Lucas / oGnomo’s CC0 fantasy SFX; cattus’
royalty-free music; and CC0 projectile and dungeon ambience effects. See
[`docs/ASSET_INVENTORY.md`](docs/ASSET_INVENTORY.md),
[`assets/ASSET_CATALOG.md`](assets/ASSET_CATALOG.md), and
[`docs/THIRD_PARTY_ASSETS.md`](docs/THIRD_PARTY_ASSETS.md) for the actual files,
licenses, credit text and release scope. Original source packs are not modified.

Game code is MIT licensed; see [`LICENSE`](LICENSE).

---

# Gunpowder Crypt (Русский)

Top-down roguelite-шутер на Rust и Bevy: процедурные подземелья, 15 этажей,
боссы, четыре героя, оружие, достижения и сохранение забега.

## Возможности

- Пять актов по три этажа, босс в конце каждого акта.
- Три биома, связные процедурные комнаты и миникарта.
- 14 видов оружия, 19 типов врагов, пять боссов, ловушки, сундуки и улучшения.
- Четыре героя, рывок с неуязвимостью, два слота оружия и прицел мышью.
- Рывковые и тяжёлые атаки получают короткий телеграф; мимик раскрывается до контактного урона.
- Пиксельная графика с ближайшей фильтрацией и анимациями из метаданных Larchrow.
- Музыка меню, лавки, подземелья, боя и босса, фон подземелья, отдельные сохранённые ползунки громкости и телеграфы рывковых атак.

## Запуск

```bash
./Copy_soul_knight
```

Запускатель сам собирает release-бинарник при необходимости и принимает
аргументы `--seed N`, `--auto`, `--floor N`, `--quit-after S`.

## Сборка и проверки

Нужны Linux x86_64, стабильный Rust, ALSA development libraries и графический
драйвер. Для звука Bevy использует декодеры WAV и Vorbis.

```bash
cargo build --release
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
python3 tools/package_linux.py
```

Подготовленный каталог Linux содержит исполняемый файл, только используемые
ресурсы и заметки о лицензиях. Он запускается из любой директории через
собственный `run.sh`.

## Управление

| Действие | Клавиша |
|---|---|
| Движение | WASD |
| Прицел / огонь | Мышь / ЛКМ |
| Умение героя | F или ПКМ |
| Рывок | Space |
| Взаимодействие | E |
| Смена оружия | Q / колесо мыши |
| Пауза | Esc или кнопка HUD |
| Миникарта | M |
| Подтверждение | Enter / ЛКМ |
| Скриншот | F12 |

## Сохранения и ассеты

Сохранение находится в `$XDG_DATA_HOME/gunpowder_crypt/save.json` или
`~/.local/share/gunpowder_crypt/save.json`. Новые звуковые настройки имеют
значения по умолчанию и совместимы с существующими сохранениями версии 2.

Использованные файлы, авторы, лицензии и ограничения распространения описаны в
[`docs/ASSET_INVENTORY.md`](docs/ASSET_INVENTORY.md),
[`assets/ASSET_CATALOG.md`](assets/ASSET_CATALOG.md) и
[`docs/THIRD_PARTY_ASSETS.md`](docs/THIRD_PARTY_ASSETS.md). Исходные ассет-паки
остаются без изменений. Код игры распространяется под MIT (`LICENSE`).
