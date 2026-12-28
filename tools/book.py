# Run by build.py: quests, rewards, shop, upgrades, settings and trials. The book's screen is the mod's own code
# (blockseed/src); it asks the server, and the server runs the functions written here as the player.
NAMES = json.loads((ROOT / "tools/names.json").read_text())       # which items are named as blocks
ALL = [(c, q) for c in CHAPTERS for q in c["quests"]]; NUM = {(c["id"], q["id"]): n for n, (c, q) in enumerate(ALL)}
# other mods' items go through a function that is only read when it runs: without that mod, nothing else breaks
def given(i, k): return f"give @s {i} {k}" if i.startswith(("minecraft:", "blockseed:")) else 'function blockseed:give {i:"%s",n:%d}' % (i, k)
def reward(text):
    r = dict(seeds=0, xp=0, items=[], choice=[])
    one = lambda w: (mc(w.partition("*")[0]), int(w.partition("*")[2] or 1))
    for w in text.split():
        if re.fullmatch(r"\d+s", w): r["seeds"] = int(w[:-1])
        elif re.fullmatch(r"\d+x", w): r["xp"] = int(w[:-1])
        elif "|" in w: r["choice"] = [one(x) for x in w.split("|")]
        else: r["items"].append(one(w))
    return r

# the only thing a player still triggers by a click in the chat: the way home from the trials
fn("book/route", """
  execute store result score #v bs run scoreboard players get @s bsq
  scoreboard players set @s bsq 0
  scoreboard players enable @s bsq
  execute if score #world bs matches 1 if score #v bs matches 5100 run function blockseed:trial/move/0
  execute if score #world bs matches 1 if score #v bs matches 5101 run function blockseed:trial/move/1""")

# --- quests: the texts, and what each reward gives
for c in CHAPTERS:
    tr(f"ch.{c['id']}", c["name"]); tr(f"ch.{c['id']}.text", c["line"])
for n, g in enumerate(GROUPS): tr(f"group.{n}", g)
for n, (c, q) in enumerate(ALL):
    id = f"{c['id']}/{q['id']}"; r = reward(q["reward"])
    tr(f"q.{c['id']}.{q['id']}", q["title"]); tr(f"q.{c['id']}.{q['id']}.text", q["text"])
    fn(f"claim/{n}", "\n".join([f"advancement grant @s only blockseed:got/{id}"] + ([f"scoreboard players add @s bs_seeds {r['seeds']}"] if r["seeds"] else []) + ([f"experience add @s {r['xp']} points"] if r["xp"] else [])
       + [given(i, k) for i, k in r["items"]] + ["playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6"]))

# --- quests as advancements, so the game itself notices them
KINDS = ("item", "many", "all", "kill", "dim", "on", "place", "data", "fn")
def items_of(names): return names[0] if len(names) == 1 and names[0].startswith("#") else [mc(i) for i in names]
def criteria(q):
    kind, *a = q["done"].split(); assert kind in KINDS, q
    inv = lambda p: {"trigger": "minecraft:inventory_changed", "conditions": {"items": [p]}}
    if kind == "item": return {"done": inv({"items": items_of(a)})}
    if kind == "many": return {i: inv({"items": mc(i), "count": {"min": int(a[0])}}) for i in a[1:]}, "any"
    if kind == "all":
        names = [i.split(":")[-1] for i in a]; assert len(set(names)) == len(names), q
        return {i.split(":")[-1]: inv({"items": mc(i)}) for i in a}
    if kind == "kill": return {i: {"trigger": "minecraft:player_killed_entity", "conditions": {"entity": {"type": "minecraft:entity_properties", "entity": "this", "predicate": {"minecraft:entity_type": mc(i)}}}} for i in a}, "any"
    if kind == "dim": return {"done": {"trigger": "minecraft:changed_dimension", "conditions": {"to": mc(a[0])}}}
    if kind == "place": return {i: {"trigger": "minecraft:placed_block", "conditions": {"location": {"type": "minecraft:match_block", "blocks": mc(i)}}} for i in a}, "any"
    if kind == "data": return {"done": inv({"items": mc(a[0]), "predicates": {"minecraft:custom_data": {a[1]: {}}}})}
    return {"done": {"trigger": "minecraft:impossible" if kind == "fn" else mc(a[0])}}
