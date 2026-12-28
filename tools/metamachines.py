"""Writes MetaMachines' data, models, names and pictures."""
from gen import *
m = Mod("metamachines", "MetaMachines")
TONE = {"bloom_engine": GREEN, "ember_forge": row(255, 142, 44), "sky_quarry": row(84, 190, 246), "star_reactor": LILAC}
YES = {"formed": ["no", "yes"]}

# --- the frame: a braced plate; its lines light up when the machine is whole ---
def plate():
    a = casing(CYAN)
    box(a, 3, 3, 13, 13, "1"); box(a, 4, 4, 12, 12, "z"); box(a, 4, 4, 12, 5, "x"); box(a, 4, 4, 5, 12, "x")
    for i in range(8):       # a cross brace
        for x, c in ((4 + i, "u"), (11 - i, "2")): dot(a, x, 4 + i, STEELY[c])
        if i < 7: dot(a, 5 + i, 4 + i, STEELY["1"]); dot(a, 10 - i, 4 + i, STEELY["1"])
    box(a, 6, 6, 10, 10, "2"); box(a, 7, 7, 9, 9, "1"); box(a, 6, 6, 10, 7, "4"); box(a, 6, 6, 7, 10, "3")
    return a
def lines(f):
    g = blank()
    ring = [(x, 3) for x in range(3, 13)] + [(12, y) for y in range(4, 13)] + [(x, 12) for x in range(11, 2, -1)] + [(3, y) for y in range(11, 3, -1)]
    for i, (x, y) in enumerate(ring): d = (i - f * 3) % 18; dot(g, x, y, CYAN[5 if d == 0 else 4 if d < 3 else 3])
    for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)): dot(g, x, y, CYAN[5 if x + y < 15 else 4])
    return g
m.tex("meta_frame", plate()); m.tex("meta_frame_glow", [lines(f) for f in range(6)], 3)
n = lambda k: f"metamachines:block/{k}"
SIX = SIDES + ["up", "down"]
m.model("meta_frame", glowing(n("meta_frame"), None)); m.model("meta_frame_on", glowing(n("meta_frame"), n("meta_frame_glow"), SIX))
m.block("meta_frame", "Meta Frame", "The frame of every big machine. Sixteen for each", states=YES, models=lambda c: {"model": n("meta_frame_on" if c["formed"] == "yes" else "meta_frame")}, light=3)

# --- glass and lens ---
def glass(on):
    g = blank()
    for i in range(16):
        for x, y, c in ((i, 0, "4"), (0, i, "4"), (i, 15, "1"), (15, i, "2")): dot(g, x, y, STEELY[c])
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15), (1, 1), (14, 1), (1, 14), (14, 14)): dot(g, x, y, CYAN[3 if y < 8 else 2])
    for x, y in ((3, 6), (4, 5), (5, 4), (6, 3), (3, 8), (4, 7), (10, 12), (11, 11), (12, 10)): dot(g, x, y, CYAN[4 if x < 8 else 3])
    if on:
        for i in range(1, 15):
            for x, y in ((i, 1), (1, i), (i, 14), (14, i)): dot(g, x, y, CYAN[4 if x < 8 and y < 8 else 3])
    return g
for k in ("", "_on"):
    m.tex("meta_glass" + k, glass(k)); m.model("meta_glass" + k, {"parent": "minecraft:block/cube_all", "render_type": "minecraft:cutout", "textures": {"all": n("meta_glass" + k)}})
m.block("meta_glass", "Meta Glass", "Lets you see the heart of a big machine. Eight for each", template="minecraft:glass", states=YES, models=lambda c: {"model": n("meta_glass_on" if c["formed"] == "yes" else "meta_glass")}, sounds="minecraft:glass", hardness=0.6)
def lens(on):
    a = casing(CYAN); box(a, 2, 2, 14, 14, "2")
    for y in range(16):
        for x in range(16):
            r = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** .5
            if r < 5.6: a[y][x] = (*(STEELY["1"] if r > 4.7 else CYAN[min(5, (3 if on else 1) + (1 if x + y < 14 else 0) + (1 if r < 2.2 else 0))]), 255)
    for x, y in ((5, 6), (6, 5), (6, 6)): dot(a, x, y, CYAN[5])
    return a
