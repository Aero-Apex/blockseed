"""Writes MetaMobs' data, models, names and pictures, and src/mobs.rs."""
from gen import *
import mobs
m = Mod("metamobs", "MetaMobs")
n = lambda k: f"metamobs:block/{k}"
T = mobs.table()
MORE = dict(armadillo=[("armadillo_scute", 1, 1, 500)], turtle=[("turtle_scute", 1, 1, 150)], chicken=[("egg", 0, 1, 1000)], goat=[("goat_horn", 1, 1, 40)], sniffer=[("torchflower_seeds", 1, 1, 300), ("pitcher_pod", 1, 1, 300)], bee=[("honeycomb", 1, 1, 500)],
    frog=[("ochre_froglight", 1, 1, 150), ("verdant_froglight", 1, 1, 150), ("pearlescent_froglight", 1, 1, 150)], allay=[("amethyst_shard", 1, 1, 500)], fox=[("sweet_berries", 0, 2, 1000)], creaking=[("resin_clump", 1, 3, 1000)], endermite=[("ender_pearl", 1, 1, 100)], silverfish=[("cobblestone", 1, 2, 1000)],
    vex=[("iron_nugget", 0, 2, 1000)], piglin=[("gold_nugget", 0, 3, 1000)], piglin_brute=[("gold_ingot", 0, 1, 1000)], pillager=[("arrow", 0, 2, 1000)], axolotl=[("clay_ball", 0, 1, 1000)], cat=[("rabbit_foot", 1, 1, 30)], sulfur_cube=[("gunpowder", 0, 2, 1000)], bat=[("glow_berries", 0, 1, 500)], wolf=[("bone", 0, 1, 1000)], ocelot=[("cocoa_beans", 0, 1, 1000)], camel=[("cactus", 0, 1, 1000)], happy_ghast=[("dried_ghast", 1, 1, 30)], tadpole=[("slime_ball", 0, 1, 300)])
LESS = dict(evoker={"totem_of_undying": 200}, ravager={"saddle": 250})
def fine(id):
    d = [(i, max(0, a), b, LESS.get(id, {}).get(i, c)) for i, a, b, c in T[id]["drops"] if i != "tipped_arrow"] + MORE.get(id, [])
    return [(i if i != "wool" else "@wool", a, b, c) for i, a, b, c in d]
q = json.dumps
def f(v): return f"{v:.2f}"
def entry(id):
    v = T[id]; lo, hi = v["lo"], v["hi"]; o = v["over"]; up = f'Some(("minecraft:{o[0]}", "entity/{o[1]}"))' if o else "None"
    gives = ", ".join(f'({q(i if i[0] == "@" else "minecraft:" + i)}, {a}, {b}, {c})' for i, a, b, c in fine(id))
    return (f'    Mob {{ id: "minecraft:{id}", layer: "minecraft:{v["layer"]}", skin: "entity/{v["skin"]}", over: {up}, '
            f'mid: [{f((lo[0] + hi[0]) / 2)}, {f(hi[1])}, {f((lo[2] + hi[2]) / 2)}], high: {f(hi[1] - lo[1])}, wide: {f(max(hi[0] - lo[0], hi[2] - lo[2]))}, xp: {v["xp"]}, wild: {str(v["wild"]).lower()}, a: 0x{(v["a"][0] << 16 | v["a"][1] << 8 | v["a"][2]):06X}, b: 0x{(v["b"][0] << 16 | v["b"][1] << 8 | v["b"][2]):06X}, '
            f'drops: &[{gives}] }},\n')
(m.root / "src").mkdir(parents=True, exist_ok=True)
(m.root / "src/mobs.rs").write_text("//! Written by tools/metamobs.py: how each creature looks in a cage and what it gives.\n"
    "pub struct Mob {\n    pub id: &'static str, pub layer: &'static str, pub skin: &'static str, pub over: Option<(&'static str, &'static str)>,\n    /// The middle of its feet and its size, in the model's units.\n    pub mid: [f32; 3], pub high: f32, pub wide: f32,\n"
    "    pub xp: i64, pub wild: bool, pub a: i32, pub b: i32,\n    /// Item, least, most, how often in a thousand.\n    pub drops: &'static [(&'static str, i64, i64, u64)],\n}\npub const MOBS: &[Mob] = &[\n" + "".join(entry(k) for k in T) + "];\n")

# --- items: a net on a short handle, empty and with something in it ---
ROPE = row(226, 208, 176)
NET = """
.........0000...
.......0033330..
......03...2230.
.....03..2..230.
.....032...2230.
......03322330..
.....0k000000w..
....0kgw.w.w.w..
...0kg.w.w.w.w..
..0kg...w.w.w...
.0kg....w.w.w...
0hg......w.w....
0h.......w.w....
0.........w.....
................
................"""
def net():
    g = blank()
    for y, r in enumerate(NET.split()):
        for x, c in enumerate(r):
            if c == ".": continue
            wood = y > 5 and x < 8 - max(0, y - 6) + 0 and c != "w"
            if c == "w": g[y][x] = (*ROPE[4 if (x + y) % 2 else 3], 255)
            elif c == "2" and 2 <= y <= 4 and 7 <= x <= 11: g[y][x] = (*ROPE[2], 255)
            elif c in "0123": g[y][x] = (*(WOOD[0] if wood else CRIMSON[int(c) + 1]), 255)
            else: g[y][x] = (*{"k": (176, 124, 82), "g": WOOD[2], "h": WOOD[1]}[c], 255)
    return g
def shape_of(text):          # white shapes, coloured by the creature
    g = blank()
    for y, r in enumerate(text.split()):
        for x, c in enumerate(r):
            if c != ".": v = {"1": 150, "2": 200, "3": 240}[c]; g[y + 6][x + 6] = (v, v, v, 255)
    return g