def when(*mods): m = [x for x in mods if x]; return {"neoforge:conditions": [{"type": "neoforge:mod_loaded", "modid": x} for x in dict.fromkeys(m)]} if m else {}
NEEDS = {"infinity_nexus_core": ("infinity_nexus_core", "infinity_nexus_miner", "infinity_nexus_cables")}
mods_of = lambda m: tuple(x for one in m.split() for x in NEEDS.get(one, (one,))) if m else ()
def adv(path, display, crit, parent=None, extra=None):
    a = dict(extra or {}, criteria=crit[0] if isinstance(crit, tuple) else crit)
    if isinstance(crit, tuple): a["requirements"] = [list(crit[0])]
    if display: a["display"] = display
    if parent: a["parent"] = "blockseed:" + parent
    j(D / f"advancement/{path}.json", a)
def shown(icon, title, text, frame="task", **k): return dict(icon={"id": mc(icon)}, title=title, description=text, frame=frame, **k)
NO = {"done": {"trigger": "minecraft:impossible"}}
for c in CHAPTERS:
    cond = mods_of(c["mod"])
    adv(f"q/{c['id']}/root", shown(c["icon"], tr(f"ch.{c['id']}", c["name"]), tr(f"ch.{c['id']}.text", c["line"]), background=f"minecraft:block/{c['back']}", show_toast=False, announce_to_chat=False), NO, extra=when(*cond))
    for q in c["quests"]:
        k = f"q.{c['id']}.{q['id']}"; w = when(*cond, *mods_of(q["mod"])); first = next((p for p in q["parent"].split() if "/" not in p), "root")
        more = {"rewards": {"function": "blockseed:book/heart"}} if q["id"] == "heart" else {"rewards": {"function": "blockseed:book/crown"}} if (c["id"], q["id"]) == ("legend", "crown") else {}
        adv(f"q/{c['id']}/{q['id']}", shown(q["icon"], tr(k, q["title"]), tr(k + ".text", q["text"]), q["frame"], show_toast=False, announce_to_chat=q["frame"] == "challenge"), criteria(q), f"q/{c['id']}/{first}", dict(w, **more))
        adv(f"got/{c['id']}/{q['id']}", None, NO, extra=w)
# the phases keep a tab of their own
ICONS = PHASE_ICONS
adv("root", shown("grass_block", tr("root", "Blockseed"), tr("root.text", "One block, and everything that grows from it"), background="minecraft:block/moss_block", show_toast=False, announce_to_chat=False), NO)
prev = "root"
for n, p in enumerate(PHASES):
    adv(f"phase/{p['id']}", shown(ICONS[p["id"]], tr(f"phase.{p['id']}", p["name"]), tr(f"line.{p['id']}", p["line"]), "challenge" if n == last else "goal", show_toast=False), NO, prev, {"rewards": {"experience": 20 * n}} if n else None); prev = f"phase/{p['id']}"
where = {n: next(f"{c['id']}/count_{n}" for c, q in ALL if q["id"] == f"count_{n}") for n, *_ in COUNTS}
fn("counts", "\n".join(f"execute if score #total bs matches {n} run advancement grant @a only blockseed:q/{where[n]}" for n in where))
with open(D / "function/player/late.mcfunction", "a") as f:
    f.write("\n".join([f"advancement grant @s only blockseed:q/{c['id']}/root" for c in CHAPTERS] + ["execute if score #total bs matches 10.. run advancement grant @s only blockseed:q/roots/gift", f"execute if score #phase bs matches {last}.. run advancement grant @s only blockseed:q/seed/wild"]
      + [f"execute if score #phase bs matches {n}.. run advancement grant @s only blockseed:q/journey/{p['id']}" for n, p in enumerate(PHASES) if ("journey", p["id"]) in NUM]
      + [f"execute if score #total bs matches {n}.. run advancement grant @s only blockseed:q/{where[n]}" for n in where]) + "\n")

