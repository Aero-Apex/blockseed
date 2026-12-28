"""The six sky islands: python3 tools/islands.py builds each one block by block. build.py writes them as structures."""
import gzip, math, random, struct
AIR = "air"
class Isle:
    def __init__(s, seed): s.b = {}; s.r = random.Random(seed); s.seed = seed; s.chests = []; s.nests = []; s.extra = []; s.arrive = s.boss = (0, 1, 0)
    def put(s, x, y, z, b):
        p = (round(x), round(y), round(z))
        if b in (None, AIR): s.b.pop(p, None)
        else: s.b[p] = b
    def new(s, x, y, z, b):
        if (round(x), round(y), round(z)) not in s.b: s.put(x, y, z, b)
    def get(s, x, y, z): return s.b.get((round(x), round(y), round(z)))
    def box(s, a, b, k, hollow=False):
        for x in range(min(a[0], b[0]), max(a[0], b[0]) + 1):
            for y in range(min(a[1], b[1]), max(a[1], b[1]) + 1):
                for z in range(min(a[2], b[2]), max(a[2], b[2]) + 1):
                    if not hollow or x in (a[0], b[0]) or z in (a[2], b[2]) or y in (a[1], b[1]): s.put(x, y, z, k(x, y, z) if callable(k) else k)
    def any(s, *k): return s.r.choice(k)
    def noise(s, x, z, size, k=0):
        def at(i, j): return random.Random((i * 73856093) ^ (j * 19349663) ^ (s.seed * 83492791) ^ k * 7919).random()
        x, z = x / size, z / size; i, j = math.floor(x), math.floor(z); u, v = x - i, z - j; u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
        return (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - v) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * v
    def top(s, x, z, start=40):
        for y in range(start, -40, -1):
            if s.get(x, y, z): return y
    def ground(s, R, deep, cover, under, rock, hills=2.5, flat=0, cx=0, cz=0, y0=0):
        """A floating island: gentle hills on top, a ragged root below. flat: this far from the middle it is level."""
        for x in range(-R - 5, R + 6):
            for z in range(-R - 5, R + 6):
                a = math.atan2(z, x); d = math.hypot(x, z) / (R * (.84 + .3 * s.noise(math.cos(a) * 9 + 50, math.sin(a) * 9 + 50, 4)))
                if d >= 1: continue
                far = max(0, math.hypot(x, z) - flat) / max(1, R - flat); h = round(hills * s.noise(x, z, 7, 1) * min(1, far * 2.2) * (1 if d < .85 else .5)) if math.hypot(x, z) > flat else 0
                low = -1 - round(deep * (1 - d ** 1.7) * (.45 + .8 * s.noise(x, z, 4.5, 2)) + 2 * s.noise(x, z, 2, 3))
                for y in range(low, h + 1):
                    k = cover if y == h else under if y > h - 3 else rock
                    s.put(cx + x, y0 + y, cz + z, k(x, y, z) if callable(k) else k)
        return s
    def ball(s, c, r, k, sq=1.0, keep=False):
        R = math.ceil(r) + 1
        for x in range(-R, R + 1):
            for y in range(-R, R + 1):
                for z in range(-R, R + 1):
                    if x * x + (y / sq) ** 2 + z * z <= r * r: (s.new if keep else s.put)(c[0] + x, c[1] + y, c[2] + z, k(x, y, z) if callable(k) else k)
    def tree(s, x, z, log, leaves, tall=5, wide=2.6, drop=0):
        y = s.top(x, z)
        if y is None: return
        for i in range(1, tall + 1): s.put(x, y + i, z, log)
        L = lambda *_: leaves if s.r.random() > drop else None
        for (dy, r) in ((tall - 1, wide), (tall, wide), (tall + 1, wide * .72), (tall + 2, wide * .35)):
            for i in range(-4, 5):
                for j in range(-4, 5):
                    if math.hypot(i, j) <= r + .25 * s.r.random():
                        k = L()
                        if k: s.new(x + i, y + dy, z + j, k)
        return y
    def chest(s, x, y, z, rich=0, face="north", kind="chest"): s.put(x, y, z, f"{kind}[facing={face}]"); s.chests.append((x, y, z, rich))
    def scatter(s, n, R, plants, on, least=0):
        for _ in range(n * 6):
            x, z = s.r.randint(-R, R), s.r.randint(-R, R)
            if math.hypot(x, z) < least: continue
            y = s.top(x, z)
            if y is not None and s.get(x, y, z).split("[")[0] in on and not s.get(x, y + 1, z): s.put(x, y + 1, z, s.r.choice(plants)); n -= 1
            if n <= 0: return
LEAF = "[persistent=true,distance=7]"

