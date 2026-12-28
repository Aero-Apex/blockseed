execute unless score @s bs_seeds matches 24.. run return 0
scoreboard players remove @s bs_seeds 24
function blockseed:give {i:"metamachines:meta_frame",n:4}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
