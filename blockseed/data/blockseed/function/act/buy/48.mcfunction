execute unless score @s bs_seeds matches 12.. run return 0
scoreboard players remove @s bs_seeds 12
function blockseed:give {i:"ae2:certus_quartz_crystal",n:32}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
