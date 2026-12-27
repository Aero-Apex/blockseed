execute unless score #world bs matches 0.. in minecraft:overworld if loaded 0 64 0 run function blockseed:first/look
execute if score #world bs matches 1 run function blockseed:run
execute if score #world bs matches 0 as @a unless score @s bsq matches 0 run function blockseed:book/route
