"""Writes MetaBees' data, models, names and pictures."""
import random, colorsys
from gen import *
from bees import *
m = Mod("metabees", "MetaBees")
n = lambda k: f"metabees:block/{k}"
ns = lambda i: f"metabees:{i}"
HON = HONEY
WAXY = [(108, 58, 14), (156, 90, 20), (206, 132, 30), (238, 172, 52), (252, 206, 92), (255, 236, 160)]
PLANK = [(84, 54, 28), (116, 78, 42), (150, 106, 60), (182, 136, 80), (206, 162, 102), (226, 188, 130)]
def ramps(id): b = BEES[id]; return row(*b["body"]), row(*b["stripe"])
def noise(seed): r = random.Random(seed); return [[r.random() for _ in range(64)] for _ in range(64)]

# --- the bee: a 64 by 64 picture for the boxes in src/model.rs ---
def bee_skin(id):
    A, S = ramps(id); g = [[CLEAR] * 64 for _ in range(64)]; q = noise(hash(id) % 999 if False else sum(map(ord, id)))
    def face(x, y, w, h, f):
        for j in range(h):
            for i in range(w):
                c = f(i, j)
                if c is not None: g[y + j][x + i] = (*c, 255) if len(c) == 3 else c
    fuzz = lambda i, j, k: (1 if q[j][i] > .82 else -1 if q[j][i] < .16 else 0) + k
    def stripe(z): return z % 3 == 1 if False else z in (2, 3, 6, 7)
    def body(z, j, i, light):      # z runs from the head to the tail
        t = S if stripe(z) else A; return t[max(0, min(5, fuzz(i, j + z, light)))]
    W, H, D = 8, 7, 9              # the body
    face(D, 0, W, D, lambda i, j: body(D - 1 - j, i, i, 4 if 1 < i < 6 else 3))              # top
    face(D + W, 0, W, D, lambda i, j: body(D - 1 - j, i, i + 9, 1))                         # belly
    face(0, D, D, H, lambda i, j: body(D - 1 - i, j, i, 4 if j < 2 else 3 if j < 5 else 2))  # one side
    face(D + W, D, D, H, lambda i, j: body(i, j, i + 3, 4 if j < 2 else 3 if j < 5 else 2))  # the other
    face(D, D, W, H, lambda i, j: A[max(0, min(5, fuzz(i, j, 4 if j < 2 else 3)))])          # front
    face(D + W + D, D, W, H, lambda i, j: S[2 if j < 2 else 1])                              # back
    # the head 6 x 5 x 3 at 0,20: big dark eyes with a glint, two rosy cheeks
    X, Y = 0, 20; w, h, d = 6, 5, 3; F = [max(0, k) for k in range(6)]
    face(X + d, Y, w, d, lambda i, j: A[4 if j else 3]); face(X + d + w, Y, w, d, lambda i, j: A[1]); face(X, Y + d, d, h, lambda i, j: A[3 if j < 3 else 2]); face(X + d + w, Y + d, d, h, lambda i, j: A[3 if j < 3 else 2]); face(X + d + w + d, Y + d, w, h, lambda i, j: A[2])
    EYE = ["......", "ew..we", "ee..ee", "ep..pe", ".cmmc."]
    def look(i, j):
        c = EYE[j][i]; return {"e": (26, 20, 34), "w": (250, 250, 255), "p": (70, 52, 88), "c": (244, 142, 132), "m": A[2]}.get(c, A[4 if j < 1 else 3])
    face(X + d, Y + d, w, h, look)
    face(24, 20, 8, 4, lambda i, j: S[1 if (i + j) % 3 else 2])       # feelers and legs
    face(36, 20, 8, 4, lambda i, j: (60, 48, 56))                     # the sting
    # the full pouches: a drop of what it carries, 2 x 2 x 2 at 0,30
    face(0, 30, 8, 4, lambda i, j: A[5 if (i + j) % 4 == 0 else 4])
    # the collar 9 x 2: soft fur in a lighter tone, at 0,36
    face(0, 36, 40, 12, lambda i, j: A[5 if q[j][i] > .55 else 4])
    return g
