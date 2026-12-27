execute unless score @s bs_seeds matches 8.. run return 0
scoreboard players remove @s bs_seeds 8
give @s minecraft:iron_block 4
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
