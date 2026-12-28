# Run by build.py after book.py: lays the quests out on their maps and writes the book into the mod's code (blockseed/src/data.rs).
RGB = dict(green=0xFF7DDB6B, yellow=0xFFFFE070, white=0xFFDDE6EE, red=0xFFFF7F72, aqua=0xFF6FE3F2, light_purple=0xFFE69BFF, gold=0xFFFFBE55, dark_purple=0xFFB98CFF, blue=0xFF7FA8FF, dark_red=0xFFFF6A5C, dark_aqua=0xFF4FD6C4, purple=0xFFC08BFF, gray=0xFF9AA6B2, pink=0xFFFF9FC8, orange=0xFFFF9B54, lime=0xFFB6F05A)
TAGS = {"#minecraft:logs": "oak_log birch_log spruce_log jungle_log acacia_log dark_oak_log cherry_log mangrove_log pale_oak_log", "#minecraft:doors": "oak_door birch_door spruce_door iron_door copper_door cherry_door", "#minecraft:shulker_boxes": "shulker_box white_shulker_box blue_shulker_box lime_shulker_box"}
FOES = {}
def lay_out(quests, flow):
    """Places of one chapter's quests: a tidy tree along each quest's first parent."""
    ids = {q["id"]: q for q in quests}; kids = {None: []} | {i: [] for i in ids}
    for q in quests:
        p = next((p for p in q["parent"].split() if p in ids), None); kids[p].append(q["id"])
    if flow == "snake":
        out, row = {}, 6
        for n, q in enumerate(quests):
            r, c = divmod(n, row); c = c if r % 2 == 0 else row - 1 - c; out[q["id"]] = (c * 1.75, r * 1.7 + (0.28 if c % 2 else 0))
        return out
    def place(i):        # the subtree: positions relative to its root, and its reach at each depth
        at = {i: (0, 0.0)} if i is not None else {}; lo, hi = ([0.0], [0.0]) if i is not None else ([], [])
        subs = [place(k) for k in kids[i]]; merged, mlo, mhi, spots = {}, [], [], []
        for sub, slo, shi in subs:
            shift = max([mhi[d] - slo[d] + 1.12 for d in range(min(len(mhi), len(slo)))] or [0.0])
            shift = max(shift, spots[-1] + 1.12) if spots else 0.0
            spots.append(shift)
            for k, (d, s) in sub.items(): merged[k] = (d, s + shift)
            for d in range(len(slo)):
                if d < len(mlo): mlo[d] = min(mlo[d], slo[d] + shift); mhi[d] = max(mhi[d], shi[d] + shift)
                else: mlo.append(slo[d] + shift); mhi.append(shi[d] + shift)
        mid = (spots[0] + spots[-1]) / 2 if spots else 0.0; e = 1 if i is not None else 0
        for k, (d, s) in merged.items(): at[k] = (d + e, s - mid)
        return at, lo + [v - mid for v in mlo], hi + [v - mid for v in mhi]
    if flow == "both":       # one root in the middle, half of the branches to each side
        root = kids[None][0]; every = kids[root]; leaves = lambda i: sum(leaves(k) for k in kids[i]) or 1
        right, left = [], []
        under = lambda i: {i}.union(*map(under, kids[i])); packs = [({k}, under(k)) for k in every]
        for q in quests:        # branches that share a quest stay on one side, so no line crosses the middle
            near = {q["id"], *(p for p in q["parent"].split() if p in ids and p != root)}; near.discard(root)
            hit = [p for p in packs if p[1] & near]
            if len(hit) > 1: packs = [p for p in packs if p not in hit] + [(set().union(*(p[0] for p in hit)), set().union(*(p[1] for p in hit)))]
        size = lambda pack: sum(map(leaves, pack))
        for pack, _ in sorted(packs, key=lambda p: (-size(p[0]), min(p[0]))): (right if size(right) <= size(left) else left).extend(sorted(pack, key=every.index))
        out = {root: (0.0, 0.0)}
        for side, way in ((right, 1), (left, -1)):
            kids[root] = [k for k in every if k in side]
            for k, (d, s) in place(root)[0].items():
                if k != root: out[k] = (d * 1.6 * way, s)
        return out
    at, _, _ = place(None)
    if flow == "down": return {k: (s * 1.35, d * 1.35) for k, (d, s) in at.items()}
    if flow == "round":
        most, least = max(s for _, s in at.values()), min(s for _, s in at.values()); span = most - least + 1.2; one = len(kids[None]) == 1
        def spin(d, s):
            a = 2 * math.pi * (s - least) / span - math.pi / 2; r = (d if one else d + 0.8) * 1.55
            return (math.cos(a) * r * 1.25, math.sin(a) * r)
        return {k: spin(d, s) for k, (d, s) in at.items()}
    return {k: (d * 1.6, s) for k, (d, s) in at.items()}