m.tex("meta_lens", lens(0)); m.tex("meta_lens_glow", [[[(*CYAN[min(5, 3 + (1 if (x + y + f) % 6 < 2 else 0) + (1 if ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** .5 < 2.2 else 0))], 255) if ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** .5 < 4.7 else CLEAR for x in range(16)] for y in range(16)] for f in range(6)], 4)
m.model("meta_lens", glowing(n("meta_lens"), None)); m.model("meta_lens_on", glowing(n("meta_lens"), n("meta_lens_glow"), SIX))
m.block("meta_lens", "Meta Lens", "Sits on top of a big machine. One for each", states=YES, models=lambda c: {"model": n("meta_lens_on" if c["formed"] == "yes" else "meta_lens")}, light=5)

# --- the four cores ---
EMBLEM = {
 "bloom_engine": """
......EE
....EEDE
...EDDCE
..EDCDD.
..DCDDC.
.BCDDC..
.BCCC...
BB......""",
 "ember_forge": """
...E....
...EE...
.E.EDE..
.EEDDE.E
EEDCDDEE
EDCBCDDE
EDCBBCDE
.DDCCDD.""",
 "sky_quarry": """
..EEEE..
.EDDDDE.
ED.CC.DE
D..CC..D
...CC...
...BC...
...BB...
...BA...""",
 "star_reactor": """
...EE...
...ED...
.EEEDDD.
EEEDDDDC
DDDDDCCC
.DDDCCC.
...DC...
...CC..."""}
BEAT = [0, 0, 1, 1, 0, 0, -1, -1]
def core_face(id, t):
    a = opening(casing(t), 3, 3, 13, 13); out = []; letters = "ABCDEF"
    for f in range(8):
        g = blank()
        for y, r in enumerate(EMBLEM[id].split()):
            for x, c in enumerate(r):
                if c != ".": dot(g, x + 4, y + 4, t[max(0, min(5, letters.index(c) + BEAT[(f + y // 3) % 8]))])
        for x, y in ((3, 3), (4, 3), (3, 4), (12, 3), (11, 3), (12, 4), (3, 12), (4, 12), (3, 11), (12, 12), (11, 12), (12, 11)): dot(g, x, y, t[4 if (x + y + f) % 4 else 5])
        out.append(g)
    return a, out
def core_top(t):
    a = casing(t); box(a, 3, 3, 13, 13, "1"); box(a, 4, 4, 12, 12, "y")
    for i in range(4, 12): dot(a, i, 4, STEELY["x"]); dot(a, 4, i, STEELY["x"])
    for x, y in ((6, 6), (9, 6), (6, 9), (9, 9)): box(a, x, y, x + 1, y + 1, "3")
    for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)): dot(a, x, y, t[4 if x + y < 15 else 3])
    return a
NAMES = {"bloom_engine": ("Bloom Engine", "Crops around it grow faster, whatever mod they are from"), "ember_forge": ("Ember Forge", "Smelts nine stacks at once and gets more out of ores"),
         "sky_quarry": ("Sky Quarry", "Makes ores out of power, from phases you have finished"), "star_reactor": ("Star Reactor", "Burns nether stars and honeycomb for a lot of power")}
for id, t in TONE.items():
    a, g = core_face(id, t); m.tex(id + "_front", a); m.tex(id + "_glow", g, 4); m.tex(id + "_top", core_top(t)); m.tex(id + "_wall", [[(*DARK[1 if x // 2 % 2 else 2], 255) for x in range(16)] for y in range(16)])
    t3 = dict(front=n(id + "_front"), back=n(id + "_front"), side=n(id + "_front"), top=n(id + "_top"), bottom=n(id + "_top"), wall=n(id + "_wall"))
    body = holed(SIDES, 3, 3, 13, 13, 2)
    for k in ("", "_on"): m.model(id + k, {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {**t3, "glow": n(id + "_glow"), "particle": n(id + "_front")}, "elements": frame() + body + [plane(f, 3, 3, 13, 13, 2, glow=15 if k else 5) for f in SIDES]})
    name, text = NAMES[id]
    m.block(id, name, text, states={"facing": list(FACING), "formed": ["no", "yes"], "working": ["no", "yes"]}, models=m.facing(id, formed={"yes": id + "_on"}), light=8)
for k, t in (("bloom", GREEN), ("ember", row(255, 128, 36)), ("star", row(196, 140, 255))): m.tex("heart_" + k, jewel(t))
SKY = row(74, 164, 236); LAND = row(110, 198, 92)
import random
rnd = random.Random(7); land = [[rnd.random() for _ in range(4)] for _ in range(4)]
m.tex("heart_sky", [[(*(LAND if land[y // 4][x // 4] > .55 else SKY)[4 if (x + y) % 7 == 0 else 3 if x + y < 18 else 2], 255) for x in range(16)] for y in range(16)])
m.tex("heart_ring", [[(*STEELY["4" if x % 4 < 2 else "3"], 255) for x in range(16)] for _ in range(16)])
m.tex("wrong", [[(255, 70, 70, 255) if min(x, y) < 1 or max(x, y) > 14 else CLEAR for x in range(16)] for y in range(16)])

# --- cards ---
m.item("range_card", "Meta Range Card", card("\n".join(["EE....EE", "E......E", "..DDDD..", "..DCCD..", "..DDDD..", "E......E", "EE....EE"]), row(255, 190, 70)), "Makes the field of a Bloom Engine 17 by 17", "rare", 16)
m.item("harvest_card", "Meta Harvest Card", card("\n".join(["....EE..", "...EDDE.", "..ED..DE", "......DC", ".....DC.", "...BDC..", "..BB...."]), GREEN), "A Bloom Engine with it harvests ripe crops and plants them again", "rare", 16)

# --- recipes ---
A2 = "metaae2:"
m.shaped("meta_frame", ["ICI", "C C", "ICI"], 4, I="iron_ingot", C=A2 + "meta_crystal")
m.shaped("meta_glass", ["GGG", "GCG", "GGG"], 8, G="glass", C=A2 + "meta_crystal")
m.shaped("meta_lens", [" G ", "GDG", " G "], G="meta_glass", D="diamond")
m.shaped("bloom_engine", ["FHF", "BKB", "FCF"], F="meta_frame", H="hay_block", B="bone_block", K=A2 + "core_1", C="composter")
m.shaped("ember_forge", ["FMF", "BKB", "FMF"], F="meta_frame", M="magma_block", B="blast_furnace", K=A2 + "core_2")
m.shaped("sky_quarry", ["FPF", "DKD", "FOF"], F="meta_frame", P="diamond_pickaxe", D="diamond_block", K=A2 + "core_3", O="obsidian")
m.shaped("star_reactor", ["FSF", "NKN", "FSF"], F="meta_frame", S="nether_star", N="netherite_ingot", K=A2 + "core_4")
m.shaped("range_card", [" E ", "CSC", " E "], E="ender_pearl", C=A2 + "meta_crystal", S=A2 + "speed_card")
m.shaped("harvest_card", [" H ", "CSC", " E "], H="diamond_hoe", C=A2 + "meta_crystal", S=A2 + "speed_card", E="emerald")

# --- words ---
said = {"wait": "Getting ready", "off": "Switched off", "nothing": "Nothing to do", "works": "Working", "power": "Needs power", "full": "No room left", "phase": "Choose what to make"}
own = {"bloom_engine": {"works": "Plants are growing faster", "nothing": "Nothing is growing around it"}, "ember_forge": {"works": "Smelting", "nothing": "Put in something to smelt"}, "sky_quarry": {"works": "Making ore"}, "star_reactor": {"works": "Burning", "nothing": "Needs fuel", "full": "Full of power"}}
for id in TONE: m.says({f"said.{k}.{id}": own.get(id, {}).get(k, v) for k, v in said.items()})
m.says({"said.parts": "%s parts are missing", "help.parts": "The small ghosts show where each part goes. The machine stands on its core, 3 blocks wide and 3 high.", "parts": "Still needed", "have": "You have %s", "build": "Build it from my inventory", "build.text": "Puts every part you carry in its place",
        "built": "Parts put in place", "none": "You carry none of the missing parts", "bloom.boost": "Faster growth", "bloom.field": "Field: %s blocks around it", "energy": "Power", "star.burn": "Burning", "star.makes": "Makes %s", "star.fuel": "Fuel",
        "quarry.ore": "What it makes", "quarry.cost": "%s FE for one", "quarry.phase": "Finish phase %s first", "forge.in": "In", "out": "Out", "cards": "Cards", "card.in": "Click to put in: %s", "card.out": "Click to take it out", "on": "On", "off": "Off", "auto": "Fetch ores", "auto.text": "Takes ores out of the vault nearby by itself",
        "vault.near": "Sends what it makes to the vault nearby", "vault.none": "No Meta Vault within 24 blocks",
        "card.cards.bloom_engine": "50% faster for each", "card.range.bloom_engine": "Field of 17 by 17", "card.harvest.bloom_engine": "Harvests and plants again", "card.cards.ember_forge": "Twice as fast for each, more from ores", "card.cards.sky_quarry": "Four times the ore for four times the power", "card.cards.star_reactor": "50,000 FE/t more for each"})
m.done("bloom_engine", ["bloom_engine", "ember_forge", "sky_quarry", "star_reactor", "meta_frame", "meta_glass", "meta_lens", "range_card", "harvest_card"])
