scoreboard players set #five bs 5
scoreboard players set #ten bs 10
scoreboard players operation #luck bs = #rich bs
scoreboard players operation #luck bs *= #five bs
execute if score #heart bs matches 1 run scoreboard players add #luck bs 15
scoreboard players operation #caches bs = #cache bs
scoreboard players operation #caches bs *= #ten bs
scoreboard players add #caches bs 20
