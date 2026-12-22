#!/usr/bin/env python3
"""Crop individual gun sprites from assets/16x16_micro_pixel_art_gun_pack.png.

The source sheet (108x108) has irregularly packed sprites, so we detect
connected components of non-transparent pixels instead of assuming a grid.
Outputs: assets/game/guns/gun_NN.png + docs/asset_previews/guns_labelled.png
Original sheet is never modified.
"""
import os
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "assets", "16x16_micro_pixel_art_gun_pack.png")
OUT = os.path.join(ROOT, "assets", "game", "guns")
PREVIEW = os.path.join(ROOT, "docs", "asset_previews")
os.makedirs(OUT, exist_ok=True)
os.makedirs(PREVIEW, exist_ok=True)

im = Image.open(SRC).convert("RGBA")
w, h = im.size
px = im.load()
seen = [[False] * w for _ in range(h)]
comps = []
for y in range(h):
    for x in range(w):
        if seen[y][x] or px[x, y][3] == 0:
            continue
        stack = [(x, y)]
        seen[y][x] = True
        pts = []
        while stack:
            cx, cy = stack.pop()
            pts.append((cx, cy))
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    nx, ny = cx + dx, cy + dy
                    if 0 <= nx < w and 0 <= ny < h and not seen[ny][nx] and px[nx, ny][3] > 0:
                        seen[ny][nx] = True
                        stack.append((nx, ny))
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        comps.append((min(xs), min(ys), max(xs) + 1, max(ys) + 1, len(pts)))

# keep real sprites (drop stray pixels)
comps = [c for c in comps if c[4] >= 20 and (c[2] - c[0]) >= 6 and (c[3] - c[1]) >= 4]
# sort into reading order: band rows of ~14px, then x
comps.sort(key=lambda c: (c[1] // 14, c[0]))

manifest = []
for i, (x0, y0, x1, y1, n) in enumerate(comps):
    crop = im.crop((x0, y0, x1, y1))
    name = f"gun_{i:02d}.png"
    crop.save(os.path.join(OUT, name))
    manifest.append((name, x0, y0, x1 - x0, y1 - y0))
    print(f"{name}: src=({x0},{y0}) size={x1-x0}x{y1-y0} px={n}")

# labelled contact sheet, 4x scale
scale = 4
cell_w, cell_h = 26 * scale, 22 * scale
cols = 6
rows = (len(comps) + cols - 1) // cols
sheet = Image.new("RGBA", (cols * cell_w, rows * cell_h), (24, 20, 32, 255))
d = ImageDraw.Draw(sheet)
for i, (x0, y0, x1, y1, _) in enumerate(comps):
    crop = im.crop((x0, y0, x1, y1)).resize(((x1 - x0) * scale, (y1 - y0) * scale), Image.NEAREST)
    cx, cy = (i % cols) * cell_w, (i // cols) * cell_h
    sheet.paste(crop, (cx + (cell_w - crop.width) // 2, cy + 14), crop)
    d.text((cx + 4, cy + 2), f"{i:02d}", fill=(255, 220, 120, 255))
sheet.save(os.path.join(PREVIEW, "guns_labelled.png"))

with open(os.path.join(OUT, "gun_manifest.csv"), "w") as f:
    f.write("file,src_x,src_y,w,h\n")
    for name, x, y, cw, ch in manifest:
        f.write(f"{name},{x},{y},{cw},{ch}\n")
print(f"done: {len(comps)} sprites")