def honeyfall():
    s = Isle(11); s.ground(19, 13, lambda x, y, z: s.any("grass_block", "grass_block", "grass_block", "moss_block"), "dirt", lambda x, y, z: s.any("stone", "stone", "andesite", "honeycomb_block") if s.noise(x, z, 3, 9) > .62 else "stone", 2.6, 9)
    # the giant hive: a skep of rope and comb, hollow, with a door to the south and honey running out of it
    for y in range(1, 15):
        r = 6.6 * math.sqrt(max(0, 1 - ((y - 3.5) / 11.8) ** 2)) + (.45 if y % 3 == 0 else 0)
        for x in range(-8, 9):
            for z in range(-8, 9):
                d = math.hypot(x, z)
                if d <= r and (d > r - 1.35 or y >= 14):
                    k = "stripped_oak_wood" if y % 3 == 0 else s.any("honeycomb_block", "honeycomb_block", "yellow_terracotta", "orange_terracotta")
                    s.put(x, y, z, k)
                elif d <= r: s.put(x, y, z, None)
    for x in (-1, 0, 1):
        for y in (1, 2, 3):
            for z in range(4, 9):
                if y < 3 or x == 0: s.put(x, y, z, None)
    for x, y in ((-2, 1), (-2, 2), (2, 1), (2, 2), (-1, 3), (1, 3), (0, 4)): 
        for z in (6, 7): s.put(x, y, z, "stripped_dark_oak_wood")
    s.put(0, 14, 0, "honeycomb_block"); s.put(0, 15, 0, "stripped_oak_wood"); s.put(0, 16, 0, "lantern")
    for x in range(-5, 6):
        for z in range(-5, 6):
            if math.hypot(x, z) < 5.4: s.put(x, 0, z, "honeycomb_block" if (x + 2 * z) % 3 else "ochre_froglight" if (x * z) % 5 == 2 else "stripped_oak_wood")
    for a in range(0, 360, 45):
        x, z = 4.3 * math.cos(math.radians(a + 22)), 4.3 * math.sin(math.radians(a + 22))
        for y in range(9, 12): s.put(x * .75, y, z * .75, "honey_block" if y < 11 else "honeycomb_block")
    s.put(0, 13, 0, "iron_chain"); s.put(0, 12, 0, "iron_chain"); s.put(0, 11, 0, "lantern[hanging=true]")
    s.chest(0, 1, -4, 1, "south"); s.chest(-4, 1, 0, 0, "east"); s.boss = (0, 1, 0)
    # honey runs over the edge
    for x0, z0, w in ((13, 7, 1), (-12, 10, 0), (4, -16, 1)):
        a = math.atan2(z0, x0)
        for t in range(0, 24):
            x, z = (9 + t * .75) * math.cos(a), (9 + t * .75) * math.sin(a); y = s.top(x, z, 1 if t < 0 else 8)
            if y is None:
                for d in range(-1, -13 - s.r.randint(0, 5), -1):
                    for k in range(-w, w + 1): s.new(x - k * math.sin(a), d + 1, z + k * math.cos(a), "honey_block" if s.r.random() > .12 else "honeycomb_block")
                break
            for k in range(-w, w + 1): s.put(x - k * math.sin(a), s.top(x - k * math.sin(a), z + k * math.cos(a), 8) or 0, z + k * math.cos(a), "honey_block")
    for x, z, l, f in ((-13, -4, "oak", "flowering_azalea"), (12, -8, "birch", "birch"), (-8, 12, "oak", "azalea"), (9, 12, "birch", "flowering_azalea"), (-6, -13, "cherry", "cherry"), (15, 1, "oak", "oak")):
        y = s.tree(x, z, l + "_log", f + "_leaves" + LEAF, s.r.randint(5, 7), 2.9)
        if y is not None: s.nests.append((x, y + 3, z + 1))
    s.nests += [(5, 1, 9), (-6, 1, 8)]
    s.scatter(60, 18, ["dandelion", "oxeye_daisy", "cornflower", "poppy", "azure_bluet", "short_grass", "short_grass", "allium", "pink_tulip"], ("grass_block", "moss_block"), 7)
    s.arrive = (0, 1, 15); return s

