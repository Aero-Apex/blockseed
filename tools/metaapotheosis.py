"""Writes MetaApotheosis' data, models, names and pictures. All of it is drawn here; nothing is taken from Apotheosis."""
from gen import *
from pix_blocks import rainbow
m = Mod("metaapotheosis", "MetaApotheosis")
n = lambda k: f"metaapotheosis:block/{k}"
V = row(168, 98, 246); G6 = GOLD + [(255, 252, 226)]
RARE = [row(150, 150, 158), row(74, 222, 92), row(92, 110, 255), row(196, 66, 214), row(240, 132, 44)]
# --- the fronts: a dark window with an emblem in violet light and gold ---
EMBLEM = {"relic_vault": """
gjjjjjjg
jFE..ihj
jED..hgj
jjjjjjjj
gihgihgg
jh.FE.Dj
jg.ED.Cj
gjjjjjjg""", "meta_salvager": """
..F..F..
.FEFFEF.
FE.jj.EF
.EjggjE.
.EjggjE.
DE.jj.ED
.DEDDED.
..D..D..""", "meta_reforger": """
......FE
.....FEF
....EDF.
.jjjEjji
..hjjjj.
....ih..
...jjii.
..jjjiih""", "gem_loom": """
FE....FE
EDj..jED
.jDj.jD.
..jDDj..
..DjjD..
.Dj..jD.
.jFEEFj.
..EDDE..""", }
def front(id):
    a = opening(casing(V), 3, 3, 13, 13)
    for x in range(4, 12): a[14][x] = (*G6[3 if x % 3 else 2], 255); a[1][x] = (*G6[2 if x % 3 else 3], 255)
    out = []; letters = "ABCDEF"; gold = "ghijk"
    for f in range(8):
        g = blank()
        for y, r in enumerate(EMBLEM[id].split()):
            for x, c in enumerate(r):
                if c in letters: dot(g, x + 4, y + 4, V[max(1, min(5, letters.index(c) + [0, 1, 1, 0, 0, -1, -1, 0][(f + x) % 8]))])
                elif c in gold: dot(g, x + 4, y + 4, G6[min(5, gold.index(c) + (1 if (x + y - f) % 8 == 0 else 0))])
        for x, y in ((3, 3), (12, 3), (3, 12), (12, 12)): dot(g, x, y, V[4 if f % 4 < 2 else 3])
        out.append(g)
    return a, out
def lid():
    a = casing(V)
    for y in range(4, 12):
        for x in range(4, 12):
            e = x in (4, 11) or y in (4, 11); a[y][x] = (*(G6[3 if (x + y) % 3 else 4] if e else V[1 if (x * y + x) % 5 else 2]), 255)
    return a
