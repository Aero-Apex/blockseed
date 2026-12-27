scoreboard players remove #rush bs 1
function blockseed:pick/rich
particle minecraft:wax_on ~0.5 ~1.1 ~0.5 0.4 0.3 0.4 0 8
execute if score #rush bs matches 0 run bossbar set blockseed:phase style notched_10