def rustworks():
    s = Isle(23); s.ground(20, 12, lambda x, y, z: s.any("coarse_dirt", "gravel", "tuff", "coarse_dirt", "rooted_dirt"), lambda x, y, z: s.any("tuff", "stone", "raw_iron_block") if s.noise(x, z, 3, 4) > .7 else "tuff", lambda x, y, z: s.any("deepslate", "tuff", "deepslate_copper_ore", "deepslate_iron_ore") if s.noise(x, y + z, 3, 5) > .64 else "deepslate", 1.8, 14)
    skin = lambda x, y, z: ("waxed_oxidized_cut_copper" if s.noise(x + z, y * 1.6, 3.4, 8) > .56 else "waxed_weathered_cut_copper" if s.noise(x + z, y * 1.6, 3.4, 8) > .34 else "bricks") if s.r.random() > .07 else "waxed_exposed_cut_copper"
    # a hall with half of its walls gone
    for x in range(-10, 11):
        for z in range(-7, 8):
            s.put(x, 0, z, s.any("polished_deepslate", "smooth_stone", "smooth_stone", "cracked_deepslate_tiles", "iron_block") if (x + z) % 7 else "waxed_copper_grate")
            if abs(x) == 10 or abs(z) == 7:
                high = 1 + round(8.5 * s.noise(x * 1.3 + 9, z * 1.3, 4.2, 6))
                for y in range(1, high + 1): s.put(x, y, z, "polished_deepslate" if x % 5 == 0 and abs(z) == 7 or abs(x) == 10 and z % 7 == 0 else "waxed_oxidized_copper_grate" if y in (3, 4) and (x + z) % 3 else skin(x, y, z))
    for x in (-10, -5, 0, 5, 10):
        for z in (-7, 7):
            for y in range(1, 9 if (x + z) % 2 else 7): s.put(x, y, z, "polished_deepslate")
        for z in range(-7, 8):
            if s.r.random() > .25 and x != 0: s.put(x, 9, z, "waxed_weathered_cut_copper" if s.r.random() > .2 else "iron_block")
    for y in range(1, 4):
        for z in (-1, 0, 1): s.put(10, y, z, None)
    # two chimneys, one of them broken, and the smoke
    for cx, cz, tall in ((-13, -9, 19), (-14, 6, 11)):
        for y in range(-3, tall):
            r = 2.6 if y < 3 else 2.0
            for x in range(-3, 4):
                for z in range(-3, 4):
                    d = math.hypot(x, z)
                    if d <= r and (d > r - 1.2 or y < 1): s.put(cx + x, y, cz + z, "polished_deepslate" if y % 6 == 0 else "mud_bricks" if s.noise(cx + x + z, y, 3, 5) > .68 else "bricks")
        if tall > 15: s.put(cx, tall - 2, cz, "hay_block"); s.put(cx, tall - 1, cz, "campfire")
    # machines that nobody switched off
    def engine(x, z, face):
        s.box((x, 1, z), (x + 2, 2, z + 1), lambda *_: s.any("iron_block", "waxed_weathered_copper", "polished_deepslate")); s.put(x + 1, 1, z + 1, f"blast_furnace[facing={face},lit=true]"); s.put(x, 3, z, "lightning_rod"); s.put(x + 2, 3, z, "redstone_lamp"); s.put(x + 1, 3, z, "hopper"); s.put(x + 1, 2, z + 1, "observer[facing=up]")
    engine(-7, -5, "south"); engine(-2, -5, "south"); engine(4, -5, "south")
    for x in range(-8, 8): s.put(x, 1, 2, "rail[shape=east_west]" if s.r.random() > .25 else None)
    for x, z in ((-8, 4), (7, 4), (2, 5), (-3, 5)): s.put(x, 1, z, s.any("dropper", "cauldron", "grindstone", "anvil"))
    s.box((-1, 7, -2), (1, 7, 2), lambda x, y, z: "iron_chain[axis=x]" if s.r.random() > .5 else None); s.put(0, 8, 0, "iron_block")
    s.chest(-8, 1, -3, 0, "south", "barrel"); s.chest(0, 1, -5, 1, "south", "chest") if not s.get(0, 1, -5) else s.chest(2, 1, -5, 1, "south"); s.chest(8, 1, -4, 0, "west", "barrel"); s.chest(8, 1, 5, 0, "west", "barrel")
    s.boss = (0, 1, 1); s.arrive = (15, 1, 0)
    for x, z in ((13, -8), (12, 9), (-4, 14), (3, -15), (-17, -2)):
        y = s.top(x, z)
        if y is not None: s.ball((x, y, z), 1.6, lambda *_: s.any("waxed_weathered_copper", "raw_copper_block", "tuff", "iron_block"), 1, True)
    s.nests = [(12, (s.top(12, 9) or 0) + 1, 9), (-4, (s.top(-4, 14) or 0) + 1, 14), (13, (s.top(13, -8) or 0) + 1, -8)]
    s.scatter(26, 19, ["dead_bush", "short_dry_grass", "short_dry_grass", "bush"], ("coarse_dirt", "rooted_dirt"), 12); return s

