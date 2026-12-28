"""Average colours of the game's blocks, only for the little island pictures: python3 tools/colors.py <assets/minecraft folder>"""
import json, pathlib, sys
from PIL import Image
import islands
A = pathlib.Path(sys.argv[1]) / "textures/block"; out = {}
ALIAS = {"water": (52, 96, 196), "lava": (232, 108, 24), "fire": (250, 160, 50), "grass_block": (104, 160, 72), "short_grass": None, "magma_block": (176, 80, 30), "honey_block": (252, 178, 40), "oak_leaves": (72, 118, 44), "jungle_leaves": (58, 130, 40), "birch_leaves": (110, 148, 70), "spruce_leaves": (64, 100, 68), "short_dry_grass": None, "bush": None, "snow_block": (240, 250, 252)}
for n in sorted({b.split("[")[0] for f in islands.BUILD.values() for b in f().b.values()}):
    if n in ALIAS: out[n] = ALIAS[n]; continue
    base = n.removeprefix("waxed_"); tries = [base, base + "_top", base + "_side", base.replace("_wood", "_log"), base.replace("_slab", "_planks"), base.replace("quartz_slab", "quartz_block_side"), base + "_front", base + "_0", base.replace("_stem", "_stem")]
    f = next((A / f"{t}.png" for t in tries if (A / f"{t}.png").exists()), None)
    if not f: print("no colour:", n); continue
    im = Image.open(f).convert("RGBA").crop((0, 0, 16, 16)); px = [p for p in im.getdata() if p[3] > 60]
    if len(px) > 110: out[n] = [sum(p[i] for p in px) // len(px) for i in range(3)]
pathlib.Path(__file__).with_name("colors.json").write_text(json.dumps({k: v for k, v in out.items() if v}, separators=(",", ":")))
