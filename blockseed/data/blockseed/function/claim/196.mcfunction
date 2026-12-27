advancement grant @s only blockseed:got/tables/ingot
scoreboard players add @s bs_seeds 25
experience add @s 200 points
function blockseed:give {i:"extendedcrafting:the_ultimate_nugget",n:3}
playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6
