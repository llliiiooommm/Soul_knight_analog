# Gunpowder Crypt («Пороховая крипта»)

2D top-down action roguelite на Rust и Bevy. Кампания состоит из 15 этажей,
пяти актов и четырёх биомов. Игра включает процедурные подземелья, оружие,
героев, деревню-хаб, задания, питомцев, реликвии и сохранения.

## Актуальное описание

- **Кампания:** 15 этажей, по три этажа в каждом из пяти актов; финал акта — босс.
- **Биомы:** Катакомбы, Лес, Крипта и Пещеры.
- **Бой:** 14 видов оружия, 19 обычных типов врагов, пять боссов с отдельными
  наборами атак и второй фазой.
- **Развитие:** 15 улучшений забега, три постоянных улучшения, четыре героя,
  питомцы, восемь реликвий и три уровня сложности.
- **Мир:** процедурные этажи, деревня, лавка, задания, бестиарий, история,
  ежедневный забег и мини-игра с вагонеткой.
- **Достижения:** 28 достижений с сохраняемым прогрессом и уведомлениями.
- **Продолжение:** сохраняется контрольная точка этажа: состояние героя,
  улучшения, реликвии, открытые сундуки, освобождённые пленники, очищенные
  комнаты и позиция. Открытие сундука, покупка в лавке, использование алтаря
  и разрушение тайника сразу записываются в контрольную точку; выход в меню и
  штатное закрытие окна также сохраняют её. Боевая сцена целиком не
  сериализуется: враги в
  незаконченных комнатах появляются снова.
- **Сохранения:** `$XDG_DATA_HOME/gunpowder_crypt/save.json` либо
  `~/.local/share/gunpowder_crypt/save.json`; поддерживается миграция v1 → v2.
  Повреждённый или нечитаемый файл копируется в `save.json.bak`, если ОС
  разрешает чтение исходника и запись резервной копии.

## Управление

| Действие | Управление |
|---|---|
| Движение | WASD или стрелки |
| Прицел и огонь | мышь и левая кнопка мыши |
| Способность героя | F или правая кнопка мыши |
| Рывок | Space |
| Действие | E |
| Смена оружия | Q или колесо мыши |
| Пауза / назад | Esc |
| Миникарта | M |
| Скриншот | F12 |

## Запуск и разработка

Запуск из каталога проекта:

```bash
cargo run --release
```

Или через `./Copy_soul_knight`: launcher собирает release, если бинарник
отсутствует или устарел, и передаёт игре аргументы.

```text
--seed N        задать seed нового забега
--floor N       начать тестовый забег с этажа 1..15
--auto          автоматически начать новый забег
--quit-after S  завершить процесс через S секунд реального времени
```

Пример: `./Copy_soul_knight --auto --seed 42 --floor 15 --quit-after 10`.
Некорректный `--floor` игнорируется с предупреждением.

Проверки проекта:

```bash
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

F12 сохраняет снимок в пользовательский каталог данных игры, подпапку
`screenshots/`.

## Runtime-ресурсы и лицензии

`python3 tools/package_runtime_assets.py` собирает отдельный минимальный
каталог `release/assets/` с ресурсами, которые загружает игра. Рядом создаётся
`release/ASSET-LICENSE-STATUS.md`. Архивы, превью и исходные материалы паков,
не нужные runtime, в этот каталог не копируются.

У Larchrow, Public Pixel Font и Free RPG UI Kit в проекте есть сопроводительные
лицензионные файлы. Условия распространения исходного набора оружия Aystar
Games и иконок достижений GTORAVERSE в проекте не подтверждены. Их кропы нужны
текущему runtime; README и release note не заявляют, что эти ресурсы очищены
для распространения. Перед публичным релизом подтвердите права или замените
эти две группы. Остальные сторонние наборы и их лицензии перечислены в
`assets/` рядом с файлами паков.

Код проекта распространяется по MIT (см. [LICENSE](LICENSE)).

## История обновлений

- Добавлены четыре биома, процедурная генерация этажей и пять боссов.
- Добавлены деревня, лавка, задания, бестиарий, пленники, реликвии и сделки.
- Добавлены питомцы, скины, ежедневные забеги и шахта с вагонеткой.
- Добавлены 28 достижений, история забегов, настройки и контрольная точка
  продолжения.

---

## English

Gunpowder Crypt is a 2D top-down action roguelite built with Rust and Bevy.
Its campaign has 15 floors across five acts and four biomes.

- **Campaign:** 15 floors; each act ends with a boss.
- **Biomes:** Catacombs, Forest, Crypt and Caves.
- **Combat:** 14 weapons, 19 regular enemy types and five multi-phase bosses.
- **Progression:** 15 run upgrades, three permanent upgrades, four heroes,
  pets, eight relics and three difficulty levels.
- **World:** procedural floors, a village hub, shop, quests, bestiary, run
  history, daily runs and a mine-cart mini-game.
- **Achievements:** 28 persistent achievements with progress notifications.
- **Continue:** saves a floor checkpoint with player state and position,
  upgrades, relics, opened chests, rescued prisoners and cleared rooms. The
  combat scene is not serialized; enemies in unfinished rooms respawn.

### Controls

| Action | Controls |
|---|---|
| Move | WASD or arrow keys |
| Aim and fire | Mouse and left mouse button |
| Hero ability | F or right mouse button |
| Dash | Space |
| Interact | E |
| Switch weapon | Q or mouse wheel |
| Pause / back | Esc |
| Minimap | M |
| Screenshot | F12 |

### Launch

```bash
cargo run --release
./Copy_soul_knight --auto --seed 42 --floor 15 --quit-after 10
```

`--floor` accepts 1 through 15. F12 writes screenshots to the game's user data
directory under `screenshots/`. Use the four Cargo commands listed above to
format, check, test and lint the project.

### Runtime assets

Run `python3 tools/package_runtime_assets.py` to prepare `release/assets/` with
the files used by the runtime loader. The generated
`release/ASSET-LICENSE-STATUS.md` records that redistribution terms for the
Aystar Games weapon source and GTORAVERSE achievement icon source have not
been verified. Their runtime crops are included because the current game uses
them; this is not a clearance claim. Confirm rights or replace them before
public distribution. Supplied license files for the other included packs are
copied beside their runtime files.

See [LICENSE](LICENSE) for the project's MIT license.
