scoreboard players set #trial bs 0
scoreboard players set #wave bs 0
function blockseed:trial/clean
schedule function blockseed:trial/sweep 30t
bossbar set blockseed:trial players
bossbar set blockseed:trial visible false
