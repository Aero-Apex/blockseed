execute unless score #phase bs matches 0.. run return 0
execute if score #soft bs matches 3.. run return 0
execute if score #soft bs matches 0 unless score @s bs_seeds matches 6.. run return 0
execute if score #soft bs matches 1 unless score @s bs_seeds matches 12.. run return 0
execute if score #soft bs matches 2 unless score @s bs_seeds matches 24.. run return 0
execute if score #soft bs matches 0 run scoreboard players remove @s bs_seeds 6
execute if score #soft bs matches 1 run scoreboard players remove @s bs_seeds 12
execute if score #soft bs matches 2 run scoreboard players remove @s bs_seeds 24
scoreboard players add #soft bs 1
advancement grant @a only blockseed:q/seed/upgrade
function blockseed:book/luck
playsound minecraft:block.beacon.power_select master @a ~ ~ ~ 0.6 1.4