def wing_skin():
    g = [[CLEAR] * 32 for _ in range(32)]
    SHAPE = ["..#####.", ".######.", "########", "########", ".#######", "..#####."]
    for y, r in enumerate(SHAPE):
        for x, c in enumerate(r):
            if c == "#": edge = y in (0, 5) or x in (0, 7) or r[max(0, x - 1)] == "." or r[min(7, x + 1)] == "."; g[y][x] = (255, 255, 255, 235 if edge else 150 if (x + y) % 3 else 205)
    for y in range(6): g[y][8:16] = list(reversed(g[y][0:8]))
    for y in range(8, 24):          # the crystal on a metabee's back
        for x in range(32): k = (x * 7 + y * 5) % 11; v = 255 if k < 3 else 222 if k < 7 else 188; g[y][x] = (v, v, v, 255)
    return g
for id in BEES: m.tex(f"bee_{id}", bee_skin(id), kind="entity")
m.tex("bee_wings", wing_skin(), kind="entity")

# --- items: every bee in its jar, every comb, honeys ---
JAR = """
.....hhhhhh.....
.....ghhhhi.....
....w......w....
...w........w...
..w..........w..
..w.v........w..
..w.v........w..
..w..........w..
..w..........w..
..w..........w..
..w..........w..
..w........v.w..
..w.......vv.w..
...w........w...
....wwwwwwww....
................"""
MINI = """
...WW.WW..
..WXXWXXW.
...XWWXW..
..AASAAS..
.eAASAASA.
.AAASAASAt
.pAASAAS..
..l.l.l..."""
def jar(id=None):
    glass = [(196, 226, 240), (232, 246, 252)]; g = blank()
    for y, r in enumerate(JAR.split()):
        for x, c in enumerate(r):
            if c in "ghi": g[y][x] = (*PLANK["ghi".index(c) * 1 + 2], 255)
            elif c == "w": g[y][x] = (*glass[0 if y > 7 else 1], 255)
            elif c == "v": g[y][x] = (*glass[1], 255)
            elif 1 < y < 14 and 2 < x < 13 and not (y < 4 and (x < 5 or x > 10)): g[y][x] = (180, 214, 232, 70)
    if id:
        A, S = ramps(id); meta = BEES[id]["group"] > 0
        for y, r in enumerate(MINI.split()):
            for x, c in enumerate(r):
                k = 4 if y < 5 else 3
                col = {"A": A[k], "S": S[2 if y < 5 else 1], "e": (26, 20, 34), "p": (244, 142, 132), "t": (60, 48, 56), "l": S[0], "W": A[5] if meta else (236, 244, 250), "X": A[4] if meta else (206, 224, 238)}.get(c)
                if col: g[y + 4][x + 3] = (*col, 255)
    return g
COMB = """
................
......pppp......
.....pqqqqp.....
..pppqrrrrsppp..
.pqqqsrxxrsqqqp.
.qrrrrsxxsrrrrs.
.qrxxrqssqrxxrs.
.qrxxrsppsrxxrs.
.sqrrsqrrqsrrss.
..sssqrrrrqsss..
.pqqqsrxxrsqqqp.
.qrrrrsxxsrrrrs.
.qrxxrqssqrxxrs.
.sqrrsppppqrrss.
..ssss....ssss..
................"""
def comb(id):
    A, S = ramps(id); d = {"p": A[5], "q": A[4], "r": A[3], "s": A[2], "x": S[2]}
    if BEES[id]["group"] == 0: d.update(p=WAXY[5], q=WAXY[4], s=WAXY[2])
    return [[CLEAR if c == "." else (*d[c], 255) for c in r] for r in COMB.split()]
def rainbow(rows, base):
    """The same picture with its colours running round the wheel."""
    out = []
    for f in range(12):
        g = []
        for y, r in enumerate(rows):
            line = []
            for x, p in enumerate(r):
                if p[3] < 255 or max(p[:3]) - min(p[:3]) < 14 and base != "all": line.append(p); continue
                h = ((x + y) / 32 + f / 12) % 1; l = (0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2]) / 255; c = colorsys.hls_to_rgb(h, min(.9, .25 + l * .6), .85); line.append((*[int(v * 255) for v in c], 255))
            g.append(line)
        out.append(g)
    return out