def coral_crown():
    s = Isle(37); s.ground(20, 12, "sand", "sandstone", lambda x, y, z: s.any("stone", "prismarine", "stone", "dark_prismarine") if s.noise(x, z, 3, 2) > .5 else "stone", 1.8, 14)
    # the lagoon, and the coral that grows in it
    for x in range(-14, 15):
        for z in range(-14, 15):
            d = math.hypot(x, z) / (12.5 * (.86 + .28 * s.noise(math.cos(math.atan2(z, x)) * 7 + 30, math.sin(math.atan2(z, x)) * 7 + 30, 3)))
            if d >= 1: continue
            deep = 1 + round(4 * (1 - d ** 2.2))
            for y in range(-deep - 2, 1):
                s.put(x, y, z, "water" if y > -deep else s.any("sand", "sand", "gravel", "clay"))
            for y in range(1, 5): s.put(x, y, z, None)
            if d < .93 and s.r.random() < .24 and math.hypot(x, z) > 5:
                c = s.any("tube", "brain", "bubble", "fire", "horn"); s.put(x, 1 - deep, z, c + "_coral_block")
                if deep > 2: s.put(x, 2 - deep, z, s.any(c + "_coral[waterlogged=true]", c + "_coral_fan[waterlogged=true]", c + "_coral_block", "sea_pickle[pickles=3,waterlogged=true]"))
    # a crown of prismarine in the middle: a round floor, eight points, a light
    for x in range(-6, 7):
        for z in range(-6, 7):
            d = math.hypot(x, z)
            if d < 5.6:
                for y in range(-5, 1): s.put(x, y, z, "prismarine_bricks" if d > 4.4 or y < 0 else "sea_lantern" if d < 1 or (abs(x) == abs(z) == 2) else "dark_prismarine" if (x + z) % 2 else "prismarine_bricks")
    for i in range(8):
        a = math.radians(45 * i + 22.5); x, z = 5 * math.cos(a), 5 * math.sin(a); tall = 7 if i % 2 else 5
        for y in range(1, tall + 1): s.put(x * (1 + y * .035), y, z * (1 + y * .035), "gold_block" if y == tall else "dark_prismarine" if y < 3 else "prismarine_bricks")
        s.put(x * (1 + tall * .035), tall + 1, z * (1 + tall * .035), "sea_lantern" if i % 2 else "end_rod")
    for x in range(-1, 2):
        for z in range(5, 16):
            if z % 2 == 0 or x == 0: s.put(x, 0, z, "jungle_slab[type=top]" if s.get(x, 0, z) == "water" else s.get(x, 0, z))
    def palm(x, z, lean):
        y = s.top(x, z)
        if y is None: return
        for i in range(1, 8): s.put(x + lean[0] * (i * i / 26), y + i, z + lean[1] * (i * i / 26), "jungle_wood")
        x, z, y = round(x + lean[0] * 49 / 26), round(z + lean[1] * 49 / 26), y + 8
        for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)):
            for i in range(0, 5): s.new(x + dx * i * (.75 if dx and dz else 1), y - (0 if i < 2 else 1 if i < 4 else 2), z + dz * i * (.75 if dx and dz else 1), "jungle_leaves" + LEAF)
        s.put(x + 1, y - 1, z, "cocoa[age=2,facing=west]")
    palm(-15, 4, (-1, .3)); palm(14, -7, (1, -.4)); palm(8, 15, (.4, 1)); palm(-9, -14, (-.4, -1)); palm(15, 5, (1, .2))
    # water falls from the rim
    for x, z in ((-19, -3), (3, -19)):
        a = math.atan2(z, x)
        for t in range(10, 24):
            X, Z = t * math.cos(a), t * math.sin(a); y = s.top(X, Z, 3)
            if y is None: break
            if s.get(X, y, Z) != "water": s.put(X, y, Z, "water"); [s.put(X, k, Z, None) for k in range(y + 1, y + 3)]
    s.chest(0, 1, -3, 1, "south"); s.chest(-12, (s.top(-15, 0) or 0) + 1, 0, 0, "east") if False else None
    for x, z in ((-16, -4), (12, 11)):
        y = s.top(x, z)
        if y is not None: s.chest(x, y + 1, z, 0, "south", "barrel")
    s.scatter(16, 19, ["sea_pickle[pickles=2,waterlogged=false]", "dead_bush", "short_dry_grass", "tall_dry_grass"], ("sand",), 13)
    s.nests = [(x, (s.top(x, z) or 0) + 1, z) for x, z in ((-13, 10), (16, -2), (-3, -17))]; s.boss = (0, 1, 0); s.arrive = (0, (s.top(0, 16) or 0) + 1, 16); return s