# --- the shop
for id, title, icon, offers in SHOP: tr(f"shelf.{id}", title)
OFFERS = [(s, o) for s, shelf in enumerate(SHOP) for o in shelf[3]]
for k, (s, o) in enumerate(OFFERS):
    i, many, price = o[:3]
    fn(f"act/buy/{k}", f"""
      execute unless score @s bs_seeds matches {price}.. run return 0
      scoreboard players remove @s bs_seeds {price}
      {given(mc(i), many)}
      playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2""")
fn("act/paid", "playsound minecraft:entity.villager.celebrate master @s ~ ~ ~ 0.7 1.1\nplaysound minecraft:entity.experience_orb.pickup master @s ~ ~ ~ 0.6 0.9")

# --- upgrades for the block
for n, (id, name, text, prices, opens, icon) in enumerate(UPGRADES):
    tr(f"up.{id}", name); tr(f"up.{id}.text", text); top = len(prices)
    fn(f"act/raise/{n}", "\n".join([f"execute unless score #phase bs matches {opens}.. run return 0", f"execute if score #{id} bs matches {top}.. run return 0"]
      + [f"execute if score #{id} bs matches {l} unless score @s bs_seeds matches {price}.. run return 0" for l, price in enumerate(prices)]
      + [f"execute if score #{id} bs matches {l} run scoreboard players remove @s bs_seeds {price}" for l, price in enumerate(prices)]
      + [f"scoreboard players add #{id} bs 1", "advancement grant @a only blockseed:q/seed/upgrade", "function blockseed:book/luck", "playsound minecraft:block.beacon.power_select master @a ~ ~ ~ 0.6 1.4"]
      + ([f"execute if score #twins bs matches {t + 1}.. in minecraft:overworld run setblock {x} 64 {z} minecraft:moss_block keep" for t, (x, z) in enumerate(TWINS)] + ["advancement grant @a only blockseed:q/seed/twin"] if id == "twins" else [])))
fn("book/luck", """
  scoreboard players set #five bs 5
  scoreboard players set #ten bs 10
  scoreboard players operation #luck bs = #rich bs
  scoreboard players operation #luck bs *= #five bs
  execute if score #heart bs matches 1 run scoreboard players add #luck bs 15
  scoreboard players operation #caches bs = #cache bs
  scoreboard players operation #caches bs *= #ten bs
  scoreboard players add #caches bs 20""")
fn("book/heart", f"""
  scoreboard players set #heart bs 1
  function blockseed:book/luck
  {say("heart", "The Block Remembers", "It gives you more of the good things now, forever", "light_purple", "minecraft:ui.toast.challenge_complete")}
  execute at @s run summon minecraft:firework_rocket ~ ~1 ~ {{LifeTime:20,FireworksItem:{{id:"minecraft:firework_rocket",count:1,components:{{"minecraft:fireworks":{{explosions:[{{shape:"star",colors:[I;7583821,16766812],fade_colors:[I;16777215],has_trail:1b,has_twinkle:1b}}]}}}}}}}}""")

# --- settings and tuning
for n, id in enumerate(("still", "calm")): fn(f"act/switch/{n}", f"scoreboard players add #{id} bs 1\nexecute if score #{id} bs matches 2.. run scoreboard players set #{id} bs 0")
fn("act/tune", f"""
  execute unless score #phase bs matches {last}.. run return 0
  $scoreboard players set #tune bs $(n)
  scoreboard players remove #tune bs 1
  execute if score #tune bs matches {last}.. run scoreboard players set #tune bs -1
  function blockseed:phase/use
  playsound minecraft:block.beacon.activate master @a ~ ~ ~ 0.6 1.5
  title @s actionbar {snbt(tr("tuned", "The block changes its mind", color="aqua"))}""")

