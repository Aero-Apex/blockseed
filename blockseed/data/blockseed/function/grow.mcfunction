execute if score #gift bs matches 1.. run return run function blockseed:gift/phase with storage blockseed:s now
execute store result score #roll bs run random value 1..1000
execute if score #roll bs matches ..20 run return run function blockseed:gift/cache
function blockseed:pick/roll with storage blockseed:s now
function blockseed:pick/take with storage blockseed:s pick
function blockseed:pick/put with storage blockseed:s pick
execute if block ~ ~ ~ #blockseed:gone run setblock ~ ~ ~ minecraft:stone
execute if score #roll bs matches 21..70 if score #total bs matches 8.. run function blockseed:visit/roll with storage blockseed:s now
