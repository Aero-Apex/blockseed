"""Writes MetaPower's pictures, models, recipes and names."""
import json, pathlib
import meta_art as art
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parent / "metapower"; A = ROOT / "assets/metapower"; D = ROOT / "data/metapower"
art.OUT = A / "textures"
def put(path, v): path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
G = [((127, 214, 232), "60"), ((111, 224, 140), "500"), ((255, 190, 85), "4,000"), ((255, 127, 176), "32,000")]
ALL = [(f"generator_{i}", f"Meta Generator {'I II III IV'.split()[i - 1]}", f"Makes {n} FE every tick without fuel", c) for i, (c, n) in enumerate(G, 1)]
ALL += [("battery", "Meta Battery", "Holds 2 billion FE and passes it on", (120, 170, 255)), ("creative_power", "Creative Power", "Fills everything beside it. Never runs dry", (255, 215, 120))]
BOLT = ["     -##- ", "    -##-  ", "   -##-   ", "  -##-    ", " -#++##-  ", "  -##++#- ", "    -##-  ", "   -##-   ", "  -##-    ", " -##-     "]
CELLS = ["  -----   ", " -#####-  ", "----------", "-########-", "-#++++++#-", "----------", "-########-", "-#++++++#-", "----------", "-########-"]
lang = {"itemGroup.metapower": "MetaPower", "metapower.holds": "%s of %s FE, +%s FE per tick", "metapower.stored": "%s of %s FE, %s full", "metapower.endless": "Endless power"}
for id, name, text, c in ALL:
    lang[f"block.metapower.{id}"] = name; lang[f"metapower.about.{id}"] = text
    if id == "creative_power":
        for face, mark in (("front", BOLT), ("side", None)):
            tall = []
            for f in range(16):
                p = art.casing()
                if mark:
                    for y, row in enumerate(mark):
                        for x, ch in enumerate(row):
                            h = art.hue(f / 16 + (x + y) / 26)
                            if ch != " ": p[3 + y][3 + x] = {"#": h, "+": art.mix(h, (255, 255, 255), .75), "-": art.mix(h, art.CASE[0], .6)}[ch]
                else:
                    for i in range(4, 12): p[7][i] = p[8][i] = art.hue(f / 16 + i / 16)
                for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)): p[y][x] = (255, 226, 140)
                tall += [[art.rgba(q) for q in row] for row in p]
            art.png(art.OUT / f"block/{id}_{face}.png", 16, 256, tall)
            put(art.OUT / f"block/{id}_{face}.png.mcmeta", {"animation": {"frametime": 3, "interpolate": True}})
    else:
        art.block(id + "_front", art.front(c, CELLS if id == "battery" else BOLT)); art.block(id + "_side", art.plate(c))
    put(A / f"models/block/{id}.json", {"parent": "minecraft:block/cube_column", "textures": {"end": f"metapower:block/{id}_side", "side": f"metapower:block/{id}_front"}})
    put(A / f"blockstates/{id}.json", {"variants": {"": {"model": f"metapower:block/{id}"}}})
    put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metapower:block/{id}"}})
    put(D / f"horizon/block/{id}.json", {"template": "minecraft:iron_block", "properties": {"hardness": 3.0, "explosion_resistance": 1200.0, "sounds": "minecraft:netherite_block", "requires_tool": False, "light": 7}})
    put(D / f"loot_table/blocks/{id}.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"metapower:{id}"}]}]})
put(D / "horizon/creative_tab/metapower.json", {"title": "itemGroup.metapower", "icon": "metapower:generator_1", "items": [f"metapower:{i[0]}" for i in ALL]})
put(ROOT / "data/minecraft/tags/block/mineable/pickaxe.json", {"values": [f"metapower:{i[0]}" for i in ALL]})
put(A / "lang/en_us.json", lang)
def shaped(out, rows, **key): put(D / f"recipe/{out}.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows, "key": {k: v if ":" in v else "minecraft:" + v for k, v in key.items()}, "result": {"id": f"metapower:{out}", "count": 1}})
C, M = "metaae2:meta_crystal", "metaae2:core_"
shaped("generator_1", ["ICI", "RKR", "IGI"], I="iron_ingot", C=C, R="redstone_block", K=M + "1", G="ae2:energy_acceptor")
for n in (2, 3, 4): shaped(f"generator_{n}", ["GCG", "CKC", "GCG"], G=f"metapower:generator_{n - 1}", C=C, K=M + str(n))
shaped("battery", ["ICI", "EKE", "ICI"], I="copper_block", C=C, E="ae2:dense_energy_cell", K=M + "2")
shaped("creative_power", ["GBG", "NKN", "GBG"], G="metapower:generator_4", B="metapower:battery", N="nether_star", K="metaae2:creative_core")
print("metapower:", len(ALL), "blocks")
