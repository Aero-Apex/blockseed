scoreboard players set #ok bs 1
execute if score #hall bs matches 1 run return run function blockseed:trial/arrive
tag @s add blockseed.going
scoreboard players set #hall_wait bs 1
execute in minecraft:overworld run forceload add -21 19979 21 20021
