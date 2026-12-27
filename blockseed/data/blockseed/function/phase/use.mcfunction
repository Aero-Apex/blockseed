execute store result storage blockseed:s at.i int 1 run scoreboard players get #phase bs
function blockseed:phase/copy with storage blockseed:s at
execute if score #phase bs matches 17.. if score #tune bs matches 0.. run function blockseed:phase/tune
execute store result score #need bs run data get storage blockseed:s now.need
execute store result score #half bs run data get storage blockseed:s now.need 0.5
execute store result score #n bs run data get storage blockseed:s now.pool
execute store result storage blockseed:s now.last int 1 run scoreboard players remove #n bs 1
execute store result score #n bs run data get storage blockseed:s now.visitors
execute store result storage blockseed:s now.guests int 1 run scoreboard players remove #n bs 1
execute store result score #n bs run data get storage blockseed:s now.rich
execute store result storage blockseed:s now.good int 1 run scoreboard players remove #n bs 1
function blockseed:book/luck
execute store result bossbar blockseed:phase max run scoreboard players get #need bs
execute store result bossbar blockseed:phase value run scoreboard players get #step bs
function blockseed:phase/bar with storage blockseed:s now
