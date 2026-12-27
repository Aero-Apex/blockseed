execute as @a[tag=!blockseed.here] run function blockseed:player/join
execute as @a[tag=!blockseed.book] run function blockseed:player/open
execute as @a[tag=!blockseed.v3] run function blockseed:player/third
execute as @a unless score @s bsq matches 0 run function blockseed:book/route
execute in minecraft:overworld positioned 0 64 0 if loaded ~ ~ ~ if block ~ ~ ~ #blockseed:gone run function blockseed:next
execute if score #twins bs matches 1.. in minecraft:overworld positioned 4 64 0 if loaded ~ ~ ~ if block ~ ~ ~ #blockseed:gone run function blockseed:next
execute if score #twins bs matches 2.. in minecraft:overworld positioned -4 64 0 if loaded ~ ~ ~ if block ~ ~ ~ #blockseed:gone run function blockseed:next
execute if score #twins bs matches 3.. in minecraft:overworld positioned 0 64 4 if loaded ~ ~ ~ if block ~ ~ ~ #blockseed:gone run function blockseed:next
execute in minecraft:overworld positioned 0 64 0 if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:low as @a[gamemode=!spectator,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute if score #twins bs matches 1.. in minecraft:overworld positioned 4 64 0 if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:low as @a[gamemode=!spectator,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute if score #twins bs matches 2.. in minecraft:overworld positioned -4 64 0 if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:low as @a[gamemode=!spectator,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute if score #twins bs matches 3.. in minecraft:overworld positioned 0 64 4 if loaded ~ ~ ~ unless block ~ ~ ~ #blockseed:low as @a[gamemode=!spectator,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute as @a[gamemode=!spectator] at @s if dimension minecraft:overworld if entity @s[y=-1100,dy=1020] run function blockseed:player/catch
execute in minecraft:overworld if loaded 0 64 0 positioned 0 65 0 as @a[tag=blockseed.home] run function blockseed:player/homed
scoreboard players add #tick bs 1
execute if score #rain bs matches 1.. run function blockseed:event/rain
execute if score #tick bs matches 20.. run function blockseed:second
execute if score #hall_wait bs matches 1 in minecraft:overworld if loaded -21 99 19979 if loaded 21 99 20021 if loaded -21 99 20021 if loaded 21 99 19979 run function blockseed:trial/build
