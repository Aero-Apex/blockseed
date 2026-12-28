execute unless score @s bs_seeds matches 8.. run return 0
scoreboard players remove @s bs_seeds 8
function blockseed:give {i:"metamobs:mob_net",n:2}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
