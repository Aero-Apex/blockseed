"""What the block holds: its phases, gifts and visitors. build.py turns this into the mod's data files; quests.py has the quest book."""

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
 P("dunes", "Dunes", 70, "yellow", "Hot sand and buried things",
   {"sand": 4, "red_sand": 3, "sandstone": 3, "red_sandstone": 2, "terracotta": 2, "orange_terracotta": 1, "yellow_terracotta": 1, "acacia_log": 2, "bone_block": 2, "gold_ore": 4, "copper_ore": 3, "chiseled_sandstone": 1, "redstone_ore": 2, "raw_gold_block": 1},
   ["camel", "husk", "rabbit", "armadillo", "spider"],
   [("cactus", 3, 6, None), ("gold_ingot", 4, 8, None), ("tnt", 3, 5, None), ("brush", 1, 1, None), ("sand", 24, 32, None), ("dead_bush", 1, 3, 1), ("rabbit_hide", 2, 4, 1), ("arrow", 12, 20, None)],
   [("gold_block", 1, 1, None), ("bone", 8, 14, None), ("string", 6, 10, None), ("emerald", 3, 6, None), ("golden_apple", 1, 1, 2), ("armadillo_scute", 6, 6, 1)]),
 P("frostline", "Frostline", 80, "white", "Cold wind, blue ice",
   {"snow_block": 6, "ice": 3, "packed_ice": 5, "blue_ice": 2, "spruce_log": 3, "stone": 3, "emerald_ore": 2, "coal_ore": 2, "iron_ore": 3, "gold_ore": 2, "calcite": 1, "cobblestone": 2},
   ["polar_bear", "goat", "stray", "snow_golem", "fox"],
   [("leather_boots", 1, 1, None), ("powder_snow_bucket", 1, 1, None), ("emerald", 4, 8, None), ("rabbit_stew", 1, 1, None), ("campfire", 1, 2, None), ("lead", 1, 2, 1), ("goat_horn", 1, 1, 1)],
   [("villager_spawn_egg", 2, 2, None), ("white_bed", 2, 2, None), ("bell", 1, 1, None), ("emerald", 6, 12, None), ("bread", 8, 12, None), ("lectern", 1, 1, None)]),
 P("lush", "Lushlight", 80, "green", "Warm light under heavy leaves",
   {"moss_block": 5, "clay": 4, "rooted_dirt": 2, "azalea_leaves": 1, "flowering_azalea_leaves": 1, "oak_log": 2, "mossy_cobblestone": 2, "mossy_stone_bricks": 1, "iron_ore": 4, "copper_ore": 3, "lapis_ore": 2, "emerald_ore": 1, "glowstone": 1, "ochre_froglight": 1, "verdant_froglight": 1, "pearlescent_froglight": 1, "honeycomb_block": 1},
   ["axolotl", "frog", "bee", "panda", "ocelot", "bogged"],
   [("glow_berries", 6, 12, None), ("big_dripleaf", 2, 4, None), ("spore_blossom", 1, 2, None), ("azalea", 1, 3, None), ("clay_ball", 16, 28, None), ("honey_bottle", 2, 4, 1), ("slime_ball", 4, 8, 2)],
   [("axolotl_bucket", 1, 1, None), ("lantern", 3, 6, None), ("beehive", 1, 1, None), ("golden_carrot", 3, 6, None), ("lapis_lazuli", 8, 14, None), ("torchflower_seeds", 1, 2, 1), ("pitcher_pod", 1, 2, 1)]),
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
 P("starfall", "Starfall", 100, "blue", "Dark stone that didn't grow here",
   {"tuff": 3, "calcite": 3, "deepslate": 3, "polished_tuff": 1, "obsidian": 1, "nether_quartz_ore": 5, "quartz_block": 2, "deepslate_redstone_ore": 4, "deepslate_lapis_ore": 2, "deepslate_diamond_ore": 2, "amethyst_block": 2, "raw_iron_block": 2, "raw_copper_block": 1},
   ["phantom", "skeleton", "allay", "breeze", "creeper"],
   [("quartz", 16, 28, None), ("redstone", 16, 28, None), ("iron_ingot", 10, 16, None), ("spyglass", 1, 1, 1), ("glowstone_dust", 8, 16, None), ("wind_charge", 4, 8, None)],
   [("diamond", 3, 5, None), ("ender_pearl", 4, 6, None), ("sticky_piston", 2, 4, None), ("comparator", 2, 3, None), ("experience_bottle", 8, 14, None)]),
 P("hush", "Hush", 100, "purple", "Listen. No, listen more quietly",
   {"sculk": 8, "deepslate": 4, "cobbled_deepslate": 2, "sculk_catalyst": 1, "reinforced_deepslate": 1, "deepslate_bricks": 2, "chiseled_deepslate": 1, "deepslate_diamond_ore": 3, "deepslate_gold_ore": 3, "deepslate_emerald_ore": 2, "soul_sand": 1, "polished_deepslate": 1},
   ["zombie", "skeleton", "cave_spider", "creeper", "allay"],
   [("echo_shard", 3, 6, None), ("sculk_sensor", 1, 2, None), ("soul_torch", 6, 12, None), ("candle", 2, 5, 1), ("experience_bottle", 12, 20, None), ("golden_carrot", 5, 9, None)],
   [("recovery_compass", 1, 1, None), ("calibrated_sculk_sensor", 1, 1, 1), ("diamond_chestplate", 1, 1, None), ("disc_fragment_5", 2, 5, 1), ("enchanted_golden_apple", 1, 1, 1), ("ward_armor_trim_smithing_template", 1, 1, 2)]),
 P("hollow", "Hollow", 120, "purple", "Quiet, pale and very far away",
   {"end_stone": 8, "end_stone_bricks": 2, "purpur_block": 3, "purpur_pillar": 2, "obsidian": 3, "crying_obsidian": 2, "deepslate_diamond_ore": 3, "deepslate_emerald_ore": 2, "sculk": 2, "sculk_catalyst": 1, "white_concrete": 1, "black_concrete": 1},
   ["enderman", "endermite", "shulker", "phantom", "breeze"],
   [("end_portal_frame", 12, 12, None), ("ender_eye", 12, 12, None), ("chorus_flower", 1, 3, None), ("ender_pearl", 4, 8, None), ("arrow", 32, 48, None), ("golden_apple", 2, 3, None)],
   [("shulker_shell", 2, 4, None), ("ender_chest", 1, 1, None), ("echo_shard", 2, 5, 1), ("disc_fragment_5", 1, 3, 1), ("diamond", 4, 7, None), ("end_rod", 4, 8, None)]),
 P("chamber", "Chambers", 110, "yellow", "Copper rooms, and wind behind the doors",
   {"tuff_bricks": 5, "chiseled_tuff": 2, "polished_tuff": 3, "waxed_copper_block": 2, "waxed_oxidized_copper": 2, "waxed_oxidized_cut_copper": 2, "deepslate_copper_ore": 4, "deepslate_iron_ore": 4, "deepslate_gold_ore": 3, "deepslate_diamond_ore": 3, "deepslate_redstone_ore": 3, "raw_copper_block": 2, "emerald_block": 1, "bone_block": 1},
   ["breeze", "breeze", "bogged", "stray", "cave_spider", "slime"],
   [("breeze_rod", 4, 8, None), ("copper_block", 4, 8, None), ("wind_charge", 12, 20, None), ("golden_apple", 1, 2, None), ("crafter", 1, 2, None), ("trial_key", 1, 2, 1)],
   [("heavy_core", 1, 1, None), ("ominous_bottle", 1, 2, 1), ("diamond", 4, 8, None), ("emerald_block", 1, 3, None), ("music_disc_creator", 1, 1, 1), ("experience_bottle", 12, 20, None)]),
 P("starforge", "Starforge", 120, "yellow", "The rarest metals there are",
   {"ancient_debris": 2, "raw_gold_block": 2, "raw_iron_block": 3, "raw_copper_block": 2, "deepslate_diamond_ore": 4, "redstone_block": 1, "lapis_block": 1, "deepslate": 3, "crying_obsidian": 2, "deepslate_gold_ore": 3, "deepslate_redstone_ore": 3, "copper_block": 1, "glowstone": 1},
   ["creeper", "witch", "vindicator", "wither_skeleton", "blaze"],
   [("netherite_ingot", 1, 1, None), ("netherite_upgrade_smithing_template", 1, 1, None), ("diamond_block", 1, 2, None), ("wither_skeleton_skull", 1, 1, None), ("soul_sand", 4, 4, None), ("experience_bottle", 16, 24, None)],
   [("enchanted_golden_apple", 1, 1, None), ("totem_of_undying", 1, 1, None), ("nether_star", 1, 1, None), ("breeze_rod", 2, 5, 1), ("heavy_core", 1, 1, 1)]),
 P("abyss", "Abyss", 130, "red", "Bring your best pickaxe",
   {"blackstone": 3, "end_stone": 2, "deepslate": 3, "ancient_debris": 3, "crying_obsidian": 2, "diamond_block": 1, "deepslate_diamond_ore": 4, "deepslate_emerald_ore": 3, "gilded_blackstone": 1, "raw_gold_block": 2, "netherrack": 1},
   ["wither_skeleton", "vindicator", "piglin_brute", "witch", "enderman"],
   [("netherite_ingot", 1, 2, None), ("diamond", 6, 10, None), ("ender_pearl", 6, 10, None), ("golden_apple", 3, 5, None), ("blaze_rod", 6, 10, None)],
   [("nether_star", 1, 1, None), ("netherite_ingot", 1, 2, None), ("totem_of_undying", 1, 1, None), ("diamond_block", 2, 3, None), ("end_crystal", 2, 4, None)]),
 P("prism", "Prism", 130, "pink", "Light that decided to stay",
   {"amethyst_block": 4, "budding_amethyst": 1, "diamond_block": 2, "emerald_block": 2, "lapis_block": 2, "redstone_block": 2, "gold_block": 2, "quartz_block": 2, "pink_stained_glass": 1, "purple_stained_glass": 1, "light_blue_stained_glass": 1, "crying_obsidian": 2, "ancient_debris": 2, "sea_lantern": 1, "pearlescent_froglight": 1, "deepslate_diamond_ore": 4},
   ["allay", "enderman", "breeze", "shulker", "blaze"],
   [("diamond_block", 2, 4, None), ("nether_star", 1, 1, None), ("netherite_ingot", 2, 3, None), ("amethyst_shard", 32, 48, None), ("experience_bottle", 24, 40, None), ("enchanted_golden_apple", 1, 1, 1)],
   [("nether_star", 1, 2, None), ("netherite_block", 1, 1, None), ("ender_pearl", 8, 16, None), ("beacon", 1, 1, None), ("totem_of_undying", 1, 2, None)]),
 P("wildseed", "Wildseed", 100, "green", "Everything, forever",
   {}, [],
   [("diamond", 3, 6, None), ("emerald", 5, 12, None), ("golden_carrot", 8, 16, None), ("netherite_scrap", 1, 2, 2), ("experience_bottle", 8, 16, None), ("shulker_shell", 1, 2, 1), ("golden_apple", 1, 3, 2), ("ender_pearl", 3, 6, 1), ("nether_star", 1, 1, 1)]),
]