for id, b in BEES.items():
    basic = b["group"] == 0; rare = ["common", "rare", "epic"][b["group"]]
    m.item(f"{id}_bee", b["name"], rainbow(jar(id), "some") if id == "prism" else jar(id), "", rare, 16)
    m.item(f"{id}_comb", b["name"].replace(" Bee", " Comb"), rainbow(comb(id), "all") if id == "prism" else comb(id), "", rare, 64, template="minecraft:honeycomb")
m.item("bee_jar", "Bee Jar", jar(), "Use it on a bee or a Wild Nest to catch a bee. It lets a bee out again on the ground", "common", 16)
DROP = """
................
.......55.......
.......54.......
......5443......
......5443......
.....554433.....
.....544433.....
....55444332....
....5w444332....
...5ww4443322...
...5w44433322...
...4444333221...
...4443333221...
....33332221....
.....222211.....
................"""
def drops(t): return [[CLEAR if c == "." else (255, 250, 226, 255) if c == "w" else (*t[int(c)], 255) for c in r] for r in DROP.split()]
m.item("honey_drop", "Honey Drop", drops(WAXY), "The Comb Press makes it. Bees need it to breed", "common", 64)
POT = """
................
.....ssssss.....
....sTTTTTTs....
.....uuuuuu.....
....gGGGGGGg....
...g55444433g...
..g5w44444332g..
..g5w44443332g..
..gLLLLLLLLLLg..
..gLMMMMMMMMLg..
..gLMMMMMMMMLg..
..gLLLLLLLLLLg..
..g4443333221g..
...g33322221g...
....gggggggg....
................"""
def pot(t, mark):
    c = {"s": (150, 106, 60), "T": (226, 188, 130), "u": (116, 78, 42), "g": (226, 240, 246), "G": (206, 226, 238), "L": (250, 240, 214), "M": mark, "w": (255, 252, 236)}
    return [[CLEAR if k == "." else (*(c[k] if k in c else t[int(k)]), 255) for k in r] for r in POT.split()]
FX = lambda *e: {"minecraft:food": {"nutrition": 6, "saturation": 7.2, "can_always_eat": True}, "minecraft:consumable": {"consume_seconds": 1.2, "animation": "drink", "sound": "minecraft:item.honey_bottle.drink", "has_consume_particles": False, "on_consume_effects": [{"type": "minecraft:apply_effects", "effects": [{"id": "minecraft:" + i, "duration": s * 20, "amplifier": a, "show_particles": False, "show_icon": True} for i, s, a in e]}]}, "minecraft:use_remainder": {"id": "minecraft:glass_bottle"}}
HONEYS = {"swift": ("Swift Honey", "redstone", row(236, 74, 50), "Speed II and Haste II for 3 minutes", FX(("speed", 180, 1), ("haste", 180, 1))),
          "stone": ("Stoneskin Honey", "iron", row(206, 196, 186), "Resistance II for 2 minutes", FX(("resistance", 120, 1))),
          "ember": ("Ember Honey", "ember", row(255, 128, 34), "Fire does nothing to you for 5 minutes", FX(("fire_resistance", 300, 0), ("strength", 120, 0))),
          "ender": ("Ender Honey", "ender", row(46, 170, 150), "Soft falls and high jumps for 5 minutes", FX(("slow_falling", 300, 0), ("jump_boost", 300, 2))),
          "tide": ("Tide Honey", "lapis", row(70, 120, 232), "Breathe and see under water for 5 minutes", FX(("water_breathing", 300, 0), ("night_vision", 300, 0), ("dolphins_grace", 300, 0))),
          "royal": ("Royal Honey", "gold", row(252, 196, 50), "Heals you and gives ten more hearts for 2 minutes", FX(("instant_health", 1, 2), ("absorption", 120, 4), ("regeneration", 30, 1)))}
