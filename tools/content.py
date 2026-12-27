"""What Blockseed holds: its phases, gifts, visitors and goals. build.py turns this into the mod's data files."""

# One entry per phase. pool: block -> weight. visitors: what may hop onto the block. gift: (item, least, most, weight or None = always)
def P(id, name, need, color, line, pool, visitors, gift, half=()):
    return dict(id=id, name=name, need=need, color=color, line=line, pool=pool, visitors=visitors, gift=gift, half=half)

PHASES = [
 P("meadow", "Meadow", 50, "green", "Soft ground and first wood",
   {"grass_block": 8, "dirt": 6, "oak_log": 7, "birch_log": 3, "pumpkin": 1, "melon": 1, "clay": 1, "hay_block": 1, "coarse_dirt": 1},
   ["sheep", "cow", "chicken", "pig"],
   [("lava_bucket", 1, 1, None), ("ice", 2, 2, None), ("oak_sapling", 2, 3, None), ("bone_meal", 6, 10, None), ("bread", 4, 6, None), ("wheat_seeds", 3, 5, 3), ("carrot", 1, 3, 2), ("potato", 1, 3, 2), ("sugar_cane", 1, 2, 2), ("string", 3, 5, 1)],
   [("apple", 3, 5, None), ("torch", 8, 12, None), ("stone_pickaxe", 1, 1, None), ("birch_sapling", 1, 2, None), ("pumpkin_seeds", 2, 3, 1), ("melon_seeds", 2, 3, 1)]),
 P("grove", "Grove", 70, "yellow", "Every tree has a place here",
   {"moss_block": 4, "podzol": 3, "mud": 2, "rooted_dirt": 2, "spruce_log": 3, "jungle_log": 3, "acacia_log": 3, "dark_oak_log": 3, "cherry_log": 2, "mangrove_log": 2, "pale_oak_log": 1, "brown_mushroom_block": 1, "red_mushroom_block": 1, "bamboo_block": 1, "bee_nest": 1, "cobblestone": 3},
   ["rabbit", "fox", "wolf", "bee", "parrot", "frog", "horse"],
   [("spruce_sapling", 2, 3, None), ("jungle_sapling", 1, 3, None), ("acacia_sapling", 1, 3, None), ("dark_oak_sapling", 4, 4, None), ("cherry_sapling", 1, 2, None), ("mangrove_propagule", 1, 2, None), ("bamboo", 2, 4, None), ("cocoa_beans", 2, 3, 1), ("sweet_berries", 3, 6, 1), ("vine", 2, 4, 1), ("glow_berries", 3, 5, 1)],
   [("shears", 1, 1, None), ("water_bucket", 1, 1, None), ("pale_oak_sapling", 4, 4, None), ("honeycomb", 3, 6, None), ("flower_pot", 1, 3, 1), ("red_mushroom", 2, 3, 1), ("brown_mushroom", 2, 3, 1), ("white_wool", 3, 6, None)]),
 P("quarry", "Quarry", 90, "white", "Stone, coal and the first iron",
   {"stone": 9, "cobblestone": 6, "andesite": 2, "diorite": 2, "granite": 2, "gravel": 2, "tuff": 2, "coal_ore": 6, "iron_ore": 5, "copper_ore": 4, "dripstone_block": 1},
   ["zombie", "spider", "skeleton", "chicken", "cow"],
   [("iron_ingot", 4, 6, None), ("coal", 8, 14, None), ("bucket", 1, 1, None), ("cooked_beef", 4, 7, None), ("torch", 12, 20, None), ("pointed_dripstone", 2, 4, 1), ("cobblestone", 24, 32, None), ("flint", 2, 5, 1)],
   [("iron_pickaxe", 1, 1, None), ("shield", 1, 1, None), ("raw_iron", 5, 9, None), ("raw_copper", 8, 14, None), ("cauldron", 1, 1, None), ("rail", 8, 16, 1), ("gunpowder", 2, 4, 1)]),
 P("foundry", "Foundry", 110, "red", "Metal for machines",
   {"deepslate": 6, "cobbled_deepslate": 3, "deepslate_iron_ore": 6, "deepslate_copper_ore": 4, "deepslate_gold_ore": 4, "deepslate_redstone_ore": 5, "deepslate_coal_ore": 3, "smooth_basalt": 1, "raw_iron_block": 1, "raw_copper_block": 1, "bricks": 1},
   ["creeper", "zombie", "skeleton", "cave_spider", "iron_golem"],
   [("redstone", 12, 20, None), ("gold_ingot", 4, 7, None), ("piston", 2, 3, None), ("hopper", 2, 2, None), ("iron_ingot", 6, 10, None), ("glass", 8, 16, None), ("repeater", 1, 3, 1), ("observer", 1, 2, 1), ("comparator", 1, 2, 1)],
   [("blast_furnace", 1, 1, None), ("anvil", 1, 1, None), ("quartz", 10, 16, None), ("lightning_rod", 1, 1, 1), ("lapis_lazuli", 6, 12, None), ("slime_ball", 4, 8, None)]),
 P("tides", "Tides", 80, "blue", "The sea, one block at a time",
   {"sand": 6, "sandstone": 3, "red_sand": 2, "terracotta": 2, "prismarine": 4, "prismarine_bricks": 1, "dark_prismarine": 1, "sea_lantern": 2, "wet_sponge": 1, "dried_kelp_block": 1, "tube_coral_block": 1, "brain_coral_block": 1, "bubble_coral_block": 1, "fire_coral_block": 1, "horn_coral_block": 1, "clay": 2, "lapis_ore": 2},
   ["turtle", "drowned", "camel", "husk", "axolotl"],
   [("fishing_rod", 1, 1, None), ("water_bucket", 1, 1, None), ("kelp", 3, 6, None), ("cactus", 1, 3, None), ("seagrass", 2, 4, 1), ("sea_pickle", 2, 4, 1), ("cooked_cod", 5, 8, None), ("ink_sac", 3, 6, None), ("lily_pad", 2, 4, 1)],
   [("oak_boat", 1, 1, None), ("nautilus_shell", 8, 8, None), ("heart_of_the_sea", 1, 1, None), ("sponge", 1, 2, None), ("trident", 1, 1, 1), ("turtle_scute", 2, 5, 2)]),
 P("frostline", "Frostline", 80, "white", "Cold wind, blue ice",
   {"snow_block": 6, "ice": 3, "packed_ice": 5, "blue_ice": 2, "spruce_log": 3, "stone": 3, "emerald_ore": 2, "coal_ore": 2, "iron_ore": 3, "gold_ore": 2, "calcite": 1, "cobblestone": 2},
   ["polar_bear", "goat", "stray", "snow_golem", "fox"],
   [("leather_boots", 1, 1, None), ("powder_snow_bucket", 1, 1, None), ("emerald", 4, 8, None), ("rabbit_stew", 1, 1, None), ("campfire", 1, 2, None), ("lead", 1, 2, 1), ("goat_horn", 1, 1, 1)],
   [("villager_spawn_egg", 2, 2, None), ("white_bed", 2, 2, None), ("bell", 1, 1, None), ("emerald", 6, 12, None), ("bread", 8, 12, None), ("lectern", 1, 1, None)]),
 P("geode", "Geode", 110, "pink", "Everything here shines",
   {"amethyst_block": 5, "calcite": 3, "smooth_basalt": 2, "lapis_ore": 3, "deepslate_lapis_ore": 2, "emerald_ore": 3, "diamond_ore": 3, "deepslate_diamond_ore": 3, "redstone_ore": 3, "gold_ore": 3, "tinted_glass": 1, "stone": 2, "deepslate": 2},
   ["cave_spider", "witch", "allay", "skeleton", "armadillo"],
   [("diamond", 2, 4, None), ("amethyst_shard", 10, 16, None), ("lapis_lazuli", 12, 20, None), ("book", 4, 6, None), ("experience_bottle", 6, 12, None), ("spyglass", 1, 1, 1), ("name_tag", 1, 1, 1)],
   [("enchanting_table", 1, 1, None), ("bookshelf", 5, 8, None), ("golden_apple", 1, 2, None), ("diamond", 2, 4, None), ("saddle", 1, 1, 1)]),
 P("ember", "Ember", 120, "red", "The heat comes up from below",
   {"netherrack": 6, "soul_sand": 3, "soul_soil": 2, "basalt": 2, "blackstone": 3, "nether_quartz_ore": 5, "nether_gold_ore": 4, "glowstone": 3, "magma_block": 2, "crimson_stem": 2, "warped_stem": 2, "shroomlight": 1, "nether_wart_block": 1, "gilded_blackstone": 1, "obsidian": 2, "ancient_debris": 1},
   ["zombified_piglin", "magma_cube", "blaze", "strider", "wither_skeleton", "hoglin"],
   [("obsidian", 10, 12, None), ("flint_and_steel", 1, 1, None), ("nether_wart", 3, 6, None), ("lava_bucket", 1, 1, None), ("crimson_fungus", 1, 3, None), ("warped_fungus", 1, 3, None), ("blaze_rod", 2, 4, None), ("ghast_tear", 1, 2, 1)],
   [("brewing_stand", 1, 1, None), ("golden_carrot", 6, 10, None), ("netherite_scrap", 1, 2, None), ("magma_cream", 3, 6, None), ("crying_obsidian", 2, 4, 1), ("respawn_anchor", 1, 1, 1)]),
 P("hollow", "Hollow", 120, "purple", "Quiet, pale and very far away",
   {"end_stone": 8, "end_stone_bricks": 2, "purpur_block": 3, "purpur_pillar": 2, "obsidian": 3, "crying_obsidian": 2, "deepslate_diamond_ore": 3, "deepslate_emerald_ore": 2, "sculk": 2, "sculk_catalyst": 1, "white_concrete": 1, "black_concrete": 1},
   ["enderman", "endermite", "shulker", "phantom", "breeze"],
   [("end_portal_frame", 12, 12, None), ("ender_eye", 12, 12, None), ("chorus_flower", 1, 3, None), ("ender_pearl", 4, 8, None), ("arrow", 32, 48, None), ("golden_apple", 2, 3, None)],
   [("shulker_shell", 2, 4, None), ("ender_chest", 1, 1, None), ("echo_shard", 2, 5, 1), ("disc_fragment_5", 1, 3, 1), ("diamond", 4, 7, None), ("end_rod", 4, 8, None)]),
 P("starforge", "Starforge", 120, "yellow", "The rarest metals there are",
   {"ancient_debris": 2, "raw_gold_block": 2, "raw_iron_block": 3, "raw_copper_block": 2, "deepslate_diamond_ore": 4, "redstone_block": 1, "lapis_block": 1, "deepslate": 3, "crying_obsidian": 2, "deepslate_gold_ore": 3, "deepslate_redstone_ore": 3, "copper_block": 1, "glowstone": 1},
   ["creeper", "witch", "vindicator", "wither_skeleton", "blaze"],
   [("netherite_ingot", 1, 1, None), ("netherite_upgrade_smithing_template", 1, 1, None), ("diamond_block", 1, 2, None), ("wither_skeleton_skull", 1, 1, None), ("soul_sand", 4, 4, None), ("experience_bottle", 16, 24, None)],
   [("enchanted_golden_apple", 1, 1, None), ("totem_of_undying", 1, 1, None), ("nether_star", 1, 1, None), ("breeze_rod", 2, 5, 1), ("heavy_core", 1, 1, 1)]),
 P("wildseed", "Wildseed", 100, "green", "Everything, forever",
   {}, [],
   [("diamond", 3, 6, None), ("emerald", 5, 12, None), ("golden_carrot", 8, 16, None), ("netherite_scrap", 1, 2, 2), ("experience_bottle", 8, 16, None), ("shulker_shell", 1, 2, 1), ("golden_apple", 1, 3, 2), ("ender_pearl", 3, 6, 1), ("nether_star", 1, 1, 1)]),
]