# A small cache may turn up in any phase.
CACHE = [("bread", 2, 4, 4), ("iron_nugget", 6, 14, 4), ("torch", 4, 8, 4), ("bone_meal", 3, 6, 4), ("coal", 3, 6, 3), ("string", 2, 4, 2), ("paper", 3, 6, 2), ("leather", 2, 4, 2), ("gold_nugget", 6, 14, 2), ("egg", 2, 4, 2), ("glass_bottle", 1, 3, 1), ("emerald", 1, 2, 1), ("feather", 2, 4, 2), ("arrow", 6, 12, 2)]

# What falls from the sky in a shower of gifts
SHOWER = [("iron_ingot", 1, 3, 8), ("gold_ingot", 1, 2, 6), ("diamond", 1, 1, 3), ("emerald", 1, 2, 5), ("experience_bottle", 1, 3, 6), ("lapis_lazuli", 2, 5, 5), ("redstone", 2, 6, 5), ("golden_carrot", 1, 2, 4), ("ender_pearl", 1, 1, 3), ("amethyst_shard", 1, 4, 4), ("golden_apple", 1, 1, 1), ("cookie", 2, 4, 3), ("firework_rocket", 1, 3, 3), ("name_tag", 1, 1, 1)]

# Blocks and gifts that join in when a mod is installed. probe: a block only that mod has. visits: nothing.
V = "vastores:"; S = "silentgems:"; E = "energizedpower:"; R = "refined_storage_horizon:"; X = "extendedcrafting:"; A = "ae2:"; D = "vastdepths:"
def ores(ns, names, w=1): return {ns + n: w for n in names}
MODS = {
 "vastores": dict(probe=V + "tin_ore", pool={
     "quarry": ores(V, ["tin_ore", "lead_ore", "zinc_ore", "aluminum_ore"], 2),
     "dunes": ores(V, ["silver_ore", "nickel_ore", "lead_ore"], 2),
     "foundry": ores(V, ["deepslate_tin_ore", "deepslate_lead_ore", "deepslate_zinc_ore", "deepslate_aluminum_ore", "deepslate_nickel_ore", "deepslate_silver_ore"], 2),
     "geode": ores(V, ["ruby_ore", "sapphire_ore", "peridot_ore"], 2),
     "starforge": ores(V, ["deepslate_platinum_ore", "deepslate_osmium_ore", "deepslate_iridium_ore", "deepslate_uranium_ore"], 3) | ores(V, ["raw_nickel_block", "raw_silver_block"])},
     gift={"quarry": ["ore_hammer 1"], "foundry": ["steel_ingot 4", "bronze_ingot 6"], "starforge": ["iridium_ingot 1", "platinum_ingot 2"]}),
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
 "ae2_horizon": dict(probe=A + "sky_stone_block", ns="ae2", pool={
     "geode": {A + "quartz_block": 2}, "starfall": {A + "sky_stone_block": 9, A + "quartz_block": 5, A + "damaged_budding_quartz": 1, A + "chipped_budding_quartz": 1}},
     gift={"starfall": ["mysterious_cube 1", "certus_quartz_crystal 12", "charger 1", "flawed_budding_quartz 1"], "hollow": ["fluix_crystal 8"]}),
 "infinity_nexus_core": dict(probe="infinity_nexus_miner:wood_structure", pool={}, gift={"foundry": ["redstone_component 1"], "starfall": ["basic_component 1"], "abyss": ["advanced_component 1"]}),
 "vastdepths": dict(probe=D + "stellarite_ore", pool={"abyss": {D + "stellarite_ore": 8, D + "infernium_ore": 5, D + "voidium_ore": 3}}, gift={"abyss": ["stellarite_ingot 3"]}),
 "metaae2": dict(probe="metaae2:vault_1", pool={}, gift={"starfall": ["meta_crystal 4"], "hollow": ["core_1 1"], "starforge": ["speed_card 2"], "abyss": ["core_2 1"], "prism": ["core_3 1", "meta_crystal 16"]}),
 "metapower": dict(probe="metapower:battery", pool={}, gift={"hush": ["generator_1 1"], "prism": ["generator_2 1"]}),
 "metabees": dict(probe="metabees:apiary",
     pool={p: {f"metabees:{b}_nest": 1 for b in who.split()} for p, who in dict(meadow="meadow clay", grove="timber meadow", quarry="stone coal copper iron", foundry="iron copper redstone", tides="sand lapis", dunes="sand gold", frostline="frost emerald", lush="slime meadow", geode="amethyst diamond", ember="ember quartz", starfall="certus", hollow="ender", starforge="alloy", abyss="netherite", prism="gem").items()},
     visit={p: [f"metabees:wild_{b}_bee" for b in who.split()] for p, who in dict(meadow="meadow", grove="timber", quarry="copper iron", foundry="redstone", tides="sand", dunes="gold", frostline="frost", lush="slime", geode="amethyst", ember="ember", hollow="ender").items()},
     gift={"grove": ["bee_jar 2"], "quarry": ["bee_jar 2", "apiary 1"], "foundry": ["honey_bench 1"], "lush": ["swift_honey 1"], "ember": ["ember_honey 2"], "hollow": ["ender_honey 2"]}),
 "metamachines": dict(probe="metamachines:meta_frame", pool={}, gift={"hush": ["meta_frame 8"], "chamber": ["range_card 1"], "abyss": ["harvest_card 1"]}),
 "metaseeds": dict(probe="metaseeds:iron_crop", pool={}, gift={"hush": ["essence_1 4"], "chamber": ["essence_2 4"], "starforge": ["essence_3 2"], "prism": ["essence_4 2"]}),
 "metamobs": dict(probe="metamobs:mob_cage", pool={}, gift={"foundry": ["mob_net 1"], "chamber": ["mob_net 2"]}),
 "metaapotheosis": dict(probe="metaapotheosis:relic_vault", pool={}, gift={}),
 "apotheosis": dict(probe="apotheosis:salvaging_table", pool={}, gift={"quarry": ["mysterious_scrap_metal 4"], "tides": ["timeworn_fabric 3"], "frostline": ["gem_dust 6"], "ember": ["luminous_crystal_shard 2"], "starforge": ["arcane_sands 2"], "prism": ["godforged_pearl 1"]}),
 "metagear": dict(probe="metaae2:vault_1", pool={}, gift={"abyss": ["module_speed 1"]}),
 "xtonesreworked": dict(probe="xtonesreworked:agon_block_0", pool={}, gift={"dunes": ["azur_block_0 16"]}),
 "additional_lights": dict(probe="additional_lights:al_lamp_stone", pool={}, gift={}),
}

# What the block gives while an ore bloom lasts, where the phase has no ores of its own
RICH = {"meadow": ["oak_log", "birch_log", "pumpkin", "melon", "hay_block"], "grove": ["cherry_log", "bee_nest", "pale_oak_log", "mangrove_log", "bamboo_block"], "tides": ["sea_lantern", "wet_sponge", "lapis_ore", "prismarine"]}

COUNTS = [(100, "One Hundred Times", "stone_pickaxe"), (500, "Five Hundred Times", "iron_pickaxe"), (1000, "A Thousand Times", "golden_pickaxe"), (2500, "Still the Same Block", "diamond_pickaxe"), (5000, "It Knows Your Name", "netherite_pickaxe")]

# the picture of each phase
PHASE_ICONS = dict(meadow="oak_sapling", grove="cherry_sapling", quarry="stone", foundry="blast_furnace", tides="prismarine_shard", dunes="cactus", frostline="blue_ice", lush="glow_berries", geode="amethyst_cluster", ember="magma_block",
  starfall="spyglass", hush="sculk_shrieker", hollow="end_stone", chamber="breeze_rod", prism="amethyst_shard", starforge="netherite_scrap", abyss="crying_obsidian", wildseed="moss_block")
