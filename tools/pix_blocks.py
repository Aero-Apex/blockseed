"""The machines of MetaAE2 and MetaPower: 16 by 16 pictures, moving lights and models with real openings.
Every edge of a model lies on a whole pixel, so all pixels in the world have the same size."""
import json, math
from pix import *
from pix_items import RAINBOW
STEELY = {**TONES, "u": (125, 131, 164), "v": (101, 105, 135)}
def row(r, g, b):
    """Six tones around one colour, from dark to light."""
    c = (r, g, b); d = lambda k: tuple(int(v * k) for v in c); l = lambda k: tuple(int(v + (255 - v) * k) for v in c)
    return [d(.32), d(.52), d(.76), c, l(.42), l(.82)]
WORK = {"miner": row(250, 128, 44), "crafter": row(84, 150, 250), "grower": row(112, 214, 74), "collector": row(172, 104, 250), "port": row(54, 206, 196)}
BLUE, AMBER = row(84, 160, 255), row(255, 168, 66)
def tones(id): return WORK.get(id) or (TIER[int(id[-1])] if id[-1].isdigit() else BLUE if id == "battery" else None)
CREATIVE = {"creative_items", "creative_power"}

# --- the casing ------------------------------------------------------------------------------------------
def casing(caps, gold=False):
    """A light steel frame around a plate; the corners carry the colour of the machine."""
    g = [["2"] * 16 for _ in range(16)]
    for y in range(2, 14):       # brushed metal: short strokes, hardly darker or lighter
        for x in range(2, 14): n = (x // 3 * 7 + y * 5 + x // 3 * y) % 11; g[y][x] = "u" if n in (1, 6) else "v" if n in (3, 9) else "2"
    for i in range(16): g[1][i] = g[i][1] = "3"; g[14][i] = g[i][14] = "2"
    for i in range(16): g[0][i] = g[i][0] = "4"; g[15][i] = g[i][15] = "1"
    for i in range(2, 14): g[2][i] = "1"; g[i][2] = "v" if i > 2 else "1"
    for i in (7, 8): g[0][i] = g[i][0] = "3"; g[1][i] = g[i][1] = "2"; g[14][i] = g[i][14] = "1"
    out = art("\n".join("".join("2" if c in "uv" else c for c in r) for r in g))
    for y in range(16):
        for x in range(16): out[y][x] = (*STEELY[g[y][x]], 255)
    c = GOLD + [GOLD[-1]] if gold else caps; cap = [[4, 3, 3], [3, 3, 2], [3, 2, -1]]
    if gold: c = [GOLD[0], GOLD[1], GOLD[2], GOLD[3], GOLD[4], GOLD[4]]
    for y in range(3):
        for x in range(3):
            k = cap[y][x]
            if k < 0: continue
            for X, Y, dark in ((x, y, 0), (15 - x, y, 1), (x, 15 - y, 1), (15 - x, 15 - y, 2)): out[Y][X] = (*c[max(1, k - dark)], 255)
    return out
def paint(a, text, x0, y0, tier=None): return over(a, art(text, tier, len(text.split()[0])), x0, y0)
def box(a, x0, y0, x1, y1, c, tier=None):
    t = {**STEELY, **(dict(zip("ABCDEF", tier)) if tier else {})}
    for y in range(y0, y1):
        for x in range(x0, x1): a[y][x] = (*t[c], 255)
    return a
def opening(a, x0, y0, x1, y1, gold=False):
    """A hole with a dark back; the rim is dark above and light below, so it looks sunk in."""
    d, l = ("h", "k") if gold else ("1", "4")
    box(a, x0 - 1, y0 - 1, x1 + 1, y0, d); box(a, x0 - 1, y0, x0, y1 + 1, d); box(a, x0, y1, x1 + 1, y1 + 1, l); box(a, x1, y0, x1 + 1, y1, l if not gold else "j")
    box(a, x0, y0, x1, y1, "y"); box(a, x0, y0, x1, y0 + 1, "x"); return box(a, x0, y0, x0 + 1, y1, "x")
def blank(): return [[CLEAR] * 16 for _ in range(16)]
def dot(g, x, y, c): g[y][x] = (*c, 255)
def rainbow(t): t = t % 1 * 6; i = int(t); a, b = RAINBOW[i % 6], RAINBOW[(i + 1) % 6]; return tuple(int(a[k] + (b[k] - a[k]) * (t - i)) for k in range(3))
def shade(c, k): return tuple(int(v + (255 - v) * k) if k > 0 else int(v * (1 + k)) for v in c)
LIGHT = [-.5, -.3, -.12, 0, .22, .6]
def tone(tier, k, x, y, p): return tier[k] if tier else shade(rainbow(p - (x + y) / 26), LIGHT[k])

# --- fronts: the plate, and the frames of its light ------------------------------------------------------------
LAMPS = {1: [7, 8], 2: [5, 6, 9, 10], 3: [4, 5, 7, 8, 10, 11], 4: [3, 4, 6, 7, 8, 9, 11, 12], 0: list(range(3, 13))}
def lamps(g, n, tier, f, frames):
    for i, x in enumerate(LAMPS[n]): dot(g, x, 13, tone(tier, 4 if (i // 2 - f // 2) % max(2, len(LAMPS[n]) // 2) == 0 else 3, x, 13, f / frames))
JEWEL = """
...43...
..5433..
.554332.
55443322
44332211
.433211.
..3221..
...21..."""
def vault(id, n, tier):
    a = opening(casing(tier, not tier), 4, 4, 12, 12, not tier); box(a, 3, 13, 13, 14, "x"); out = []
    for f in range(12):
        g = blank(); lamps(g, n, tier, f, 12)
        for y, r in enumerate(JEWEL.split()):
            for x, c in enumerate(r):
                if c == ".": continue
                k = int(c); glint = x + y - (f * 3 - 4); dot(g, x + 4, y + 4, tone(tier, min(5, k + (1 if glint in (0, 1) else 0)), x, y, f / 12))
        out.append(g)
    return a, out
BOLT = """
....554.
...554..
..554...
.555543.
...543..
..543...
..43....
..3....."""
def generator(id, n, tier):
    a = opening(casing(tier, not tier), 4, 4, 12, 12, not tier); box(a, 3, 13, 13, 14, "x"); out = []
    for x, y in ((4, 4), (11, 4), (4, 11), (11, 11)): box(a, x, y, x + 1, y + 1, "i")
    for f in range(12):
        g = blank(); lamps(g, n, tier, f, 12); weak = f in (5, 9)
        for y, r in enumerate(BOLT.split()):
            for x, c in enumerate(r):
                if c != ".": dot(g, x + 4, y + 4, tone(tier, max(1, min(5, int(c) - (1 if weak else 0) + (1 if y == f - 1 else 0))), x, y, f / 12))
        if f in (3, 4, 9):       # the contacts in the corners flash
            for x, y in ((4, 4), (11, 4), (4, 11), (11, 11)): dot(g, x, y, tone(tier, 5, x, y, f / 12))
        out.append(g)
    return a, out
def battery(tier):
    a = opening(casing(tier), 3, 3, 13, 13); out = []
    for x in (4, 7, 10): box(a, x, 3, x + 2, 4, "j"); box(a, x, 12, x + 2, 13, "h"); box(a, x, 4, x + 2, 12, "z")
    for f in range(12):
        g = blank()
        for i, x in enumerate((4, 7, 10)):
            level = 5 + [0, 0, 1, 1, 1, 0][(f // 2 + i * 2) % 6]
            for y in range(level, 12): up = (y + f + i) % 8 == 0; dot(g, x, y, tier[5 if y == level or up else 4]); dot(g, x + 1, y, tier[4 if y == level or up else 3 if y < 10 else 2])
        out.append(g)
    return a, out
def collector(tier):
    """Rings of light that run inwards."""
    a = opening(casing(tier), 4, 4, 12, 12); out = []
    for f in range(8):
        g = blank()
        for y in range(8):
            for x in range(8):
                r = max(abs(x - 3.5), abs(y - 3.5)) - .5
                if r == 3 and x in (0, 7) and y in (0, 7): continue
                k = [5, 3, 2, 1][int((r + f / 2) % 4)] if r else 5
                if k > 1 or r < 3: dot(g, x + 4, y + 4, tier[max(0, k - (1 if x + y > 8 and k > 1 else 0))])
        out.append(g)
    return a, out
PLANS = ["###.#..#.", "##.##..#.", ".#..#..#.", "####.####", "###......", "#.##.####", "###.#.###", "#.#.#.#.#"]
def crafter(tier):
    a = opening(casing(tier), 3, 3, 13, 13)
    for j in range(3):
        for i in range(3): box(a, 4 + i * 3, 4 + j * 3, 6 + i * 3, 6 + j * 3, "z")
    for k in (6, 9): box(a, k, 3, k + 1, 13, "1"); box(a, 3, k, 13, k + 1, "1")
    out = []
    for plan in PLANS:
        g = blank()
        for k, c in enumerate(plan):
            x, y = 4 + k % 3 * 3, 4 + k // 3 * 3
            if c == "#": dot(g, x, y, tier[5]); dot(g, x + 1, y, tier[4]); dot(g, x, y + 1, tier[4]); dot(g, x + 1, y + 1, tier[3])
        out.append(g)
    return a, out
PLANTS = ["""
..........
..........
..........
..........
..........
....on....
.....m....""", """
..........
..........
..........
.....o....
...on.n...
....nm....
.....m....""", """
..........
.....o....
...on.on..
....nmn...
..on.m.on.
...nnmmn..
.....m....""", """
.....o....
..Qon.onQ.
....nmn...
..on.m.on.
.Q.nnmmn.Q
.....m....
.....m...."""]
def grower(tier):
    a = opening(casing(tier), 3, 3, 13, 13); box(a, 3, 11, 13, 13, "r")
    for x in (4, 7, 8, 11): dot(a, x, 11, WOOD[2])
    for x in (3, 6, 10): dot(a, x, 12, WOOD[0])
    out = []
    for f in range(8):
        g = blank()
        for x in range(3, 13): dot(g, x, 3, PINK[3 if (x + f) % 4 else 2])
        out.append(g)
    return a, out
def plants(): return [paint(blank(), p, 3, 4) for p in PLANTS]
def miner(tier):
    a = opening(casing(tier), 4, 4, 12, 12)
    for i in range(3, 13):       # warning stripes around the hole
        for x, y in ((i, 3), (i, 12), (3, i), (12, i)): a[y][x] = (*(tier[3] if (x + y) // 2 % 2 else DARK[1]), 255)
    return a, [blank()]
def drill(f):
    """Rings that get lighter to the tip, with two bright grooves that turn."""
    g = [[(*STEEL[1], 255)] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            u, v = x - 7.5, y - 7.5; r = int(max(abs(u), abs(v))); turn = (math.atan2(v, u) / math.pi + r * .3 - f / 4) % 1
            g[y][x] = (*STEEL[max(1, min(5, 4 - r // 2 + (1 if turn < .3 else 0 if turn < .55 else -1)))], 255)
    return g
ARROW = [".44.", "4443", ".43.", ".43.", ".43.", ".43.", ".32.", "...."]
def port(tier):
    """In and out: a brighter step runs along each arrow."""
    a = opening(casing(tier), 4, 4, 12, 12); out = []
    for f in range(8):
        g = blank()
        for y in range(8):
            for x in range(4):
                c, d = ARROW[y][x], ARROW[7 - y][x]
                if c != ".": dot(g, x + 4, y + 4, tier[int(c) + (1 if y == 7 - f else 0)])
                if d != ".": dot(g, x + 8, y + 4, AMBER[int(d) + (1 if y == f else 0)])
        out.append(g)
    return a, out

# --- sides, back and top ---------------------------------------------------------------------------------------
def slot(a, x0, x1, y): box(a, x0, y, x1, y + 1, "x"); return box(a, x0, y + 1, x1, y + 2, "4")
def side(tier):
    a = casing(tier); box(a, 3, 6, 13, 7, "1"); box(a, 3, 7, 13, 9, "x"); box(a, 3, 9, 13, 10, "4")
    for x in (4, 9): slot(a, x, x + 3, 4); slot(a, x, x + 3, 11)
    return a
def back(tier):
    a = casing(tier); box(a, 3, 6, 13, 7, "1"); box(a, 3, 7, 13, 9, "x"); box(a, 3, 9, 13, 10, "4"); slot(a, 4, 12, 4); return slot(a, 4, 12, 11)
def strips(tier):
    out = []
    for f in range(10):
        g = blank()
        for x in range(3, 13): d = min((x - 3 - f) % 10, (3 + f - x) % 10); dot(g, x, 7, tier[5 if d == 0 else 4 if d < 3 else 3]); dot(g, x, 8, tier[4 if d == 0 else 3 if d < 3 else 2])
        out.append(g)
    return out
FAN = """
..111111..
.1yyyy341.
11yyy341y1
14yyy41yy1
1344y25331
1332541441
1yy13yyy31
1y133yyy11
.133yyyy1.
..111111.."""
HATCH = """
1111111111
1444444443
1422222232
1421111232
14215u4232
1421u24232
1421444232
1422222232
1433333332
1111111111"""
COIL = """
.hhhhhhhh.
hkjjjjjjih
hj111111ih
hj1jjjj1ih
hj1j11h1ih
hj1j1zh1ih
hj1jhhh1ih
hj111111ih
hiiiiiiihh
.hhhhhhhh."""
def top(tier, look, gold=False):
    a = casing(tier, gold); t = {"fan": FAN, "hatch": HATCH, "coil": COIL}[look].split()
    for y, r in enumerate(t):
        for x, c in enumerate(r):
            if c != ".": a[y + 3][x + 3] = (*STEELY[c], 255)
    return a
def wall(gold):
    """The inside of an opening: dark, a little lighter to the outside."""
    return [[(*(GOLD[0] if gold and y in (0, 15) else DARK[1 if (x // 2) % 2 else 2]), 255) for x in range(16)] for y in range(16)]

def pictures(id):
    t = tones(id); n = int(id[-1]) if id[-1].isdigit() else 0; gold = id in CREATIVE; out = {}
    a, glow = vault(id, n, t) if id.startswith("vault") or id == "creative_items" else generator(id, n, t) if id.startswith("generator") or id == "creative_power" else {"battery": battery, "collector": collector, "crafter": crafter, "grower": grower, "miner": miner, "port": port}[id](t)
    out["front"] = a; look = "coil" if id.startswith("generator") or id in ("battery", "creative_power") else "fan" if id in ("miner", "collector", "port") else "hatch"
    if id != "miner": out["glow"] = glow
    out["top"] = top(t, look, gold); out["wall"] = wall(gold)
    if id in WORK: out["side"], out["back"], out["strip"] = side(t), back(t), strips(t)
    if id == "miner": out["drill"] = [drill(f) for f in range(8)]
    if id == "grower": out["plant"] = plants()
    return out

# --- models ----------------------------------------------------------------------------------------------------
SIDE = {"north": "#front", "south": "#back", "west": "#side", "east": "#side", "up": "#top", "down": "#bottom"}
SIDES = ["north", "south", "west", "east"]
def cube(a, b, tex, only=None, uv=None, glow=0):
    t = tex if isinstance(tex, dict) else {n: tex for n in SIDE}
    e = {"from": list(a), "to": list(b), "faces": {n: {"texture": t[n], **({"uv": uv} if uv else {})} for n in (only or SIDE) if n in t}}
    if glow: e["light_emission"] = glow; e["shade"] = False
    return e
def frame():
    """Twelve beams around the block; what lies between them sits one pixel deeper."""
    e = [([x, 0, z], [x + 2, 16, z + 2]) for x in (0, 14) for z in (0, 14)]
    for y in (0, 14): e += [([2, y, z], [14, y + 2, z + 2]) for z in (0, 14)] + [([x, y, 2], [x + 2, y + 2, 14]) for x in (0, 14)]
    out = []
    for a, b in e:
        faces = {}
        for n, k, end in (("west", 0, 0), ("east", 0, 1), ("down", 1, 0), ("up", 1, 1), ("north", 2, 0), ("south", 2, 1)):
            v = (b if end else a)[k]
            if (a[0] == 2 and k == 0) or (a[2] == 2 and k == 2): continue    # hidden where two beams meet
            faces[n] = {"texture": SIDE[n], **({"cullface": n} if v in (0, 16) else {})}
        out.append({"from": a, "to": b, "faces": faces})
    return out
def plane(face, x0, y0, x1, y1, deep, tex="#glow", glow=15):
    """A sheet of light over one side, `deep` pixels in. x and y as in the picture."""
    d = round(deep - .03, 2); Y0, Y1 = 16 - y1, 16 - y0; r = round(16 - d, 2)
    a, b = {"north": ([16 - x1, Y0, d], [16 - x0, Y1, d]), "south": ([x0, Y0, r], [x1, Y1, r]), "west": ([d, Y0, x0], [d, Y1, x1]), "east": ([r, Y0, 16 - x1], [r, Y1, 16 - x0])}[face]
    return cube(a, b, tex, [face], [x0, y0, x1, y1], glow)
def holed(faces, x0, y0, x1, y1, deep):
    """The body with an opening of this size in each of the given sides."""
    out = []; Y0, Y1 = 16 - y1, 16 - y0
    if faces == ["north"]:
        return [cube([1, 1, deep], [15, 15, 15], SIDE), cube([1, Y1, 1], [15, 15, deep], {**SIDE, "down": "#wall"}, ["north", "up", "west", "east", "down"]), cube([1, 1, 1], [15, Y0, deep], {**SIDE, "up": "#wall"}, ["north", "down", "west", "east", "up"]),
                cube([1, Y0, 1], [16 - x1, Y1, deep], {**SIDE, "east": "#wall"}, ["north", "west", "east"]), cube([16 - x0, Y0, 1], [15, Y1, deep], {**SIDE, "west": "#wall"}, ["north", "west", "east"])]
    out = [cube([deep, Y0, deep], [16 - deep, Y1, 16 - deep], SIDE, SIDES), cube([1, Y1, 1], [15, 15, 15], {**SIDE, "down": "#wall"}), cube([1, 1, 1], [15, Y0, 15], {**SIDE, "up": "#wall"})]
    for X in ((1, x0), (x1, 15)):
        for Z in ((1, x0), (x1, 15)):
            own = {"west": X[0] == 1, "east": X[1] == 15, "north": Z[0] == 1, "south": Z[1] == 15}
            out.append(cube([X[0], Y0, Z[0]], [X[1], Y1, Z[1]], {n: SIDE[n] if own[n] else "#wall" for n in SIDES}, SIDES))
    return out
def shape(ns, id):
    n = lambda k: f"{ns}:block/{id}_{k}"; e = frame(); four = id not in WORK
    tex = dict(front=n("front"), back=n("front"), side=n("front"), top=n("top"), bottom=n("top"), wall=n("wall"), glow=n("glow")) if four else dict(front=n("front"), back=n("back"), side=n("side"), top=n("top"), bottom=n("top"), wall=n("wall"), glow=n("glow"), strip=n("strip"))
    if id == "battery": e += holed(SIDES, 3, 3, 13, 13, 2) + [plane(f, 3, 3, 13, 13, 2) for f in SIDES]
    elif four:
        e += holed(SIDES, 4, 4, 12, 12, 3)
        for f in SIDES: e += [plane(f, 4, 4, 12, 12, 2), plane(f, 3, 13, 13, 14, 1)]
    else:
        e += [plane(f, 3, 7, 13, 9, 1, "#strip") for f in ("west", "east", "south")]
        if id == "miner":
            e += holed(["north"], 4, 4, 12, 12, 4); tex["drill"] = n("drill"); del tex["glow"]
            for r, z0, z1 in ((3, 3, 4), (2, 2, 3), (1, 0, 2)): e.append(cube([8 - r, 8 - r, z0], [8 + r, 8 + r, z1], "#drill", ["north", "west", "east", "up", "down"]))
        elif id == "grower": e += holed(["north"], 3, 3, 13, 13, 3) + [plane("north", 3, 3, 13, 4, 2), plane("north", 3, 4, 13, 11, 2, "#plant", 8)]; tex["plant"] = n("plant")
        elif id == "crafter": e += holed(["north"], 3, 3, 13, 13, 2) + [plane("north", 3, 3, 13, 13, 2)]
        else: e += holed(["north"], 4, 4, 12, 12, 3) + [plane("north", 4, 4, 12, 12, 2)]
    tex["particle"] = tex["side"]
    return {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": tex, "elements": e}

TIME = {"drill": 2, "strip": 4, "plant": 40}
def make(ns, assets, ids):
    """Draws the blocks and writes their models."""
    for old in (assets / "textures/block").glob("*.png*"): old.unlink()
    for i in ids:
        for k, rows in pictures(i).items():
            path = assets / f"textures/block/{i}_{k}.png"
            if isinstance(rows[0][0], tuple): save(path, rows); continue
            save(path, [r for f in rows for r in f]); time = TIME.get(k) or {"crafter": 30, "collector": 3, "port": 3, "grower": 8}.get(i, 4)
            path.with_suffix(".png.mcmeta").write_text(json.dumps({"animation": {"frametime": time}}) + "\n")
        (assets / f"models/block/{i}.json").write_text(json.dumps(shape(ns, i), separators=(",", ":")) + "\n")
def flat(id):
    """The front with its light on, for icons."""
    p = pictures(id); return over(p["front"], p["glow"][0]) if "glow" in p else p["front"]