# --- the trials
HALL = 21; SETS = {"chainmail": "chainmail", "iron": "iron", "diamond": "diamond", "netherite": "netherite"}
def summon(m, x, z, boss=False):
    tags = ["blockseed.foe"] + (["blockseed.boss"] if boss is True else []) + ([f"apotheosis:boss_{m['rank']}"] if m.get("rank") else [])
    at = [("max_health", m["hp"]), ("scale", m["scale"]), ("attack_damage", m["dmg"]), ("movement_speed", m["speed"]), ("follow_range", 64), ("knockback_resistance", 0.8 if boss else None)]
    d = [f'Tags:[{",".join(json.dumps(t) for t in tags)}]', "PersistenceRequired:1b", "attributes:[" + ",".join(f'{{id:"minecraft:{k}",base:{v}d}}' for k, v in at if v) + "]"]
    if m["hp"]: d.append(f"Health:{m['hp']}f")
    eq = {"mainhand": m["hand"]} if m["hand"] else {"mainhand": "bow"} if m["type"] in ("skeleton", "stray") else {"mainhand": "iron_axe"} if m["type"] == "vindicator" else {}
    if m["armor"]: eq |= {s: f"{m['armor']}_{p}" for s, p in (("head", "helmet"), ("chest", "chestplate"), ("legs", "leggings"), ("feet", "boots"))}
    if eq: d.append("equipment:{" + ",".join(f'{s}:{{id:"minecraft:{i}",count:1}}' for s, i in eq.items()) + "}"); d.append("drop_chances:{" + ",".join(f"{s}:0f" for s in eq) + "}")
    if m["name"]: d.append("CustomNameVisible:1b"); d.append(f"CustomName:{snbt(tr('boss.' + m['name'].lower().replace(' ', '_'), m['name'], color='gold'))}")
    if m["extra"]: d.append(m["extra"])
    return f"summon minecraft:{m['type']} ~{x:.1f} ~ ~{z:.1f} {{{','.join(d)}}}"
