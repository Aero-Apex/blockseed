scoreboard players add #total bs 1
scoreboard players add #step bs 1
execute as @e[type=#blockseed:loose,dx=0,dy=0,dz=0] positioned ~0.5 ~1.1 ~0.5 run function blockseed:lift
execute as @e[type=!#blockseed:loose,type=!#blockseed:fixed,dx=0,dy=0,dz=0] at @s run tp @s ~ 65 ~
execute if score #step bs >= #need bs run function blockseed:phase/up
execute if score #step bs = #half bs run scoreboard players set #gift bs 2
execute if score #total bs matches 10 run scoreboard players set #gift bs 1
execute if score #total bs matches 10 run advancement grant @a only blockseed:q/roots/gift
function blockseed:grow
execute store result bossbar blockseed:phase value run scoreboard players get #step bs
particle minecraft:happy_villager ~0.5 ~1.1 ~0.5 0.35 0.1 0.35 0 4
function blockseed:counts
