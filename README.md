# Gunpowder Crypt («Пороховая крипта»)

2D top-down action roguelite / dungeon shooter на **Rust + Bevy**, вдохновлённый
жанровым циклом Soul Knight (без использования её защищённых материалов).
Процедурные подземелья, 15 этажей, боссы, достижения, миникарта, пауза, сохранения.

A 2D top-down action roguelite / dungeon shooter in **Rust + Bevy**, inspired by
Soul Knight's genre loop (no protected Soul Knight material is used).
Procedural dungeons, 15 floors, bosses, achievements, minimap, pause, saves.

![menu](docs/screenshots/menu.png)
![gameplay](docs/screenshots/gameplay_start.png)

---

## RU — Русский

### Возможности
- **15 проходимых этажей** кампании с постепенной сложностью; боссы-вехи на 5/10/15 этажах;
  финальный экран победы после 15-го.
- **3 биома**, чередующихся по этажам: Катакомбы (dungeon), Пещеры (village/cave),
  Крипта (crypt/castle). Разный состав врагов, ловушек и декора.
- **Процедурная генерация**: 8–10 связных комнат на этаж, seed воспроизводим,
  BFS-проверка связности и достижимости босса, fallback-планировка.
- **Миникарта** в левом верхнем углу: весь этаж (комнаты/коридоры/двери), маркер
  игрока, подсветка текущей комнаты, посещённые/непосещённые комнаты; сворачивается
  клавишей `M` или кнопкой; обновляется при смене этажа.
- **Бой**: 8 видов оружия (пистолет, ПП, дробовик, винтовка, гранатомёт, магический
  посох, рельса, плазма), снаряды с hit-once/пробитием/AoE, криты, отбрасывание.
  Удерживаемое оружие отображается на 15% меньше (масштаб 0.85).
- **Враги**: 10 типов с разным ИИ + 3 босса с фазами и призывом миньонов.
- **Игрок**: WASD, прицел мышью, ЛКМ огонь, рывок Space (i-frames), 2 слота оружия.
- **Пауза**: кнопка в HUD и `Esc`; полная остановка симуляции; меню паузы —
  Продолжить / Настройки / В главное меню (с подтверждением и сохранением забега).
- **Достижения**: 16 штук с иконками GTORAVERSE, прогрессом, тостами и звуком;
  экран «Достижения» и панель «Недавно получено» в главном меню; сохраняются.
- **Прогрессия**: монеты, сундуки, сердца, 10 улучшений забега (выбор 1 из 3),
  3 постоянных улучшения за монеты банка.
- **Камера**: плавно следует за игроком, слегка приподнята (персонаж ниже центра),
  pixel-perfect (nearest, целочисленный зум); zoom не меняется смещением.
- **Сохранения**: XDG, версия 2 с миграцией v1, устойчивость к повреждениям.
- **Звук**: пак Lo-Fi Lo-Fantasy (CC0) + оригинальный синтез; троттлинг повторов.
- **Шрифт**: Public Pixel Font (CC0) с полной кириллицей включая Ё/ё.
- **UI**: Free RPG UI Kit (chunkcraft) — панели, кнопки, бары, иконки.

### Управление
| Действие | Клавиша |
|---|---|
| Движение | WASD |
| Прицел / Огонь | Мышь / ЛКМ |
| Рывок | Space |
| Взаимодействие | E |
| Смена оружия | Q / колесо |
| Пауза | Esc или кнопка «II» |
| Миникарта свернуть | M |
| Подтверждение в меню | Enter / ЛКМ |
| Скриншот | F12 |

### Запуск одной командой
```bash
./Copy_soul_knight
```
Launcher сам соберёт release при отсутствии/устаревании бинарника и запустит игру
из любой директории. Аргументы передаются игре (`--seed N`, `--auto`, `--floor N`,
`--quit-after S`).

