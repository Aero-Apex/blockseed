execute if score #gift bs matches 1.. run return run function blockseed:gift/phase with storage blockseed:s now
execute if score #rush bs matches 1.. run return run function blockseed:event/ore
execute store result score #roll bs run random value 1..1000
execute if score #roll bs <= #caches bs run return run function blockseed:gift/cache
execute if score #roll bs matches 989.. if score #total bs matches 60.. unless score #calm bs matches 1 run function blockseed:event/start
execute store result score #soil bs run random value 1..100
execute if score #soil bs <= #luck bs run return run function blockseed:pick/rich
function blockseed:pick/roll with storage blockseed:s now
function blockseed:pick/take with storage blockseed:s pick
function blockseed:pick/put with storage blockseed:s pick
execute if block ~ ~ ~ #blockseed:gone run setblock ~ ~ ~ minecraft:stone
execute if score #roll bs matches 200..250 if score #total bs matches 8.. unless score #still bs matches 1 run function blockseed:visit/roll with storage blockseed:s now
