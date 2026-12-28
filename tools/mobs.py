"""Reads the creatures of the installed game (sizes, health, what they drop) and makes MetaMobs' table of them."""
import json, math, pathlib, struct
from PIL import Image
G = pathlib.Path(__import__("os").environ["HORIZON_RESOURCES"])       # the game's own files: <Horizon>/.local/horizon-client/26.4.1
MODELS = json.load(open(G / "entity-models.json")); TYPES = json.load(open(G / "entity-types.json"))
# creature: picture, (second layer, its picture), a model name that differs
LOOK = dict(allay="allay/allay", armadillo="armadillo/armadillo", axolotl="axolotl/axolotl_lucy", bat="bat/bat", bee="bee/bee", blaze="blaze/blaze", bogged="skeleton/bogged", breeze="breeze/breeze", camel="camel/camel", camel_husk="camel/camel_husk", cat="cat/cat_tabby",
    cave_spider="spider/cave_spider", chicken="chicken/chicken_temperate", cod="fish/cod", copper_golem="copper_golem/copper_golem", cow="cow/cow_temperate", creaking="creaking/creaking", creeper="creeper/creeper", dolphin="dolphin/dolphin", donkey="horse/donkey", drowned="zombie/drowned",
    enderman="enderman/enderman", endermite="endermite/endermite", evoker="illager/evoker", fox="fox/fox", frog="frog/frog_temperate", frostbite="zombie/frostbite", ghast="ghast/ghast", glow_squid="squid/glow_squid", goat="goat/goat", guardian="guardian/guardian", happy_ghast="ghast/happy_ghast",
    hoglin="hoglin/hoglin", horse="horse/horse_brown", husk="zombie/husk", iron_golem="iron_golem/iron_golem", llama="llama/llama_creamy", magma_cube="slime/magmacube", mooshroom="cow/mooshroom_red", mule="horse/mule", nautilus="nautilus/nautilus", ocelot="cat/ocelot", panda="panda/panda",
    parched="skeleton/parched", parrot="parrot/parrot_red_blue", phantom="phantom/phantom", pig="pig/pig_temperate", piglin="piglin/piglin", piglin_brute="piglin/piglin_brute", pillager="illager/pillager", polar_bear="bear/polarbear", pufferfish="fish/pufferfish", rabbit="rabbit/rabbit_brown",
    ravager="illager/ravager", salmon="fish/salmon", sheep="sheep/sheep", shulker="shulker/shulker", silverfish="silverfish/silverfish", skeleton="skeleton/skeleton", skeleton_horse="horse/horse_skeleton", slime="slime/slime", sniffer="sniffer/sniffer", snow_golem="snow_golem/snow_golem", spider="spider/spider",
    squid="squid/squid", stray="skeleton/stray", strider="strider/strider", sulfur_cube="sulfur_cube/sulfur_cube_inner", tadpole="tadpole/tadpole", trader_llama="llama/llama_creamy", turtle="turtle/turtle", vex="illager/vex", vindicator="illager/vindicator", witch="witch/witch",
    wither_skeleton="skeleton/wither_skeleton", wolf="wolf/wolf", zoglin="hoglin/zoglin", zombie="zombie/zombie", zombie_horse="horse/horse_zombie", zombie_nautilus="nautilus/zombie_nautilus", zombie_villager="zombie_villager/zombie_villager", zombified_piglin="piglin/zombified_piglin")
OVER = dict(sheep=("sheep#wool", "sheep/sheep_wool"), slime=("slime#outer", "slime/slime"), drowned=("drowned#outer", "zombie/drowned_outer_layer"), stray=("stray#outer", "skeleton/stray_overlay"), bogged=("bogged#outer", "skeleton/bogged_overlay"), frostbite=("frostbite#outer", "zombie/frostbite_outer_layer"))
MAIN = dict(pufferfish="pufferfish_big", camel_husk="camel")
# drops that hang on more than chance, written by hand: item, least, most, in a thousand
HAND = dict(sheep=[("wool", 1, 1, 1000), ("mutton", 1, 2, 1000)], slime=[("slime_ball", 0, 2, 1000)], magma_cube=[("magma_cream", 0, 1, 1000)])
XP = dict(blaze=10, guardian=10, evoker=10, piglin_brute=20, ravager=20, breeze=10, endermite=3, vex=3, slime=2, magma_cube=2, zoglin=5, shulker=5, iron_golem=0, snow_golem=0, copper_golem=0, bat=0, allay=0)
SKIP = {"player", "ender_dragon", "wither", "warden", "elder_guardian", "villager", "wandering_trader", "giant", "illusioner", "armor_stand", "mannequin"}

