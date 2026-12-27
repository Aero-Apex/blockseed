execute store result score #event bs run random value 1..10
execute if score #event bs matches 1..4 run return run function blockseed:event/bloom
execute if score #event bs matches 5..7 run return run function blockseed:event/shower
execute if score #event bs matches 8 run return run function blockseed:event/trader
execute if score #phase bs matches 2.. unless score #still bs matches 1 run function blockseed:event/ambush
