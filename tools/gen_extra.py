"""Builds the village map, the music loops and the footstep sound.
Run from the project root: python3 tools/gen_extra.py"""
import csv, random, shutil, glob, wave
import numpy as np
from PIL import Image

A = "assets/"
RATE = 22050


def note(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def tone(freq, dur, kind, vol):
    t = np.arange(int(dur * RATE)) / RATE
    ph = (t * freq) % 1.0
    if kind == "square":
        w = np.where(ph < 0.25, 1.0, -0.34)
    elif kind == "tri":
        w = 4 * np.abs(ph - 0.5) - 1
    else:
        w = np.sin(2 * np.pi * ph)
    env = np.minimum(1, t / 0.01) * np.exp(-t * 2.2 / max(dur, 0.05))
    return w * env * vol


def drum(kind, vol):
    n = int(0.16 * RATE)
    t = np.arange(n) / RATE
    if kind == "kick":
        return np.sin(2 * np.pi * (110 * t - 250 * t * t)) * np.exp(-t * 25) * vol
    rng = np.random.default_rng(7)
    decay = 60 if kind == "hat" else 28
    return rng.uniform(-1, 1, n) * np.exp(-t * decay) * vol * 0.5


def track(name, bpm, chords, melody, drums, lead="square"):
    beat = 60.0 / bpm
    total = int(len(chords) * 4 * beat * RATE)
    buf = np.zeros(total)

    def put(at, s):
        i = int(at * RATE) % total
        idx = (np.arange(len(s)) + i) % total
        buf[idx] += s

    for bar, chord in enumerate(chords):
        start = bar * 4 * beat
        for b in range(4):
            put(start + b * beat, tone(note(chord[0] - 24 + (7 if b == 2 else 0)), beat * 0.9, "tri", 0.34))
        for i in range(8):
            put(start + i * beat / 2, tone(note(chord[i % len(chord)]), beat / 2, "sine", 0.10))
        for i, step in enumerate(melody[bar % len(melody)]):
            if step is not None:
                put(start + i * beat / 2, tone(note(chord[0] + 12 + step), beat * 0.6, lead, 0.11))
        if drums:
            for i in range(8):
                put(start + i * beat / 2, drum("hat", 0.10 * drums))
            for b in (0, 2):
                put(start + b * beat, drum("kick", 0.45 * drums))
            for b in (1, 3):
                put(start + b * beat, drum("snare", 0.22 * drums))
    buf = np.tanh(buf * 1.2) * 0.8
    with wave.open(A + f"game/music/{name}.wav", "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes((buf * 32000).astype(np.int16).tobytes())


def music():
    import os
    os.makedirs(A + "game/music", exist_ok=True)
    C, Am, F, G, Dm, E, Bb, Gm = ([60, 64, 67], [57, 60, 64], [53, 57, 60], [55, 59, 62],
                                  [50, 53, 57], [52, 56, 59], [46, 50, 53], [55, 58, 62])
    N = None
    track("village", 92, [C, G, Am, F, C, F, G, C],
          [[0, N, 4, N, 7, N, 4, N], [7, N, N, 5, 4, N, 2, N], [0, 3, 7, N, 12, N, 7, N], [4, N, 2, N, 0, N, N, N]],
          0.0, "tri")
    track("dungeon", 104, [Am, Am, F, E, Am, Dm, F, E],
          [[0, N, N, 3, N, N, 7, N], [N, N, 8, 7, N, 3, N, N], [0, N, 4, N, N, 7, N, 4], [N, N, N, 1, 0, N, N, N]],
          0.55)
    track("boss", 148, [Dm, Dm, Bb, Gm, Dm, Bb, E, E],
          [[0, 0, 12, 0, 10, 0, 7, 8], [0, 0, 7, 0, 8, 7, 3, 2], [12, N, 10, N, 8, 7, 5, 3], [0, 3, 7, 12, 7, 3, 0, N]],
          1.0)


def sheet(path, index):
    im = Image.open(A + path + ".png").convert("RGBA")
    rows = {r[1]: (int(r[2]), int(r[3])) for r in csv.reader(open(A + index)) if r[0].isdigit()}
    return lambda n: im.crop((rows[n][0] * 16, rows[n][1] * 16, rows[n][0] * 16 + 16, rows[n][1] * 16 + 16))


def surround(inner, nat, mx=15, my=9):
    """frame the village with a forest that darkens outwards, so any screen
    size shows scenery instead of a blank border"""
    random.seed(11)
    w, h = inner.width // 16, inner.height // 16
    big = Image.new("RGBA", ((w + 2 * mx) * 16, (h + 2 * my) * 16))

    def shaded(t, f):
        r, g, b, al = t.split()
        return Image.merge("RGBA", [c.point(lambda v: int(v * f)) for c in (r, g, b)] + [al])

    def put(t, x, y):
        px, py = int(x * 16), int(y * 16)
        if 0 <= px <= big.width - 16 and -16 < py <= big.height - 16:
            big.alpha_composite(t, (px, max(0, py)))

    cells = []
    for y in range(h + 2 * my):
        for x in range(w + 2 * mx):
            dx = max(mx - x, 0, x - (mx + w - 1))
            dy = max(my - y, 0, y - (my + h - 1))
            d = max(dx, dy)
            f = 1.0 if d <= 1 else max(0.42, 1.0 - 0.09 * d)
            put(shaded(nat(random.choice(["grass_0"] * 5 + ["grass_1", "grass_3"])), f), x, y)
            if d:
                cells.append((y, x, d, f))
    big.alpha_composite(inner, (mx * 16, my * 16))
    for y, x, d, f in sorted(cells):
        jx, jy = random.randint(-2, 2) / 16, random.randint(-1, 1) / 16
        if d == 1:
            n = random.choice(["bush_0", "bush_1", "tree_small", "bush_0"])
        else:
            n = random.choice(["pine_10", "pine_10", "tree_small", "bush_1"])
        put(shaded(nat(n), f), x + jx, y + jy)
        if n == "pine_10":
            put(shaded(nat("pine_00"), f), x + jx, y + jy - 1)
    return big


def village():
    random.seed(4)
    nat = sheet("larchrow-pixel-tileset/Tilesheets/larchrow_tileset_16x16", "larchrow-pixel-tileset/tile_index.csv")
    vil = sheet("larchrow-village-cave-tileset/Tilesheets/larchrow_village_cave_16x16",
                "larchrow-village-cave-tileset/tile_index.csv")
    W, H = 28, 16
    img = Image.new("RGBA", (W * 16, H * 16))

    def put(t, x, y):
        img.alpha_composite(t, (int(x * 16), int(y * 16)))

    for y in range(H):
        for x in range(W):
            put(nat(random.choice(["grass_0"] * 6 + ["grass_1", "grass_2", "grass_3"])), x, y)
    path = {(x, 8) for x in range(3, 25)} | {(x, 9) for x in range(3, 25)}
    path |= {(x, y) for x in (13, 14) for y in range(3, 14)}
    path |= {(4, y) for y in range(5, 8)} | {(23, y) for y in range(5, 8)}
    for x, y in path:
        put(nat(random.choice(["cobble_0", "cobble_1", "cobble_2", "cobble_3"])), x, y)

    def house(x0, y0, w, roof, wall):
        cells = {(x, y) for x in range(x0, x0 + w) for y in range(y0, y0 + 2)}
        front = [f"{wall}_window"] * w
        front[w // 2] = f"{wall}_door"
        front[0] = front[-1] = f"{wall}_wall"
        for i, n in enumerate(front):
            put(vil(n), x0 + i, y0 + 2)
        for y in range(y0, y0 + 3):
            for x in range(x0, x0 + w + 1):
                m = sum(bit for bit, c in ((1, (x - 1, y - 1)), (2, (x, y - 1)), (4, (x - 1, y)), (8, (x, y))) if c in cells)
                if m:
                    put(vil(f"{roof}_{m:02}"), x - 0.5, y - 0.5)

    house(2, 2, 5, "roof_red", "timber")
    house(21, 2, 5, "roof_blue", "stone")
    for dx, dy, n in ((0, 0, "00"), (1, 0, "01"), (0, 1, "10"), (1, 1, "11")):
        put(vil("market_stall_" + n), 7 + dx, 5 + dy)
    put(vil("well"), 18, 6)
    for x in (11, 16):
        put(vil("lamp_post_0"), x, 7)
        put(vil("lamp_post_0"), x, 10)
    for n, x, y in (("barrel_lidded", 9, 6), ("crate_apples", 6, 6), ("barrel_water", 26, 4), ("haystack", 25, 11),
                    ("signpost", 16, 4), ("crate_apples", 1, 4)):
        put(vil(n), x, y)
    for x in range(18, 24):
        for y in (11, 12, 13):
            put(vil("tilled_soil_0"), x, y)
            if y != 12:
                put(vil(random.choice(["crop_0", "crop_1", "crop_2"])), x, y)
    for x in range(2, 9):
        put(vil("rail_h"), x, 12)
    put(vil("minecart"), 3, 12)
    for x in range(W):
        if x not in (13, 14):
            put(vil("fence_h"), x, 14)
    taken = path | {(x, y) for x in range(1, 28) for y in range(1, 8) if x < 10 or x > 16}
    for _ in range(46):
        x, y = random.randrange(W), random.randrange(H)
        if (x, y) not in taken and y not in (11, 12, 13, 14):
            put(nat(random.choice(["flowers_0", "flowers_1", "grass_tuft", "mushroom", "rock_small"])), x, y)
    for x, y, n in [(x, 0, random.choice(["bush_0", "bush_1", "tree_small"])) for x in range(W) if x not in (13, 14)] + \
            [(0, y, "tree_small") for y in range(1, 14, 2)] + [(27, y, "tree_small") for y in range(1, 14, 2)]:
        put(nat(n), x, y)
    img = surround(img, nat)
    img.save(A + "game/village.png")


music()
village()
src = glob.glob(A + "Lo-Fi Lo-Fantasy SFX Pack/WAV/*/FEETHmn*Boots 01*.wav")[0]
shutil.copy(src, A + "game/sfx/step.wav")
print("ok")
