scoreboard players set #tick bs 0
execute in minecraft:overworld run bossbar set blockseed:phase players @a[x=0,y=64,z=0,distance=..48]
execute in minecraft:overworld if loaded 0 64 0 run setblock 0 63 0 minecraft:barrier keep
execute if score #twins bs matches 1.. in minecraft:overworld if loaded 4 64 0 run setblock 4 63 0 minecraft:barrier keep
execute if score #twins bs matches 2.. in minecraft:overworld if loaded -4 64 0 run setblock -4 63 0 minecraft:barrier keep
execute if score #twins bs matches 3.. in minecraft:overworld if loaded 0 64 4 run setblock 0 63 4 minecraft:barrier keep
execute if score #crown bs matches 1 in minecraft:overworld run function blockseed:book/glow
execute if score #trial bs matches 1.. run function blockseed:trial/second
