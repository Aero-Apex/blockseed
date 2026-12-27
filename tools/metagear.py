"""Writes MetaGear's pictures, item files, recipes and names."""
import json, pathlib, random
import meta_art as art
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parent / "metagear"; A = ROOT / "assets/metagear"; D = ROOT / "data/metagear"
def put(path, v): path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
INK, DARK, MID, HI = (13, 15, 24), (32, 36, 56), (58, 64, 96), (104, 114, 158)
G0, G1, G2 = (92, 56, 200), (150, 104, 255), (222, 204, 255)
C = {"k": INK, "d": DARK, "m": MID, "h": HI, "1": G0, "2": G1, "3": G2, "y": (255, 214, 120), "b": (96, 62, 44), "B": (140, 94, 62)}
PIC = {
"meta_drill": ["           kkk  ", "         kkhhk  ", "       kkhmm2k  ", "      khmm22k   ", "     kmmd2k3k   ", "    khmd2k2mk   ", "    kmd2k2dmk   ", "    kk2k2dmhk   ", "   k3kk2dmhk    ", "  kBk3kdmhk     ", "  kBBkkkkk      ", " kBBk k         ", "kbBk            ", "kbk             ", " k              ", "                "],
"meta_blade": ["             kkk", "            k33k", "           k323k", "          k322k ", "         k322k  ", "        k322k   ", "       k322k    ", "      k322k     ", "  kk k322k      ", "  kmk221k       ", "  kmmk1k        ", "   kmmk         ", "  kBkmmk        ", " kBk kkk        ", "kyk             ", " k              "],
"meta_magnet": ["                ", "  kkkk    kkkk  ", " k333k    k333k ", " k322k    k322k ", " khhhk    khhhk ", " kmmhk    kmmhk ", " kmmhk    kmmhk ", " k22hk    k22hk ", " k22hk    k22hk ", " k122hk  kh221k ", " k1222hkkh2221k ", "  k1222222221k  ", "   k11222211k   ", "    kk1111kk    ", "      kkkk      ", "                "],
"meta_helmet": ["                ", "                ", "    kkkkkkkk    ", "   khhhhhhhmk   ", "  khhmmmmmmmdk  ", "  khmmm22mmmdk  ", "  khmmm33mmmdk  ", "  khmk2222kmdk  ", "  khk322223kdk  ", "  khk1kkkk1kdk  ", "  kmkk    kkdk  ", "  kmk      kdk  ", "  kkk      kkk  ", "                ", "                ", "                "],
"meta_chestplate": ["                ", "  kkkk    kkkk  ", " khhhkk  kkhhmk ", " khmmmhkkhmmmdk ", " kmmmmmmmmmmmdk ", " k2kmmm22mmmk2k ", " kkkmm2332mmkkk ", "   kmm2332mmk   ", "   khmm22mmdk   ", "   khm2mm2mdk   ", "   khmmmmmmdk   ", "   khm2222mdk   ", "   kmmmmmmddk   ", "   kkddddddkk   ", "     kkkkkk     ", "                "],
"meta_leggings": ["                ", "   kkkkkkkkkk   ", "   khhhhhhhmk   ", "   km222222dk   ", "   khmmmmmmdk   ", "   khmmkkmmdk   ", "   khmk  kmdk   ", "   kh2k  k2dk   ", "   kh2k  k2dk   ", "   khmk  kmdk   ", "   khmk  kmdk   ", "   kh2k  k2dk   ", "   kmdk  kddk   ", "   kkkk  kkkk   ", "                ", "                "],
"meta_boots": ["                ", "                ", "                ", "  kkkk    kkkk  ", "  khmk    khmk  ", "  khmk    khmk  ", "  kh2k    k2mk  ", "  khmk    khmk  ", " khmmk    khmmk ", "khmmmk    khmmmk", "k2222k    k2222k", "k3333k    k3333k", "kkkkkk    kkkkkk", "                ", "                ", "                "]}
NAMES = {"meta_drill": ("Meta Drill", "Digs everything, 3 by 3", "Right-click: 3 by 3 on or off. Sneak: one block"), "meta_blade": ("Meta Blade", "Never wears out", ""), "meta_magnet": ("Meta Magnet", "Pulls items to you from 10 blocks away", "Right-click: on or off. Sneak: pause"),
 "meta_helmet": ("Meta Helmet", "See in the dark, breathe under water", ""), "meta_chestplate": ("Meta Chestplate", "Lets you fly", "Jump twice"), "meta_leggings": ("Meta Leggings", "Run faster, fire does nothing", ""), "meta_boots": ("Meta Boots", "Jump higher, falls do nothing", "All four pieces: never hungry, 40% less damage")}