def frostspire():
    s = Isle(41); s.ground(17, 17, lambda x, y, z: s.any("snow_block", "snow_block", "snow_block", "packed_ice"), lambda x, y, z: s.any("packed_ice", "snow_block"), lambda x, y, z: s.any("packed_ice", "blue_ice", "stone", "calcite"), 2.5, 10)
    wall = lambda x, y, z: "blue_ice" if (y + round(4 * math.atan2(z, x))) % 9 == 0 else "calcite" if y % 10 == 0 else "snow_block" if s.noise(math.atan2(z, x) * 4 + 40, y * .8, 2.6, 4) > .66 else "packed_ice"
    H = 30
    for y in range(0, H + 1):
        R = 7.6 - 1.1 * min(1, y / 18)
        for x in range(-9, 10):
            for z in range(-9, 10):
                d = math.hypot(x, z)
                if R - 1.5 < d <= R: s.put(x, y, z, wall(x, y, z))
                elif d <= R - 1.5: s.put(x, y, z, "polished_diorite" if y == 0 else "blue_ice" if d < 1.2 and y % 6 else "sea_lantern" if d < .5 else None if d >= 1.2 else "packed_ice")
    # windows and the door
    for y in range(4, H - 2, 6):
        for a in range(0, 360, 60):
            x, z = 6.6 * math.cos(math.radians(a + y * 9)), 6.6 * math.sin(math.radians(a + y * 9))
            for t in (0, 1): 
                for k in (.86, 1, 1.12): s.put(x * k, y + t, z * k, "light_blue_stained_glass" if k == 1 else None)
    # the stair winds up along the wall, half a block with every step
    n = 0; ang = math.radians(100)
    while n / 2 < H - 1:
        y = n // 2 + 1; half = "bottom" if n % 2 == 0 else "top"
        for r in (2.4, 3.2, 4.0, 4.7):
            x, z = r * math.cos(ang), r * math.sin(ang)
            if math.hypot(round(x), round(z)) < 5.2 and math.hypot(round(x), round(z)) > 1.2 and (round(x), y, round(z)) not in s.b: s.put(x, y, z, f"quartz_slab[type={half}]")
        if n in (18, 38):
            for r in (3.2, 4.0): s.put(r * math.cos(ang + .5), y, r * math.sin(ang + .5), "quartz_block")
            s.chest(round(4.0 * math.cos(ang + .5)), y + 1, round(4.0 * math.sin(ang + .5)), 0, "south", "barrel")
        n += 1; ang += .235
    for x in range(-10, 11):
        for z in range(-10, 11):
            d = math.hypot(x, z)
            if d < 9.4:
                hole = 1.4 < math.hypot(x, z) < 5.3 and ((math.atan2(z, x) - ang + math.pi * 2.0) % (2 * math.pi)) > 2 * math.pi - 1.75
                if not hole: s.put(x, H, z, "blue_ice" if d > 8.4 or d < 1.5 else "polished_diorite" if (x + z) % 2 else "snow_block")
                if d > 8.3: s.put(x, H + 1, z, "packed_ice"); s.put(x, H - 1, z, "packed_ice")
                if d > 8.3 and round(math.degrees(math.atan2(z, x)) / 11.25) % 2: s.put(x, H + 2, z, "packed_ice")
    for i in range(6):
        a = math.radians(60 * i + 15); tall = 7 if i % 2 else 5
        for y in range(H - 6, H + tall): s.put((9.4 + .16 * (y - H)) * math.cos(a), y, (9.4 + .16 * (y - H)) * math.sin(a), "blue_ice"); 
    s.put(0, H + 1, 0, "sea_lantern"); s.chest(0, H + 1, -6, 1, "south"); s.boss = (3, H + 1, 3)
    for z in range(5, 10):
        for y in (1, 2, 3): 
            for x in (-1, 0, 1):
                if y < 3 or x == 0: s.put(x, y, z, None)
    for x, z in ((-11, 4), (11, -6), (3, -13), (-8, -10), (12, 5)): s.tree(x, z, "spruce_log", "spruce_leaves" + LEAF, 6, 2.6)
    for x, z, t in ((-13, -3, 6), (9, 10, 5), (-6, 12, 4)):
        y = s.top(x, z)
        if y is not None:
            for i in range(t): s.ball((x, y + i, z), 1.5 * (1 - i / t) + .3, "packed_ice")
    s.nests = [(x, (s.top(x, z, 6) or 0) + 1, z) for x, z in ((10, 2), (-9, 7), (6, -11))]; s.arrive = (0, (s.top(0, 13) or 0) + 1, 13); return s

