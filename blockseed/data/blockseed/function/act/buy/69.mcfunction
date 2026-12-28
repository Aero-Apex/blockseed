execute unless score @s bs_seeds matches 14.. run return 0
scoreboard players remove @s bs_seeds 14
function blockseed:give {i:"apotheosis:timeworn_fabric",n:4}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
