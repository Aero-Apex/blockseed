advancement grant @s only blockseed:got/legend/crown
scoreboard players add @s bs_seeds 300
experience add @s 5000 points
function blockseed:give {i:"metaae2:creative_items",n:1}
function blockseed:give {i:"metapower:creative_power",n:1}
function blockseed:give {i:"metaapotheosis:creative_gem",n:1}
function blockseed:give {i:"metaseeds:creative_seed",n:1}
function blockseed:give {i:"metamobs:creative_cage",n:1}
playsound minecraft:entity.player.levelup master @s ~ ~ ~ 0.5 1.6