# A small cache may turn up in any phase.
CACHE = [("bread", 2, 4, 4), ("iron_nugget", 6, 14, 4), ("torch", 4, 8, 4), ("bone_meal", 3, 6, 4), ("coal", 3, 6, 3), ("string", 2, 4, 2), ("paper", 3, 6, 2), ("leather", 2, 4, 2), ("gold_nugget", 6, 14, 2), ("egg", 2, 4, 2), ("glass_bottle", 1, 3, 1), ("emerald", 1, 2, 1), ("feather", 2, 4, 2), ("arrow", 6, 12, 2)]

# Blocks and gifts that join in when a mod is installed. probe: a block only that mod has.
V = "vastores:"; S = "silentgems:"; E = "energizedpower:"; R = "refined_storage_horizon:"; X = "extendedcrafting:"
def ores(ns, names, w=1): return {ns + n: w for n in names}
MODS = {
 "vastores": dict(probe=V + "tin_ore", pool={
     "quarry": ores(V, ["tin_ore", "lead_ore", "zinc_ore", "aluminum_ore"]),
     "foundry": ores(V, ["deepslate_tin_ore", "deepslate_lead_ore", "deepslate_zinc_ore", "deepslate_aluminum_ore", "deepslate_nickel_ore", "deepslate_silver_ore"], 2),
     "geode": ores(V, ["ruby_ore", "sapphire_ore", "peridot_ore"], 2),
     "starforge": ores(V, ["deepslate_platinum_ore", "deepslate_osmium_ore", "deepslate_iridium_ore", "deepslate_uranium_ore"], 3) | ores(V, ["raw_nickel_block", "raw_silver_block"])},
     gift={"foundry": ["steel_ingot 4", "bronze_ingot 6"], "starforge": ["iridium_ingot 1", "platinum_ingot 2"]}),
 "silentgems": dict(probe=S + "ruby_ore", pool={
     "geode": ores(S, ["alexandrite_ore", "aquamarine_ore", "heliodor_ore", "turquoise_ore", "garnet_ore", "iolite_ore", "opal_ore", "topaz_ore", "ruby_ore", "sapphire_ore", "peridot_ore"]),
     "ember": ores(S, ["nether_citrine_ore", "nether_moldavite_ore", "nether_carnelian_ore", "nether_black_diamond_ore", "nether_tanzanite_ore"]),
     "hollow": ores(S, ["end_kyanite_ore", "end_rose_quartz_ore", "end_pearl_ore", "end_white_diamond_ore", "end_ammolite_ore"])}, gift={}),
 "energizedpower": dict(probe=E + "tin_ore", pool={"quarry": {E + "tin_ore": 2}, "foundry": {E + "deepslate_tin_ore": 2}},
     gift={"foundry": ["copper_cable 8", "basic_machine_frame 1", "coal_engine 1"], "tides": ["fluid_pipe 6"], "geode": ["hardened_machine_frame 1", "solar_panel_2 1"], "starforge": ["advanced_machine_frame 1"]}),
 "refined_storage_horizon": dict(probe=R + "cable_red", pool={},
     gift={"geode": ["cable_red 8", "carcasa_maquina 1", "disco_1k 1"], "hollow": ["disco_4k 1"], "starforge": ["disco_16k 1"]}),
 "extendedcrafting": dict(probe=X + "basic_table", pool={},
     gift={"frostline": ["black_iron_ingot 4"], "geode": ["basic_component 1"], "hollow": ["ender_ingot 3"], "starforge": ["advanced_component 1"]}),
 "villagers_in_a_box": dict(probe="villagers_in_a_box:trading_post", pool={}, gift={"frostline": ["villager_box 1", "trading_post 1"]}),
 "simplylight": dict(probe="simplylight:illuminant_block", pool={}, gift={"grove": ["illuminant_panel 4"], "quarry": ["rodlamp 4"], "hollow": ["illuminant_block 8"]}),
}

