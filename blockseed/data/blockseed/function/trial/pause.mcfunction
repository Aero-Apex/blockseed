scoreboard players remove #wait bs 1
execute if score #wait bs matches 1.. run return 0
scoreboard players add #wave bs 1
execute store result storage blockseed:q r.n int 1 run scoreboard players get #trial bs
execute store result storage blockseed:q r.w int 1 run scoreboard players get #wave bs
function blockseed:trial/wave with storage blockseed:q r
