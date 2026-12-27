execute store result score #v bs run scoreboard players get @s bsq
scoreboard players set @s bsq 0
scoreboard players enable @s bsq
execute if score #world bs matches 1 if score #v bs matches 5100 run function blockseed:trial/move/0
execute if score #world bs matches 1 if score #v bs matches 5101 run function blockseed:trial/move/1
