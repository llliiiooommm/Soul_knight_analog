# Каталог ассетов Gunpowder Crypt

Аудит выполнен рекурсивно по `assets/`. Все наборы Larchrow используют единую
32-цветную палитру (`Palette/larchrow32.*`), жёсткие пиксели (alpha 0/255),
сетку 16×16 без отступов. Исходные файлы не изменялись; производные файлы
(кропы оружий, превью) созданы в `assets/game/` и `docs/asset_previews/`.

## Наборы

| Путь | Назначение | Ключевые файлы / размеры | Формат | Лицензия | Использование в игре |
|---|---|---|---|---|---|
| `assets/larchrow-16x16-characters-monsters/` | 8 героев/NPC + 10 монстров, анимации | `Spritesheet/per_character/<name>_16x16.png` — лист на персонажа: 4 колонки 16×16 (64 px ширина), 1 строка = 1 анимация; `animation_index.json` — точные rect'ы кадров, fps, loop | PNG RGBA | Larchrow royalty-free (`LICENSE.txt`) | Игрок (knight), враги (slime, bat, goblin, skeleton, ghost, mushroom, rat, wolf, spider, golem), боссы (увеличенные golem/spider/skeleton). Кадры берутся из JSON, не «на глаз» |
| `assets/larchrow-16x16-dungeon-tileset/` | 309 тайлов подземелья | `Tilesheets/larchrow_dungeon_16x16.png` 256×368 (16 col × 23 row); `tile_index.csv/json` — id/name/col/row/solid/animation | PNG RGBA | Larchrow royalty-free | Биомы «Катакомбы» и «Крипта»: полы, стены (cap-автотайлы + фасады), двери, сундуки, шипы, факелы, колонны, гробы, лестница-портал |
| `assets/larchrow-village-cave-tileset/` | 170 тайлов деревни/пещер | `Tilesheets/larchrow_village_cave_16x16.png` 256×176 (16×11); `tile_index.csv` | PNG RGBA | Larchrow royalty-free | Биом «Пещеры»: cave_floor_0..3, cave_wall_00..15 (Wang-углы), сталагмиты, кристаллы, руда, грибы |
| `assets/larchrow-16x16-effects-projectiles/` | 31 эффект/снаряд | `Spritesheet/per_effect/<name>_16x16.png` (128×16 = 8 кадров; slash 128×64; explosion_large/level_up 32×32); `animation_index.json` | PNG RGBA | Larchrow royalty-free | Снаряды (fireball, magic_bolt, energy_orb, rock, throwing_knife, ice_shard), вспышки (hit_spark), взрывы (explosion_small/medium), смерть (smoke_puff), телепорт, лечение, подбор (pickup_sparkle, coin_glint), рывок (dust_step) |
| `assets/larchrow-rpg-item-icons/` | 240 иконок 16×16 | `Spritesheet/larchrow_rpg_icons_16x16.png` 256×320 (16×20); `icon_index.csv` — id/name/x/y | PNG RGBA | Larchrow royalty-free | HUD и улучшения: coin_gold, potion_flask_red, boots_winged, ring_gold_ruby, dice, cape_red, arrow, shield_kite_star, amulet_ruby, coin_bag, bomb, staff_sapphire (оружие «Посох гроз»), gem_* |
| `assets/larchrow-pixel-tileset/` | 149 тайлов overworld | `Tilesheets/larchrow_tileset_16x16.png` 256×160 | PNG RGBA | Larchrow royalty-free | Резервный набор; в текущей версии не используется в геймплее (3 биома покрыты dungeon + village/cave). Задокументирован для полноты аудита |
| `assets/16x16_micro_pixel_art_gun_pack.png` | Пак оружий, нерегулярная упаковка | 108×108 RGBA, 33 спрайта | PNG RGBA | **Лицензионный файл не найден** — см. ASSET_CREDITS.md | Оружие игрока и иконки: кропы `assets/game/guns/gun_NN.png` (границы найдены по connected components, манифест `gun_manifest.csv`), сердце gun_00 для HP |

## Производные и добавленные ассеты

| Путь | Происхождение | Использование |
|---|---|---|
| `assets/game/guns/gun_00..32.png` | Кропы пака оружий (`tools/crop_guns.py`, исходник не изменён) | gun_07 пистолет, gun_16 ПП, gun_20 дробовик, gun_14 винтовка, gun_28 гранатомёт, gun_00 сердце; остальные — резерв |
| `assets/audio/*.wav` | 23 оригинальных процедурных эффекта (`tools/gen_audio.py`, синтез с нуля: sine/square/noise + огибающие, 22050 Hz 16-bit mono) | Выстрелы, попадания, взрыв, подбор, двери, сундук, UI, босс, победа/поражение |
| `assets/fonts/NotoSans-Regular.ttf`, `NotoSans-Bold.ttf` | Системный шрифт Noto Sans (SIL OFL 1.1), скопирован из `/usr/share/fonts/noto/` | Кириллический UI-текст (встроенный шрифт Bevy кириллицу не поддерживает) |
| `docs/asset_previews/guns_labelled.png` | Контактный лист оружий с номерами (4×) | Визуальная проверка кропов |

## Карты кадров (ключевое)

- **Персонажи**: `animation_index.json` → `characters[].animations[]`:
  `row` (строка листа), `frame_rects` (пиксельные rect'ы), `frames`, `fps`, `loop`.
  Индекс атласа = `row * 4 + column`. Герои: idle/walk × 4 направления (2/4 кадра).
  Монстры: idle/move (+направления у skeleton/goblin/ghost/rat/wolf), `hit` (1 кадр
  белой вспышки), `death` (4 кадра, проигрывается один раз). Right = зеркало left.
- **Эффекты**: `animation_index.json` → `effects[].animations[]` (`fly_right`,
  `burst`, `explode`, `puff`, `out`/`in` у teleport и т.д.), fps/loop указаны.
- **Тайлы**: `tile_index.csv` (id, name, column, row[, solid, animation]).
  Атласный индекс = `row * 16 + column`. Анимации: spikes 208–211, wall_torch
  228–230, brazier 231–233, brazier_ghost 234–236, chest_wood 243 / open 244,
  chest_gold 247 / open 248, boss_door 60,61,76,77, bars_door 287 / open 289,
  stairs_down 316. Wang-углы cap-тайлов: TL=1, TR=2, BL=4, BR=8 (бит = стена).
- **Иконки**: `icon_index.csv` (x, y в пикселях) → индекс = `(y/16)*16 + x/16`.
- **Оружия**: `assets/game/guns/gun_manifest.csv` (src_x, src_y, w, h).

Загрузка в коде: `src/assets.rs` парсит JSON/CSV индексы при старте и строит
`TextureAtlasLayout` — номера кадров нигде не выдумываются вручную.