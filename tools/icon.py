#!/usr/bin/env python3
"""Draws icon.png: a small floating block with a sprout, 32x32 pixels scaled up. Needs Pillow."""
import pathlib, random
from PIL import Image
R = random.Random(7); N = 32; im = Image.new("RGB", (N, N))
def mix(a, b, t): return tuple(round(x + (y - x) * t) for x, y in zip(a, b))
def shade(c, k): return tuple(max(0, min(255, round(v * k))) for v in c)
for y in range(N):
    for x in range(N): im.putpixel((x, y), mix((52, 96, 190), (178, 220, 255), (y // 2 * 2) / N))
def cloud(x0, y0, w):
    for x in range(x0, x0 + w):
        for y in range(y0 + (x in (x0, x0 + w - 1)), y0 + 2):
            if 0 <= x < N: im.putpixel((x, y), (236, 246, 255) if y == y0 else (206, 228, 250))
cloud(1, 7, 7); cloud(24, 4, 7); cloud(-2, 23, 6); cloud(26, 25, 8)
cx, cy, r = 16, 15, 10                                              # an isometric cube: top centre and half width
GRASS, DIRT, SEED = (104, 190, 70), (140, 96, 62), (255, 214, 92)
for y in range(N):
    for x in range(N):
        dx, dy = x + .5 - cx, y + .5 - cy; n = R.uniform(.88, 1.1)
        if abs(dx) / r + abs(dy) / (r / 2) <= 1: im.putpixel((x, y), shade(GRASS, n)); continue
        if abs(dx) >= r: continue
        edge = r / 2 * (1 - abs(dx) / r); d = dy - edge
        if 0 <= d < 11:
            lip = 2 + (x * 7 % 3 == 0); side = .74 if dx < 0 else .56
            im.putpixel((x, y), shade(GRASS if d < lip else DIRT, side * n))
for x, y, k in ((11, 23, 1), (12, 23, 1), (11, 24, .9), (12, 24, .8), (20, 22, .8), (21, 22, .75), (20, 23, .7)): im.putpixel((x, y), shade(SEED, k))   # seeds inside
STEM, LEAF = (70, 140, 52), (150, 232, 96)
for y in range(8, 15): im.putpixel((16, y), STEM)
for x, y, k in ((15, 9, 1), (14, 8, 1), (13, 8, .9), (13, 7, 1), (12, 7, .95), (14, 7, 1.05), (17, 8, 1), (18, 7, 1), (19, 7, .95), (18, 6, 1.05), (19, 6, 1.05), (20, 6, .9), (16, 7, 1.05)): im.putpixel((x, y), shade(LEAF, k))
root = pathlib.Path(__file__).resolve().parent.parent; big = im.resize((256, 256), Image.NEAREST)
for p in (root / "icon.png", root / "blockseed/icon.png"): big.save(p, optimize=True)

# The icons of the newer Meta mods come from their own pictures, on the dark panel all of them share.
def own(mod, picture, block=False):
    art = Image.open(root / mod / f"assets/{mod}/textures/{picture}.png").convert("RGBA").crop((0, 0, 16, 16))
    back = Image.new("RGBA", (16, 16), (24, 30, 40, 255))
    if not block: back.alpha_composite(art)
    else: back = art; back.alpha_composite(Image.open(root / mod / f"assets/{mod}/textures/{picture.replace('_front', '_glow')}.png").convert("RGBA").crop((0, 0, 16, 16)))
    back.convert("RGB").resize((256, 256), Image.NEAREST).save(root / mod / "icon.png", optimize=True)
for m, pic, block in (("metabees", "item/diamond_bee", False), ("metamachines", "block/bloom_engine_front", True), ("metaseeds", "item/creative_seed", False), ("metamobs", "item/mob_net", False), ("metaapotheosis", "item/creative_gem", False)): own(m, pic, block)