import math
LIGHT = {"red": "#ff8080", "dark_red": "#ff9a80", "blue": "#9db4ff", "dark_purple": "#dba6ff", "purple": "#dba6ff", "light_purple": "#ffa6f2", "dark_aqua": "#74e4d8"}
def ring(n, r=13, turn=0.4): return [(r * math.cos(turn + 2 * math.pi * i / n), r * math.sin(turn + 2 * math.pi * i / n)) for i in range(n)]
tr("hall.keep", "The trial hall stays as it is"); go_home = tr("trial.home", "Go Home", color="aqua", underlined=True); go_home["click_event"] = {"action": "run_command", "command": "trigger bsq set 5101"}
for n, (name, color, opens, waves, boss) in enumerate(TRIALS, 1):
    tr(f"trial.{n}", name)
    hue = LIGHT.get(color, color)
    fn(f"trial/ask/{n}", f"""
      execute unless score #phase bs matches {opens}.. run return 0
      execute if score #trial bs matches 1.. run return run function blockseed:trial/move/0
      execute store result score #hard bs run difficulty
      execute if score #hard bs matches 0 run return run title @s actionbar {snbt(tr("trial.peaceful", "The Trials don't open on Peaceful", color="red"))}
      function blockseed:trial/move/0
      execute unless score #ok bs matches 1 run return 0
      scoreboard players set #trial bs {n}
      scoreboard players set #wave bs 0
      scoreboard players set #wait bs 6
      scoreboard players set #gone bs 0
      bossbar set blockseed:trial color {color}
      bossbar set blockseed:trial name {snbt(tr(f"trial.{n}", name))}
      bossbar set blockseed:trial max 6
      bossbar set blockseed:trial value 6
      bossbar set blockseed:trial visible true
      title @s times 10 50 10
      title @s subtitle {snbt(tr("trial.ready", "Get ready", color="gray"))}
      title @s title {snbt(tr(f"trial.{n}", name, color=hue))}
      tellraw @a {snbt(tr("trial.called", "%s started %s. Join from the Trials page of the book (G).", color="gold", **{"with": [{"selector": "@s"}, dict(translate=f"blockseed.trial.{n}")]}))}""")
    for w, foes in enumerate(waves + [[boss]], 1):
        flat_foes = [m for m in foes for _ in range(m["n"])]; spots = ring(len(flat_foes), 13, 0.4 * w) if w < 4 else [(0, -6)]
        fn(f"trial/{n}/{w}", "\n".join(summon(m, x, z, w == 4) for m, (x, z) in zip(flat_foes, spots))
           + (f"\nbossbar set blockseed:trial max {len(flat_foes)}\nbossbar set blockseed:trial value {len(flat_foes)}\nbossbar set blockseed:trial name {snbt(tr('trial.wave', '%s: wave %s of 3', **{'with': [dict(translate=f'blockseed.trial.{n}'), str(w)]}))}\nplaysound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8" if w < 4 else
              f"\nbossbar set blockseed:trial max {boss['hp']}\nbossbar set blockseed:trial value {boss['hp']}\nbossbar set blockseed:trial name {snbt(tr('boss.' + boss['name'].lower().replace(' ', '_'), boss['name'], color='gold'))}\ntitle @a[distance=..60] title {snbt(tr('boss.' + boss['name'].lower().replace(' ', '_'), boss['name'], color='gold'))}\nplaysound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2"))
    fn(f"trial/win/{n}", f"""
      advancement grant @a[distance=..60] only blockseed:q/trials/t{n}
      scoreboard players add @a[distance=..60] bs_seeds {4 * n}
      execute as @a[distance=..60] run loot give @s loot blockseed:trial/{n}""")
    j(D / f"loot_table/trial/{n}.json", table([("golden_apple", 1, min(4, n + 1), None), ("experience_bottle", 6 * n, 10 * n, None), ("diamond", n, 2 * n, None), ("emerald", 3 * n, 6 * n, 3), ("iron_ingot", 8 * n, 10 * n, 3), ("ender_pearl", n, 2 * n, 2)] + ([("netherite_scrap", 1, n - 1, None)] if n > 3 else []) + ([("nether_star", 1, 1, None)] if n >= 6 else [])))
fn("trial/move/0", """
  scoreboard players set #ok bs 1
  execute if score #hall bs matches 1 run return run function blockseed:trial/arrive
  tag @s add blockseed.going
  scoreboard players set #hall_wait bs 1
  execute in minecraft:overworld run forceload add -21 19979 21 20021""")
fn("trial/arrive", """
  tag @s remove blockseed.going
  execute in minecraft:overworld positioned 0 100 20000 unless entity @s[distance=..32] run effect give @s minecraft:resistance 5 4 true
  effect give @s minecraft:slow_falling 3 0 true
  execute in minecraft:overworld run tp @s 0.5 100 20015.5 180 0""")
fn("trial/move/1", """
  function blockseed:player/home""")
fn("trial/second", """
  execute in minecraft:overworld positioned 0 100 20000 run function blockseed:trial/watch""")
fn("trial/watch", """
  execute store result score #there bs if entity @a[distance=..60,gamemode=!spectator]
  execute if score #there bs matches 0 run scoreboard players add #gone bs 1
  execute if score #there bs matches 1.. run scoreboard players set #gone bs 0
  execute if score #gone bs matches 8.. run return run function blockseed:trial/end
  execute if score #there bs matches 0 run return run scoreboard players set #empty bs 0
  execute store result score #hard bs run difficulty
  execute if score #hard bs matches 0 run return run function blockseed:trial/calm
  bossbar set blockseed:trial players @a[distance=..60]
  execute if score #wait bs matches 1.. run return run function blockseed:trial/pause
  function blockseed:isle/angry
  execute if score #trial bs matches 9 run function blockseed:trial/storm
  execute store result score #foes bs if entity @e[tag=blockseed.foe,distance=..90]
  execute if score #wave bs matches 1..3 store result bossbar blockseed:trial value run scoreboard players get #foes bs
  execute if score #wave bs matches 4 store result bossbar blockseed:trial value run data get entity @e[tag=blockseed.boss,limit=1,distance=..90] Health
  execute as @e[tag=blockseed.foe,distance=..90] at @s unless entity @s[x=-20,y=99,z=19980,dx=40,dy=12,dz=40] run tp @s 0.5 101 20000.5
  execute if score #foes bs matches 1.. run return run scoreboard players set #empty bs 0
  scoreboard players add #empty bs 1
  execute if score #empty bs matches ..3 run return 0
  scoreboard players set #empty bs 0
  execute if score #wave bs matches 4.. run return run function blockseed:trial/won
  scoreboard players set #wait bs 2
  playsound minecraft:block.note_block.chime master @a ~ ~ ~ 1 1.4""")
