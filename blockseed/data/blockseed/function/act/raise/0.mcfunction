execute unless score #phase bs matches 0.. run return 0
execute if score #rich bs matches 5.. run return 0
execute if score #rich bs matches 0 unless score @s bs_seeds matches 10.. run return 0
execute if score #rich bs matches 1 unless score @s bs_seeds matches 20.. run return 0
execute if score #rich bs matches 2 unless score @s bs_seeds matches 35.. run return 0
execute if score #rich bs matches 3 unless score @s bs_seeds matches 55.. run return 0
execute if score #rich bs matches 4 unless score @s bs_seeds matches 80.. run return 0
execute if score #rich bs matches 0 run scoreboard players remove @s bs_seeds 10
execute if score #rich bs matches 1 run scoreboard players remove @s bs_seeds 20
execute if score #rich bs matches 2 run scoreboard players remove @s bs_seeds 35
execute if score #rich bs matches 3 run scoreboard players remove @s bs_seeds 55
execute if score #rich bs matches 4 run scoreboard players remove @s bs_seeds 80
scoreboard players add #rich bs 1
advancement grant @a only blockseed:q/seed/upgrade
function blockseed:book/luck
playsound minecraft:block.beacon.power_select master @a ~ ~ ~ 0.6 1.4
