execute unless score #phase bs matches 0.. run return 0
execute if score #cache bs matches 5.. run return 0
execute if score #cache bs matches 0 unless score @s bs_seeds matches 8.. run return 0
execute if score #cache bs matches 1 unless score @s bs_seeds matches 16.. run return 0
execute if score #cache bs matches 2 unless score @s bs_seeds matches 28.. run return 0
execute if score #cache bs matches 3 unless score @s bs_seeds matches 40.. run return 0
execute if score #cache bs matches 4 unless score @s bs_seeds matches 60.. run return 0
execute if score #cache bs matches 0 run scoreboard players remove @s bs_seeds 8
execute if score #cache bs matches 1 run scoreboard players remove @s bs_seeds 16
execute if score #cache bs matches 2 run scoreboard players remove @s bs_seeds 28
execute if score #cache bs matches 3 run scoreboard players remove @s bs_seeds 40
execute if score #cache bs matches 4 run scoreboard players remove @s bs_seeds 60
scoreboard players add #cache bs 1
advancement grant @a only blockseed:q/seed/upgrade
function blockseed:book/luck
playsound minecraft:block.beacon.power_select master @a ~ ~ ~ 0.6 1.4
