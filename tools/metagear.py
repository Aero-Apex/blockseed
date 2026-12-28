"""Writes MetaGear's pictures, item files, recipes and names."""
import json, pathlib
import pix_items as pix
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parent / "metagear"; A = ROOT / "assets/metagear"; D = ROOT / "data/metagear"
def put(path, v): path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
NAMES = {"crown_of_creation": ("Crown of Creation", "Made from all five creative goals. Lets you fly", "Wear it, and everything a Meta Helmet does comes with it"), "meta_hammer": ("Meta Hammer", "Digs everything, 5 by 5", "Right-click: 5 by 5 on or off. Sneak: one block"), "meta_bow": ("Meta Bow", "Needs no arrows, is drawn twice as fast and shoots through two", ""), "meta_drill": ("Meta Drill", "Digs everything, 3 by 3", "Right-click: 3 by 3 on or off. Sneak: one block"), "meta_blade": ("Meta Blade", "Never wears out", ""), "meta_magnet": ("Meta Magnet", "Pulls items to you from 10 blocks away", "Right-click: on or off. Sneak: pause"),
 "meta_helmet": ("Meta Helmet", "See in the dark, breathe under water", ""), "meta_chestplate": ("Meta Chestplate", "Lets you fly", "Jump twice"), "meta_leggings": ("Meta Leggings", "Run faster, fire does nothing", ""), "meta_boots": ("Meta Boots", "Jump higher, falls do nothing", "All four pieces: never hungry, 40% less damage")}
E_ = A / "textures/entity/equipment"
upper, legs = pix.worn(); pix.save(E_ / "humanoid/meta.png", upper); pix.save(E_ / "humanoid_leggings/meta.png", legs)
put(A / "equipment/meta.json", {"layers": {"humanoid": [{"texture": "metagear:meta"}], "humanoid_leggings": [{"texture": "metagear:meta"}]}})
def mod(type, id, n, slot): return {"type": f"minecraft:{type}", "id": f"minecraft:{id}", "amount": n, "operation": "add_value", "slot": slot}
lang = {"itemGroup.metagear": "MetaGear", "metagear.meta_drill.on": "Drill: 3 by 3", "metagear.meta_drill.off": "Drill: one block", "metagear.meta_magnet.on": "Magnet on", "metagear.meta_magnet.off": "Magnet off"}
SOLID = {"!minecraft:max_damage": {}, "!minecraft:damage": {}, "!minecraft:repairable": {}}
def tool(*rules, speed=1.0): return {"rules": [{"blocks": b, "correct_for_drops": True, "speed": s} for b, s in rules], "default_mining_speed": speed, "damage_per_block": 0}
HAND = lambda dmg, spd: [mod("attack_damage", "base_attack_damage", dmg, "mainhand"), mod("attack_speed", "base_attack_speed", spd, "mainhand")]
files = {
 "meta_drill": ("netherite_pickaxe", {"minecraft:tool": tool(*[(f"#minecraft:mineable/{k}", 40.0) for k in ("pickaxe", "axe", "shovel", "hoe")], speed=12.0), "minecraft:attribute_modifiers": HAND(9.0, -2.4) + [mod("block_interaction_range", "metagear_reach", 3.0, "mainhand")]}),
 "meta_blade": ("netherite_sword", {"minecraft:attribute_modifiers": HAND(23.0, -1.8) + [mod("entity_interaction_range", "metagear_reach", 2.0, "mainhand")]}),
 "meta_hammer": ("netherite_pickaxe", {"minecraft:tool": tool(*[(f"#minecraft:mineable/{k}", 26.0) for k in ("pickaxe", "axe", "shovel", "hoe")], speed=10.0), "minecraft:attribute_modifiers": HAND(17.0, -3.1) + [mod("block_interaction_range", "metagear_reach", 2.0, "mainhand")]}),
 "meta_bow": ("bow", {}),
 "meta_magnet": ("stick", {})}
