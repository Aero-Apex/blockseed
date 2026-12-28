"""The resources that MetaSeeds grows and MetaBees collects: one table, so that names, colours and phases agree."""
from pix_blocks import row
# id: name, the item, tier, colour, the phase it belongs to, the block a bee's Nectar Slot takes as well
R = {
 "coal": ("Coal", "minecraft:coal", 1, (74, 78, 92), 3, "minecraft:coal_block"),
 "copper": ("Copper", "minecraft:copper_ingot", 1, (222, 124, 82), 3, "minecraft:copper_block"),
 "iron": ("Iron", "minecraft:iron_ingot", 1, (214, 206, 200), 3, "minecraft:iron_block"),
 "clay": ("Clay", "minecraft:clay_ball", 1, (150, 164, 184), 1, "minecraft:clay"),
 "slime": ("Slime", "minecraft:slime_ball", 1, (112, 200, 92), 3, "minecraft:slime_block"),
 "gold": ("Gold", "minecraft:gold_ingot", 2, (250, 200, 62), 4, "minecraft:gold_block"),
 "redstone": ("Redstone", "minecraft:redstone", 2, (226, 44, 38), 4, "minecraft:redstone_block"),
 "lapis": ("Lapis", "minecraft:lapis_lazuli", 2, (58, 96, 214), 5, "minecraft:lapis_block"),
 "quartz": ("Quartz", "minecraft:quartz", 2, (236, 226, 216), 10, "minecraft:quartz_block"),
 "glowstone": ("Glowstone", "minecraft:glowstone_dust", 2, (250, 214, 120), 8, "minecraft:glowstone"),
 "tin": ("Tin", "vastores:tin_ingot", 2, (176, 202, 214), 4, None),
 "diamond": ("Diamond", "minecraft:diamond", 3, (94, 226, 222), 9, "minecraft:diamond_block"),
 "emerald": ("Emerald", "minecraft:emerald", 3, (52, 210, 104), 7, "minecraft:emerald_block"),
 "amethyst": ("Amethyst", "minecraft:amethyst_shard", 3, (170, 116, 236), 9, "minecraft:amethyst_block"),
 "ender": ("Ender", "minecraft:ender_pearl", 3, (34, 144, 128), 13, None),
 "blaze": ("Blaze", "minecraft:blaze_rod", 3, (255, 156, 38), 10, None),
 "certus": ("Certus", "ae2:certus_quartz_crystal", 3, (156, 208, 238), 11, "ae2:quartz_block"),
 "silver": ("Silver", "vastores:silver_ingot", 3, (204, 220, 236), 6, None),
 "netherite": ("Netherite", "minecraft:netherite_scrap", 4, (112, 92, 98), 10, "minecraft:ancient_debris"),
 "iridium": ("Iridium", "vastores:iridium_ingot", 4, (212, 190, 246), 13, None),
}
def ramp(id): return row(*R[id][3])
