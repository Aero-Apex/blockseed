advancement grant @s only blockseed:got/heavy/upgrade
scoreboard players add @s bs_seeds 6
function blockseed:give {i:"energizedpower:basic_upgrade_module",n:2}
playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6