SHAPE = {"task": ("Circle", 1.0), "goal": ("Hexagon", 1.18), "challenge": ("Star", 1.32)}
def rs(s): return json.dumps(s, ensure_ascii=False)
def lst(v, f=rs): return "&[" + ", ".join(f(x) for x in v) + "]"
pair = lambda p: f"({rs(p[0])}, {p[1]})"
def what(q):
    kind, *a = q["done"].split(); a = TAGS.get(a[0], "").split() or a if a else a
    if kind == "many": return f"Kind::Many({q['done'].split()[1]})", [mc(i) for i in a[1:]]
    if kind == "kill":
        for i in a: FOES[i] = i.replace("_", " ").capitalize()
        return "Kind::Kill", [f"minecraft:{i}_spawn_egg" for i in a]
    if kind in ("item", "all", "place"): return f"Kind::{kind.capitalize()}", [mc(i) for i in a]
    return ("Kind::Go" if kind == "dim" else "Kind::Event"), []
rows = []
for cn, c in enumerate(CHAPTERS):
    spots = lay_out(c["quests"], c["flow"]); own = {q["id"] for q in c["quests"]}
    for q in c["quests"]:
        r = reward(q["reward"]); kind, things = what(q); shape_, size = SHAPE[q["frame"]]
        if q["shape"]: shape_ = q["shape"]
        if q["opt"]: size *= 0.86
        x, y = q["at"] or spots[q["id"]]
        deps = [NUM[(c["id"], p) if "/" not in p else tuple(p.split("/"))] for p in q["parent"].split()]
        rows.append(f"    Quest {{ chapter: {cn}, id: {rs(q['id'])}, icon: {rs(mc(q['icon']))}, shape: Shape::{shape_}, size: {size:.2f}, at: [{x:.2f}, {y:.2f}], deps: {lst(deps, str)}, optional: {str(q['opt']).lower()}, "
                    f"kind: {kind}, what: {lst(things)}, seeds: {r['seeds']}, xp: {r['xp']}, items: {lst(r['items'], pair)}, choice: {lst(r['choice'], pair)}, mods: {lst(mods_of(q['mod']))} }},")
for i, name in FOES.items(): tr(f"foe.{i}_spawn_egg", name)
def color(c): return f"0x{RGB[c]:08X}"
def static(name, kind, items): return f"pub static {name}: &[{kind}] = &[\n" + "\n".join(items) + "\n];\n"
code = "// Written by tools/build.py from tools/quests.py and tools/content.py: change those instead.\n#![cfg_attr(rustfmt, rustfmt_skip)]\nuse crate::kit::Shape;\nuse crate::model::*;\n\n"
code += static("CHAPTERS", "Chapter", [f"    Chapter {{ id: {rs(c['id'])}, icon: {rs(mc(c['icon']))}, color: {color(c['color'])}, back: {rs('minecraft:block/' + c['back'])}, group: {c['group']}, mods: {lst(mods_of(c['mod']))} }}," for c in CHAPTERS])
code += static("QUESTS", "Quest", rows)
code += static("PHASES", "Phase", [f"    Phase {{ id: {rs(p['id'])}, icon: {rs(mc(PHASE_ICONS[p['id']]))}, color: {color(p['color'])} }}," for p in PHASES])
code += static("SHELVES", "Shelf", [f"    Shelf {{ id: {rs(s[0])}, icon: {rs(mc(s[2]))} }}," for s in SHOP])
code += static("OFFERS", "Offer", [f"    Offer {{ item: {rs(mc(o[0]))}, count: {o[1]}, price: {o[2]}, shelf: {s}, opens: {o[3] if len(o) > 3 else 0}, mods: {lst(mods_of(o[4]) if len(o) > 4 else ())} }}," for s, o in OFFERS])
code += static("UPGRADES", "Upgrade", [f"    Upgrade {{ id: {rs(u[0])}, icon: {rs(mc(u[5]))}, prices: {lst(u[3], str)}, opens: {u[4]} }}," for u in UPGRADES])
code += static("TRIALS", "Trial", [f"    Trial {{ color: {color(t[1])}, icon: {rs(mc(next(q['icon'] for c, q in ALL if c['id'] == 'trials' and q['id'] == f't{n}')))}, boss: {rs(t[4]['name'].lower().replace(' ', '_'))}, opens: {t[2]}, quest: {NUM['trials', f't{n}']} }}," for n, t in enumerate(TRIALS, 1)])
code += static("ISLES", "Isle", rows_i)
code += static("ORDERS", "Order", [f"    Order {{ item: {rs(mc(o[0]))}, count: {o[1]}, seeds: {o[2]}, from: {o[3]}, mods: {lst(mods_of(o[4]) if len(o) > 4 else ())} }}," for o in ORDERS])
code += "/// Deliveries that finish a quest.\n" + static("DELIVERIES", "(i32, &str)", [f"    ({q['id'][7:]}, {rs(c['id'] + '/' + q['id'])})," for c, q in ALL if q["id"].startswith("orders_")])
kinds_ = []; plan_ = []
for row in rows_:
    _, x1, y1, z1, x2, y2, z2, b = row.split(); kinds_ += [b] * (b not in kinds_)
    plan_.append(f"    ([{x1}, {int(y1) - 98}, {int(z1) - 20000}, {x2}, {int(y2) - 98}, {int(z2) - 20000}], {kinds_.index(b)}),")
