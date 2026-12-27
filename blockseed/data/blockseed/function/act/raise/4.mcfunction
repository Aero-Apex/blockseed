execute unless score #phase bs matches 9.. run return 0
execute if score #twins bs matches 3.. run return 0
execute if score #twins bs matches 0 unless score @s bs_seeds matches 50.. run return 0
execute if score #twins bs matches 1 unless score @s bs_seeds matches 100.. run return 0
execute if score #twins bs matches 2 unless score @s bs_seeds matches 160.. run return 0
execute if score #twins bs matches 0 run scoreboard players remove @s bs_seeds 50
execute if score #twins bs matches 1 run scoreboard players remove @s bs_seeds 100
execute if score #twins bs matches 2 run scoreboard players remove @s bs_seeds 160
scoreboard players add #twins bs 1
advancement grant @a only blockseed:q/seed/upgrade
function blockseed:book/luck
playsound minecraft:block.beacon.power_select master @a ~ ~ ~ 0.6 1.4
execute if score #twins bs matches 1.. in minecraft:overworld run setblock 4 64 0 minecraft:moss_block keep
execute if score #twins bs matches 2.. in minecraft:overworld run setblock -4 64 0 minecraft:moss_block keep
execute if score #twins bs matches 3.. in minecraft:overworld run setblock 0 64 4 minecraft:moss_block keep
advancement grant @a only blockseed:q/seed/twin
