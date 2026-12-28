#!/usr/bin/env python3
"""Writes the Blockseed mod's data files from content.py and quests.py: python3 tools/build.py"""
import json, pathlib, re, shutil
from content import *
from quests_more import CHAPTERS, GROUPS, ORDERS, SHOP, TRIALS, UPGRADES
import math
ROOT = pathlib.Path(__file__).resolve().parent.parent; MOD = ROOT / "blockseed"; D = MOD / "data/blockseed"; T = MOD / "data/minecraft/tags"
ART = ROOT / "tools/art"
for d in (MOD / "data", MOD / "assets"): shutil.rmtree(d, ignore_errors=True)      # generated folders only
mc = lambda i: i if ":" in i else "minecraft:" + i
snbt = lambda v: json.dumps(v, ensure_ascii=False)
LANG = {}
def j(p, v): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
def fn(name, text): p = D / "function" / (name + ".mcfunction"); p.parent.mkdir(parents=True, exist_ok=True); p.write_text("\n".join(l.strip() for l in text.strip().splitlines()) + "\n")
def tr(key, text, **k): LANG["blockseed." + key] = text; return dict(translate="blockseed." + key, **k)
def spread(pool): return [mc(b) for b, w in pool.items() for _ in range(w)]

# --- the world type
flat = {"type": "minecraft:flat", "settings": {"biome": "blockseed:open_sky", "features": False, "lakes": False, "layers": [{"block": "minecraft:air", "height": 1}], "structure_overrides": []}}
noise = lambda n, src: {"type": "minecraft:noise", "settings": "minecraft:" + n, "biome_source": src}
j(D / "worldgen/world_preset/one_block.json", {"dimensions": {
  "minecraft:overworld": {"type": "minecraft:overworld", "generator": flat},
  "minecraft:the_nether": {"type": "minecraft:the_nether", "generator": noise("nether", {"type": "minecraft:multi_noise", "preset": "minecraft:nether"})},
  "minecraft:the_end": {"type": "minecraft:the_end", "generator": noise("end", {"type": "minecraft:the_end"})}}})
j(T / "worldgen/world_preset/normal.json", {"values": ["blockseed:one_block"]}); LANG["generator.blockseed.one_block"] = "Blockseed: One Block"; LANG["biome.blockseed.open_sky"] = "Open Sky"
spawn = lambda **k: [{"type": "minecraft:" + t, "weight": w, "count": n} for t, (w, n) in k.items()]
j(D / "worldgen/biome/open_sky.json", {"has_precipitation": True, "temperature": 0.7, "downfall": 0.5, "effects": {"water_color": "#3f8fe4"}, "carvers": [], "features": [],
  "attributes": {"minecraft:visual/sky_color": "#6fb1ff", "minecraft:gameplay/natural_mob_spawns": {"modifier": "overlay", "argument": {"spawn_costs": {}, "spawns_by_category": {
    "ambient": [], "axolotls": [], "misc": [], "underground_water_creature": [], "creature": spawn(sheep=(6, 2), cow=(6, 2), chicken=(6, 2), pig=(6, 2)),
    "monster": spawn(zombie=(50, 2), skeleton=(50, 2), spider=(40, 2), creeper=(40, 1), slime=(20, 1), enderman=(12, 1), witch=(6, 1)),
    "water_ambient": spawn(cod=(10, 3), salmon=(6, 2), tropical_fish=(6, 3)), "water_creature": spawn(squid=(8, 2), dolphin=(2, 1))}}}}})

# --- tags
j(T / "function/load.json", {"values": ["blockseed:load"]}); j(T / "function/tick.json", {"values": ["blockseed:tick"]})
AIR = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"]
j(D / "tags/block/gone.json", {"values": AIR + ["minecraft:water", "minecraft:lava", "minecraft:fire", "minecraft:soul_fire", "minecraft:bubble_column"]})
j(D / "tags/block/standable.json", {"values": AIR + ["minecraft:water", "minecraft:torch", "minecraft:short_grass", "minecraft:snow"]})
j(D / "tags/block/low.json", {"values": ["minecraft:chest", "minecraft:soul_sand", "minecraft:mud"]})      # you stand lower than 1 block on these
j(D / "tags/entity_type/fixed.json", {"values": ["minecraft:" + e for e in ("item_frame", "glow_item_frame", "painting", "leash_knot", "item_display", "block_display", "text_display", "interaction", "marker")]})
j(D / "tags/entity_type/loose.json", {"values": ["minecraft:item", "minecraft:experience_orb"]})

