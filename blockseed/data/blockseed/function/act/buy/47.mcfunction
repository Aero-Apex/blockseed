execute unless score @s bs_seeds matches 10.. run return 0
scoreboard players remove @s bs_seeds 10
function blockseed:give {i:"vastores:steel_ingot",n:16}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