code += f"/// The trial hall: from, to, and which of its blocks. The last one that covers a place counts.\npub static HALL: [([i8; 6], u8); {len(plan_)}] = [\n" + "\n".join(plan_) + "\n];\npub static HALL_BLOCKS: [&str; " + f"{len(kinds_)}] = [{', '.join(rs(k) for k in kinds_)}];\n"
(MOD / "src/data.rs").write_text(code)

# --- the texts of the book's screen
for k, v in {
  "page.quests": "Quests", "page.shop": "Shop", "page.upgrades": "Upgrades", "page.orders": "Orders", "page.trials": "Trials", "page.isles": "Islands", "isle.line": "Chests, wild bees, and a boss who comes back after 20 minutes. Fall off, and you wake up at home.", "isle.go": "Fly there", "isle.first": "Find it", "isle.home": "Go home", "isle.soon": "Boss back in %s min", "isle.ready": "The boss is waiting", "isle.fight": "Fighting now", "page.settings": "Settings",
  "phase_line": "%s of %s blocks to the next phase", "phase_last": "The last phase: it never ends", "phase_total": "%s blocks mined in this world",
  "state.got": "Done", "state.ready": "Reward ready", "state.open": "Open", "state.locked": "Locked", "optional": "Optional",
  "needs": "Do first", "task.one": "Get", "task.any": "Get any of these", "task.all": "Get all of these", "task.kill": "Defeat", "task.place": "Place any of these", "progress": "Progress", "reward": "Reward", "pick": "Pick one",
  "xp": "%s xp", "claim": "Collect reward", "claimed": "Reward collected", "not_yet": "Not done yet", "claim_all": "Collect all (%s)", "pin": "Pin to the screen", "unpin": "Unpin",
  "zoom_in": "Zoom in", "zoom_out": "Zoom out", "zoom_fit": "Show the whole map", "find": "Find a quest (F)", "find_none": "No quest with that name or item.", "find_hint": "Search quests and items",
  "shop.line": "Pay with seeds. Quests, orders and new phases give you more of them.", "buy_tip": "Click to buy, Shift-click for five", "poor": "Not enough seeds yet", "opens": "Opens in %s",
  "up.line": "Upgrades help everyone in the world, forever.", "up.full": "Finished",
  "orders.line": "People below the clouds need things. Send them what they ask for and they pay in seeds.", "orders.done": "%s delivered", "orders.wait": "A new order comes in %s", "orders.give": "Deliver", "orders.skip": "Send this one away",
  "trial.line": "Three waves, then a boss. Bring armour, food and blocks. Every win pays.", "trial.home": "Go home", "trial.join": "Join the fight", "trial.visit": "Visit the hall", "trial.boss": "Boss: %s", "trial.pays": "%s seeds and loot per win", "trial.runs": "Running now", "trial.again": "Fight again", "trial.start": "Start",
  "set.line": "These count for everyone in the world.", "set.still": "Visitors", "set.still.text": "Animals and monsters that hop onto the block", "set.calm": "Surprises", "set.calm.text": "Ore blooms, falling gifts, travellers and ambushes",
  "tune": "Tune the block", "tune.text": "Choose which phase the block grows.", "tune.later": "Once the last phase is reached, you choose here what the block grows.", "tune.all": "Everything",
  "elsewhere": "This is an ordinary world. To play Blockseed, create a new world and pick the world type Blockseed: One Block.",
  "card": "Quest done!", "hud.ready": "%s rewards ready [%s]", "hud.ready1": "1 reward ready [%s]",
  "setting.tracker": "Quest tracker", "setting.tracker.text": "Shows your pinned quests, or the next one, at the left of the screen", "setting.cards": "Quest cards", "setting.cards.text": "Shows a card when you finish a quest",
}.items(): tr(k, v)
LANG["key.blockseed.book"] = "Open the quest book"; LANG["key.category.blockseed"] = "Blockseed"
sprites = MOD / "assets/blockseed/textures/gui/sprites"; sprites.mkdir(parents=True, exist_ok=True); shutil.copy(ART / "seed.png", sprites / "seed.png")
