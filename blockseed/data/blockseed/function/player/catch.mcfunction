function blockseed:player/home
execute if score #soft bs matches 0 run damage @s 6 minecraft:generic
execute if score #soft bs matches 1 run damage @s 4 minecraft:generic
execute if score #soft bs matches 2 run damage @s 2 minecraft:generic
advancement grant @s only blockseed:q/roots/caught
title @s actionbar {"translate": "blockseed.caught", "color": "aqua"}
execute at @s run playsound minecraft:entity.allay.item_given master @s ~ ~ ~ 1 0.8
