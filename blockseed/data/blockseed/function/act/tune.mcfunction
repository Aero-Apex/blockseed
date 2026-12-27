execute unless score #phase bs matches 17.. run return 0
$scoreboard players set #tune bs $(n)
scoreboard players remove #tune bs 1
execute if score #tune bs matches 17.. run scoreboard players set #tune bs -1
function blockseed:phase/use
playsound minecraft:block.beacon.activate master @a ~ ~ ~ 0.6 1.5
title @s actionbar {"translate": "blockseed.tuned", "color": "aqua"}