# creatures load a moment later than the land, so only the fourth empty look in a row counts as won
fn("trial/calm", f"""
  title @a[distance=..60] actionbar {snbt(tr("trial.calm", "The trial is over: nobody fights on Peaceful", color="red"))}
  function blockseed:trial/end""")
fn("trial/pause", """
  scoreboard players remove #wait bs 1
  execute if score #wait bs matches 1.. run return 0
  scoreboard players add #wave bs 1
  execute store result storage blockseed:q r.n int 1 run scoreboard players get #trial bs
  execute store result storage blockseed:q r.w int 1 run scoreboard players get #wave bs
  function blockseed:trial/wave with storage blockseed:q r""")
fn("trial/storm", """
  execute store result score #v bs run random value 1..4
  execute if score #v bs matches 1 at @r[distance=..60,gamemode=!spectator] run summon minecraft:lightning_bolt ~3 ~ ~-2
  execute if score #v bs matches 2 at @r[distance=..60,gamemode=!spectator] run summon minecraft:lightning_bolt ~-3 ~ ~3""")
fn("trial/wave", "$function blockseed:trial/$(n)/$(w)")
won = tr("trial.won", "You won! ", color="green"); won["extra"] = [go_home]
fn("trial/won", f"""
  execute store result storage blockseed:q r.n int 1 run scoreboard players get #trial bs
  function blockseed:trial/win with storage blockseed:q r
  title @a[distance=..60] title {snbt(tr("trial.victory", "Victory", color="green"))}
  tellraw @a[distance=..60] {snbt(won)}
  playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 1 1
  function blockseed:trial/end""")
fn("trial/win", "$function blockseed:trial/win/$(n)")
# cubes split a second after they die, so they shrink first and one more sweep follows
fn("trial/clean", """
  execute as @e[type=#blockseed:splits,distance=..90] run data merge entity @s {Size:0}
  kill @e[type=#blockseed:splits,distance=..90]
  kill @e[type=minecraft:vex,distance=..90]""")
fn("trial/sweep", "execute if score #trial bs matches 0 in minecraft:overworld positioned 0 100 20000 run function blockseed:trial/clean")
fn("trial/end", """
  scoreboard players set #trial bs 0
  scoreboard players set #wave bs 0
  function blockseed:trial/clean
  schedule function blockseed:trial/sweep 30t
  bossbar set blockseed:trial players
  bossbar set blockseed:trial visible false""")
# the hall: a round floor pattern, walls with pillars, and light
rows_ = []
def fill(x1, y1, z1, x2, y2, z2, b): rows_.append(f"fill {x1} {y1 + 96} {z1 + 20000} {x2} {y2 + 96} {z2 + 20000} minecraft:{b}")
fill(-HALL, 2, -HALL, HALL, 3, HALL, "polished_tuff")
for z in range(-HALL + 1, HALL):
    run_ = None
    for x in range(-HALL + 1, HALL + 1):
        r = math.hypot(x, z); b = None
        if x < HALL: b = "chiseled_tuff_bricks" if r < 1.5 else "waxed_weathered_cut_copper" if r < 3.5 else "polished_deepslate" if r < 5 else "gilded_blackstone" if 8.5 <= r < 9.5 else "polished_deepslate" if 15.5 <= r < 16.5 else "tuff_bricks" if (x * 7 + z * 13) % 11 == 0 else None
        if run_ and run_[0] != b: fill(run_[1], 3, z, x - 1, 3, z, run_[0]); run_ = None
        if b and not run_: run_ = (b, x)
