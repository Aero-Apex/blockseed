execute unless score @s bs_seeds matches 60.. run return 0
scoreboard players remove @s bs_seeds 60
function blockseed:give {i:"apotheosis:arcane_sands",n:2}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
