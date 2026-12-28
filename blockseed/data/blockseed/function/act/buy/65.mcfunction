execute unless score @s bs_seeds matches 30.. run return 0
scoreboard players remove @s bs_seeds 30
function blockseed:give {i:"metaseeds:essence_2",n:4}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