# Goals after the one for joining and one per phase: id, icon, title, text, parent, what completes it
GOALS = [
 ("cobble", "cobblestone", "Endless Stone", "Let water and lava meet, then mine what they make", "phase/meadow", ["cobblestone"]),
 ("bread", "bread", "Grown, Not Found", "Bake bread", "phase/meadow", ["bread"]),
 ("bed", "white_bed", "Somewhere to Sleep", "Have a bed on your island", "phase/meadow", ["#minecraft:beds"]),
 ("iron", "iron_ingot", "First Metal", "Smelt or find iron", "phase/quarry", ["iron_ingot"]),
 ("bucket", "water_bucket", "Carry the Sea", "Fill a bucket with water", "goal/iron", ["water_bucket"]),
 ("diamond", "diamond", "Worth the Wait", "Get a diamond", "phase/geode", ["diamond"]),
 ("elytra", "elytra", "No Longer Falling", "Find an elytra", "phase/hollow", ["elytra"]),
 ("netherite", "netherite_ingot", "Forged by One Block", "Get a netherite ingot", "phase/ember", ["netherite_ingot"]),
]
# Goals that only appear once done, because they need another mod
MOD_GOALS = [
 ("metals", "raw_copper", "New Metals", "Get a metal the plain game doesn't have", "phase/quarry", [V + i + "_ingot" for i in ("tin", "lead", "zinc", "aluminum", "nickel", "silver")] + [E + "tin_ingot"]),
 ("machine", "redstone_lamp", "It Hums", "Build your first powered machine", "phase/foundry", [E + i for i in ("crusher", "pulverizer", "powered_furnace", "sawmill", "compressor", "charger", "assembling_machine", "auto_crafter", "metal_press")]),
 ("sun", "daylight_detector", "Free Light, Free Power", "Get a solar panel", "goal/machine", [E + f"solar_panel_{i}" for i in range(1, 8)]),
 ("network", "chest", "One Block, One Network", "Build the controller of a storage network", "phase/geode", [R + "controlador_red"]),
 ("bigtable", "crafting_table", "Room to Craft", "Build a crafting table bigger than 3x3", "phase/frostline", [X + i for i in ("basic_table", "advanced_table", "elite_table", "ultimate_table")]),
 ("ultimate", "nether_star", "Nothing Left to Craft", "Make the Ultimate Ingot", "goal/bigtable", [X + "the_ultimate_ingot"]),
 ("gems", "amethyst_shard", "Every Colour", "Get a gem the plain game doesn't have", "phase/geode", [S + i for i in ("alexandrite", "aquamarine", "heliodor", "turquoise", "garnet", "iolite", "opal", "topaz", "ruby", "sapphire", "peridot", "citrine", "moldavite", "carnelian", "black_diamond", "tanzanite", "kyanite", "rose_quartz", "pearl", "white_diamond", "ammolite")] + [V + i for i in ("ruby", "sapphire", "peridot")]),
 ("boxed", "emerald", "Neighbour to Go", "Carry a villager in a box", "phase/frostline", ["villagers_in_a_box:villager_box"]),
]
COUNTS = [(100, "One Hundred Times", "stone_pickaxe"), (500, "Five Hundred Times", "iron_pickaxe"), (1000, "A Thousand Times", "golden_pickaxe"), (2500, "Still the Same Block", "diamond_pickaxe"), (5000, "It Knows Your Name", "netherite_pickaxe")]
