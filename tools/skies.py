# Run by build.py after book.py: the six sky islands (tools/islands.py), who lives on them and what they hold.
import sys; sys.path.insert(0, str(ROOT / "tools"))
import islands as isles
from quests import mob
COLORS = {k: tuple(v) for k, v in json.loads((ROOT / "tools/colors.json").read_text()).items()}
BAR = {"aqua": "blue", "light_purple": "purple"}
# id -> (the boss, who comes to help and how many, seeds for a win)
WHO = dict(
  honeyfall=(mob("bee", 1, 90, None, None, "Hive Queen", 4.0, 3, 0.42), [mob("bee", 2, 6, scale=1.3, dmg=1)], 10),
  rustworks=(mob("pillager", 1, 150, "crossbow", "iron", "The Foreman", 1.6, 6), [mob("vindicator", 1, hand="iron_shovel", dmg=2), mob("zombie", 1, armor="chainmail", hand="iron_shovel")], 14),
  coral=(mob("drowned", 1, 200, "trident", "iron", "Captain Brine", 1.7, 6, 0.28), [mob("drowned", 2, armor="leather" if False else "chainmail")], 18),
  frostspire=(mob("breeze", 1, 160, None, None, "The Cold Wind", 1.7, None), [mob("stray", 2, armor="iron")], 24),
  cinderhold=(mob("blaze", 1, 420, None, None, "Furnace Heart", 2.2, 10), [mob("magma_cube", 1, extra="Size:2"), mob("wither_skeleton", 1, hand="stone_sword")], 34),
  starfall=(mob("wither_skeleton", 1, 1000, "netherite_sword", "netherite", "The Fallen Star", 2.2, 20, 0.33), [mob("enderman", 1), mob("wither_skeleton", 1, hand="diamond_sword", armor="diamond")], 60))
