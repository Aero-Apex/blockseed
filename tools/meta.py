"""Writes MetaAE2's data and asset files. Run after changing a recipe, a name or a picture."""
import json, pathlib, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent / "metaae2"; A = ROOT / "assets/metaae2"; D = ROOT / "data/metaae2"
def put(path, v): path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")

VAULTS = [("vault_1", "Meta Vault I", "8 kinds of items, 4,096 of each"), ("vault_2", "Meta Vault II", "16 kinds of items, 32,768 of each"),
          ("vault_3", "Meta Vault III", "32 kinds of items, 262,144 of each"), ("vault_4", "Meta Vault IV", "64 kinds of items, 4,194,304 of each"),
          ("creative_items", "Creative Items", "128 kinds of items, no limit. 25,000 of an item make it endless")]
WORKS = [("miner", "Meta Miner", "Mines the block in front, again and again"), ("crafter", "Meta Crafter", "Keeps as many of an item in stock as you ask for"),
         ("grower", "Meta Grower", "Grows every plant whose seed is in the vault"), ("collector", "Meta Collector", "Picks up items lying around"),
         ("port", "Meta Port", "Moves items between the vault and the block in front")]
ITEMS = [("meta_crystal", "Meta Crystal"), ("core_1", "Meta Core I"), ("core_2", "Meta Core II"), ("core_3", "Meta Core III"), ("core_4", "Meta Core IV"),
         ("creative_core", "Creative Core"), ("speed_card", "Meta Speed Card"), ("remote", "Meta Remote")]
FACING = {"north": 0, "east": 90, "south": 180, "west": 270}
TURN = {"miner", "port"}  # these can look up and down as well
lang = {"itemGroup.metaae2": "MetaAE2", "key.category.metaae2": "MetaAE2"}

def block(id, name, text, creative=False):
    lang[f"block.metaae2.{id}"] = name; lang[f"metaae2.about.{id}"] = text
    sides = list(FACING) + (["up", "down"] if id in TURN else [])
    put(D / f"horizon/block/{id}.json", {"template": "minecraft:iron_block",
        "properties": {"hardness": 3.0, "explosion_resistance": 1200.0, "sounds": "minecraft:netherite_block", "requires_tool": False, "light": 10 if creative else 4},
        "state_properties": {"facing": {"type": "enum", "values": sides}}, "default_state": {"facing": "north"}})
    front, side = f"metaae2:block/{id}_front", f"metaae2:block/{id}_side"
    put(A / f"models/block/{id}.json", {"parent": "minecraft:block/orientable_with_bottom", "textures": {"front": front, "side": side, "top": side, "bottom": side}} if id in TURN else
        {"parent": "minecraft:block/cube_column", "textures": {"end": side, "side": front}} if id.startswith("vault") or creative else
        {"parent": "minecraft:block/orientable", "textures": {"front": front, "side": side, "top": side}})
    v = {}
    for f in sides:
        m = {"model": f"metaae2:block/{id}"}
        if f == "up": m["x"] = 270
        elif f == "down": m["x"] = 90
        elif FACING[f]: m["y"] = FACING[f]
        v[f"facing={f}"] = m
    put(A / f"blockstates/{id}.json", {"variants": v})
    put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metaae2:block/{id}"}})
    # A vault keeps what is in it when it is taken away: the code drops it, not a table.
    vault = id.startswith("vault") or creative
    put(D / f"loot_table/blocks/{id}.json", {"type": "minecraft:block", "pools": [] if vault else [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"metaae2:{id}"}]}]})