for s1 in (-HALL, HALL):
    for y1, y2, b in ((4, 5, "polished_deepslate"), (6, 13, "tuff_bricks"), (10, 10, "chiseled_tuff_bricks")): fill(s1, y1, -HALL, s1, y2, HALL, b); fill(-HALL, y1, s1, HALL, y2, s1, b)
fill(-HALL, 14, -HALL, HALL, 14, HALL, "dark_oak_planks"); fill(-HALL, 15, -HALL, HALL, 15, HALL, "barrier")      # a roof, or the undead would burn; nothing appears on barriers
for a in range(-18, 19, 6):
    for s1 in (-HALL + 1, HALL - 1):
        for x, z in ((a, s1), (s1, a)): fill(x, 4, z, x, 7, z, "waxed_weathered_cut_copper"); fill(x, 8, z, x, 8, z, "ochre_froglight"); fill(x, 9, z, x, 13, z, "waxed_weathered_cut_copper")
for x, z in ((-9, -9), (9, -9), (-9, 9), (9, 9)): fill(x, 4, z, x, 6, z, "polished_deepslate"); fill(x, 7, z, x, 7, z, "ochre_froglight")
for x in range(-12, 13, 8):
    for z in range(-12, 13, 8): fill(x, 12, z, x, 13, z, "iron_chain"); fill(x, 11, z, x, 11, z, "ochre_froglight")
for x, z in ((0, -12), (0, 12), (-12, 0), (12, 0), (5, 5), (-5, 5), (5, -5), (-5, -5), (13, 13), (-13, 13), (13, -13), (-13, -13)): fill(x, 3, z, x, 3, z, "ochre_froglight")
fn("trial/build", "\n".join(rows_ + ["scoreboard players set #hall bs 1", "scoreboard players set #hall_wait bs 0", "forceload remove -21 19979 21 20021", "execute as @a[tag=blockseed.going] run function blockseed:trial/arrive"]))
with open(D / "function/run.mcfunction", "a") as f: f.write("execute if score #hall_wait bs matches 1 in minecraft:overworld if loaded -21 99 19979 if loaded 21 99 20021 if loaded -21 99 20021 if loaded 21 99 19979 run function blockseed:trial/build\n")

# --- an item of its own: the Heart, the last craft
j(D / "horizon/item/heart.json", {"template": "minecraft:nether_star", "rarity": "epic"}); LANG["item.blockseed.heart"] = "Heart of the Seed"
A_ = MOD / "assets/blockseed"
j(A_ / "items/heart.json", {"model": {"type": "minecraft:model", "model": "blockseed:item/heart"}}); j(A_ / "models/item/heart.json", {"parent": "minecraft:item/generated", "textures": {"layer0": "blockseed:item/heart"}})
(A_ / "textures/item").mkdir(parents=True, exist_ok=True); shutil.copy(ART / "heart.png", A_ / "textures/item/heart.png")
big = ["extendedcrafting", "ae2_horizon", "metaae2", "energizedpower", "vastdepths", "infinity_nexus_core", "silentgems", "vastores"]
j(D / "recipe/heart_big.json", dict(when(*big), type="extendedcrafting:shaped_table", pattern=["GSVMUMVSG", "SEAURUAES", "VAIFBFIAV", "MUFWDWFUM", "URBDNDBRU", "MUFWDWFUM", "VAIFBFIAV", "SEAURUAES", "GSVMUMVSG"],
  key={"G": "minecraft:grass_block", "S": "silentgems:white_diamond", "V": "vastdepths:voidium_ingot", "M": "energizedpower:energized_crystal_matrix", "U": "extendedcrafting:the_ultimate_nugget", "E": "ae2:cell_component_64k", "A": "vastores:iridium_ingot",
       "R": "metaae2:meta_crystal", "I": "extendedcrafting:crystaltine_ingot", "F": "extendedcrafting:enhanced_ender_ingot", "B": "minecraft:netherite_block", "W": "vastdepths:voidium_stellarite_alloy_ingot", "D": "minecraft:nether_star", "N": "infinity_nexus_core:infinity_component"}, result={"id": "blockseed:heart", "count": 1}))
