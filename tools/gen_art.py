"""Builds enemy and boss sheets (palette swaps + details) and the lighting
textures. Run from the project root: python3 tools/gen_art.py"""
import os
from PIL import Image
import numpy as np

A = "assets/"
PER = A + "larchrow-16x16-characters-monsters/Spritesheet/per_character/"
OUT = A + "game/chars/"
FX = A + "game/fx/"
OUTLINE = (18, 14, 26)


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


SKIN = {rgb(h) for h in ("ecd69e", "d4b67a", "b88856")}
DARK = {rgb("120e1a"), rgb("2a2436")}


def recolor(base, swap, eyes=None):
    im = Image.open(PER + base + "_16x16.png").convert("RGBA")
    px = im.load()
    w, h = im.size
    src = im.copy().load()
    swap = {rgb(k): rgb(v) for k, v in swap.items()}
    for y in range(h):
        for x in range(w):
            r, g, b, a = src[x, y]
            if a == 0:
                continue
            c = (r, g, b)
            if eyes and c in DARK and (y % 16) not in (0, 15):
                skin = 0
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < w and 0 <= ny < h and src[nx, ny][:3] in SKIN:
                        skin += 1
                if skin >= 2:
                    px[x, y] = rgb(eyes) + (255,)
                    continue
            if c in swap:
                px[x, y] = swap[c] + (a,)
    return im


