execute unless score @s bs_seeds matches 5.. run return 0
scoreboard players remove @s bs_seeds 5
give @s minecraft:chicken_spawn_egg 2
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
