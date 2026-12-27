effect give @s minecraft:slow_falling 3 0 true
execute in minecraft:overworld if loaded 0 64 0 positioned 0 65 0 run return run function blockseed:player/land
tag @s add blockseed.home
execute in minecraft:overworld run tp @s 0.5 66 0.5