for i, (slot, body, part, arm) in enumerate([("head", "helmet", "helmet", 6), ("chest", "chestplate", "chestplate", 12), ("legs", "leggings", "leggings", 9), ("feet", "boots", "boots", 6)]):
    at = f"armor.{part}"
    files[f"meta_{body}"] = (f"netherite_{body}", {"minecraft:equippable": {"slot": slot, "asset_id": "metagear:meta", "equip_sound": "minecraft:item.armor.equip_netherite"},
        "minecraft:attribute_modifiers": [mod("armor", at, arm, slot), mod("armor_toughness", at, 5.0, slot), mod("knockback_resistance", at, .2, slot), mod("max_health", at, 4.0, slot)]})
files["crown_of_creation"] = ("golden_helmet", {"minecraft:equippable": {"slot": "head", "asset_id": "metagear:crown", "equip_sound": "minecraft:item.armor.equip_gold"}, "minecraft:enchantment_glint_override": True,
    "minecraft:attribute_modifiers": [mod("armor", "armor.helmet", 10, "head"), mod("armor_toughness", "armor.helmet", 8.0, "head"), mod("knockback_resistance", "armor.helmet", .3, "head"), mod("max_health", "armor.helmet", 20.0, "head")]})
pix.save(E_ / "humanoid/crown.png", pix.crown_worn()); put(A / "equipment/crown.json", {"layers": {"humanoid": [{"texture": "metagear:crown"}]}})
for id, draw in pix.GEAR.items():
    pix.save(A / f"textures/item/{id}.png", draw())
    held = id in ("meta_drill", "meta_blade", "meta_hammer")
    put(A / f"models/item/{id}.json", {"parent": f"minecraft:item/{'handheld' if held else 'generated'}", "textures": {"layer0": f"metagear:item/{id}"}})
    put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metagear:item/{id}"}})
    base, parts = files[id]; put(D / f"horizon/item/{id}.json", {"template": f"minecraft:{base}", "rarity": "rare" if id == "meta_magnet" else "epic", "max_stack_size": 1, "components": {**(SOLID if id != "meta_magnet" else {}), **parts}})
    name, about, use = NAMES[id]; lang[f"item.metagear.{id}"] = name; lang[f"metagear.about.{id}"] = about
    if use: lang[f"metagear.use.{id}"] = use
# the bow's three steps, twice as fast as the game's own
import copy
for k in range(3):
    pix.save(A / f"textures/item/meta_bow_{k}.png", pix.bow(k + 1)); put(A / f"models/item/meta_bow_{k}.json", {"parent": "minecraft:item/bow", "textures": {"layer0": f"metagear:item/meta_bow_{k}"}})
put(A / "models/item/meta_bow.json", {"parent": "minecraft:item/bow", "textures": {"layer0": "metagear:item/meta_bow"}})
M_ = lambda k: {"type": "minecraft:model", "model": f"metagear:item/meta_bow{k}"}
put(A / "items/meta_bow.json", {"model": {"type": "minecraft:condition", "property": "minecraft:using_item", "on_false": M_(""), "on_true": {"type": "minecraft:range_dispatch", "property": "minecraft:use_duration", "scale": .1, "fallback": M_("_0"), "entries": [{"threshold": .65, "model": M_("_1")}, {"threshold": .9, "model": M_("_2")}]}}})
MODS = {"speed": ("Speed Module", "Dig, run and hit faster. Several add up"), "reach": ("Reach Module", "Reach 1.5 blocks further. Several add up"), "magnet": ("Magnet Module", "Pulls items to you, as the Meta Magnet does"), "sight": ("Night Vision Module", "See in the dark"), "smelt": ("Smelting Module", "Ores come out smelted. For the drill and the hammer"), "bee": ("Bee Friend Module", "Bees never mind you, and wild metabees fly to you")}
for k, (name, about) in MODS.items():
    id = f"module_{k}"; pix.save(A / f"textures/item/{id}.png", pix.module(k)); put(A / f"models/item/{id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"metagear:item/{id}"}}); put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metagear:item/{id}"}})
    put(D / f"horizon/item/{id}.json", {"template": "minecraft:amethyst_shard", "rarity": "rare", "max_stack_size": 16}); lang[f"item.metagear.{id}"] = name; lang[f"metagear.about.{id}"] = about
