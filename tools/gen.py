"""What the generators of the newer Meta mods share: one class that writes a mod's data, models, names and pictures."""
import json, pathlib, shutil
from pix import *
from pix_blocks import casing, opening, box, dot, blank, frame, holed, plane, cube, SIDE, SIDES, row, STEELY, paint
HERE = pathlib.Path(__file__).resolve().parent
FACING = {"north": 0, "east": 90, "south": 180, "west": 270}
def put(path, v): path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
class Mod:
    def __init__(s, id, name):
        s.id, s.name, s.root = id, name, HERE.parent / id
        s.A, s.D = s.root / f"assets/{id}", s.root / f"data/{id}"
        for d in ("assets", "data"): shutil.rmtree(s.root / d, ignore_errors=True)   # all of it is written here
        s.lang = {f"itemGroup.{id}": name}; s.every, s.mine, s.recipes = [], [], 0
    def say(s, **k): s.lang.update({f"{s.id}.{a.replace('__', '.')}": b for a, b in k.items()})
    def says(s, d): s.lang.update({f"{s.id}.{a}": b for a, b in d.items()})
    def name_of(s, i): return i if ":" in i or i.startswith("#") else (f"{s.id}:{i}" if i in s.every else "minecraft:" + i)
    # --- pictures ---
    def tex(s, name, rows, time=0, kind="block"):
        """One picture, or a list of them that plays, `time` ticks each."""
        p = s.A / f"textures/{kind}/{name}.png"
        if isinstance(rows[0][0], tuple): save(p, rows); return
        save(p, [r for f in rows for r in f]); p.with_suffix(".png.mcmeta").write_text(json.dumps({"animation": {"frametime": time or 4}}) + "\n")
    def model(s, name, v): p = s.A / f"models/block/{name}.json"; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(v, separators=(",", ":")) + "\n")
    # --- things ---
    def item(s, id, name, rows, about="", rarity="uncommon", stack=64, template="minecraft:amethyst_shard", **more):
        s.every.append(id); s.lang[f"item.{s.id}.{id}"] = name
        if about: s.lang[f"{s.id}.about.{id}"] = about
        put(s.D / f"horizon/item/{id}.json", {"template": template, "max_stack_size": stack, "rarity": rarity, **more})
        put(s.A / f"models/item/{id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{s.id}:item/{id}"}})
        put(s.A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"{s.id}:item/{id}"}})
        if rows: s.tex(id, rows, kind="item")
    def block(s, id, name, about="", template="minecraft:iron_block", states=None, models=None, icon=None, drops=True, tool="pickaxe", top=None, **props):
        """`states`: property -> values, the first is the default. `models`: a function from a state to a model entry."""
        s.every.append(id); s.lang[f"block.{s.id}.{id}"] = name
        if about: s.lang[f"{s.id}.about.{id}"] = about
        states = states or {}; v = {"template": template, "properties": {"hardness": 3.0, "explosion_resistance": 1200.0, "sounds": "minecraft:netherite_block", "requires_tool": False, "light": 0, **props}}
        if states: v["state_properties"] = {k: {"type": "enum", "values": x} for k, x in states.items()}; v["default_state"] = {k: x[0] for k, x in states.items()}
        v.update(top or {})
        put(s.D / f"horizon/block/{id}.json", v)
        combos = [{}]
        for k, x in states.items(): combos = [{**c, k: y} for c in combos for y in x]
        pick = models or (lambda c: {"model": f"{s.id}:block/{id}"})
        put(s.A / f"blockstates/{id}.json", {"variants": {",".join(f"{k}={y}" for k, y in sorted(c.items())): pick(c) for c in combos}})
        put(s.A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": icon or f"{s.id}:block/{id}"}})
        put(s.D / f"loot_table/blocks/{id}.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{s.id}:{id}"}]}] if drops else []})
        if tool: s.mine.append((tool, id))
    def facing(s, id, **by):
        """Model entries for a block that looks somewhere; `by` picks another model for a property's value."""
        def pick(c):
            m = id
            for k, names in by.items(): m = names.get(c.get(k), m)
            e = {"model": f"{s.id}:block/{m}"}
            if FACING[c["facing"]]: e["y"] = FACING[c["facing"]]
            return e
        return pick
    # --- recipes ---
    def shaped(s, out, rows, n=1, id=None, **key):
        s.recipes += 1
        put(s.D / f"recipe/{id or out}.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows, "key": {k: s.name_of(v) for k, v in key.items()}, "result": {"id": s.name_of(out), "count": n}})
    def loose(s, out, parts, n=1, id=None):
        s.recipes += 1
        put(s.D / f"recipe/{id or out}.json", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [s.name_of(p) for p in parts], "result": {"id": s.name_of(out), "count": n}})
    def done(s, icon, order=None):
        put(s.D / f"horizon/creative_tab/{s.id}.json", {"title": f"itemGroup.{s.id}", "icon": f"{s.id}:{icon}", "items": [f"{s.id}:{i}" for i in (order or s.every)]})
        for t in {t for t, _ in s.mine}: put(s.root / f"data/minecraft/tags/block/mineable/{t}.json", {"values": [f"{s.id}:{i}" for k, i in s.mine if k == t]})
        put(s.A / "lang/en_us.json", s.lang)
        print(f"{s.id}: {len(s.every)} blocks and items, {s.recipes} recipes, {len(s.lang)} texts")

# --- art they share ---
CYAN = row(70, 206, 232); HONEY = row(250, 176, 40); GREEN = row(118, 214, 78); CRIMSON = row(226, 62, 78); LILAC = row(176, 112, 250)
def glowing(texture, glow, faces=SIDES, body=None, deep=1.0, more=None, extra=None):
    """The framed body of all Meta blocks with a sheet of light on some sides."""
    e = frame() + (body or [cube([1, 1, 1], [15, 15, 15], SIDE)])
    if glow: e += [plane(f, 1, 1, 15, 15, deep) if f in SIDES else cube([1, 16 - deep + .03, 1] if f == "up" else [1, deep - .03, 1], [15, 16 - deep + .03, 15] if f == "up" else [15, deep - .03, 15], "#glow", [f], [1, 1, 15, 15], 15) for f in faces]
    t = texture if isinstance(texture, dict) else {k: texture for k in ("front", "back", "side", "top", "bottom", "wall")}
    if glow: t = {**t, "glow": glow}
    return {"parent": "minecraft:block/block", "render_type": "minecraft:cutout", "textures": {**t, "particle": t["side"], **(extra or {})}, "elements": e + (more or [])}
def stamp(a, text, x0, y0, tier): return paint(a, text, x0, y0, tier)
def jewel(tier, k=(0, 1)):
    """A 16 by 16 face of cut crystal, for hearts that turn."""
    g = blank()
    for y in range(16):
        for x in range(16):
            u, v = x - 7.5, y - 7.5; edge = max(abs(u), abs(v)); d = abs(u) + abs(v)
            n = 1 if edge > 7 else 2 + (1 if u + v < 0 else 0) + (1 if d < 6 else 0) + (1 if d < 3 else 0)
            if abs(abs(u) - abs(v)) < 1 and edge <= 7: n = min(5, n + 1)
            g[y][x] = (*tier[min(5, n)], 255)
    return g
CARD = """
................
.00000000000000.
.05444444444430.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04xxxxxxxxxx20.
.04333333333210.
.03222222222110.
.00000000000000.
..gkgkgkgkgkgg..
..gigigigigigh..
..gggggggggggg.."""
def card(emblem, tier): return paint(art(CARD), emblem, 4, 3, tier)
