execute unless score @s bs_seeds matches 40.. run return 0
scoreboard players remove @s bs_seeds 40
give @s minecraft:end_portal_frame 12
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