j(D / "recipe/heart.json", {"neoforge:conditions": [{"type": "neoforge:not", "value": {"type": "neoforge:mod_loaded", "modid": "extendedcrafting"}}], "type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["GNG", "BSB", "GNG"], "key": {"G": "minecraft:grass_block", "N": "minecraft:netherite_block", "B": "minecraft:beacon", "S": "minecraft:dragon_egg"}, "result": {"id": "blockseed:heart", "count": 1}})
# Extended Crafting's Horizon port has no recipe for its last ingot, so the pack brings one of its own
j(D / "recipe/ultimate_ingot.json", dict(when("extendedcrafting", "vastores"), type="extendedcrafting:shaped_table", pattern=["ICGTLZANS"] * 9, key={k: f"#c:ingots/{m}" for k, m in zip("ICGTLZANS", ("iron", "copper", "gold", "tin", "lead", "zinc", "aluminum", "nickel", "silver"))}, result={"id": "extendedcrafting:the_ultimate_ingot", "count": 1}))
# This version of the game skips Extended Crafting's own recipes for its tables and machines, so these stand in for them
E_ = "extendedcrafting:"; T_ = {"C": "minecraft:crafting_table", "R": "minecraft:redstone_block", "H": "minecraft:hopper", "I": E_ + "black_iron_ingot", "L": E_ + "black_iron_slate", "F": E_ + "frame", "B": E_ + "black_iron_block", "W": "#minecraft:planks", "S": "minecraft:stick",
  "e": E_ + "ender_ingot", "r": E_ + "redstone_ingot", "y": "minecraft:ender_eye", "g": "minecraft:gold_ingot", "p": E_ + "elite_component", "c": E_ + "elite_catalyst", "N": E_ + "ender_crafter", "X": E_ + "flux_crafter"}
def ec(name, rows, count=1, **more):
    k = T_ | {a: E_ + b for a, b in more.items()}
    j(D / f"recipe/extended/{name}.json", dict(when("extendedcrafting"), type="minecraft:crafting_shaped", category="misc", pattern=rows, key={ch: k[ch] for ch in dict.fromkeys("".join(rows)) if ch != " "}, result={"id": E_ + name, "count": count}))
before = None
for tier in ("basic", "advanced", "elite", "ultimate"):
    ec(f"{tier}_table", ["mLm", "aCa" if before is None else "aba", "mLm"], m=f"{tier}_component", a=f"{tier}_catalyst", **({"b": f"{before}_table"} if before else {}))
    ec(f"{tier}_auto_table", ["mHm", "RtR", "mLm"], m=f"{tier}_component", t=f"{tier}_table"); before = tier
ec("handheld_table", ["  C", " S ", "S  "]); ec("pedestal", ["III", " B ", "III"], 2); ec("crafting_core", ["IcI", "pFp", "IBI"]); ec("compressor", ["BcB", "pFp", "BLB"])
ec("ender_crafter", ["yyy", "eCe", "eLe"]); ec("flux_crafter", ["ggg", "rCr", "rLr"]); ec("ender_alternator", [" y ", " e ", "eee"], 2); ec("flux_alternator", [" g ", " r ", "rrr"], 2)
ec("auto_ender_crafter", ["eHe", "RNR", "eLe"]); ec("auto_flux_crafter", ["rHr", "RXR", "rLr"])
j(D / "tags/entity_type/splits.json", {"values": ["minecraft:slime", "minecraft:magma_cube"]})