def frames(im):
    for fy in range(im.height // 16):
        for fx in range(im.width // 16):
            box = (fx * 16, fy * 16, fx * 16 + 16, fy * 16 + 16)
            f = im.crop(box)
            if f.getbbox():
                yield box, f


def stamp(im, art, pal, dy=0, anchor="top"):
    """paint a small ASCII sprite onto every frame, centred on the head"""
    out = im.copy()
    for (bx, by, _, _), f in frames(im):
        alpha = np.array(f)[:, :, 3] > 0
        rows = np.where(alpha.any(axis=1))[0]
        top = rows[0]
        head = np.where(alpha[top:top + 4].any(axis=0))[0]
        cx = int(round(head.mean()))
        h, w = len(art), len(art[0])
        oy = max(0, top - h + 1 + dy) if anchor == "top" else top + dy
        ox = min(16 - w, max(0, cx - w // 2))
        for j, line in enumerate(art):
            for i, ch in enumerate(line):
                if ch != ".":
                    out.putpixel((bx + ox + i, by + oy + j), rgb(pal[ch]) + (255,))
    return out


CROWN = ["o.o.o", "oYoYo", "oYYYo", "ooooo"]
BIG_CROWN = ["o..o..o", "oYooYYo", "oYYRYYo", "ooooooo"]
HALO = ["yyyy"]
HORNS = ["o....o", "oh..ho", ".h..h."]
FLAME = [".y.", "yry", "rrr"]
FUSE = [".y", "w.", "rr", "rr"]
PAL = {"o": "120e1a", "Y": "fce062", "R": "e24228", "y": "fce062", "h": "ccccc8",
       "r": "e24228", "w": "ffffff"}


def chars():
    os.makedirs(OUT, exist_ok=True)
    made = {}
    pyro = recolor("mage", {"78528c": "a3262e", "542e64": "5c1420", "306cb2": "3a1c22",
                            "1e4486": "241016", "5ca0d8": "ff9a30", "fce062": "ffb13c",
                            "c47432": "b5481f"}, eyes="ffe25a")
    made["pyro"] = pyro
    assassin = recolor("rogue", {"464256": "2c1b47", "506076": "4b2a6e", "6a687a": "7a4aa6",
                                 "8c2430": "c2388f", "68422a": "2a2436", "422a20": "1a1424"},
                       eyes="ff5ad8")
    made["assassin"] = assassin
    necro = recolor("elder", {"306cb2": "24563a", "1e4486": "143322", "5ca0d8": "86e04a",
                              "ecd69e": "d9dccb", "d4b67a": "b5bba8", "9696a2": "6c7a6a",
                              "92623c": "3a2e40", "68422a": "2a2030", "b88856": "8a9080"},
                    eyes="8dff4f")
    made["necro"] = stamp(necro, HORNS, PAL, dy=1)
    sniper = recolor("archer", {"448238": "7b2230", "2a5c32": "4e141f", "6ea842": "b8434a",
                                "68422a": "34303c", "422a20": "221f2a", "92623c": "55505e"},
                     eyes="ff4040")
    made["sniper"] = sniper
    priest = recolor("villager", {"68422a": "e8e0c8", "422a20": "b9ae92", "92623c": "c99a3a",
                                  "5ca0d8": "fce062", "306cb2": "c99a3a", "b2deee": "ffffff"})
    made["priest"] = stamp(priest, HALO, PAL, dy=-2)
    bomber = recolor("rat", {"9696a2": "6b4f4a", "6a687a": "463230", "ffffff": "d8b09a",
                             "ccccc8": "a8826c", "464256": "2a1c1c", "e676a0": "ff7a30"})
    made["bomber"] = stamp(bomber, FUSE, PAL, dy=1, anchor="body")
    made["dark_slime"] = recolor("slime", {"448238": "6a3f8f", "2a5c32": "432660",
                                           "6ea842": "9a62c4", "a8ce5c": "c99ae8"})
    # bosses get their own look and regalia
    made["b_golem"] = recolor("golem", {"448238": "3fd8d0", "6ea842": "a8fff0", "2a5c32": "1f8a8a"})
    queen = recolor("spider", {"78528c": "8a1f4a", "542e64": "571233", "fce062": "8dff4f",
                               "e24228": "8dff4f"})
    made["b_queen"] = stamp(queen, CROWN, PAL, dy=1)
    king = recolor("skeleton", {"9696a2": "8d86a8", "8c2430": "542e64", "68422a": "2a2436"})
    made["b_king"] = stamp(king, BIG_CROWN, PAL, dy=1)
    made["b_wolf"] = recolor("wolf", {"9696a2": "4a3440", "ccccc8": "8a6468", "6a687a": "2e1e28",
                                      "ffffff": "c8a8a0", "fce062": "ff3a2a", "464256": "22141c"})
    arch = recolor("mage", {"78528c": "3a2a7a", "542e64": "23184f", "306cb2": "8c2430",
                            "1e4486": "561420", "5ca0d8": "ffcf40"}, eyes="ff8a20")
    made["b_arch"] = stamp(arch, FLAME, PAL, dy=-1)
    for name, im in made.items():
        im.save(OUT + name + ".png")
    return made


def lighting():
    os.makedirs(FX, exist_ok=True)

    def grad(w, h, fn):
        a = np.zeros((h, w, 4), np.uint8)
        for y in range(h):
            for x in range(w):
                r, g, b, al = fn(x, y)
                a[y, x] = (r, g, b, int(max(0, min(255, al))))
        return Image.fromarray(a)

    grad(16, 16, lambda x, y: (8, 4, 14, 170 * max(0, 1 - y / 11) ** 1.4)).save(FX + "shadow_n.png")
    grad(16, 16, lambda x, y: (8, 4, 14, 130 * max(0, 1 - x / 8) ** 1.4)).save(FX + "shadow_w.png")

    yy, xx = np.mgrid[0:256, 0:256]
    d = np.sqrt((xx - 127.5) ** 2 + (yy - 127.5) ** 2) / 127.5
    a = np.clip(1 - d, 0, 1) ** 1.8 * 255
    rgba = np.full((256, 256, 4), 255, np.uint8)
    rgba[:, :, 3] = a.astype(np.uint8)
    Image.fromarray(rgba).save(FX + "glow.png")

    yy, xx = np.mgrid[0:600, 0:960]
    d = np.sqrt(((xx - 479.5) / 480) ** 2 + ((yy - 299.5) / 300) ** 2)
    a = np.clip((d - 0.55) / 0.75, 0, 1) ** 1.3 * 210
    # ordered dithering keeps the soft edge free of banding
    bayer = np.array([[0, 2], [3, 1]]) / 4.0
    a = np.floor(a + bayer[yy % 2, xx % 2])
    rgba = np.zeros((600, 960, 4), np.uint8)
    rgba[:, :, 0], rgba[:, :, 1], rgba[:, :, 2] = 4, 2, 10
    rgba[:, :, 3] = a.astype(np.uint8)
    Image.fromarray(rgba).save(FX + "vignette.png")


if __name__ == "__main__":
    made = chars()
    lighting()
    sheet = Image.new("RGBA", (len(made) * 110, 230), (58, 62, 78, 255))
    for i, (name, im) in enumerate(made.items()):
        sheet.alpha_composite(im.crop((0, 0, 16, 16)).resize((96, 96), 0), (i * 110 + 6, 10))
        row = 64 if im.height >= 96 else 16
        sheet.alpha_composite(im.crop((0, row, 16, row + 16)).resize((96, 96), 0), (i * 110 + 6, 120))
    sheet.save("/tmp/chars_preview.png")
    print("ok", list(made))
