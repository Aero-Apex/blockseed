scoreboard players set #world bs 1
scoreboard players set #total bs 0
scoreboard players set #step bs 0
scoreboard players set #phase bs 0
scoreboard players set #gift bs 0
function blockseed:first/scores
setblock 0 63 0 minecraft:barrier
setblock 0 64 0 minecraft:grass_block
setworldspawn 0 65 0
gamerule respawn_radius 0
function blockseed:phase/use
