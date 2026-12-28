advancement grant @s only blockseed:got/bees/basic
scoreboard players add @s bs_seeds 25
experience add @s 200 points
function blockseed:give {i:"metabees:bee_jar",n:4}
give @s minecraft:diamond 6
playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6
