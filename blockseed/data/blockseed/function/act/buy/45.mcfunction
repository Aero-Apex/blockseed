execute unless score @s bs_seeds matches 45.. run return 0
scoreboard players remove @s bs_seeds 45
function blockseed:give {i:"energizedpower:advanced_machine_frame",n:1}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