for id, name, text in VAULTS: block(id, name, text, id == "creative_items")
for id, name, text in WORKS: block(id, name, text)
for id, name in ITEMS:
    lang[f"item.metaae2.{id}"] = name
    put(D / f"horizon/item/{id}.json", {"template": "minecraft:amethyst_shard", "max_stack_size": 1 if id == "remote" else 64, "rarity": "epic" if id == "creative_core" else "rare" if id in ("core_4", "remote") else "uncommon"})
    put(A / f"models/item/{id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"metaae2:item/{id}"}})
    put(A / f"items/{id}.json", {"model": {"type": "minecraft:model", "model": f"metaae2:item/{id}"}})
every = [i for i, *_ in VAULTS + WORKS + ITEMS]
put(D / "horizon/creative_tab/metaae2.json", {"title": "itemGroup.metaae2", "icon": "metaae2:creative_items", "items": [f"metaae2:{i}" for i in every]})
put(ROOT / "data/minecraft/tags/block/mineable/pickaxe.json", {"values": [f"metaae2:{i}" for i, *_ in VAULTS + WORKS]})

# --- recipes: every step costs what the step before brings in ---
have = {p.stem for p in (HERE.parent.parent / "x2/ae2_horizon/assets/ae2/items").glob("*.json")}
def ident(i):
    if i.startswith("#") or ":" not in i: return i if i.startswith("#") else ("metaae2:" + i if i in every else "minecraft:" + i)
    # checked only where AE2 lies unpacked beside this repository
    if have and i.startswith("ae2:"): assert i[4:] in have, i
    return i
def shaped(out, rows, n=1, **key): put(D / f"recipe/{out}.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows, "key": {k: ident(v) for k, v in key.items()}, "result": {"id": f"metaae2:{out}", "count": n}})
shaped("meta_crystal", ["FAF", "ADA", "FAF"], 4, F="ae2:fluix_crystal", A="amethyst_shard", D="diamond")
shaped("core_1", ["CLC", "LKL", "CLC"], C="meta_crystal", L="ae2:logic_processor", K="ae2:cell_component_1k")
shaped("core_2", ["CLC", "KGK", "CKC"], C="meta_crystal", L="ae2:calculation_processor", K="core_1", G="ae2:cell_component_4k")
shaped("core_3", ["CLC", "KGK", "CKC"], C="meta_crystal", L="ae2:engineering_processor", K="core_2", G="ae2:cell_component_16k")
shaped("core_4", ["CLC", "KGK", "CKC"], C="meta_crystal", L="ae2:engineering_processor", K="core_3", G="ae2:cell_component_64k")
shaped("creative_core", ["SKS", "KNK", "SKS"], S="ae2:singularity", K="core_4", N="nether_star")
for n in range(1, 5): shaped(f"vault_{n}", ["IGI", "GKG", "IGI"], I="iron_block" if n < 3 else "meta_crystal", G="ae2:quartz_glass", K=f"core_{n}")
shaped("creative_items", ["NCN", "CKC", "NCN"], N="netherite_block", C="creative_core", K="ae2:controller")
shaped("speed_card", [" C ", "CAC", " R "], C="meta_crystal", A="ae2:speed_card", R="redstone_block")
shaped("miner", ["ICI", "PKP", "IEI"], I="iron_ingot", C="meta_crystal", P="diamond_pickaxe", K="core_1", E="ae2:annihilation_core")
shaped("crafter", ["ICI", "TKT", "IEI"], I="iron_ingot", C="meta_crystal", T="crafting_table", K="core_1", E="ae2:molecular_assembler")
shaped("grower", ["ICI", "BKB", "IEI"], I="iron_ingot", C="meta_crystal", B="bone_block", K="core_1", E="ae2:growth_accelerator")
shaped("collector", ["ICI", "HKH", "IEI"], I="iron_ingot", C="meta_crystal", H="hopper", K="core_1", E="ae2:annihilation_core")
shaped("port", ["ICI", "HKH", "IEI"], I="iron_ingot", C="meta_crystal", H="hopper", K="core_1", E="ae2:storage_bus")
shaped("remote", [" W ", "CKC", " C "], W="ae2:wireless_receiver", C="meta_crystal", K="core_2")

put(A / "lang/en_us.json", {**json.loads((HERE / "meta_lang.json").read_text()), **lang} if (HERE / "meta_lang.json").exists() else lang)
if "noart" not in sys.argv: subprocess.run([sys.executable, str(HERE / "meta_art.py")], check=True)
print("metaae2:", sum(1 for p in ROOT.rglob("*") if p.is_file() and p.suffix in (".json", ".png") and "target" not in p.parts and ".horizon" not in p.parts), "files")
