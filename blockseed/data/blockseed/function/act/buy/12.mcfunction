execute unless score @s bs_seeds matches 3.. run return 0
scoreboard players remove @s bs_seeds 3
give @s minecraft:grass_block 16
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
