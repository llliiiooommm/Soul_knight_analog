# Авторы и лицензии ассетов

## Larchrow (6 наборов)

Автор: **Larchrow** — https://larchrow.itch.io/

Использованные наборы:
- 16x16 Characters & Monsters — https://larchrow.itch.io/larchrow-16x16-characters-monsters
- 16x16 Dungeon Tileset — страница автора на itch.io (каталог `larchrow-16x16-dungeon-tileset`)
- 16x16 Effects & Projectiles — страница автора на itch.io (каталог `larchrow-16x16-effects-projectiles`)
- Pixel Dungeon & Overworld Tileset — https://larchrow.itch.io/larchrow-pixel-tileset
- RPG Item Icons — https://larchrow.itch.io/larchrow-rpg-item-icons
- Village & Cave Expansion — https://larchrow.itch.io/larchrow-village-cave-tileset

Лицензия (дословно из `LICENSE.txt` каждого набора):

> LICENSE (Larchrow)
> Royalty-free for commercial and non-commercial use in games, apps and videos.
> Credit appreciated, not required.
> You may modify the sprites and use them in as many projects as you like.
> You may NOT resell or redistribute these assets as-is or as part of another
> asset pack, sprite pack or tileset.

Условия соблюдены: ассеты используются внутри игры (не как отдельный пак),
модификации (кропы) допустимы, атрибуция приведена здесь и в меню игры
(кнопка «Об авторах» / строка в меню). Исходные файлы наборов не изменялись.
По происхождению (README/page.md авторов): все спрайты нарисованы собственным
Python-кодом автора (numpy + Pillow), без генеративного ИИ и заимствований.

## 16x16 Micro Pixel Art Gun Pack

Файл: `assets/16x16_micro_pixel_art_gun_pack.png` (108×108).
**Лицензионный файл и README в поставке отсутствуют, автор по содержимому
файла не установлен.** Условия использования неясны — разрешения не
выдумываются. Пак предоставлен владельцем репозитория в составе задания и
используется в игре по его указанию. Перед публичным распространением игры
владелец должен подтвердить права на этот пак либо заменить оружия
(кропы изолированы в `assets/game/guns/`, замена тривиальна). Эта оговорка
также продублирована в README.md.

## Noto Sans

Файлы: `assets/fonts/NotoSans-Regular.ttf`, `NotoSans-Bold.ttf`.
Copyright The Noto Project Authors (https://github.com/notofonts/notofonts.github.io).
Лицензия: **SIL Open Font License 1.1** — свободное использование и
распространение, в т.ч. в составе программ. Копия лицензии:
https://openfontlicense.org/ (шрифт скопирован из системного пакета noto-fonts).

## Звуки

`assets/audio/*.wav` — синтезированы с нуля скриптом `tools/gen_audio.py`
(осцилляторы + шум + огибающие). Оригинальные произведения, не являются
семплами из каких-либо игр. Права: MIT (как у кода проекта).

## Код игры

MIT, Copyright (c) 2026 John — см. `LICENSE` в корне.
Игра не использует код, персонажей, названия, спрайты, музыку или иные
материалы Soul Knight; совпадает только жанровая механика.