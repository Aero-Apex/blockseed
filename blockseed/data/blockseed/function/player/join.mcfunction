tag @s add blockseed.here
effect give @s minecraft:slow_falling 3 0 true
function blockseed:player/home
advancement grant @s only blockseed:root
tellraw @s {"translate": "blockseed.hello", "color": "green"}
