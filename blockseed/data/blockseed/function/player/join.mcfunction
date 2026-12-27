tag @s add blockseed.here
effect give @s minecraft:slow_falling 3 0 true
execute in minecraft:overworld positioned 0 65 0 run function blockseed:player/land
advancement grant @s only blockseed:root
tellraw @s {"translate": "blockseed.hello", "color": "green"}
function blockseed:player/late
