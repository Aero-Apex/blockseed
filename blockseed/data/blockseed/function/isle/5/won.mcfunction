advancement grant @a[distance=..64] only blockseed:q/islands/starfall_boss
scoreboard players add @a[distance=..64] bs_seeds 60
execute as @a[distance=..64] run loot give @s loot blockseed:isle/starfall_boss
title @a[distance=..64] title {"translate": "blockseed.trial.victory", "color": "green"}
title @a[distance=..64] subtitle {"translate": "blockseed.boss.the_fallen_star", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a[distance=..64] ~ ~ ~ 1 1
execute as @e[type=#blockseed:splits,tag=blockseed.isle5h] run data merge entity @s {Size:0}
kill @e[tag=blockseed.isle5h]
bossbar set blockseed:isle players