rows_i = []
tr("isle.rises", "The clouds part", color="aqua")
tr("guard.gone", "It stood in the way of something here, so it is gone again. All your blocks are back.", color="gray")
for n, (id, name, line, icon, color, opens, boss, rarity, plain, extra, bees) in enumerate(isles.ISLES):
    s = isles.BUILD[id](); data, lo, size = isles.structure(s, 5141); p = D / f"structure/isle/{id}.nbt"; p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(data)
    (MOD / "assets/blockseed/textures/gui/sprites/isle").mkdir(parents=True, exist_ok=True); isles.picture(s, MOD / f"assets/blockseed/textures/gui/sprites/isle/{id}.png", COLORS)
    tr(f"isle.{id}", name); tr(f"isle.{id}.text", line); who, helpers, pay = WHO[id]; key = boss.lower().replace(" ", "_"); tag = f"blockseed.isle{n}"
    hue = LIGHT.get(color, color); mark = lambda c, *t: c.replace('Tags:["blockseed.foe"', "Tags:[" + ",".join(json.dumps(x) for x in ("blockseed.foe", *t)))
    fn(f"isle/{n}/boss", "\n".join([mark(summon(who, .5, .5, True), tag, f"apotheosis:boss_{rarity}"), f"bossbar set blockseed:isle color {BAR.get(color, color)}", f"bossbar set blockseed:isle max {who['hp']}", f"bossbar set blockseed:isle value {who['hp']}",
      f"bossbar set blockseed:isle name {snbt(tr('boss.' + key, boss, color='gold'))}", f"title @a[distance=..48] title {snbt(tr('boss.' + key, boss, color='gold'))}", f"title @a[distance=..48] subtitle {snbt(tr(f'isle.{id}', name, color=hue))}", "playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3"]))
    flat_ = [m for m in helpers for _ in range(m["n"])]
    fn(f"isle/{n}/help", "\n".join(mark(summon(m, x, z), f"{tag}h") for m, (x, z) in zip(flat_, ring(len(flat_), 4, n))) + "\nplaysound minecraft:entity.evoker.prepare_summon hostile @a[distance=..48] ~ ~ ~ 0.6 1.3")
    fn(f"isle/{n}/won", f"""
      advancement grant @a[distance=..64] only blockseed:q/islands/{id}_boss
      scoreboard players add @a[distance=..64] bs_seeds {pay}
      execute as @a[distance=..64] run loot give @s loot blockseed:isle/{id}_boss
      title @a[distance=..64] title {snbt(tr("trial.victory", "Victory", color="green"))}
      title @a[distance=..64] subtitle {snbt(tr('boss.' + key, boss, color='gold'))}
      playsound minecraft:ui.toast.challenge_complete master @a[distance=..64] ~ ~ ~ 1 1
      execute as @e[type=#blockseed:splits,tag={tag}h] run data merge entity @s {{Size:0}}
      kill @e[tag={tag}h]
      bossbar set blockseed:isle players""")
    fn(f"isle/{n}/come", f"""
      advancement grant @s only blockseed:q/islands/{id}
      effect give @s minecraft:slow_falling 3 0 true
      effect give @s minecraft:resistance 4 4 true
      title @s times 10 50 20
      title @s subtitle {snbt(tr(f"isle.{id}.text", line, color="gray"))}
      title @s title {snbt(tr(f"isle.{id}", name, color=hue))}
      playsound minecraft:block.amethyst_block.chime master @s ~ ~ ~ 1 0.7
      playsound minecraft:item.elytra.flying master @s ~ ~ ~ 0.25 1.6""")
    j(D / f"loot_table/isle/{id}.json", {"type": "minecraft:chest", "pools": [{"rolls": {"type": "minecraft:uniform", "min": 3, "max": 4}, "entries": [dict(entry(e), weight=5 if k < 4 else 1) for k, e in enumerate(plain)]}]})
    j(D / f"loot_table/isle/{id}_rich.json", {"type": "minecraft:chest", "pools": [{"rolls": 1, "entries": [entry(e)]} for e in plain]})
    j(D / f"loot_table/isle/{id}_boss.json", table([("golden_apple", 1, 1 + n // 2, None), ("experience_bottle", 6 + 6 * n, 12 + 8 * n, None), ("diamond", 1 + n, 2 + 2 * n, None), (plain[2][0], plain[2][1], plain[2][2], 3), (plain[4][0], plain[4][1], plain[4][2], 3)] + ([("netherite_scrap", 1, n - 2, None)] if n > 3 else [])))
    rel = lambda p: f"[{p[0]}, {p[1]}, {p[2]}]"
    loot = [(e.startswith("!"), *e.lstrip("!").split()) for e in extra]
    rows_i.append(f"    Isle {{ id: {rs_(id)}, color: 0x{RGB_[color]:08X}, opens: {index[opens]}, lo: {rel(lo)}, size: {rel(size)}, arrive: {rel(s.arrive)}, boss: {rel(s.boss)}, boss_name: {rs_(key)}, seeds: {pay}, quest: {NUM['islands', id]}, won: {NUM['islands', id + '_boss']}, "
                  f"chests: &[{', '.join(f'({rel(c)}, {str(bool(c[3])).lower()})' for c in s.chests)}], nests: &[{', '.join(f'({rel(p)}, {rs_(b)})' for p, b in zip(s.nests, bees))}], loot: &[{', '.join(f'({str(a).lower()}, {rs_(i)}, {k})' for a, i, k in loot)}] }},")
fn("isle/angry", """
  execute as @e[type=#blockseed:angers,tag=blockseed.foe,distance=..90] at @s run data modify entity @s angry_at set from entity @p[distance=..48,gamemode=!spectator,gamemode=!creative] UUID
  execute as @e[type=#blockseed:angers,tag=blockseed.foe,distance=..90] run data merge entity @s {HasStung:0b,anger_end_time:9000000000L}""")
# --- the towers of Apotheosis come with an empty chest: early, middle and late phases (guard.rs puts it in)
for n, plain in enumerate((
    [("iron_ingot", 4, 8, None), ("cooked_beef", 4, 8, None), ("experience_bottle", 4, 8, None), ("arrow", 12, 24, None), ("golden_apple", 1, 1, 2), ("gold_ingot", 3, 6, 3), ("name_tag", 1, 1, 1)],
    [("gold_ingot", 6, 12, None), ("golden_carrot", 6, 12, None), ("experience_bottle", 8, 16, None), ("diamond", 1, 3, None), ("golden_apple", 1, 2, 3), ("emerald", 4, 8, 2), ("saddle", 1, 1, 1)],
    [("diamond", 3, 6, None), ("golden_apple", 2, 3, None), ("experience_bottle", 16, 32, None), ("ender_pearl", 4, 8, 3), ("netherite_scrap", 1, 1, 2), ("gold_block", 2, 4, 2)])):
    j(D / f"loot_table/tower/{n}.json", table(plain))
j(D / "tags/entity_type/angers.json", {"values": ["minecraft:bee", "minecraft:polar_bear", "minecraft:enderman"]})
# --- the Crown of Creation: the block glows for everyone, forever
fn("book/crown", f"""
  scoreboard players set #crown bs 1
  {say("crown", "Crown of Creation", "Look at the block", "gold", "minecraft:ui.toast.challenge_complete")}
  function blockseed:book/glow
  execute at @s run summon minecraft:firework_rocket ~ ~1 ~ {{LifeTime:20,FireworksItem:{{id:"minecraft:firework_rocket",count:1,components:{{"minecraft:fireworks":{{explosions:[{{shape:"large_ball",colors:[I;16766812,16774550],fade_colors:[I;16777215],has_trail:1b,has_twinkle:1b}}]}}}}}}}}""")
glow = [f"execute {w}positioned {x} 64 {z} if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:open unless entity @e[type=minecraft:block_display,tag=blockseed.glow,distance=..1.5] run summon minecraft:block_display ~ ~ ~ {{Tags:[\"blockseed.glow\"],Glowing:1b,glow_color_override:16766812,brightness:{{sky:15,block:15}},block_state:{{Name:\"minecraft:gold_block\"}},transformation:{{left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],scale:[0.98f,0.92f,0.98f],translation:[-0.49f,0.01f,-0.49f]}}}}" for w, x, z in SPOTS]
j(D / "tags/block/open.json", {"values": ["minecraft:chest", "minecraft:light", *[{"id": f"metabees:{b}_nest", "required": False} for b in __import__("bees").NESTS]]})
fn("book/glow", "\n".join([f"execute {w}positioned {x} 64 {z} if block ~ ~ ~ #blockseed:open run kill @e[type=minecraft:block_display,tag=blockseed.glow,distance=..1.5]" for w, x, z in SPOTS] + glow + [f"execute {w}positioned {x} 64 {z} if loaded ~ ~ ~ run particle minecraft:{k} ~ ~0.6 ~ {a} {b} {a} {v} {m}" for w, x, z in SPOTS for k, a, b, v, m in (("end_rod", .55, .5, .01, 3), ("wax_on", .6, .5, 0, 4))]))
