advancement grant @s only blockseed:got/network/pattern
scoreboard players add @s bs_seeds 12
function blockseed:give {i:"ae2:blank_pattern",n:12}
playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6
