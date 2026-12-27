scoreboard players operation #old bs = #phase bs
execute if score #old bs matches 0 run scoreboard players set #phase bs 0
execute if score #old bs matches 1 run scoreboard players set #phase bs 1
execute if score #old bs matches 2 run scoreboard players set #phase bs 2
execute if score #old bs matches 3 run scoreboard players set #phase bs 3
execute if score #old bs matches 4 run scoreboard players set #phase bs 4
execute if score #old bs matches 5 run scoreboard players set #phase bs 6
execute if score #old bs matches 6 run scoreboard players set #phase bs 8
execute if score #old bs matches 7 run scoreboard players set #phase bs 9
execute if score #old bs matches 8 run scoreboard players set #phase bs 12
execute if score #old bs matches 9 run scoreboard players set #phase bs 14
execute if score #old bs matches 10 run scoreboard players set #phase bs 17
function blockseed:first/scores
