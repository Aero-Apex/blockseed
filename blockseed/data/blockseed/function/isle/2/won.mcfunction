advancement grant @a[distance=..64] only blockseed:q/islands/coral_boss
scoreboard players add @a[distance=..64] bs_seeds 18
execute as @a[distance=..64] run loot give @s loot blockseed:isle/coral_boss
title @a[distance=..64] title {"translate": "blockseed.trial.victory", "color": "green"}
title @a[distance=..64] subtitle {"translate": "blockseed.boss.captain_brine", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a[distance=..64] ~ ~ ~ 1 1
execute as @e[type=#blockseed:splits,tag=blockseed.isle2h] run data merge entity @s {Size:0}
kill @e[tag=blockseed.isle2h]
bossbar set blockseed:isle players
