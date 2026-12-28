execute unless score #phase bs matches 15.. run return 0
execute if score #trial bs matches 1.. run return run function blockseed:trial/move/0
execute store result score #hard bs run difficulty
execute if score #hard bs matches 0 run return run title @s actionbar {"translate": "blockseed.trial.peaceful", "color": "red"}
function blockseed:trial/move/0
execute unless score #ok bs matches 1 run return 0
scoreboard players set #trial bs 6
scoreboard players set #wave bs 0
scoreboard players set #wait bs 6
scoreboard players set #gone bs 0
bossbar set blockseed:trial color yellow
bossbar set blockseed:trial name {"translate": "blockseed.trial.6"}
bossbar set blockseed:trial max 6
bossbar set blockseed:trial value 6
bossbar set blockseed:trial visible true
title @s times 10 50 10
title @s subtitle {"translate": "blockseed.trial.ready", "color": "gray"}
title @s title {"translate": "blockseed.trial.6", "color": "yellow"}
tellraw @a {"translate": "blockseed.trial.called", "color": "gold", "with": [{"selector": "@s"}, {"translate": "blockseed.trial.6"}]}