m.tex("top", lid()); m.tex("side", casing(V)); m.tex("wall", [[(*DARK[1 if x // 2 % 2 else 2], 255) for x in range(16)] for _ in range(16)])
T3 = lambda f: dict(front=n(f), back=n("side"), side=n("side"), top=n("top"), bottom=n("side"), wall=n("wall"))
NAMES = {"relic_vault": ("Relic Vault", "Keeps gear and gems of Apotheosis, sorted the way you like"), "meta_salvager": ("Meta Salvager", "Takes gear apart up to the rarity you choose"),
         "meta_reforger": ("Meta Reforger", "Reforges a piece until it has the rarity and the affix you want"), "gem_loom": ("Gem Loom", "Joins equal gems into better ones, up to Mythic")}
for id, (name, text) in NAMES.items():
    a, g = front(id); m.tex(id + "_front", a); m.tex(id + "_glow", g, 4)
    m.model(id, {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {**T3(id + "_front"), "glow": n(id + "_glow"), "particle": n("side")}, "elements": frame() + holed(["north"], 3, 3, 13, 13, 2) + [plane("north", 3, 3, 13, 13, 2)]})
    m.block(id, name, text, states={"facing": list(FACING)}, models=m.facing(id), light=7)

# --- the altar: three steps, runes that glow, four golden claws ---
def stone(seed, runes=0, f=0):
    import random
    r = random.Random(seed); g = [[(*row(74, 62, 104)[2 + (r.random() > .6) - (r.random() > .8)], 255) for _ in range(16)] for _ in range(16)]
    for i in range(16): g[0][i] = (*row(74, 62, 104)[4], 255); g[15][i] = (*row(74, 62, 104)[1], 255)
    return g
RUNE = ["F..F.FF.F..F.FF.", ".FF..F..F.FFF.F.", ".F..FFF.FFF.F.F.", "FF..F.F...F.F.FF"]
runes = []
for f in range(8):
    g = blank()
    for y, r in enumerate(RUNE):
        for x, c in enumerate(r):
            if c == "F": dot(g, x, y + 6, V[[3, 4, 5, 4, 3, 2, 2, 3][(f + x // 4 * 2) % 8]])
    runes.append(g)
m.tex("altar_stone", stone(3)); m.tex("altar_runes", runes, 5)
def dish():
    g = stone(9)
    for y in range(16):
        for x in range(16):
            d = max(abs(x - 7.5), abs(y - 7.5)); c = abs(x - 7.5) + abs(y - 7.5)
            if 5 < d < 7: g[y][x] = (*G6[3 if (x + y) % 3 else 4], 255)
            elif d < 5: g[y][x] = (*V[1 if c > 6 else 2 if c > 3 else 3], 255)
    return g
m.tex("altar_dish", dish()); m.tex("altar_gold", [[(*G6[4 if x % 4 == 0 else 3 if x % 4 < 3 else 2], 255) for x in range(16)] for _ in range(16)])
S = "#stone"; claws = []
for X in (1, 13):
    for Z in (1, 13): claws += [cube([X, 12, Z], [X + 2, 15, Z + 2], "#gold"), cube([X + (1 if X == 1 else 0), 15, Z + (1 if Z == 1 else 0)], [X + (2 if X == 1 else 1), 17, Z + (2 if Z == 1 else 1)], "#gold")]
m.model("boss_altar", {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {"stone": n("altar_stone"), "runes": n("altar_runes"), "dish": n("altar_dish"), "gold": n("altar_gold"), "particle": n("altar_stone")},
    "elements": [cube([0, 0, 0], [16, 3, 16], S), cube([2, 3, 2], [14, 9, 14], S, SIDES), cube([0, 9, 0], [16, 12, 16], {**{k: S for k in SIDE}, "up": "#dish"})] + [cube({"north": [2, 3, 1.95], "south": [2, 3, 14.05], "west": [1.95, 3, 2], "east": [14.05, 3, 2]}[f], {"north": [14, 9, 1.95], "south": [14, 9, 14.05], "west": [1.95, 9, 14], "east": [14.05, 9, 14]}[f], "#runes", [f], [2, 5, 14, 11], 15) for f in SIDES] + claws})
m.block("boss_altar", "Boss Altar", "Give it Gem Dust, choose a rarity and stand back: it calls a boss of Apotheosis", light=9, occludes=False, sounds="minecraft:deepslate_bricks", top={"shapes": {"default": [[0, 0, 0, 1, .75, 1]]}})

# --- the Creative Gem ---
BIG = """
................
....00000000....
...0FFAABBCC0...
..0FffAabbBCC0..
.0FffaAabbbcCC0.
0kkkkkkkkkkkkkk0
.0EeeFfAaBbCcD0.
.0EEeFfAaBbCDD0.
..0EEeFAaBCDD0..
...0EEFAaBCD0...
....0EEAaCD0....
.....0EAaD0.....
......0Aa0......
.......00.......
................
................"""
frames = []
for f in range(12):
    g = blank()
    for y, r in enumerate(BIG.split()):
        for x, c in enumerate(r):
            if c == ".": continue
            if c == "0": g[y][x] = (*GOLD[1 if x + y > 15 else 2], 255); continue
            if c == "k": g[y][x] = (*[(255, 250, 220), (255, 226, 140)][(x + f) % 5 == 0], 255); continue
            base = rainbow("ABCDEF".index(c.upper()) / 6 + f / 12); k = (.45 if y < 5 else .12) + (.22 if c.islower() else 0) - (.28 if y > 5 and x > 9 else 0)
            g[y][x] = (*(tuple(int(v + (255 - v) * k) if k > 0 else int(v * (1 + k)) for v in base)), 255)
    for x, y in ((5, 3), (4, 4), (6, 2)): g[y][x] = (255, 255, 255, 255)
    frames.append(g)
m.item("creative_gem", "Creative Gem", None, "All seven Mythic gems in one socket. Hold it, put a piece with an empty socket into the other hand and use it. It is never used up", "epic", 1)
m.tex("creative_gem", frames, 3, kind="item")

# --- recipes ---
A2, AP = "metaae2:", "apotheosis:"
m.shaped("relic_vault", ["GCG", "MVM", "GCG"], G="gold_ingot", C=A2 + "meta_crystal", M=AP + "mysterious_scrap_metal", V=A2 + "vault_1")
m.shaped("meta_salvager", ["GSG", "MKM", "GCG"], G="gold_ingot", S=AP + "salvaging_table", M=AP + "timeworn_fabric", K=A2 + "core_2", C="grindstone")
m.shaped("meta_reforger", ["GSG", "MKM", "GCG"], G="gold_block", S=AP + "simple_reforging_table", M=AP + "luminous_crystal_shard", K=A2 + "core_3", C="anvil")
m.shaped("gem_loom", ["GSG", "MKM", "GCG"], G="gold_block", S=AP + "gem_cutting_table", M=AP + "gem_dust", K=A2 + "core_3", C="loom")
m.shaped("boss_altar", ["GDG", "BKB", "OOO"], G="gold_block", D=AP + "gem_dust", B="netherite_ingot", K=A2 + "core_3", O="crying_obsidian")
m.shaped("creative_gem", ["PGP", "ECE", "PNP"], P=AP + "godforged_pearl", G=AP + "gem_tyrannical", E=AP + "gem_vampiric", C=A2 + "creative_core", N="nether_star")

# --- words ---
for i, k in enumerate(("Common", "Uncommon", "Rare", "Epic", "Mythic")): m.says({f"rarity.{i}": k})
m.says({"affix.any": "Any affix", "affix.crit_c": "Crit chance", "affix.crit_d": "Crit damage", "affix.lifesteal": "Life steal", "affix.def": "Defense", "affix.dr": "Less damage", "affix.mine": "Mining speed", "affix.arrow": "Arrow damage", "affix.dmg": "Attack damage",
    "stat.weapon": "+%s attack damage", "stat.ranged": "+%s arrow damage", "stat.armor": "+%s defense", "stat.shield": "+%s defense", "stat.tool": "+%s mining speed", "line.crit_c": "+%s percent crit chance", "line.crit_d": "+%s percent crit damage", "line.lifesteal": "+%s percent life steal", "line.def": "+%s defense", "line.dr": "-%s percent damage taken", "line.mine": "+%s mining speed", "line.arrow": "+%s arrow damage", "line.dmg": "+%s attack damage",
    "sockets": "%s sockets", "gem.in": "In a socket: %s",
    "missing": "Needs the mod Apotheosis", "take": "Click to take it", "put": "Click it in your inventory to put it in", "relics": "Relics", "sort.0": "By rarity", "sort.1": "By kind", "sort.2": "By affixes", "sort.3": "By sockets", "only.0": "All", "only.1": "Weapons", "only.2": "Armor", "only.3": "Tools", "only.4": "Gems", "page": "Page %s", "shown": "%s relics",
    "store": "Put away all", "store.text": "Puts all gear and gems of Apotheosis from your inventory into it, but not what is in your hotbar",
    "said.works.relic_vault": "%s relics", "said.full.relic_vault": "No room left", "in": "In", "out": "Out", "stock": "Materials", "stock.in": "Goes in: %s", "vault.near": "Works with the vaults nearby", "vault.none": "No vault within 24 blocks", "cards": "Cards", "card.in": "Click to put in: %s", "card.out": "Click to take out", "card.cards": "50% faster for each",
    "upto": "Takes apart up to", "auto": "Take from the Relic Vault", "auto.salvager": "Takes every relic up to that rarity from the Relic Vault. Gear with gems in it stays", "auto.loom": "Takes equal gems from the Relic Vault and puts the new ones back",
    "said.works.meta_salvager": "Taking gear apart", "said.empty.meta_salvager": "Put in gear or gems", "said.full.meta_salvager": "No room left", "said.keeps.meta_salvager": "What is in it is too good for this setting",
    "want": "Rarity", "affix": "Affix", "start": "Start", "stop": "Stop", "tries": "%s tries so far", "cost": "One try costs", "said.works.meta_reforger": "Trying: %s so far", "said.empty.meta_reforger": "Put in a weapon, a tool or armor", "said.ready.meta_reforger": "Choose, then start", "said.needs.meta_reforger": "Needs more materials", "said.done.meta_reforger": "Done", "piece": "The piece",
    "loom.upto": "Stop at", "said.works.gem_loom": "Joining gems", "said.empty.gem_loom": "Put in two equal gems", "said.needs.gem_loom": "Needs more materials", "said.full.gem_loom": "No room left",
    "call": "Call the boss", "said.ready.boss_altar": "Choose a rarity", "said.needs.boss_altar": "Needs %s Gem Dust", "said.works.boss_altar": "It is coming ...", "said.alive.boss_altar": "The boss is still here", "said.wait.boss_altar": "The altar rests: %s seconds", "said.room.boss_altar": "Needs 3 free blocks above it", "dust": "Gem Dust", "reward": "It drops", "reward.text": "Gear and a gem of this rarity, and two of its material",
    "peaceful": "Nobody answers the call on Peaceful", "gem.done": "All seven gems are in it", "gem.none": "Put a piece with an empty socket into your other hand", "gem.twice": "This piece has a Creative Gem already",
    "boss.0": "Common", "boss.1": "Uncommon", "boss.2": "Rare", "boss.3": "Epic", "boss.4": "Mythic"})
m.done("creative_gem", ["relic_vault", "meta_salvager", "meta_reforger", "gem_loom", "boss_altar", "creative_gem"])
