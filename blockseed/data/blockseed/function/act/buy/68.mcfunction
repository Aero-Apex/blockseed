execute unless score @s bs_seeds matches 16.. run return 0
scoreboard players remove @s bs_seeds 16
function blockseed:give {i:"apotheosis:gem_dust",n:8}
playsound minecraft:entity.villager.yes master @s ~ ~ ~ 0.7 1.2
