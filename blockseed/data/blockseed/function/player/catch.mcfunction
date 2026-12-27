effect give @s minecraft:slow_falling 3 0 true
execute in minecraft:overworld positioned 0 65 0 run function blockseed:player/land
damage @s 6 minecraft:generic
advancement grant @s only blockseed:goal/caught
title @s actionbar {"translate": "blockseed.caught", "color": "aqua"}
execute at @s run playsound minecraft:entity.allay.item_given master @s ~ ~ ~ 1 0.8
