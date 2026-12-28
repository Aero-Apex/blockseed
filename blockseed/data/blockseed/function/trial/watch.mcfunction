execute store result score #there bs if entity @a[distance=..60,gamemode=!spectator]
execute if score #there bs matches 0 run scoreboard players add #gone bs 1
execute if score #there bs matches 1.. run scoreboard players set #gone bs 0
execute if score #gone bs matches 8.. run return run function blockseed:trial/end
execute if score #there bs matches 0 run return run scoreboard players set #empty bs 0
execute store result score #hard bs run difficulty
execute if score #hard bs matches 0 run return run function blockseed:trial/calm
bossbar set blockseed:trial players @a[distance=..60]
execute if score #wait bs matches 1.. run return run function blockseed:trial/pause
function blockseed:isle/angry
execute if score #trial bs matches 9 run function blockseed:trial/storm
execute store result score #foes bs if entity @e[tag=blockseed.foe,distance=..90]
execute if score #wave bs matches 1..3 store result bossbar blockseed:trial value run scoreboard players get #foes bs
execute if score #wave bs matches 4 store result bossbar blockseed:trial value run data get entity @e[tag=blockseed.boss,limit=1,distance=..90] Health
execute as @e[tag=blockseed.foe,distance=..90] at @s unless entity @s[x=-20,y=99,z=19980,dx=40,dy=12,dz=40] run tp @s 0.5 101 20000.5
execute if score #foes bs matches 1.. run return run scoreboard players set #empty bs 0
scoreboard players add #empty bs 1
execute if score #empty bs matches ..3 run return 0
scoreboard players set #empty bs 0
execute if score #wave bs matches 4.. run return run function blockseed:trial/won
scoreboard players set #wait bs 2
playsound minecraft:block.note_block.chime master @a ~ ~ ~ 1 1.4
