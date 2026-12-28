advancement grant @a[distance=..64] only blockseed:q/islands/rustworks_boss
scoreboard players add @a[distance=..64] bs_seeds 14
execute as @a[distance=..64] run loot give @s loot blockseed:isle/rustworks_boss
title @a[distance=..64] title {"translate": "blockseed.trial.victory", "color": "green"}
title @a[distance=..64] subtitle {"translate": "blockseed.boss.the_foreman", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a[distance=..64] ~ ~ ~ 1 1
execute as @e[type=#blockseed:splits,tag=blockseed.isle1h] run data merge entity @s {Size:0}
kill @e[tag=blockseed.isle1h]
bossbar set blockseed:isle players