def cinderhold():
    s = Isle(53); s.ground(20, 15, lambda x, y, z: s.any("blackstone", "basalt", "blackstone", "netherrack") if s.noise(x, z, 3, 3) < .68 else "magma_block", lambda x, y, z: s.any("blackstone", "smooth_basalt"), lambda x, y, z: s.any("blackstone", "smooth_basalt", "magma_block", "netherrack") if s.noise(x, y + z, 3, 7) > .6 else "blackstone", 3.2, 12)
    brick = lambda *_: s.any("polished_blackstone_bricks", "polished_blackstone_bricks", "cracked_polished_blackstone_bricks", "gilded_blackstone" if s.r.random() < .2 else "polished_blackstone_bricks", "nether_bricks")
    s.box((-9, 0, -8), (9, 0, 8), lambda x, y, z: "polished_blackstone" if (x + z) % 2 else "polished_blackstone_bricks")
    for x in range(-9, 10):
        for z in range(-8, 9):
            if abs(x) == 9 or abs(z) == 8:
                for y in range(1, 8): s.put(x, y, z, "red_nether_bricks" if y == 5 else brick())
                if (x + z) % 2 == 0: s.put(x, 8, z, "polished_blackstone_bricks")
                if 2 <= abs(x) <= 6 and x % 2 == 0 and abs(z) == 8 or 2 <= abs(z) <= 5 and z % 2 == 0 and abs(x) == 9: s.put(x, 3, z, "iron_bars"); s.put(x, 4, z, "iron_bars")
    for cx in (-9, 9):
        for cz in (-8, 8):
            for y in range(-2, 13):
                for x in range(-2, 3):
                    for z in range(-2, 3):
                        if abs(x) + abs(z) < 4 and (abs(x) == 2 or abs(z) == 2 or y in (0, 10)): s.put(cx + x, y, cz + z, brick() if y < 11 else "polished_blackstone_bricks" if (x + z) % 2 else None)
            s.put(cx, 11, cz, "netherrack"); s.put(cx, 12, cz, "fire"); s.put(cx, 1, cz, "shroomlight")
    for y in range(1, 5):
        for x in (-1, 0, 1): 
            for z in (8,): s.put(x, y, z, None if y < 4 or x == 0 else "red_nether_bricks")
    # the great forge: a chimney over a pit of lava
    s.box((-3, 1, -7), (3, 6, -5), brick); s.box((-2, 1, -6), (2, 3, -5), None); s.box((-2, 0, -6), (2, 0, -5), "lava"); s.box((-2, -1, -6), (2, -1, -5), "blackstone")
    for y in range(6, 17):
        w = 3 - (y - 6) // 4
        for x in range(-w, w + 1):
            for z in range(-7, -4):
                if abs(x) == w or z in (-7, -5): s.put(x, y, z, brick())
    s.put(0, 15, -6, "campfire"); s.put(0, 14, -6, "hay_block")
    for x in (-6, 6):
        s.put(x, 1, -5, "anvil"); s.put(x, 1, -3, "smithing_table"); s.put(x, 1, 4, "blast_furnace[facing=south,lit=true]"); s.put(x, 6, 0, "iron_chain"); s.put(x, 7, 0, "iron_chain"); s.put(x, 5, 0, "soul_lantern[hanging=true]" if x < 0 else "lantern[hanging=true]")
        for z in range(-7, 8): s.put(x, 8, z, "crimson_stem[axis=z]")
    for x, z in ((-3, 3), (3, 3), (-3, -2), (3, -2)): s.put(x, 0, z, "shroomlight")
    s.chest(-7, 1, 6, 0, "east", "barrel"); s.chest(7, 1, 6, 0, "west", "barrel"); s.chest(0, 1, -4, 1, "south"); s.boss = (0, 1, 1)
    # lava falls over the edge
    for x0, z0 in ((-17, -10), (18, 3), (-8, 18)):
        a = math.atan2(z0, x0)
        for t in range(13, 25):
            X, Z = t * math.cos(a), t * math.sin(a); y = s.top(X, Z, 6)
            if y is None: break
            s.put(X, y, Z, "lava")
    for x, z, t in ((14, -10, 8), (-14, 8, 6), (12, 11, 5), (-12, -13, 7)):
        y = s.top(x, z)
        if y is not None:
            for i in range(-1, t): s.ball((x + i * .15, y + i, z), 1.7 * (1 - i / t) + .4, lambda *_: s.any("basalt", "polished_basalt", "magma_block" if s.r.random() < .3 else "basalt"))
    s.scatter(22, 19, ["crimson_roots", "crimson_fungus", "fire"], ("netherrack",), 12); s.scatter(8, 19, ["fire"], ("magma_block", "netherrack"), 12)
    s.nests = [(x, (s.top(x, z) or 0) + 1, z) for x, z in ((-15, 2), (14, -4), (5, 15))]; s.arrive = (0, (s.top(0, 14) or 0) + 1, 14); return s