for k, (name, bee, t, text, comps) in HONEYS.items(): m.item(f"{k}_honey", name, pot(t, t[2]), text, "rare", 16, template="minecraft:honey_bottle", components=comps)
BOOK = """
................
...hhhhhhhhhh...
..hiiiiiiiiiih..
..hiiiiiiiiijh..
..hiipqqqpiijw..
..hipqrxrqpijw..
..hiqrxxxrqijw..
..hiqrxxxrqijw..
..hipqrxrqpijw..
..hiipqqqpiijw..
..hiiiiiiiiijw..
..hiiiiiiiiijw..
..hjjjjjjjjjjw..
..hwwwwwwwwwww..
...hhhhhhhhhhh..
................"""
c = {"h": (84, 40, 20), "i": (150, 78, 36), "j": (116, 58, 28), "w": (244, 234, 208), "p": WAXY[5], "q": WAXY[4], "r": WAXY[3], "x": WAXY[1]}
m.item("bee_album", "Bee Album", [[CLEAR if k == "." else (*c[k], 255) for k in r] for r in BOOK.split()], "Every bee there is, where it lives and how to breed it", "common", 1)

# --- Wild Nests: a paper hive of three rings in the colours of its bees ---
def nest_side(id):
    A, S = ramps(id); q = noise(len(id) * 31 + ord(id[0])); g = blank()
    for y in range(16):
        for x in range(16):
            band = (y + (1 if x % 8 in (3, 4) else 0) + (1 if x % 8 in (2, 3, 4, 5) else 0)) % 4; k = [4, 3, 3, 1][band] + (1 if q[y][x] > .85 else -1 if q[y][x] < .12 else 0)
            t = [PLANK[i] if (y // 4) % 2 else tuple((PLANK[i][j] + A[i][j]) // 2 for j in range(3)) for i in range(6)]; g[y][x] = (*t[max(0, min(5, k))], 255)
    return g
def nest_front(id):
    g = nest_side(id); A, S = ramps(id)
    for y in range(16):
        for x in range(16):
            r = ((x - 7.5) ** 2 / 1.1 + (y - 8.5) ** 2) ** .5
            if r < 2.6: g[y][x] = (28, 16, 12, 255)
            elif r < 3.7: g[y][x] = (*A[5 if y < 8 else 3], 255)
    return g
def nest_top(id):
    A, S = ramps(id); g = blank()
    for y in range(16):
        for x in range(16): r = int(max(abs(x - 7.5), abs(y - 7.5))); g[y][x] = (*(PLANK if r % 3 else A)[[4, 3, 3, 2, 3, 2, 2, 1][r]], 255)
    return g
NEST = [([4, 14, 4], [12, 16, 12]), ([2, 11, 2], [14, 14, 14]), ([1, 5, 1], [15, 11, 15]), ([2, 2, 2], [14, 5, 14]), ([4, 0, 4], [12, 2, 12])]
def nest_model(id):
    e = [cube(a, b, {"north": "#front" if i == 2 else "#side", "south": "#side", "west": "#side", "east": "#side", "up": "#top", "down": "#top"}, uv=None) for i, (a, b) in enumerate(NEST)]
    e.append(cube([5, 6, 0], [11, 7, 1], "#top", ["north", "up", "down", "west", "east"]))
    return {"parent": "minecraft:block/block", "textures": {"front": n(f"nest_{id}_front"), "side": n(f"nest_{id}_side"), "top": n(f"nest_{id}_top"), "particle": n(f"nest_{id}_side")}, "elements": e}
for id in NESTS:
    m.tex(f"nest_{id}_front", nest_front(id)); m.tex(f"nest_{id}_side", nest_side(id)); m.tex(f"nest_{id}_top", nest_top(id)); m.model(f"{id}_nest", nest_model(id))
    m.block(f"{id}_nest", BEES[id]["name"].replace(" Bee", "") + " Nest", "Wild bees live here. Use a Bee Jar on it", template="minecraft:oak_planks", states={"facing": list(FACING)}, models=m.facing(f"{id}_nest"), tool="axe", hardness=0.6, explosion_resistance=0.6, sounds="minecraft:beehive", occludes=False, top={"shapes": {"default": [[.0625, 0, .0625, .9375, 1, .9375]]}})
    put(m.D / f"loot_table/blocks/{id}_nest.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": ns(f"{id}_comb"), "modifier": {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 2, "max": 4}}}]}]})

