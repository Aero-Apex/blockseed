scoreboard players remove #rain bs 1
execute store result score #drop bs run random value 1..14
execute if score #drop bs matches 1 in minecraft:overworld positioned 0 64 0 at @r[distance=..64,gamemode=!spectator] positioned ~ ~7 ~ run function blockseed:event/drop
