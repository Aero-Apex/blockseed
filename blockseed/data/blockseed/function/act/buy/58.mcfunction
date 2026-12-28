execute unless score @s bs_seeds matches 6.. run return 0
scoreboard players remove @s bs_seeds 6
function blockseed:give {i:"metabees:bee_jar",n:2}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