# --- the Apiary: a wooden hive on legs ---
def planks(k=0, seed=3):
    q = noise(seed); g = blank()
    for y in range(16):
        for x in range(16):
            e = y % 4; v = [4, 3, 3, 1][e] + (-1 if (x + (y // 4) * 5) % 8 == 0 and e < 3 else 0) + (1 if q[y][x] > .9 else 0); g[y][x] = (*PLANK[max(0, min(5, v + k))], 255)
    return g
def gate(g):
    for x in range(4, 12): dot(g, x, 9, (40, 24, 14)); dot(g, x, 10, (28, 16, 10))
    for x in range(3, 13): dot(g, x, 11, PLANK[5]); dot(g, x, 8, PLANK[1])
    for y, r in enumerate(["..5555..", ".545545.", ".554455.", "..4334.."]):      # a small comb as its sign
        for x, k in enumerate(r):
            if k != ".": dot(g, 4 + x, 3 + y, WAXY[int(k)])
    return g
def honey_glow(full):
    """Honey that runs down over the front."""
    out = []
    LONG = [3, 5, 4, 7, 6, 3, 8, 5, 4, 6, 3, 5]
    for f in range(8):
        g = blank()
        for i, l in enumerate(LONG):
            l = l + ((f + i * 3) % 8 == 0) if full else max(0, l - 4)
            for y in range(l): dot(g, 2 + i, 4 + y, WAXY[5 if y == 0 or (y + f) % 8 == 0 else 4 if i % 3 else 3])
            if l: dot(g, 2 + i, 4 + l - 1, WAXY[4]); 
        out.append(g)
    return out
m.tex("apiary_front", gate(planks())); m.tex("apiary_side", planks(0, 5)); m.tex("apiary_roof", planks(1, 8)); m.tex("honey_some", honey_glow(False), 5); m.tex("honey_full", honey_glow(True), 5)
def apiary(honey):
    s = {"north": "#front", "south": "#side", "west": "#side", "east": "#side", "up": "#roof", "down": "#side"}
    e = [cube([x, 0, z], [x + 2, 3, z + 2], "#roof") for x in (2, 12) for z in (2, 12)]
    e += [cube([1, 3, 1], [15, 13, 15], s), cube([0, 13, 0], [16, 15, 16], "#roof"), cube([2, 15, 2], [14, 16, 14], "#roof"), cube([4, 4, 0], [12, 5, 1], "#roof", ["north", "up", "down", "west", "east"])]
    t = {"front": n("apiary_front"), "side": n("apiary_side"), "roof": n("apiary_roof"), "particle": n("apiary_side")}
    if honey != "none":
        t["honey"] = n("honey_" + honey); e += [plane(f, 1, 3, 15, 13, .96, "#honey", 6) for f in SIDES]
    return {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": t, "elements": e}
for h in ("none", "some", "full"): m.model("apiary" + ("" if h == "none" else "_" + h), apiary(h))
HIVE = {"facing": list(FACING), "honey": ["none", "some", "full"]}
m.block("apiary", "Apiary", "A home for 3 bees. Put what they shall collect into its Nectar Slot", template="minecraft:oak_planks", states=HIVE, models=m.facing("apiary", honey={"some": "apiary_some", "full": "apiary_full"}), tool="axe", hardness=1.5, explosion_resistance=1200.0, sounds="minecraft:oak_planks", occludes=False)

# --- the Meta Apiary, Honey Bench and Comb Press: machine casings with a honey gold light ---
HEX = ["..55...55...", ".5445.5445..", "5433455433455"[:12], "543224322345", ".4334..4334.", "..44.55.44..", "....5445....", "...543345...", "...543235...", "....4334....", ".....44....."]
def meta_front():
    a = opening(casing(HON), 3, 3, 13, 13); out = []
    CELL = [(4, 4), (8, 4), (6, 7), (10, 7), (4, 10), (8, 10)]
    for f in range(12):
        g = blank()
        for i, (x, y) in enumerate(CELL):
            lit = (f // 2 + i * 2) % 6; k = [5, 4, 3, 3, 3, 4][lit]
            for dx, dy, v in ((1, 0, k), (2, 0, k), (0, 1, k), (3, 1, k - 1), (0, 2, k), (3, 2, k - 1), (1, 2, k - 1), (2, 2, k - 1), (1, 1, k - 2), (2, 1, k - 2)):
                if 3 <= x + dx < 13 and 3 <= y + dy < 13: dot(g, x + dx, y + dy, HON[max(1, v)])
        out.append(g)
    return a, out
a, g = meta_front(); m.tex("meta_apiary_front", a); m.tex("meta_apiary_glow", g, 4)
def comb_top():
    a = casing(HON); box(a, 3, 3, 13, 13, "1")
    for y in range(3, 13):
        for x in range(3, 13):
            u = (x - 3 + (2 if (y - 3) // 3 % 2 else 0)) % 4; v = (y - 3) % 3
            dot(a, x, y, WAXY[4] if v == 0 and u in (1, 2) else WAXY[3] if u in (0, 3) and v else WAXY[1] if v else WAXY[2])
    return a
m.tex("honey_top", comb_top()); m.tex("honey_wall", [[(*DARK[1 if x // 2 % 2 else 2], 255) for x in range(16)] for y in range(16)])
def meta_side():
    a = casing(HON); box(a, 3, 4, 13, 12, "x")
    for i in range(3):
        for y in range(5, 11): dot(a, 5 + i * 3, y, WAXY[3]); dot(a, 6 + i * 3, y, WAXY[2])
    return a
m.tex("honey_side", meta_side())
def casing_model(front, glow, top="honey_top", light=15): 
    t = dict(front=n(front), back=n("honey_side"), side=n("honey_side"), top=n(top), bottom=n("honey_side"), wall=n("honey_wall"), particle=n("honey_side"))
    return {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {**t, "glow": n(glow)}, "elements": frame() + holed(["north"], 3, 3, 13, 13, 2) + [plane("north", 3, 3, 13, 13, 2, glow=light)]}
def with_honey(model, honey):
    if honey == "none": return model
    return {**model, "textures": {**model["textures"], "honey": n("honey_" + honey)}, "elements": model["elements"] + [plane(f, 0, 2, 16, 14, -.02, "#honey", 6) for f in SIDES]}
for h in ("none", "some", "full"): m.model("meta_apiary" + ("" if h == "none" else "_" + h), with_honey(casing_model("meta_apiary_front", "meta_apiary_glow"), h))
m.block("meta_apiary", "Meta Apiary", "A home for 6 bees with 3 Nectar Slots. Takes speed cards and sends combs to a vault", states=HIVE, models=m.facing("meta_apiary", honey={"some": "meta_apiary_some", "full": "meta_apiary_full"}), light=6, occludes=False)
def bench_front():
    a = opening(casing(HON), 3, 3, 13, 13); out = []
    HEART = ["..55.55...", ".5445445..", ".5444443..", "..544443..", "...5443...", "....43....", ".........."]
    for f in range(8):
        g = blank(); up = f in (1, 2, 5)
        for y, r in enumerate(HEART):
            for x, c in enumerate(r):
                if c != ".": dot(g, 3 + x, 5 + y, PINK[min(3, max(0, int(c) - 2 + (0 if up else -1)))] if len(PINK) < 6 else PINK[int(c)])
        out.append(g)
    return a, out
a, g = bench_front(); m.tex("honey_bench_front", a); m.tex("honey_bench_glow", g, 4); m.model("honey_bench", casing_model("honey_bench_front", "honey_bench_glow"))
m.block("honey_bench", "Honey Bench", "Breeds two bees. The parents stay, and with luck a new kind comes out", states={"facing": list(FACING), "working": ["no", "yes"]}, models=m.facing("honey_bench"), light=4, occludes=False)
def press_front():
    a = opening(casing(HON), 3, 3, 13, 13); out = []
    for f in range(8):
        g = blank(); y0 = 3 + [0, 1, 2, 3, 3, 2, 1, 0][f]
        for x in range(4, 12): dot(g, x, y0, STEEL[4]); dot(g, x, y0 + 1, STEEL[2])
        for x in (7, 8):
            for y in range(3, y0): dot(g, x, y, STEEL[3])
        for x in range(4, 12):
            for y in range(max(9, y0 + 2), 12): dot(g, x, y, WAXY[5 if y == max(9, y0 + 2) else 4 if (x + y) % 3 else 3])
        out.append(g)
    return a, out
a, g = press_front(); m.tex("comb_press_front", a); m.tex("comb_press_glow", g, 4); m.model("comb_press", casing_model("comb_press_front", "comb_press_glow", light=10))
m.block("comb_press", "Comb Press", "Turns four combs into what they are made of, and honey", states={"facing": list(FACING), "working": ["no", "yes"]}, models=m.facing("comb_press"), light=4)

# --- wild bees: small flying creatures ---
SMALL = {"template": "minecraft:parrot", "width": 0.6, "height": 0.5, "shadow_radius": 0.22, "shadow_strength": 0.6, "attributes": {"minecraft:max_health": 8.0, "minecraft:flying_speed": 0.45}, "sounds": {"ambient": "minecraft:entity.bee.loop", "hurt": "minecraft:entity.bee.hurt", "death": "minecraft:entity.bee.death", "step": "none", "volume": 0.35, "ambient_interval": 260}}
for id, b in BEES.items():
    put(m.D / f"horizon/entity_type/wild_{id}_bee.json", SMALL); m.lang[f"entity.metabees.wild_{id}_bee"] = b["name"]
    put(m.D / f"loot_table/entities/wild_{id}_bee.json", {"type": "minecraft:entity", "pools": []})
SPAWN = {"meadow": ("#minecraft:is_forest", 8), "timber": ("#minecraft:is_forest", 5), "frost": ("#minecraft:is_taiga", 5), "clay": ("#minecraft:is_river", 5), "sand": ("#minecraft:is_savanna", 5), "stone": ("#minecraft:is_mountain", 5), "slime": ("#minecraft:is_jungle", 5)}
for id, (where, w) in SPAWN.items(): put(m.root / f"data/metabees/neoforge/biome_modifier/wild_{id}.json", {"type": "neoforge:add_spawns", "biomes": where, "spawners": {"type": ns(f"wild_{id}_bee"), "weight": w, "minCount": 1, "maxCount": 2}})

# --- recipes ---
A2 = "metaae2:"
m.shaped("bee_jar", [" S ", "G G", "GGG"], 2, S="#minecraft:wooden_slabs", G="glass_pane")
m.shaped("apiary", ["SSS", "PCP", "L L"], S="#minecraft:wooden_slabs", P="#minecraft:planks", C="honeycomb", L="stick")
m.shaped("meta_apiary", ["IHI", "MAM", "ICI"], I="iron_block", H="honey_block", A="apiary", C=A2 + "core_1", M=A2 + "meta_crystal")
m.shaped("honey_bench", ["PHP", "JCJ", "III"], P="#minecraft:planks", H="honeycomb", J="bee_jar", C="crafting_table", I="iron_ingot")
m.shaped("comb_press", ["III", "PCP", "IBI"], I="iron_ingot", P="piston", C="honeycomb", B="bucket")
m.loose("bee_album", ["book", "honeycomb"])
for k, (_, bee, *_r) in HONEYS.items(): m.shaped(f"{k}_honey", ["DDD", "DBD", " C "], 1, D="honey_drop", B="glass_bottle", C=f"{bee}_comb")
m.shaped("honey_block", ["DD", "DD"], id="honey_block_from_drops", D="honey_drop")
m.loose("honey_bottle", ["honey_drop", "honey_drop", "glass_bottle"], id="honey_bottle_from_drops")

# --- words ---
m.says({"said.works.apiary": "Bees are collecting", "said.empty.apiary": "Put bees into it", "said.nectar.apiary": "Its bees need something to collect", "said.full.apiary": "No room for more combs", "said.night.apiary": "Basic bees rest at night and in the rain",
        "said.works.honey_bench": "Getting along well", "said.early.honey_bench": "Their young comes with the %s phase", "said.idle.honey_bench": "Put two bees into it", "said.none.honey_bench": "These two have no young together", "said.honey.honey_bench": "Needs %s Honey Drops", "said.full.honey_bench": "Take the young bee out first",
        "said.works.comb_press": "Pressing", "said.idle.comb_press": "Put combs into it: four of a kind", "said.full.comb_press": "No room left",
        "bee.works": "Works for its hive", "bees": "Bees", "nectar": "Nectar: what they collect", "combs": "Combs", "cards": "Cards", "bee.slot": "Click a jar with a bee in your inventory", "nectar.slot": "Click a diamond, some iron or another resource", "bee.out": "Click to take it out", "bee.trip": "One trip: %s seconds", "bee.brings": "Brings %s combs each time", "bee.likes": "Collects: %s", "bee.missing": "Nothing here that it collects",
        "bee.rests": "Rests at night and in rain", "bee.never": "Never rests", "near": "A block of it nearby: twice as fast", "comb.of": "Four become: %s", "nectar.keeps": "It is never used up", "card.in": "Click to put in: %s", "card.out": "Click to take it out", "card.cards": "Half as fast again for each",
        "vault.near": "Sends combs to the vault nearby", "vault.none": "No Meta Vault within 24 blocks", "parents": "Parents", "young": "Young", "chance": "Chance", "bench.help": "Two bees of a kind always have young. Some pairs bring a new kind.", "bench.seen": "Pairs you know", "bench.pair": "%s", "bench.unknown": "Another pair to find", "bench.second": "A second bee, or a block a Meadow Bee can learn from",
        "auto": "Fetch combs", "auto.text": "Takes combs out of the vault nearby by itself", "on": "On", "off": "Off", "in": "Combs", "out": "Out", "press.vault": "Sends what it makes to the vault nearby",
        "album.found": "Found", "album.basic": "Basic bees", "album.meta": "Metabees", "album.legend": "The legend", "album.lives": "Lives: %s", "album.bred": "Bred from: %s", "album.taught": "A Meadow Bee learns it from: %s", "album.not": "Not found yet", "album.name": "%s", "pair.chance": "%s in 100", "bench.half": "One parent: %s", "album.any": "Collects anything another bee knows",
        "caught": "Caught: %s", "jar.fight": "This bee fights: a jar is no way out", "jar.room": "No room for a bee here", "nest.empty": "No bee at home. One comes back in a while", "jar.more": "Your inventory is full"})
bees = [f"{i}_bee" for i in BEES]; combs = [f"{i}_comb" for i in BEES]
put(m.root / "data/minecraft/tags/block/beehives.json", {"values": [ns("apiary")]}) if False else None
m.done("diamond_bee", ["apiary", "meta_apiary", "honey_bench", "comb_press", "bee_jar", "bee_album", "honey_drop"] + [f"{k}_honey" for k in HONEYS] + bees + combs + [f"{i}_nest" for i in NESTS])
def rs(v): return json.dumps(v)
def color(c): return "0x%02X%02X%02X" % c
L = ["//! Written by tools/metabees.py from tools/bees.py.", "pub struct Bee { pub id: &'static str, pub name: &'static str, pub group: u8, pub body: u32, pub stripe: u32, pub nectar: &'static [&'static str], pub makes: &'static str, pub n: i64, pub secs: i64, pub lives: &'static str }", f"pub static BEES: [Bee; {len(BEES)}] = ["]
for i, b in BEES.items(): L.append(f"    Bee {{ id: {rs(i)}, name: {rs(b['name'])}, group: {b['group']}, body: {color(b['body'])}, stripe: {color(b['stripe'])}, nectar: &[{', '.join(rs(x) for x in b['nectar'])}], makes: {rs(b['makes'][0])}, n: {b['makes'][1]}, secs: {b['secs']}, lives: {rs(b['lives'])} }},")
L += ["];", "/// Two parents, their child and its chance in percent.", f"pub static PAIRS: [(&str, &str, &str, i64); {len(PAIRS)}] = [{', '.join('(%s, %s, %s, %d)' % (rs(a), rs(b_), rs(c_), p) for a, b_, c_, p in PAIRS)}];", f"pub static TEACH: [(&str, &str); {len(TEACH)}] = [{', '.join('(%s, %s)' % (rs(a), rs(b_)) for a, b_ in TEACH.items())}];"]
(m.root / "src").mkdir(exist_ok=True); (m.root / "src/bees.rs").write_text("\n".join(L) + "\n")