def starfall_reach():
    s = Isle(67); s.ground(21, 18, lambda x, y, z: s.any("end_stone", "end_stone", "end_stone_bricks") if s.noise(x, z, 4, 3) < .66 else "amethyst_block", "end_stone", lambda x, y, z: s.any("obsidian", "crying_obsidian", "end_stone", "amethyst_block") if s.noise(x, y + z, 3, 7) > .55 else "end_stone", 3, 13)
    for x in range(-12, 13):
        for z in range(-12, 13):
            d = math.hypot(x, z); a = math.degrees(math.atan2(z, x)) % 72
            if d < 12: s.put(x, 0, z, "gold_block" if 10.6 < d < 11.4 else "crying_obsidian" if d < 2 else "polished_blackstone" if d > 11.4 else "purpur_block" if abs(a - 36) * d < 95 else "obsidian" if d < 10.7 else "purpur_pillar")
    for i in range(5):
        a = math.radians(72 * i + 18); x, z = 10.8 * math.cos(a), 10.8 * math.sin(a); tall = 11 if i != 3 else 5
        for y in range(1, tall):
            for dx in (0, 1):
                for dz in (0, 1): s.put(x + dx, y, z + dz, "purpur_pillar" if y % 4 else "end_stone_bricks")
        if tall > 6:
            for dx in (0, 1):
                for dz in (0, 1): s.put(x + dx, tall, z + dz, "pearlescent_froglight")
    # the star that fell, still hanging a little above the floor, and its broken ring
    star = lambda x, y, z: s.any("pearlescent_froglight", "yellow_stained_glass", "sea_lantern", "gold_block")
    s.ball((0, 19, 0), 2.6, star)
    for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
        for i in range(2, 7): s.put(d[0] * i, 19 + d[1] * i, d[2] * i, "yellow_stained_glass" if i > 4 else "gold_block")
    for i in range(0, 360, 3):
        if i % 90 < 62:
            a = math.radians(i)
            for r in (13, 14): s.put(r * math.cos(a), 19 + 4.5 * math.sin(a), r * math.sin(a), "crying_obsidian" if (i // 3) % 5 else "purple_stained_glass"); s.put(r * math.cos(a), 20 + 4.5 * math.sin(a), r * math.sin(a), "obsidian")
    for x, z, h in ((17, -6, 9), (-16, -8, 12), (-13, 13, 7), (12, 14, 10), (2, -18, 8)):
        y = s.top(x, z)
        if y is not None:
            for i in range(-1, h): s.ball((x + i * .22 * (1 if x > 0 else -1), y + i, z), 1.9 * (1 - i / h) + .3, lambda *_: s.any("amethyst_block", "amethyst_block", "budding_amethyst" if s.r.random() < .25 else "amethyst_block", "purple_stained_glass"))
    for x, y, z, r in ((26, 6, 4, 2.6), (-25, 9, -3, 2.2), (6, 4, 27, 2.4), (-9, 12, -25, 2)): s.ball((x, y, z), r, lambda *_: s.any("end_stone", "obsidian", "amethyst_block"), .7)
    s.scatter(10, 20, ["amethyst_cluster", "large_amethyst_bud"], ("amethyst_block",), 12)
    s.chest(0, 1, -9, 1, "south"); s.chest(-9, 1, 3, 0, "east", "barrel"); s.chest(9, 1, 3, 0, "west", "barrel"); s.boss = (0, 1, 0)
    s.nests = [(x, (s.top(x, z, 8) or 0) + 1, z) for x, z in ((-17, 2), (17, 3), (-6, 17), (8, -15))]; s.arrive = (6, (s.top(6, 15, 8) or 0) + 1, 15); return s
# id, name, what it is, icon, colour, the phase that opens it, loot of the plain chest and the rich one, what mods add ("!" always), bees, the boss and its helpers
ISLES = [
 ("honeyfall", "Honeyfall", "A hive as big as a house", "honeycomb_block", "yellow", "quarry", "Hive Queen", "uncommon",
  [("honeycomb", 4, 8), ("honey_bottle", 2, 4), ("iron_ingot", 6, 12), ("bread", 4, 8), ("beehive", 1, 1), ("golden_apple", 1, 1)],
  ["!metabees:bee_jar 2", "!metabees:apiary 1", "metabees:honey_drop 12", "metabees:meadow_comb 6", "metabees:copper_comb 4", "metabees:honey_bench 1", "metabees:swift_honey 1", "apotheosis:mysterious_scrap_metal 4"], ["meadow", "timber", "clay", "stone", "coal", "copper", "iron", "meadow"]),
 ("rustworks", "Rustworks", "Machines nobody switched off", "waxed_weathered_cut_copper", "aqua", "tides", "The Foreman", "uncommon",
  [("copper_block", 3, 6), ("iron_ingot", 10, 18), ("redstone", 12, 24), ("piston", 2, 4), ("gold_ingot", 6, 10), ("powered_rail", 6, 12)],
  ["energizedpower:basic_machine_frame 2", "energizedpower:copper_cable 16", "vastores:steel_ingot 8", "energizedpower:silicon 12", "infinity_nexus_core:redstone_component 1", "metabees:bee_jar 2", "apotheosis:timeworn_fabric 3", "metamobs:mob_net 1"], ["copper", "iron", "redstone"]),
 ("coral", "Coral Crown", "A lagoon that floats", "brain_coral_block", "blue", "dunes", "Captain Brine", "rare",
  [("prismarine_shard", 12, 24), ("sea_lantern", 4, 8), ("nautilus_shell", 2, 4), ("cooked_salmon", 6, 12), ("diamond", 1, 2), ("sponge", 1, 2)],
  ["metabees:tide_honey 2", "metabees:lapis_comb 4", "vastores:silver_ingot 6", "apotheosis:timeworn_fabric 4", "apotheosis:gem_dust 4", "metabees:bee_jar 2"], ["sand", "lapis", "clay"]),
 ("frostspire", "Frostspire", "Thirty blocks of stairs", "blue_ice", "white", "lush", "The Cold Wind", "rare",
  [("blue_ice", 8, 16), ("emerald", 6, 12), ("diamond", 2, 3), ("wind_charge", 6, 12), ("experience_bottle", 8, 16), ("rabbit_stew", 1, 1)],
  ["metabees:stone_honey 2", "metabees:emerald_comb 3", "apotheosis:luminous_crystal_shard 2", "apotheosis:gem_dust 6", "extendedcrafting:black_iron_ingot 6", "ae2:fluix_crystal 12"], ["frost", "emerald", "slime"]),
 ("cinderhold", "Cinderhold", "The forge is still hot", "magma_block", "red", "starfall", "Furnace Heart", "epic",
  [("netherite_scrap", 1, 2), ("blaze_rod", 6, 10), ("gold_block", 2, 4), ("golden_apple", 2, 3), ("diamond", 3, 6), ("fire_charge", 6, 12)],
  ["!metamachines:ember_forge 1", "!metamachines:meta_frame 8", "metabees:ember_honey 2", "metabees:quartz_comb 6", "apotheosis:arcane_sands 2", "apotheosis:luminous_crystal_shard 4", "metaae2:meta_crystal 4", "metaae2:speed_card 1"], ["ember", "quartz", "gold"]),
 ("starfall", "Starfall Reach", "Where the star came down", "crying_obsidian", "light_purple", "abyss", "The Fallen Star", "mythic",
  [("ender_pearl", 8, 16), ("experience_bottle", 24, 40), ("diamond_block", 2, 4), ("netherite_ingot", 1, 3), ("nether_star", 1, 1), ("enchanted_golden_apple", 1, 1)],
  ["!apotheosis:godforged_pearl 1", "metabees:ender_comb 6", "metabees:royal_honey 2", "metaae2:core_3 1", "metaae2:meta_crystal 12", "apotheosis:arcane_sands 4", "metaseeds:essence_4 2", "vastdepths:stellarite_ingot 3"], ["ender", "certus", "alloy", "diamond"]),
]
BUILD = dict(honeyfall=honeyfall, rustworks=rustworks, coral=coral_crown, frostspire=frostspire, cinderhold=cinderhold, starfall=starfall_reach)

# --- written as a structure the game places
def nbt(v):
    if isinstance(v, bool): return 1, struct.pack(">b", v)
    if isinstance(v, int): return 3, struct.pack(">i", v)
    if isinstance(v, str): b = v.encode(); return 8, struct.pack(">H", len(b)) + b
    if isinstance(v, dict): return 10, b"".join(bytes([t]) + struct.pack(">H", len(k)) + k.encode() + d for k, x in v.items() for t, d in [nbt(x)]) + b"\0"
    if isinstance(v, (list, tuple)): all = [nbt(x) for x in v]; return 9, bytes([all[0][0] if all else 0]) + struct.pack(">i", len(all)) + b"".join(d for _, d in all)
    raise TypeError(v)
def structure(s, version):
    lo = [min(p[i] for p in s.b) for i in range(3)]; size = [max(p[i] for p in s.b) - lo[i] + 1 for i in range(3)]
    names = sorted(set(s.b.values())); at = {n: i for i, n in enumerate(names)}
    def state(n):
        name, _, props = n.rstrip("]").partition("["); r = {"Name": "minecraft:" + name}
        if props: r["Properties"] = dict(p.split("=") for p in props.split(","))
        return r
    own = {"chest", "barrel", "campfire", "blast_furnace", "hopper", "dropper"}
    blocks = [{"pos": [p[i] - lo[i] for i in range(3)], "state": at[b], **({"nbt": {"id": "minecraft:" + b.split("[")[0]}} if b.split("[")[0] in own else {})} for p, b in sorted(s.b.items(), key=lambda e: (e[0][1], e[0][2], e[0][0]))]
    t, d = nbt({"DataVersion": version, "size": size, "palette": [state(n) for n in names], "blocks": blocks, "entities": []})
    return gzip.compress(bytes([t]) + b"\0\0" + d, 9, mtime=0), lo, size
def picture(s, path, colors):
    """A small view of an island from above and the side, for the book."""
    from PIL import Image
    im = Image.new("RGBA", (168, 128)); px = im.load(); u = 2
    xs = [p[0] - p[2] for p in s.b]; ys = [(p[0] + p[2]) / 2 - p[1] * 1.15 for p in s.b]; ox, oy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2; k = min(160 / (max(xs) - min(xs) + 3), 122 / (max(ys) - min(ys) + 3))
    def cube(p, c):
        x, y, z = p; X = 84 + (x - z - ox) * k; Y = 64 + ((x + z) / 2 - y * 1.15 - oy) * k
        for i in range(int(X - k), int(X + k) + 1):
            for j in range(int(Y - k * .5), int(Y + k * 1.7) + 1):
                if 0 <= i < 168 and 0 <= j < 128:
                    a, b = (i + .5 - X) / k, (j + .5 - Y) / k
                    if abs(a) > 1.02: continue
                    if abs(a) / 1 + abs(b) / .5 <= 1.02: f = 1.12
                    elif b > 0 and b - .5 * (1 - abs(a)) <= 1.17: f = .82 if a < 0 else .62
                    else: continue
                    px[i, j] = tuple(min(255, int(v * f)) for v in c) + (255,)
    for p in sorted(s.b, key=lambda p: (p[0] + p[2] + p[1], p[1])):
        if all((p[0] + a, p[1] + b, p[2] + c) in s.b for a, b, c in ((1, 0, 0), (0, 1, 0), (0, 0, 1))): continue
        name = s.b[p].split("[")[0]; c = colors.get(name)
        if c: cube(p, c)
    im.resize((84, 64), Image.BOX).save(path)
if __name__ == "__main__":
    for k, f in BUILD.items():
        s = f(); data, lo, size = structure(s, 0); print(k, len(s.b), "blocks", size, len(data) // 1024, "KB", "chests", len(s.chests), "nests", len(s.nests), "arrive", s.arrive, s.get(s.arrive[0], s.arrive[1] - 1, s.arrive[2]))