### Сборка и проверки
```bash
cargo build --release
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

### Сохранения
`$XDG_DATA_HOME/gunpowder_crypt/save.json` (или `~/.local/share/gunpowder_crypt/`).
Формат версии 2; старые v1 мигрируют без потери прогресса.

### Структура
`src/` (game/, ui/, achievements, save, run, assets, anim, audio, config, states),
`assets/` (паки + производные `game/ui`, `game/ach`, `game/sfx`, `game/guns`),
`tools/` (генерация производных ассетов), `docs/screenshots/`.

---

## EN — English

### Features
- **15 playable campaign floors** with gradual difficulty; milestone bosses on
  floors 5 / 10 / 15; victory screen after floor 15.
- **3 biomes** cycling per floor: Catacombs (dungeon), Caves (village/cave),
  Crypt (crypt/castle), each with distinct enemies, traps and decor.
- **Procedural generation**: 8–10 connected rooms per floor, reproducible seed,
  BFS connectivity / boss-reachability validation, fallback layout.
- **Minimap** (top-left): whole floor (rooms / corridors / doors), player marker,
  current-room highlight, visited vs unvisited rooms; collapse with `M` or button;
  refreshes on floor change.
- **Combat**: 8 weapons (pistol, SMG, shotgun, rifle, launcher, magic staff,
  railgun, plasma); projectiles with hit-once / pierce / AoE, crits, knockback.
  Held weapons render 15% smaller (scale 0.85).
- **Enemies**: 10 AI types + 3 bosses with phases and minion summons.
- **Player**: WASD, mouse aim, LMB fire, Space dash (i-frames), 2 weapon slots.
- **Pause**: HUD button and `Esc`; full simulation stop; pause menu offers
  Resume / Settings / Main menu (with confirmation + run snapshot).
- **Achievements**: 16 with GTORAVERSE icons, progress, toasts and sound;
  Achievements screen and "Recent" panel in the main menu; persisted.
- **Progression**: coins, chests, hearts, 10 run upgrades (pick 1 of 3),
  3 permanent upgrades bought with banked coins.
- **Camera**: smooth follow, slightly raised framing (player below centre),
  pixel-perfect (nearest, integer zoom); the offset does not change zoom.
- **Saves**: XDG, version 2 with v1 migration, corruption-safe.
- **Audio**: Lo-Fi Lo-Fantasy pack (CC0) + original synthesis; repeat throttling.
- **Font**: Public Pixel Font (CC0) with full Cyrillic incl. Ё/ё.
- **UI**: Free RPG UI Kit (chunkcraft) panels, buttons, bars, icons.

### Controls
| Action | Key |
|---|---|
| Move | WASD |
| Aim / Fire | Mouse / LMB |
| Dash | Space |
| Interact | E |
| Swap weapon | Q / wheel |
| Pause | Esc or "II" button |
| Toggle minimap | M |
| Confirm in menus | Enter / LMB |
| Screenshot | F12 |

### One-command launch
```bash
./Copy_soul_knight
```
The launcher builds release if the binary is missing/stale and runs the game from
any directory; CLI args are forwarded (`--seed N`, `--auto`, `--floor N`,
`--quit-after S`).

### Build & checks
```bash
cargo build --release
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

### Saves
`$XDG_DATA_HOME/gunpowder_crypt/save.json` (fallback `~/.local/share/gunpowder_crypt/`).
Version 2; old v1 saves migrate without losing progress.

### Requirements
Linux x86_64, Rust stable (tested 1.100), Bevy 0.16 system deps
(alsa-lib, libudev, Vulkan drivers). On Arch/Garuda these are usually present.

---

## Assets & Credits / Ассеты и благодарности

Использованные локальные наборы и их авторы. / Local packs actually used and their authors.

