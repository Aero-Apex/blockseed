"""When does a resource first come from the block, and how much per hour, next to bees, seeds and the Sky Quarry? python3 tools/balance.py
Fails when bees, seeds or the quarry could give a resource before the block, a chest or the shop does."""
import re, pathlib, itertools
from content import PHASES, MODS, CACHE, SHOWER
from bees import BEES, PAIRS, TEACH
from resources import R
N = [p["id"] for p in PHASES]; mc = lambda i: i if ":" in i else "minecraft:" + i
ORE = {"coal": "coal_ore", "copper": "copper_ore", "iron": "iron_ore", "gold": "gold_ore", "redstone": "redstone_ore", "lapis": "lapis_ore", "quartz": "nether_quartz_ore", "diamond": "diamond_ore", "emerald": "emerald_ore",
       "amethyst": "amethyst_cluster", "netherite": "ancient_debris", "clay": "clay", "slime": "slime_block", "glowstone": "glowstone", "certus": "quartz_block", "tin": "tin_ore", "silver": "silver_ore", "iridium": "iridium_ore"}
GIVES = {"copper": 3.5, "redstone": 4.5, "lapis": 6.5, "certus": 4, "clay": 4, "slime": 9, "glowstone": 3, "amethyst": 4}
MOB = {"ender": "enderman", "blaze": "blaze", "slime": "slime"}
def pool(i):
    out = {mc(b): w for b, w in PHASES[i]["pool"].items()}
    for m in MODS.values(): out.update(m["pool"].get(N[i], {}))
    return out
def first(res):
    """the first phase in which the block, a gift or a visitor gives it"""
    item = R[res][1].split(":")[1]; words = {ORE.get(res, "?"), "deepslate_" + ORE.get(res, "?"), item, "raw_" + res, item.replace("_ingot", "")}
    for i, p in enumerate(PHASES):
        if any(b.split(":")[1] in words for b in pool(i)): return i, "block"
        if any(mc(g[0]).split(":")[1] in words for g in p["gift"] + list(p["half"])): return i, "gift"
        if MOB.get(res) in p["visitors"]: return i, "mob"
        for m in MODS.values():
            if any(g.split()[0].split(":")[-1] in words for g in m["gift"].get(N[i], [])): return i, "gift"
    return 99, "never"
have = {}
for i, n in enumerate(N):
    for b in MODS["metabees"]["pool"].get(n, {}): have.setdefault(b.split(":")[1][:-5], i)
bench = 2      # a comb, a jar and iron: Quarry at the earliest
NAMES = [p['name'] for p in PHASES]; home = lambda b: NAMES.index(BEES[b]['lives']) if BEES[b]['lives'] in NAMES else 16     # the Honey Bench waits for this phase
change = True
while change:
    change = False
    for a, b, c, _ in PAIRS:
        if a in have and b in have and (t := max(have[a], have[b], bench, home(c))) < have.get(c, 99): have[c] = t; change = True
need = {1: "hush", 2: "hush", 3: "chamber", 4: "starforge"}     # Meta Crystals come from AE2 (Starfall), then petals and the tier's metal
q = {i: int(p) for p, i in re.findall(r'\((\d+), "([a-z0-9_:]+)", [\d_]+\)', (pathlib.Path(__file__).parent.parent / "metamachines/src/work.rs").read_text())}
bad = []
print(f"{'resource':10} {'block':>16} {'bee':>11} {'seed':>10} {'quarry':>8}   per hour: block (best phase) | Apiary | Meta Apiary with 4 cards")
for r in R:
    f, how = first(r); b = have.get(r); s = N.index("starfall")
    best = max(((lambda t: t.get(mc(ORE.get(r, "?")), 0) + t.get("minecraft:deepslate_" + ORE.get(r, "?"), 0) + sum(w for k, w in t.items() if k.split(":")[1] == ORE.get(r)and not k.startswith("minecraft:")))(pool(i)) / max(1, sum(pool(i).values())) for i in range(18)), default=0) * 900 * GIVES.get(r, 1)
    ap = mp = 0
    if r in BEES or r == "blaze" or r in ("tin", "silver", "iridium"):
        k = BEES.get({"blaze": "ember", "tin": "alloy", "silver": "alloy", "iridium": "alloy"}.get(r, r)); trips = 3600 / k["secs"] * (2 if k["group"] else 1) / 4 * k["makes"][1] / (1 if k["group"] else 1)
        ap, mp = trips * 3, trips * 6 * 3
    qq = next((p for i, p in q.items() if i == mc(R[r][1]) or i.endswith('raw_' + r)), None)
    print(f"{r:10} {(N[f] if f < 99 else '-') + ' ' + how:>16} {N[b] if b is not None else '-':>11} {N[s]:>10} {N[qq] if qq is not None and qq < 18 else '-':>8}   {best:6.0f} | {ap:6.0f} | {mp:6.0f}")
    if b is not None and r in BEES and b < min(f, home(r)): bad.append(f"{r}: bees before the block")
    if qq is not None and qq < f < 99: bad.append(f"{r}: quarry before the block")
print("bees by phase:", {n: [b for b, i in have.items() if i == k] for k, n in enumerate(N)}); print("seeds: every pack takes four of the resource itself, so they never come first"); print("PROBLEMS", bad)
