$setblock ~ ~ ~ minecraft:chest{CustomName:{translate:"$(name)"}}
execute if score #gift bs matches 1 run function blockseed:gift/extras
$execute if score #gift bs matches 1 run loot insert ~ ~ ~ loot blockseed:gift/$(id)
$execute if score #gift bs matches 2 run loot insert ~ ~ ~ loot blockseed:gift/$(id)_half
scoreboard players set #gift bs 0
playsound minecraft:block.amethyst_block.chime block @a ~ ~ ~ 1.5 1.2
particle minecraft:end_rod ~0.5 ~1.3 ~0.5 0.3 0.4 0.3 0.02 16