lang.update({"metagear.meta_hammer.on": "Hammer: 5 by 5", "metagear.meta_hammer.off": "Hammer: one block", "metagear.use.module": "Hold gear in the other hand and use it. Sneak: takes it out again", "metagear.module.free": "Free places for modules: %s", "metagear.module.none": "Hold a piece of MetaGear in your other hand", "metagear.module.in": "The module is in", "metagear.module.out": "The module is out again", "metagear.module.not_in": "This module is not in it", "metagear.module.full": "All three places are taken", "metagear.module.twice": "One of these is enough", "metagear.module.tools": "Only for the drill and the hammer"})
put(D / "horizon/creative_tab/metagear.json", {"title": "itemGroup.metagear", "icon": "metagear:meta_drill", "items": [f"metagear:{i}" for i in [*pix.GEAR, *(f"module_{k}" for k in MODS)]]})
put(ROOT / "data/minecraft/tags/item/enchantable/bow.json", {"values": ["metagear:meta_bow"]})
for tag, id in {"pickaxes": "meta_drill", "swords": "meta_blade", "head_armor": "meta_helmet", "chest_armor": "meta_chestplate", "leg_armor": "meta_leggings", "foot_armor": "meta_boots"}.items(): put(ROOT / f"data/minecraft/tags/item/{tag}.json", {"values": [f"metagear:{id}"] + (["metagear:meta_hammer"] if tag == "pickaxes" else ["metagear:crown_of_creation"] if tag == "head_armor" else [])})
put(A / "lang/en_us.json", lang)
def shaped(out, rows, **key): put(D / f"recipe/{out}.json", {"type": "minecraft:crafting_shaped", "category": "equipment", "pattern": rows, "key": {k: v if ":" in v else "minecraft:" + v for k, v in key.items()}, "result": {"id": f"metagear:{out}", "count": 1}})
M, K = "metaae2:meta_crystal", "metaae2:core_"
shaped("meta_drill", ["MPM", "AKS", " B "], M=M, P="netherite_pickaxe", A="diamond_axe", S="diamond_shovel", K=K + "2", B="blaze_rod")
shaped("meta_blade", [" M ", "MKM", " S "], M=M, K=K + "2", S="netherite_sword")
shaped("meta_hammer", ["NDN", "NKN", " B "], N="netherite_ingot", D="metagear:meta_drill", K=K + "4", B="blaze_rod")
shaped("meta_bow", [" MS", "MKB", " MS"], M=M, S="string", K=K + "2", B="bow")
for k, x in dict(speed="metaae2:speed_card", reach="ender_eye", magnet="metagear:meta_magnet", sight="golden_carrot", smelt="blast_furnace", bee="honey_block").items(): shaped(f"module_{k}", [" M ", "MXM", " M "], M=M, X=x)
shaped("crown_of_creation", ["IXP", "SHC", "NGN"], I="metaae2:creative_items", X="nether_star", P="metapower:creative_power", S="metaseeds:creative_seed", H="golden_helmet", C="metamobs:creative_cage", N="netherite_block", G="metaapotheosis:creative_gem")
shaped("meta_magnet", ["R L", "MKM", "IMI"], R="redstone_block", L="lapis_block", M=M, K=K + "1", I="iron_ingot")
for b in ("helmet", "chestplate", "leggings", "boots"): shaped(f"meta_{b}", ["MKM", "MNM", "MEM"] if b == "chestplate" else ["MKM", "MNM"], M=M, K=K + ("4" if b == "chestplate" else "3"), N=f"netherite_{b}", **({"E": "elytra"} if b == "chestplate" else {}))
print("metagear:", len(pix.GEAR), "items")