def matrix(p):
    x, y, z, rx, ry, rz, sx, sy, sz = p; c, s = math.cos, math.sin
    X = [[1, 0, 0], [0, c(rx), -s(rx)], [0, s(rx), c(rx)]]; Y = [[c(ry), 0, s(ry)], [0, 1, 0], [-s(ry), 0, c(ry)]]; Z = [[c(rz), -s(rz), 0], [s(rz), c(rz), 0], [0, 0, 1]]
    mul = lambda a, b: [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    r = mul(mul(Z, Y), X); return [[r[i][j] * (sx, sy, sz)[j] for j in range(3)] for i in range(3)], (x, y, z)
def points(part, up=lambda v: v):
    r, t = matrix(part["pose"])
    here = lambda v: up([sum(r[i][j] * v[j] for j in range(3)) + t[i] for i in range(3)])
    for poly in part["polygons"]:
        for v in poly: yield here(v[:3])
    for c in part["children"].values(): yield from points(c, here)
def box(layer):
    p = list(points(MODELS[f"minecraft:{layer}"])); return [min(v[i] for v in p) for i in range(3)], [max(v[i] for v in p) for i in range(3)]
def health(id):
    for k, v in TYPES[f"minecraft:{id}"].get("attributes", {}).items():
        if k.endswith("max_health"): return v if isinstance(v, (int, float)) else struct.unpack(">d", bytes.fromhex(v))[0]
    return 20
def colours(id):
    im = Image.open(G / f"assets/minecraft/textures/entity/{LOOK[id]}.png").convert("RGBA"); n = {}
    for r, g, b, a in im.getdata():
        if a > 200: k = (r // 24, g // 24, b // 24); c = n.setdefault(k, [0, 0, 0, 0]); c[0] += 1; c[1] += r; c[2] += g; c[3] += b
    best = sorted(n.values(), reverse=True); mid = lambda c: tuple(x // c[0] for x in c[1:]); a = mid(best[0])
    b = next((mid(c) for c in best[1:] if sum(abs(x - y) for x, y in zip(mid(c), a)) > 90), tuple(x * 2 // 3 for x in a))
    return a, b
def chance(c):
    """How likely a condition holds for a creature a player kills; 0 for one that hangs on something else."""
    if not c: return 1.0
    t = c["type"][10:]
    if t == "killed_by_player": return 1.0
    if t == "random_chance": v = c["chance"]; return v if isinstance(v, (int, float)) else 0
    if t == "random_chance_with_enchanted_bonus": return c["unenchanted_chance"]
    if t == "all_of": return math.prod(chance(x) for x in c["terms"])
    if t == "inverted": return 1.0 if chance(c["term"]) == 0 else 0
    return 0
def span(n): return (n, n) if isinstance(n, (int, float)) else (n.get("min", n.get("value", 1)), n.get("max", n.get("value", 1)))
def drops(id):
    if id in HAND: return HAND[id]
    out = []
    for pool in json.load(open(G / f"data/minecraft/loot_table/entities/{id}.json")).get("pools", []):
        p = chance(pool.get("condition")); es = pool["entries"]; whole = sum(e.get("weight", 1) for e in es)
        for e in es:
            if e["type"] != "minecraft:item": continue
            q = p * chance(e.get("condition")) * e.get("weight", 1) / whole; lo = hi = 1
            for mod in (e["modifier"] if isinstance(e.get("modifier"), list) else [e["modifier"]] if e.get("modifier") else []):
                if mod["type"] == "minecraft:set_count": lo, hi = span(mod["count"])
            if q > 0 and hi > 0 and "disc" not in e["name"]: out.append((e["name"][10:], int(lo), int(hi), round(q * 1000)))
    return out
def table():
    out = {}
    for id in sorted(LOOK):
        lo, hi = box(f"{MAIN.get(id, id)}#main")
        if id in OVER: a, b = box(OVER[id][0]); lo, hi = [min(x, y) for x, y in zip(lo, a)], [max(x, y) for x, y in zip(hi, b)]
        cat = TYPES[f"minecraft:{id}"]["category"]
        a, b = colours(id)
        out[id] = dict(layer=f"{MAIN.get(id, id)}#main", skin=LOOK[id], over=OVER.get(id), lo=lo, hi=hi, hp=health(id), wild=cat == "monster", xp=XP.get(id, 5 if cat == "monster" else 2), a=a, b=b, drops=drops(id))
    return out
if __name__ == "__main__":
    t = table()
    for k, v in t.items(): print(k, "hp", v["hp"], "xp", v["xp"], "size", [round(h - l, 1) for l, h in zip(v["lo"], v["hi"])], v["drops"])
    print("not in it:", sorted(set(p.stem for p in (G / "data/minecraft/loot_table/entities").glob("*.json")) - set(t) - SKIP))
