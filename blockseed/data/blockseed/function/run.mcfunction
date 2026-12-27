execute as @a[tag=!blockseed.here] run function blockseed:player/join
execute in minecraft:overworld if loaded 0 64 0 if block 0 64 0 #blockseed:gone positioned 0 64 0 run function blockseed:next
execute in minecraft:overworld unless block 0 64 0 #blockseed:low as @a[gamemode=!spectator,x=0,y=64,z=0,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute as @a[gamemode=!spectator] at @s if dimension minecraft:overworld if entity @s[y=-1100,dy=1020] run function blockseed:player/catch
scoreboard players add #tick bs 1
execute if score #tick bs matches 20.. run function blockseed:second
