tag @s remove blockseed.going
execute in minecraft:overworld positioned 0 100 20000 unless entity @s[distance=..32] run effect give @s minecraft:resistance 5 4 true
effect give @s minecraft:slow_falling 3 0 true
execute in minecraft:overworld run tp @s 0.5 100 20015.5 180 0
