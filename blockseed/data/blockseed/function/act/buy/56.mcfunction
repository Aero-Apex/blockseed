execute unless score @s bs_seeds matches 80.. run return 0
scoreboard players remove @s bs_seeds 80
function blockseed:give {i:"metaae2:core_2",n:1}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
