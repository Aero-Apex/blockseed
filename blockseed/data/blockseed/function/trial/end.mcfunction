scoreboard players set #trial bs 0
scoreboard players set #wave bs 0
function blockseed:trial/clean
kill @e[tag=blockseed.foe,distance=..90]
schedule function blockseed:trial/sweep 30t
bossbar set blockseed:trial players
bossbar set blockseed:trial visible false