def shape(n, x, y): return DARK if n < .28 else MID if n < .82 else HI
def armour(path, boxes, lights):
    rnd = random.Random(7); px = [[(0, 0, 0, 0)] * 64 for _ in range(32)]
    for x0, y0, w, h in boxes:
        for y in range(y0, y0 + h):
            for x in range(x0, x0 + w):
                edge = y in (y0, y0 + h - 1) or x == x0
                c = art.mix(MID, DARK, (y - y0) / max(1, h) * .7 + rnd.random() * .12)
                px[y][x] = art.rgba(art.mix(c, INK, .55) if edge and y != y0 else art.mix(c, HI, .55) if y == y0 else c)
    for x, y, w, h in lights:
        for j in range(y, y + h):
            for i in range(x, x + w): px[j][i] = art.rgba(G2 if (w > 1 and x < i < x + w - 1) else G1)
    art.png(path, 64, 32, px)
E_ = A / "textures/entity/equipment"
armour(E_ / "humanoid/meta.png", [(8, 0, 8, 8), (0, 8, 32, 5), (0, 13, 8, 3), (8, 13, 2, 3), (14, 13, 2, 3), (16, 13, 16, 3), (20, 16, 8, 4), (16, 20, 24, 11), (44, 16, 4, 4), (40, 20, 16, 7), (4, 26, 0, 0), (0, 26, 16, 6), (8, 16, 4, 4)],
       [(9, 11, 6, 1), (11, 2, 2, 5), (22, 22, 4, 1), (23, 23, 2, 3), (21, 28, 6, 1), (33, 21, 1, 9), (38, 21, 1, 9), (41, 25, 14, 1), (1, 30, 14, 1)])
armour(E_ / "humanoid_leggings/meta.png", [(16, 27, 24, 5), (0, 20, 16, 10), (4, 16, 4, 4)], [(17, 29, 22, 1), (5, 22, 1, 6), (13, 22, 1, 6), (1, 24, 1, 3)])
put(A / "equipment/meta.json", {"layers": {"humanoid": [{"texture": "metagear:meta"}], "humanoid_leggings": [{"texture": "metagear:meta"}]}})
def mod(type, id, n, slot): return {"type": f"minecraft:{type}", "id": f"minecraft:{id}", "amount": n, "operation": "add_value", "slot": slot}
lang = {"itemGroup.metagear": "MetaGear", "metagear.meta_drill.on": "Drill: 3 by 3", "metagear.meta_drill.off": "Drill: one block", "metagear.meta_magnet.on": "Magnet on", "metagear.meta_magnet.off": "Magnet off"}
SOLID = {"!minecraft:max_damage": {}, "!minecraft:damage": {}, "!minecraft:repairable": {}}
def tool(*rules, speed=1.0): return {"rules": [{"blocks": b, "correct_for_drops": True, "speed": s} for b, s in rules], "default_mining_speed": speed, "damage_per_block": 0}
HAND = lambda dmg, spd: [mod("attack_damage", "base_attack_damage", dmg, "mainhand"), mod("attack_speed", "base_attack_speed", spd, "mainhand")]
files = {
 "meta_drill": ("netherite_pickaxe", {"minecraft:tool": tool(*[(f"#minecraft:mineable/{k}", 40.0) for k in ("pickaxe", "axe", "shovel", "hoe")], speed=12.0), "minecraft:attribute_modifiers": HAND(9.0, -2.4) + [mod("block_interaction_range", "metagear_reach", 3.0, "mainhand")]}),
 "meta_blade": ("netherite_sword", {"minecraft:attribute_modifiers": HAND(23.0, -1.8) + [mod("entity_interaction_range", "metagear_reach", 2.0, "mainhand")]}),
 "meta_magnet": ("stick", {})}
