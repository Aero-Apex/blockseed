execute unless score @s bs_seeds matches 15.. run return 0
scoreboard players remove @s bs_seeds 15
give @s minecraft:villager_spawn_egg 1
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
