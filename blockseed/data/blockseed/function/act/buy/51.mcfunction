execute unless score @s bs_seeds matches 60.. run return 0
scoreboard players remove @s bs_seeds 60
function blockseed:give {i:"ae2:flawless_budding_quartz",n:1}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