for i, (slot, body, part, arm) in enumerate([("head", "helmet", "helmet", 6), ("chest", "chestplate", "chestplate", 12), ("legs", "leggings", "leggings", 9), ("feet", "boots", "boots", 6)]):
    at = f"armor.{part}"
    files[f"meta_{body}"] = (f"netherite_{body}", {"minecraft:equippable": {"slot": slot, "asset_id": "metagear:meta", "equip_sound": "minecraft:item.armor.equip_netherite"},
        "minecraft:attribute_modifiers": [mod("armor", at, arm, slot), mod("armor_toughness", at, 5.0, slot), mod("knockback_resistance", at, .2, slot), mod("max_health", at, 4.0, slot)]})
for id, rows in PIC.items():
    for r in rows: assert len(r) == 16, (id, r, len(r))
    assert len(rows) == 16, id
    art.png(A / f"textures/item/{id}.png", 16, 16, [[art.rgba(C[c]) if c != " " else (0, 0, 0, 0) for c in r] for r in rows])
    held = id in ("meta_drill", "meta_blade")
    put(A / f"models/item/{id}.json", {"parent": f"minecraft:item/{'handheld' if held else 'generated'}", "textures": {"layer0": f"metagear:item/{id}"}})
    put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metagear:item/{id}"}})
    base, parts = files[id]; put(D / f"horizon/item/{id}.json", {"template": f"minecraft:{base}", "rarity": "rare" if id == "meta_magnet" else "epic", "max_stack_size": 1, "components": {**(SOLID if id != "meta_magnet" else {}), **parts}})
    name, about, use = NAMES[id]; lang[f"item.metagear.{id}"] = name; lang[f"metagear.about.{id}"] = about
    if use: lang[f"metagear.use.{id}"] = use
put(D / "horizon/creative_tab/metagear.json", {"title": "itemGroup.metagear", "icon": "metagear:meta_drill", "items": [f"metagear:{i}" for i in PIC]})
for tag, id in {"pickaxes": "meta_drill", "swords": "meta_blade", "head_armor": "meta_helmet", "chest_armor": "meta_chestplate", "leg_armor": "meta_leggings", "foot_armor": "meta_boots"}.items(): put(ROOT / f"data/minecraft/tags/item/{tag}.json", {"values": [f"metagear:{id}"]})
put(A / "lang/en_us.json", lang)
def shaped(out, rows, **key): put(D / f"recipe/{out}.json", {"type": "minecraft:crafting_shaped", "category": "equipment", "pattern": rows, "key": {k: v if ":" in v else "minecraft:" + v for k, v in key.items()}, "result": {"id": f"metagear:{out}", "count": 1}})
M, K = "metaae2:meta_crystal", "metaae2:core_"
shaped("meta_drill", ["MPM", "AKS", " B "], M=M, P="netherite_pickaxe", A="diamond_axe", S="diamond_shovel", K=K + "2", B="blaze_rod")
shaped("meta_blade", [" M ", "MKM", " S "], M=M, K=K + "2", S="netherite_sword")
shaped("meta_magnet", ["R L", "MKM", "IMI"], R="redstone_block", L="lapis_block", M=M, K=K + "1", I="iron_ingot")
for b in ("helmet", "chestplate", "leggings", "boots"): shaped(f"meta_{b}", ["MKM", "MNM", "MEM"] if b == "chestplate" else ["MKM", "MNM"], M=M, K=K + ("4" if b == "chestplate" else "3"), N=f"netherite_{b}", **({"E": "elytra"} if b == "chestplate" else {}))
print("metagear:", len(PIC), "items")
