#!/usr/bin/env python3
"""Derive game-ready UI textures, achievement icons and WAV sfx from local packs.

- Composites 9-slice panel / button / bar textures from free_rpg_ui_kit_base.
- Copies selected UI icons and GTORAVERSE achievement icons under short names.
- Converts selected Lo-Fi Lo-Fantasy OGG sfx to 16-bit 44.1 kHz WAV.
- Uses one CC0 magic-shot effect for ranged enemy fire instead of a melee slash.
Original pack files are never modified.
"""
import os
import shutil
import subprocess
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
A = os.path.join(ROOT, "assets")
KIT = os.path.join(A, "free_rpg_ui_kit_base", "items")
ACH = os.path.join(A, "Achievement Icon Pack", "16 x 16", "Individual Assets")
SFX = os.path.join(A, "Lo-Fi Lo-Fantasy SFX Pack", "OGG")
UI_OUT = os.path.join(A, "game", "ui")
ACH_OUT = os.path.join(A, "game", "ach")
SFX_OUT = os.path.join(A, "game", "sfx")
for d in (UI_OUT, ACH_OUT, SFX_OUT):
    os.makedirs(d, exist_ok=True)


def k(name):
    return os.path.join(KIT, name)


def compose_grid(names, out, cols=3):
    imgs = [Image.open(k(n)).convert("RGBA") for n in names]
    w, h = imgs[0].size
    rows = (len(imgs) + cols - 1) // cols
    canvas = Image.new("RGBA", (w * cols, h * rows), (0, 0, 0, 0))
    for i, im in enumerate(imgs):
        canvas.paste(im, ((i % cols) * w, (i // cols) * h), im)
    canvas.save(os.path.join(UI_OUT, out))
    print("ui", out, canvas.size)


def compose_row(names, out):
    imgs = [Image.open(k(n)).convert("RGBA") for n in names]
    h = max(i.size[1] for i in imgs)
    w = sum(i.size[0] for i in imgs)
    canvas = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    x = 0
    for im in imgs:
        canvas.paste(im, (x, 0), im)
        x += im.size[0]
    canvas.save(os.path.join(UI_OUT, out))
    print("ui", out, canvas.size)


compose_grid([
    "01_panel_navy_tl.png", "02_panel_navy_t.png", "03_panel_navy_tr.png",
    "04_panel_navy_l.png", "05_panel_navy_c.png", "06_panel_navy_r.png",
    "07_panel_navy_bl.png", "08_panel_navy_b.png", "09_panel_navy_br.png",
], "panel_navy.png")
compose_grid([
    "19_panel_wood_tl.png", "20_panel_wood_t.png", "21_panel_wood_tr.png",
    "22_panel_wood_l.png", "23_panel_wood_c.png", "24_panel_wood_r.png",
    "25_panel_wood_bl.png", "26_panel_wood_b.png", "27_panel_wood_br.png",
], "panel_wood.png")
compose_row(["38_button_l.png", "39_button_m.png", "40_button_r.png"], "button.png")
compose_row(["41_button_pressed_l.png", "42_button_pressed_m.png", "43_button_pressed_r.png"], "button_pressed.png")
compose_row(["53_bar_frame_l.png", "54_bar_frame_m.png", "55_bar_frame_r.png"], "bar_frame.png")

UI_ICONS = {
    "82_icon_pause.png": "pause.png",
    "83_icon_play.png": "play.png",
    "60_heart_full.png": "heart_full.png",
    "62_heart_empty.png": "heart_empty.png",
    "76_icon_coin.png": "coin.png",
    "93_icon_chest.png": "chest.png",
    "85_icon_bag.png": "bag.png",
    "84_icon_map.png": "map.png",
    "79_icon_gear.png": "gear.png",
    "87_icon_skull.png": "skull.png",
    "66_star_full.png": "star_full.png",
    "67_star_empty.png": "star_empty.png",
    "80_icon_sound_on.png": "sound_on.png",
    "81_icon_sound_off.png": "sound_off.png",
    "69_slot_selected.png": "slot_selected.png",
    "68_slot_normal.png": "slot_normal.png",
    "103_ui_arrow_up.png": "arrow_up.png",
    "104_ui_arrow_down.png": "arrow_down.png",
    "98_ui_check_on.png": "check_on.png",
    "97_ui_check_off.png": "check_off.png",
    "47_btn_round_x.png": "x.png",
    "49_btn_round_plus.png": "plus.png",
    "50_btn_round_minus.png": "minus.png",
    "56_bar_fill_hp.png": "bar_fill_hp.png",
    "89_icon_sword.png": "sword.png",
    "92_icon_lightning.png": "lightning.png",
}
for src, dst in UI_ICONS.items():
    shutil.copyfile(k(src), os.path.join(UI_OUT, dst))
print("ui icons", len(UI_ICONS))
ACH_ICONS = {
    "Bronze-Trophy": "trophy_bronze.png",
    "Silver-Trophy": "trophy_silver.png",
    "Gold-Trophy": "trophy_gold.png",
    "Bronze-Medal": "medal_bronze.png",
    "Silver-Medal": "medal_silver.png",
    "Gold-Medal": "medal_gold.png",
    "Bronze-Star": "star_bronze.png",
    "Silver-Star": "star_silver.png",
    "Gold-Star": "star_gold.png",
    "Bronze-Crown": "crown_bronze.png",
    "Silver-Crown": "crown_silver.png",
    "Gold-Crown": "crown_gold.png",
    "Bronze-Shield": "shield_bronze.png",
    "Silver-Shield": "shield_silver.png",
    "Gold-Shield": "shield_gold.png",
    "Bronze-Heart": "heart_bronze.png",
    "Gold-Heart": "heart_gold.png",
    "Red-Heart": "heart_red.png",
    "Bronze-Coin": "coin_bronze.png",
    "Silver-Coin": "coin_silver.png",
    "Gold-Coin": "coin_gold.png",
    "Brown-Chest": "chest_brown.png",
    "Open-Brown-Chest": "chest_open.png",
    "Gold-Chest-3_4-Opened": "chest_gold_open.png",
    "Diamond": "diamond.png",
    "Diamond-Crystal": "crystal.png",
    "Bronze-Pin": "pin_bronze.png",
    "Gold-Pin": "pin_gold.png",
    "Gift-Box-Red": "gift_red.png",
    "Gift-Box-Green-Open": "gift_green_open.png",
}
for base, dst in ACH_ICONS.items():
    src = os.path.join(ACH, f"Achievement-Pack-16x16_{base}-16x16.png")
    shutil.copyfile(src, os.path.join(ACH_OUT, dst))
print("ach icons", len(ACH_ICONS))

MC = os.path.join(SFX, "Movement & Combat")
UI = os.path.join(SFX, "UI & Interaction")
AM = os.path.join(SFX, "Ambiences & Environment")
SFX_MAP = {
    "hit": (MC, "DSGNImpt-MELEE_Hit Taken 01"),
    "hurt": (MC, "DSGNImpt-MELEE_Hit Taken 05"),
    "enemy_die": (MC, "DSGNMisc-COMBAT_Enemy Defeated 01"),
    "dash": (MC, "DSGNMisc-MELEE_Dodge Woosh"),
    "shoot_magic": (MC, "MAGSpel-MAGIC_Fireball Cast 01"),
    "explosion": (MC, "MAGSpel-MAGIC_Fireball Impact 02"),
    "boss_roar": (MC, "DSGNStngr_Combat Start 01"),
    "summon": (MC, "DSGNStngr-COMBAT_Enemy Summoned 01"),
    "door_close": (AM, "DOORDungn_Dungeon Door Closed 01"),
    "door_open": (AM, "DOORDungn_Door Unlock 01"),
    "stairs": (AM, "DOORDungn_Squeaky Prison Door 01"),
    "chest_open": (UI, "DSGNStngr-USABLE_Keys 01"),
    "coin": (UI, "DSGNStngr-USABLE_Vitality Pickup 01"),
    "heal": (UI, "DSGNStngr-USABLE_Potion Pickup 01"),
    "upgrade": (UI, "DSGNStngr_Character Recruited 01"),
    "achievement": (UI, "DSGNStngr-USABLE_Checkpoint Stinger 01"),
    "click": (UI, "UIMisc-UI_Confirm 01"),
    "cancel": (UI, "UIMisc-UI_Cancel 01"),
    "hover": (UI, "UIMisc-UI_Hover 01"),
}
for event, (folder, base) in SFX_MAP.items():
    src = os.path.join(folder, base + "_GNOMO_WLDP.ogg")
    dst = os.path.join(SFX_OUT, event + ".wav")
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-i", src,
         "-ac", "1", "-ar", "44100", "-sample_fmt", "s16", dst],
        check=True,
    )

# The old Lo-Fi mapping used a sword slash for all ranged enemy shots. Use a
# short, generic RPG magic projectile from the local CC0 collection instead.
subprocess.run(
    [
        "ffmpeg",
        "-y",
        "-loglevel",
        "error",
        "-i",
        os.path.join(
            A,
            "800-game-sound-effects",
            "07_magic_spells",
            "magic_48kHz_16bit_0.7s_07_s35.wav",
        ),
        "-ac",
        "1",
        "-ar",
        "44100",
        "-sample_fmt",
        "s16",
        os.path.join(SFX_OUT, "enemy_shoot.wav"),
    ],
    check=True,
)
print("sfx", len(SFX_MAP) + 1)
print("done")