| # | Автор / Author | Набор / Pack | Ссылка / Link | Использование / Used for | Лицензия / License |
|---|---|---|---|---|---|
| 1 | Larchrow | 16x16 Dungeon Tileset | https://larchrow.itch.io/larchrow-16x16-dungeon-tileset | тайлы катакомб/крипты, двери, сундуки, шипы | Larchrow royalty-free (credit appreciated) |
| 2 | Larchrow | 16x16 Characters & Monsters | https://larchrow.itch.io/larchrow-16x16-characters-monsters | игрок, враги, боссы | Larchrow royalty-free |
| 3 | Larchrow | 16x16 Effects & Projectiles | https://larchrow.itch.io/larchrow-16x16-effects-projectiles | снаряды, вспышки, взрывы, дым | Larchrow royalty-free |
| 4 | Larchrow | Pixel Dungeon & Overworld Tileset | https://larchrow.itch.io/larchrow-pixel-tileset | резервный набор (аудит выполнен) | Larchrow royalty-free |
| 5 | Larchrow | RPG Item Icons | https://larchrow.itch.io/larchrow-rpg-item-icons | иконки улучшений/предметов | Larchrow royalty-free |
| 6 | Larchrow | Village & Cave Tileset | https://larchrow.itch.io/larchrow-village-cave-tileset | биом пещер | Larchrow royalty-free |
| 7 | Aystar Games | 16x16 Micro Pixel Art Guns | https://aystargames.itch.io/16x16-micro-pixel-art-gun-pack | спрайты оружия (кропы) | **License not verified / Лицензия не проверена** (файл лицензии в поставке отсутствует) |
| 8 | GTORAVERSE | Achievement Icon Pack Pixel | https://gtoraverse.itch.io/achievement-icon-pack-pixel | иконки достижений | по локальным файлам; условия не подтверждены → **License not verified** |
| 9 | Ognomo (Chris Lucas) | Lo-Fi Lo-Fantasy SFX Pack | https://ognomo.itch.io/lo-fi-fantasy-sfx-pack | боевые/UI/дверные звуки | CC0 1.0 (подтверждено README пака) |
| 10 | Chunkcraft | Free RPG UI Kit | https://chunkcraft.itch.io/free-rpg-ui-kit | панели, кнопки, бары, иконки HUD | chunkcraft license (commercial ok, credit appreciated; подтверждено LICENSE.txt) |
| 11 | GGBot | Public Pixel Font | https://ggbot.itch.io/public-pixel-font | весь UI-шрифт (кириллица) | CC0 1.0 (подтверждено License.txt) |
| 12 | GG Studio | Torchward Props | https://ggstudioassets.itch.io/torchward-props | **не найден локально / not present locally — не интегрирован** | — |
| 13 | Mira Forge | Free Pixel Spell Effects | https://miraforge.itch.io/free-pixel-spell-effects | **не найден локально / not present locally — не интегрирован** | — |

Дополнительно / additionally: звуки выстрелов/победы/поражения — оригинальный
процедурный синтез (`tools/gen_audio.py`, MIT); шрифт Noto Sans (OFL) оставлен в
`assets/fonts/` как резервный, в UI не используется.

Благодарности / Thanks: Larchrow, Aystar Games, GTORAVERSE, Ognomo, Chunkcraft, GGBot.
Код игры / game code: MIT (см. `LICENSE`).

Примечание / note: наборы 7 и 8 распространяются без файла лицензии в поставке;
их условия не подтверждены и не выдуманы. Перед публичным распространением
подтвердите права или замените соответствующие ассеты.

## Обновление: Лавка, герои и порох

**Запуск:** установить Rust (https://rustup.rs), затем в папке проекта `cargo run --release`.

**Управление:** способность героя — правая кнопка мыши или F.

- **Лавка** (кнопка в меню): усиления, 4 героя, 2 питомца и оружие на следующую новую игру. Всё за монеты из банка.
- **Герои:** Рыцарь (щит), Разбойник (веер ножей), Маг (заморозка), Лучник (молнии).
- **Торговец** в стартовой комнате со 2-го этажа: лечение, оружие, усиление за монеты забега.
- **Красные бочки** взрываются от выстрела и запускают цепную реакцию.
- **5 новых оружий** и **4 эффекта пуль:** рикошет, поджог, заморозка, цепная молния.
- **Сложность:** враги бьют на +1 сильнее с 6-го этажа и ещё на +1 с 11-го.

**Для раздачи игры:** положите папку `assets` рядом с готовым исполняемым файлом из `target/release`.

**Баланс** меняется в `src/game/heroes.rs` (герои, питомцы, цены) и `src/game/weapons.rs`.