BODY = shape_of(".333332\n3333222\n3332222\n.33222.\n..222..\n..121..")
SPOT = shape_of(".......\n..3.2..\n.1.....\n....3..\n...2...\n.......")
m.item("mob_net", "Mob Net", net(), "Use it on a creature to catch it. Monsters must be weakened to half their health first", "uncommon", 16)
m.item("full_net", "Full Mob Net", net(), "Goes into a Mob Cage. Used on a block, it lets the creature out", "rare", 1)
m.tex("full_net_body", BODY, kind="item"); m.tex("full_net_spot", SPOT, kind="item")
put(m.A / "models/item/full_net.json", {"parent": "minecraft:item/generated", "textures": {"layer0": "metamobs:item/full_net_body", "layer1": "metamobs:item/full_net_spot", "layer2": "metamobs:item/full_net"}})
tint = lambda i, c: {"type": "minecraft:custom_model_data", "index": i, "default": c}
put(m.A / "items/full_net.json", {"model": {"type": "minecraft:model", "model": "metamobs:item/full_net", "tints": [tint(0, 0xE2485A), tint(1, 0x701828), {"type": "minecraft:constant", "value": -1}]}})

# --- the cages: a steel floor and roof with a red lamp ring, bars between them ---
def plate(gold, f=0):
    a = casing(CRIMSON, gold)
    for y in range(4, 12):
        for x in range(4, 12):
            edge = x in (4, 11) or y in (4, 11)
            if edge: k = (x + y + f) % 4 < 2; c = CRIMSON[4 if k else 3] if not gold else rainbow((x + y) / 22 + f / 12); a[y][x] = (*c, 255)
            else: a[y][x] = (*STEELY["1" if (x + y) % 2 else "2"], 255)
    return a
def rim(gold): a = casing(CRIMSON, gold); return a
from pix_blocks import rainbow
for id, gold in (("mob_cage", False), ("creative_cage", True)):
    m.tex(id + "_plate", [plate(gold, f) for f in range(12 if gold else 4)], 4 if gold else 6); m.tex(id + "_rim", rim(gold))
    tones, caps = ([GOLD[4], GOLD[3], GOLD[2], GOLD[1]], [VIOLET[5], VIOLET[4], VIOLET[3], VIOLET[2]]) if gold else ([STEELY[c] for c in "4321"], [CRIMSON[5], CRIMSON[4], CRIMSON[3], CRIMSON[1]])
    m.tex(id + "_bar", [[(*(caps if y in (2, 3, 12, 13) else tones)[x % 4], 255) for x in range(16)] for y in range(16)])
    P, R, B = n(id + "_plate"), n(id + "_rim"), n(id + "_bar")
    slab = lambda y0, y1: [cube([0, y0, 0], [16, y1, 16], {"up": "#plate", "down": "#plate", **{s: "#rim" for s in SIDES}})]
    posts = [cube([x, 2, z], [x + 2, 14, z + 2], "#rim", SIDES) for x in (0, 14) for z in (0, 14)]
    W = .6; bars = [cube([x, 2, z], [x + W, 14, z + W], "#bar", SIDES) for z in (.5, 14.9) for x in (5, 10.4)] + [cube([x, 2, z], [x + W, 14, z + W], "#bar", SIDES) for x in (.5, 14.9) for z in (5, 10.4)]
    m.model(id, {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {"plate": P, "rim": R, "bar": B, "particle": R}, "elements": slab(0, 2) + slab(14, 16) + posts + bars})
m.block("mob_cage", "Mob Cage", "Put a Full Mob Net into it: it gives what the creature drops, and experience", light=6, occludes=False)
m.block("creative_cage", "Creative Cage", "Four creatures at once, ten times as fast, with twice the experience", light=12, occludes=False)

# --- recipes ---
A2 = "metaae2:"
m.shaped("mob_net", [" SS", " SS", "I  "], 1, S="string", I="gold_ingot")
m.shaped("mob_cage", ["ICI", "BKB", "ICI"], I="iron_block", C=A2 + "meta_crystal", B="iron_bars", K=A2 + "core_2")
m.shaped("creative_cage", ["CSC", "HMH", "CSC"], C="mob_cage", S="nether_star", H="wither_skeleton_skull", M=A2 + "creative_core")

# --- words ---
for id in ("mob_cage", "creative_cage"): m.says({f"said.works.{id}": "Working", f"said.full.{id}": "No room left for the drops", f"said.empty.{id}": "Put a Full Mob Net into it", f"said.none.{id}": "This creature drops nothing"})
m.says({"net": "Creature", "nets": "Creatures", "net.in": "Click a Full Mob Net in your inventory", "net.out": "Click to take the net out", "gives": "What it gives", "out": "Drops", "xp": "Experience: %s", "xp.take": "Click to take it", "cards": "Cards",
    "card.in": "Click to put in: %s", "card.out": "Click to take out", "card.cards": "50% faster for each", "vault.near": "Sends the drops to the vault nearby", "vault.none": "No Meta Vault within 24 blocks", "often": "%s of 100 times", "round": "One round takes %s seconds", "holds": "Holds: %s",
    "caught": "Caught: %s", "no.room": "There is no room for it here", "no.boss": "This one can't be caught", "no.strong": "Too strong still: weaken it to half its health", "no.yours": "It belongs to somebody else", "no.rider": "Not while somebody rides it", "no.jar": "Use a Bee Jar for bees like this", "free": "%s is free again", "nothing": "Nothing"})
m.done("mob_net", ["mob_net", "mob_cage", "creative_cage"])
