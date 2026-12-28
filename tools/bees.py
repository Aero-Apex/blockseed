"""All 24 bees. resources.py has the metals and gems; the numbers here are the ones the balance pass may move."""
# id: name, group (0 basic, 1 meta, 2 legend), body colour, stripe colour, nectar (items it flies to; blocks near the hive work as well),
#     what four combs become (item, how many), seconds for one trip, where it lives, honey it gives
M = "minecraft:"
def B(name, group, body, stripe, nectar, makes, secs, lives): return dict(name=name, group=group, body=body, stripe=stripe, nectar=nectar, makes=makes, secs=secs, lives=lives)
BEES = {
 "meadow": B("Meadow Bee", 0, (246, 196, 58), (74, 48, 30), [M+"dandelion", M+"poppy", M+"cornflower", M+"oxeye_daisy", M+"azure_bluet", M+"sunflower"], (M+"honeycomb", 4), 20, "Meadow"),
 "timber": B("Timber Bee", 0, (170, 124, 70), (84, 56, 32), [M+"oak_log", M+"birch_log", M+"spruce_log", M+"jungle_log", M+"acacia_log", M+"dark_oak_log", M+"cherry_log", M+"mangrove_log"], ("same", 8), 20, "Grove"),
 "stone": B("Stone Bee", 0, (142, 142, 146), (84, 84, 92), [M+"cobblestone", M+"stone"], (M+"cobblestone", 12), 15, "Quarry"),
 "clay": B("Clay Bee", 0, (164, 176, 198), (108, 118, 146), [M+"clay_ball", M+"clay"], (M+"clay_ball", 8), 25, "Meadow"),
 "coal": B("Coal Bee", 0, (76, 78, 90), (34, 34, 42), [M+"coal", M+"coal_block"], (M+"coal", 4), 25, "Quarry"),
 "copper": B("Copper Bee", 0, (226, 126, 84), (78, 146, 124), [M+"copper_ingot", M+"raw_copper", M+"copper_block"], (M+"raw_copper", 4), 25, "Quarry"),
 "iron": B("Iron Bee", 0, (220, 212, 206), (150, 122, 104), [M+"iron_ingot", M+"raw_iron", M+"iron_block"], (M+"raw_iron", 2), 25, "Quarry"),
 "sand": B("Sand Bee", 0, (232, 214, 158), (186, 156, 98), [M+"sand", M+"red_sand", M+"sandstone"], (M+"sand", 12), 15, "Tides"),
 "slime": B("Slime Bee", 0, (126, 212, 104), (66, 138, 60), [M+"slime_ball", M+"slime_block"], (M+"slime_ball", 3), 35, "Lushlight"),
 "frost": B("Frost Bee", 0, (176, 220, 250), (96, 150, 214), [M+"snowball", M+"snow_block", M+"ice", M+"packed_ice", M+"blue_ice"], (M+"packed_ice", 4), 20, "Frostline"),
 "gold": B("Gold Bee", 1, (252, 206, 66), (196, 122, 32), [M+"gold_ingot", M+"raw_gold", M+"gold_block"], (M+"raw_gold", 2), 70, "Dunes"),
 "redstone": B("Redstone Bee", 1, (230, 48, 40), (112, 14, 18), [M+"redstone", M+"redstone_block"], (M+"redstone", 6), 50, "Foundry"),
 "lapis": B("Lapis Bee", 1, (62, 104, 222), (28, 46, 128), [M+"lapis_lazuli", M+"lapis_block"], (M+"lapis_lazuli", 5), 60, "Tides"),
 "quartz": B("Quartz Bee", 1, (238, 230, 222), (196, 160, 146), [M+"quartz", M+"quartz_block"], (M+"quartz", 4), 60, "Ember"),
 "diamond": B("Diamond Bee", 1, (104, 232, 226), (34, 128, 146), [M+"diamond", M+"diamond_block"], (M+"diamond", 1), 225, "Geode"),
 "emerald": B("Emerald Bee", 1, (58, 216, 110), (16, 112, 58), [M+"emerald", M+"emerald_block"], (M+"emerald", 1), 200, "Frostline"),
 "amethyst": B("Amethyst Bee", 1, (180, 124, 242), (96, 56, 168), [M+"amethyst_shard", M+"amethyst_block"], (M+"amethyst_shard", 3), 90, "Geode"),
 "ember": B("Ember Bee", 1, (255, 158, 42), (170, 50, 20), [M+"blaze_powder", M+"blaze_rod", M+"magma_block"], (M+"blaze_rod", 1), 140, "Ember"),
 "ender": B("Ender Bee", 1, (38, 148, 132), (20, 34, 48), [M+"ender_pearl", M+"end_stone"], (M+"ender_pearl", 1), 180, "Hollow"),
 "certus": B("Certus Bee", 1, (168, 214, 242), (92, 128, 190), ["ae2:certus_quartz_crystal", "ae2:charged_certus_quartz_crystal", "ae2:quartz_block"], ("ae2:certus_quartz_crystal", 2), 90, "Starfall"),
 "alloy": B("Alloy Bee", 1, (182, 200, 212), (112, 86, 122), ["vastores:%s_ingot" % i for i in ("tin", "lead", "zinc", "aluminum", "silver", "nickel", "osmium", "uranium", "platinum", "iridium")], ("same", 2), 140, "Starforge"),
 "gem": B("Gem Bee", 1, (244, 84, 128), (92, 96, 222), ["silentgems:ruby", "silentgems:sapphire", "silentgems:topaz", "silentgems:peridot", "silentgems:amber", "silentgems:tanzanite", "silentgems:moonstone", "silentgems:opal", "silentgems:turquoise", "silentgems:onyx"], ("same", 1), 170, "Prism"),
 "netherite": B("Netherite Bee", 1, (120, 98, 104), (58, 46, 56), [M+"netherite_scrap", M+"netherite_ingot", M+"ancient_debris", M+"netherite_block"], (M+"netherite_scrap", 1), 700, "Abyss"),
 "prism": B("Prism Bee", 2, (250, 240, 255), (214, 110, 240), [], ("any", 1), 0, "Bred only"),
}
# parents -> (child, percent). The same two bees always give one more of their kind.
PAIRS = [("copper", "iron", "gold", 60), ("coal", "iron", "redstone", 60), ("clay", "frost", "lapis", 60), ("sand", "gold", "quartz", 50), ("lapis", "quartz", "amethyst", 50),
         ("slime", "gold", "emerald", 40), ("coal", "amethyst", "diamond", 40), ("gold", "redstone", "ember", 40), ("amethyst", "emerald", "ender", 35), ("quartz", "redstone", "certus", 45),
         ("copper", "gold", "alloy", 50), ("diamond", "emerald", "gem", 35), ("diamond", "ember", "netherite", 25), ("gem", "netherite", "prism", 20)]
# a Meadow Bee learns a basic resource from its block
TEACH = {"timber": M+"oak_log", "stone": M+"stone", "clay": M+"clay", "coal": M+"coal_block", "copper": M+"copper_block", "iron": M+"iron_block", "sand": M+"sandstone", "slime": M+"slime_block", "frost": M+"packed_ice"}
NESTS = [i for i, b in BEES.items() if b["group"] < 2]
assert len(BEES) == 24 and len({frozenset(p[:2]) for p in PAIRS}) == len(PAIRS)
