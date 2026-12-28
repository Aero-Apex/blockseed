advancement grant @a[distance=..64] only blockseed:q/islands/cinderhold_boss
scoreboard players add @a[distance=..64] bs_seeds 34
execute as @a[distance=..64] run loot give @s loot blockseed:isle/cinderhold_boss
title @a[distance=..64] title {"translate": "blockseed.trial.victory", "color": "green"}
title @a[distance=..64] subtitle {"translate": "blockseed.boss.furnace_heart", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a[distance=..64] ~ ~ ~ 1 1
execute as @e[type=#blockseed:splits,tag=blockseed.isle4h] run data merge entity @s {Size:0}
kill @e[tag=blockseed.isle4h]
bossbar set blockseed:isle players