# --- gifts
def table(entries, extra=None):
    pools = [{"rolls": 1, "entries": [entry(e)]} for e in entries if e[3] is None]
    some = [e for e in entries if e[3]]
    if some: pools.append({"rolls": {"type": "minecraft:uniform", "min": 1, "max": 2} if extra is None else extra, "entries": [dict(entry(e), weight=e[3]) for e in some]})
    return {"type": "minecraft:chest", "pools": pools}
def entry(e):
    r = {"type": "minecraft:item", "name": mc(e[0])}
    if e[2] > 1: r["modifier"] = {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": e[1], "max": e[2]} if e[1] != e[2] else e[1]}
    return r
for p in PHASES:
    j(D / f"loot_table/gift/{p['id']}.json", table(p["gift"]))
    j(D / f"loot_table/gift/{p['id']}_half.json", table(p["half"] or p["gift"]))
j(D / "loot_table/gift/cache.json", table(CACHE, {"type": "minecraft:uniform", "min": 3, "max": 5}))
j(D / "loot_table/gift/shower.json", table(SHOWER, 1))

# --- load: the phase list, plus what installed mods add
GOOD = re.compile("_ore$|debris|raw_.*_block|budding|(diamond|emerald|lapis|redstone|gold)_block")
def rich(p): return [mc(b) for b in RICH.get(p["id"], []) or [b for b in p["pool"] if GOOD.search(b)]]
rows = []
for n, p in enumerate(PHASES):
    rows.append({"id": p["id"], "color": p["color"], "need": p["need"], "name": f"blockseed.phase.{p['id']}", "line": f"blockseed.line.{p['id']}", "pool": spread(p["pool"]), "visitors": [mc(v) for v in p["visitors"]], "extra": [], "rich": rich(p)})
    tr(f"phase.{p['id']}", p["name"]); tr(f"line.{p['id']}", p["line"])
load = ["scoreboard objectives add bs dummy", "scoreboard objectives add bs_seeds dummy", "scoreboard objectives add bsq trigger", "bossbar add blockseed:phase \"\"", "bossbar set blockseed:phase style notched_10", "bossbar add blockseed:trial \"\"", "bossbar add blockseed:isle \"\"", "bossbar set blockseed:isle style notched_6", "bossbar set blockseed:isle players", "data modify storage blockseed:q has set value {}"]
load += [f"data modify storage blockseed:s phases set value []"] + [f"data modify storage blockseed:s phases append value {snbt(r)}" for r in rows]
index = {p["id"]: n for n, p in enumerate(PHASES)}
for m, v in MODS.items():
    load += [f"execute store result score #mod bs run function blockseed:probe {{block:\"{v['probe']}\"}}", f"execute if score #mod bs matches 2 run function blockseed:with/{m}"]
    lines = [f"data modify storage blockseed:s phases[{index[p]}].pool append value \"{b}\"" for p, pool in v["pool"].items() for b in spread(pool)]
    lines += [f"data modify storage blockseed:s phases[{index[p]}].rich append value \"{b}\"" for p, pool in v["pool"].items() for b in pool if GOOD.search(b)]
    lines += [f"data modify storage blockseed:s phases[{index[p]}].visitors append value \"{b}\"" for p, who in v.get("visit", {}).items() for b in who]
    for p, items in v["gift"].items(): lines += [f"data modify storage blockseed:s phases[{index[p]}].extra append value {{item:\"{v.get('ns', m)}:{i}\"}}" for i in items]
    lines += [f"data modify storage blockseed:q has.{m} set value 1b"]
    fn(f"with/{m}", "\n".join(lines))
last = len(PHASES) - 1
load += [f"data modify storage blockseed:s phases[{last}].{k} append from storage blockseed:s phases[{n}].{k}[]" for n in range(last) for k in ("pool", "visitors", "rich")]
load += ["execute if score #world bs matches 1 unless score #ver bs matches 2.. run function blockseed:first/update", "execute if score #world bs matches 1 unless score #ver bs matches 3.. run function blockseed:first/third", "execute if score #world bs matches 1 run function blockseed:phase/use"]
fn("load", "\n".join(load))
fn("probe", """$execute if block 0 64 0 $(block) run return 2
               return 2""")

# --- every tick
fn("tick", """
  execute unless score #world bs matches 0.. in minecraft:overworld if loaded 0 64 0 run function blockseed:first/look
  execute if score #world bs matches 1 run function blockseed:run
  execute if score #world bs matches 0 as @a unless score @s bsq matches 0 run function blockseed:book/route""")
fn("first/look", """
  scoreboard players set #world bs 0
  execute if biome 0 64 0 blockseed:open_sky run function blockseed:first/plant""")
fn("first/plant", """
  scoreboard players set #world bs 1
  scoreboard players set #total bs 0
  scoreboard players set #step bs 0
  scoreboard players set #phase bs 0
  scoreboard players set #gift bs 0
  function blockseed:first/scores
  setblock 0 63 0 minecraft:barrier
  setblock 0 64 0 minecraft:grass_block
  setworldspawn 0 65 0
  gamerule respawn_radius 0
  function blockseed:phase/use""")
fn("first/scores", "scoreboard players set #ver bs 3\n" + "\n".join(f"scoreboard players set #{k} bs 0" for k in ["rush", "rain", "trial", "wave", "wait", "hall", "hall_wait", "calm", "still", "heart"] + [u[0] for u in UPGRADES]) + "\nscoreboard players set #tune bs -1")
# a world from version 1.0 had eleven phases: move it to the same phase in the longer list
OLD = ["meadow", "grove", "quarry", "foundry", "tides", "frostline", "geode", "ember", "hollow", "starforge", "wildseed"]
fn("first/update", "\n".join(["scoreboard players operation #old bs = #phase bs"] + [f"execute if score #old bs matches {n} run scoreboard players set #phase bs {index[o]}" for n, o in enumerate(OLD)] + ["function blockseed:first/scores"]))
fn("first/third", "scoreboard players set #ver bs 3\ngamerule send_command_feedback true")      # the book has a screen of its own and no longer hides what commands say
TWINS = [(4, 0), (-4, 0), (0, 4)]
SPOTS = [("", 0, 0)] + [(f"if score #twins bs matches {n + 1}.. ", x, z) for n, (x, z) in enumerate(TWINS)]
fn("run", "\n".join(["execute as @a[tag=!blockseed.here] run function blockseed:player/join", "execute as @a[tag=!blockseed.book] run function blockseed:player/open", "execute as @a[tag=!blockseed.v3] run function blockseed:player/third", "execute as @a unless score @s bsq matches 0 run function blockseed:book/route"]
  + [f"execute {w}in minecraft:overworld positioned {x} 64 {z} if loaded ~ ~ ~ if block ~ ~ ~ #blockseed:gone run function blockseed:next" for w, x, z in SPOTS]
  + [f"execute {w}in minecraft:overworld positioned {x} 64 {z} if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:low as @a[gamemode=!spectator,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~" for w, x, z in SPOTS]
  + ["execute as @a[gamemode=!spectator] at @s if dimension minecraft:overworld if entity @s[y=-1100,dy=1020] run function blockseed:player/catch",
     "execute in minecraft:overworld if loaded 0 64 0 positioned 0 65 0 as @a[tag=blockseed.home] run function blockseed:player/homed",
     "scoreboard players add #tick bs 1", "execute if score #rain bs matches 1.. run function blockseed:event/rain", "execute if score #tick bs matches 20.. run function blockseed:second"]))
fn("second", "\n".join(["scoreboard players set #tick bs 0", "execute in minecraft:overworld run bossbar set blockseed:phase players @a[x=0,y=64,z=0,distance=..48]"]
  + [f"execute {w}in minecraft:overworld if loaded {x} 64 {z} run setblock {x} 63 {z} minecraft:barrier keep" for w, x, z in SPOTS]
  + ["execute if score #crown bs matches 1 in minecraft:overworld run function blockseed:book/glow", "execute if score #trial bs matches 1.. run function blockseed:trial/second"]))

# --- players
hello = tr("hello", "One block. Mine it, and it grows back as something new.", color="green")
key = tr("key", "Press %s to open your quest book.", color="yellow"); key["with"] = [{"text": "G", "color": "white"}]
fn("player/join", f"""
  tag @s add blockseed.here
  effect give @s minecraft:slow_falling 3 0 true
  function blockseed:player/home
  advancement grant @s only blockseed:root
  tellraw @s {snbt(hello)}""")
# the book opens once for everyone, also for players who come from a world of version 1.0. Late joiners get the seeds of the phases before them
fn("player/open", f"""
  tag @s add blockseed.book
  scoreboard players set #five bs 5
  scoreboard players operation @s bs_seeds = #phase bs
  scoreboard players operation @s bs_seeds *= #five bs
  scoreboard players set @s bsq 0
  scoreboard players enable @s bsq""")
fn("player/third", f"tag @s add blockseed.v3\ntellraw @s {snbt(key)}\nfunction blockseed:player/late")
fn("player/late", "\n".join(f"execute if score #phase bs matches {n}.. run advancement grant @s only blockseed:phase/{p['id']}" for n, p in enumerate(PHASES)))
# far from the block its chunk may not be loaded: go there first, and find a free spot once it is
fn("player/home", """
  effect give @s minecraft:slow_falling 3 0 true
  execute in minecraft:overworld if loaded 0 64 0 positioned 0 65 0 run return run function blockseed:player/land
  tag @s add blockseed.home
  execute in minecraft:overworld run tp @s 0.5 66 0.5""")
fn("player/homed", """
  tag @s remove blockseed.home
  effect give @s minecraft:slow_falling 3 0 true
  function blockseed:player/land""")
fn("player/land", """
  execute if block ~ ~ ~ #blockseed:standable if block ~ ~1 ~ #blockseed:standable run return run tp @s 0.5 ~ 0.5
  execute positioned ~ ~1 ~ run function blockseed:player/land""")
caught = tr("caught", "The block pulled you back up", color="aqua")
fn("player/catch", f"""
  function blockseed:player/home
  execute if score #soft bs matches 0 run damage @s 6 minecraft:generic
  execute if score #soft bs matches 1 run damage @s 4 minecraft:generic
  execute if score #soft bs matches 2 run damage @s 2 minecraft:generic
  advancement grant @s only blockseed:q/roots/caught
  title @s actionbar {snbt(caught)}
  execute at @s run playsound minecraft:entity.allay.item_given master @s ~ ~ ~ 1 0.8""")

# --- the block grows back (runs at the block, or at one of its twins)
fn("next", """
  scoreboard players add #total bs 1
  scoreboard players add #step bs 1
  execute as @e[type=#blockseed:loose,dx=0,dy=0,dz=0] positioned ~0.5 ~1.1 ~0.5 run function blockseed:lift
  execute as @e[type=!#blockseed:loose,type=!#blockseed:fixed,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
  execute if score #step bs >= #need bs run function blockseed:phase/up
  execute if score #step bs = #half bs run scoreboard players set #gift bs 2
  execute if score #total bs matches 10 run scoreboard players set #gift bs 1
  execute if score #total bs matches 10 run advancement grant @a only blockseed:q/roots/gift
  function blockseed:grow
  execute store result bossbar blockseed:phase value run scoreboard players get #step bs
  particle minecraft:happy_villager ~0.5 ~1.1 ~0.5 0.35 0.1 0.35 0 4
  function blockseed:counts""")
fn("lift", """
  tp @s ~ ~ ~
  data merge entity @s {Motion:[0.0d,0.12d,0.0d]}""")
fn("grow", """
  execute if score #gift bs matches 1.. run return run function blockseed:gift/phase with storage blockseed:s now
  execute if score #rush bs matches 1.. run return run function blockseed:event/ore
  execute store result score #roll bs run random value 1..1000
  execute if score #roll bs <= #caches bs run return run function blockseed:gift/cache
  execute if score #roll bs matches 989.. if score #total bs matches 60.. unless score #calm bs matches 1 run function blockseed:event/start
  execute store result score #soil bs run random value 1..100
  execute if score #soil bs <= #luck bs run return run function blockseed:pick/rich
  function blockseed:pick/roll with storage blockseed:s now
  function blockseed:pick/take with storage blockseed:s pick
  function blockseed:pick/put with storage blockseed:s pick
  execute if block ~ ~ ~ #blockseed:gone run setblock ~ ~ ~ minecraft:stone
  execute if score #roll bs matches 200..250 if score #total bs matches 8.. unless score #still bs matches 1 run function blockseed:visit/roll with storage blockseed:s now""")
fn("pick/rich", """
  function blockseed:pick/roll_rich with storage blockseed:s now
  function blockseed:pick/take_rich with storage blockseed:s pick
  function blockseed:pick/put with storage blockseed:s pick
  execute if block ~ ~ ~ #blockseed:gone run setblock ~ ~ ~ minecraft:iron_ore""")
fn("pick/roll_rich", "$execute store result storage blockseed:s pick.i int 1 run random value 0..$(good)")
fn("pick/take_rich", "$data modify storage blockseed:s pick.block set from storage blockseed:s now.rich[$(i)]")

# --- events: about one block in ninety starts one
say = lambda key, text, sub, color, sound: f"""title @a times 5 40 15
  title @a subtitle {snbt(tr(key + ".text", sub, color="gray"))}
  title @a title {snbt(tr(key, text, color=color))}
  playsound {sound} master @a ~ ~ ~ 0.8 1"""
fn("event/start", """
  execute store result score #event bs run random value 1..10
  execute if score #event bs matches 1..4 run return run function blockseed:event/bloom
  execute if score #event bs matches 5..7 run return run function blockseed:event/shower
  execute if score #event bs matches 8 run return run function blockseed:event/trader
  execute if score #phase bs matches 2.. unless score #still bs matches 1 run function blockseed:event/ambush""")
fn("event/bloom", f"""
  scoreboard players set #rush bs 20
  scoreboard players operation #more bs = #bloom bs
  scoreboard players operation #more bs *= #ten bs
  scoreboard players operation #rush bs += #more bs
  bossbar set blockseed:phase style progress
  {say("event.bloom", "Ore Bloom", "Only the good blocks grow now", "gold", "minecraft:block.amethyst_block.resonate")}""")
fn("event/ore", """
  scoreboard players remove #rush bs 1
  function blockseed:pick/rich
  particle minecraft:wax_on ~0.5 ~1.1 ~0.5 0.4 0.3 0.4 0 8
  execute if score #rush bs matches 0 run bossbar set blockseed:phase style notched_10""")
fn("event/shower", f"""
  scoreboard players set #rain bs 200
  {say("event.shower", "Falling Gifts", "Look up", "aqua", "minecraft:block.bell.resonate")}""")
fn("event/rain", """
  scoreboard players remove #rain bs 1
  execute store result score #drop bs run random value 1..14
  execute if score #drop bs matches 1 in minecraft:overworld positioned 0 64 0 at @r[distance=..64,gamemode=!spectator] positioned ~ ~7 ~ run function blockseed:event/drop""")
fn("event/drop", """
  loot spawn ~ ~ ~ loot blockseed:gift/shower
  execute as @e[type=minecraft:item,distance=..1] run data merge entity @s {Motion:[0.0d,-0.1d,0.0d]}
  particle minecraft:end_rod ~ ~ ~ 0.2 0.2 0.2 0.02 6""")
fn("event/trader", f"""
  summon minecraft:wandering_trader ~0.5 ~1.05 ~0.5 {{DespawnDelay:12000}}
  {say("event.trader", "A Traveller", "They won't stay long", "blue", "minecraft:entity.wandering_trader.yes")}""")
fn("event/ambush", f"""
  scoreboard players set #gift bs 0
  function blockseed:visit/roll with storage blockseed:s now
  function blockseed:visit/roll with storage blockseed:s now
  function blockseed:visit/roll with storage blockseed:s now
  scoreboard players set #caches bs 1000
  {say("event.ambush", "Unexpected Guests", "A cache for whoever is left standing", "red", "minecraft:entity.evoker.prepare_summon")}""")
fn("pick/roll", "$execute store result storage blockseed:s pick.i int 1 run random value 0..$(last)")
fn("pick/take", "$data modify storage blockseed:s pick.block set from storage blockseed:s now.pool[$(i)]")
fn("pick/put", "$setblock ~ ~ ~ $(block)")
fn("visit/roll", """
  $execute store result storage blockseed:s visit.i int 1 run random value 0..$(guests)
  function blockseed:visit/take with storage blockseed:s visit
  function blockseed:visit/come with storage blockseed:s visit""")
fn("visit/take", "$data modify storage blockseed:s visit.who set from storage blockseed:s now.visitors[$(i)]")
fn("visit/come", "$summon $(who) ~0.5 ~1.05 ~0.5")

# --- gifts
fn("gift/phase", """
  $setblock ~ ~ ~ minecraft:chest{CustomName:{translate:"$(name)"}}
  execute if score #gift bs matches 1 run function blockseed:gift/extras
  $execute if score #gift bs matches 1 run loot insert ~ ~ ~ loot blockseed:gift/$(id)
  $execute if score #gift bs matches 2 run loot insert ~ ~ ~ loot blockseed:gift/$(id)_half
  scoreboard players set #gift bs 0
  playsound minecraft:block.amethyst_block.chime block @a ~ ~ ~ 1.5 1.2
  particle minecraft:end_rod ~0.5 ~1.3 ~0.5 0.3 0.4 0.3 0.02 16""")
fn("gift/cache", f"""
  setblock ~ ~ ~ minecraft:barrel[facing=up]{{CustomName:{snbt(tr("cache", "Small Cache"))},LootTable:"blockseed:gift/cache"}}
  playsound minecraft:block.barrel.open block @a ~ ~ ~ 0.7 1.3
  function blockseed:book/luck""")
fn("gift/extras", "\n".join(l for k in range(9) for l in ("data remove storage blockseed:s give", f"data modify storage blockseed:s give.item set from storage blockseed:s now.extra[{k}].item", f"data modify storage blockseed:s give.slot set value {18 + k}", "function blockseed:gift/extra with storage blockseed:s give")))
fn("give", "$give @s $(i) $(n)")
fn("gift/extra", "$item replace block ~ ~ ~ container.$(slot) with $(item)")

# --- phases
fn("phase/use", """
  execute store result storage blockseed:s at.i int 1 run scoreboard players get #phase bs
  function blockseed:phase/copy with storage blockseed:s at
  execute if score #phase bs matches LAST.. if score #tune bs matches 0.. run function blockseed:phase/tune
  execute store result score #need bs run data get storage blockseed:s now.need
  execute store result score #half bs run data get storage blockseed:s now.need 0.5
  execute store result score #n bs run data get storage blockseed:s now.pool
  execute store result storage blockseed:s now.last int 1 run scoreboard players remove #n bs 1
  execute store result score #n bs run data get storage blockseed:s now.visitors
  execute store result storage blockseed:s now.guests int 1 run scoreboard players remove #n bs 1
  execute store result score #n bs run data get storage blockseed:s now.rich
  execute store result storage blockseed:s now.good int 1 run scoreboard players remove #n bs 1
  function blockseed:book/luck
  execute store result bossbar blockseed:phase max run scoreboard players get #need bs
  execute store result bossbar blockseed:phase value run scoreboard players get #step bs
  function blockseed:phase/bar with storage blockseed:s now""".replace("LAST", str(last)))
fn("phase/tune", """
  execute store result storage blockseed:s at.i int 1 run scoreboard players get #tune bs
  function blockseed:phase/tuned with storage blockseed:s at""")
fn("phase/tuned", "\n".join(f"$data modify storage blockseed:s now.{k} set from storage blockseed:s phases[$(i)].{k}" for k in ("pool", "visitors", "rich")))
fn("phase/copy", "$data modify storage blockseed:s now set from storage blockseed:s phases[$(i)]")
fn("phase/bar", """
  $bossbar set blockseed:phase name {translate:"$(name)"}
  $bossbar set blockseed:phase color $(color)""")
fn("phase/up", f"""
  scoreboard players set #step bs 0
  scoreboard players set #gift bs 1
  scoreboard players add @a bs_seeds 5
  execute if score #phase bs matches {last}.. run return 1
  scoreboard players add #phase bs 1
  function blockseed:phase/use
  function blockseed:phase/tell with storage blockseed:s now""")
fn("phase/tell", """
  title @a times 10 50 20
  $title @a subtitle {translate:"$(line)",color:"gray"}
  $title @a title {translate:"$(name)",color:"$(color)"}
  $advancement grant @a only blockseed:phase/$(id)
  $advancement grant @a only blockseed:q/journey/$(id)
  execute if score #phase bs matches LAST.. run advancement grant @a only blockseed:q/seed/wild
  playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 0.6 1.3""".replace("LAST", str(last)))

exec((ROOT / "tools/book.py").read_text()); RGB_ = eval(re.search(r"RGB = (dict\(.*?\))", (ROOT / "tools/map.py").read_text()).group(1)); rs_ = lambda v: json.dumps(v, ensure_ascii=False); exec((ROOT / "tools/skies.py").read_text()); exec((ROOT / "tools/map.py").read_text())
(MOD / "assets/blockseed").mkdir(parents=True, exist_ok=True); shutil.copy(ROOT / "LICENSE", MOD / "assets/blockseed/license.txt")
j(MOD / "assets/blockseed/lang/en_us.json", dict(sorted(LANG.items())))
n = sum(1 for p in D.rglob("*") if p.is_file()); print(n, "data files,", len(PHASES), "phases,", sum(p["need"] for p in PHASES[:-1]), "blocks to the last one,", sum(len(c["quests"]) for c in CHAPTERS), "quests,", len({b for p in PHASES for b in p["pool"]}), "plain blocks +", len({b for m in MODS.values() for q in m["pool"].values() for b in q}), "from mods")
