summon minecraft:breeze ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle3","apotheosis:boss_rare","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:160d},{id:"minecraft:scale",base:1.7d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:160f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_cold_wind", "color": "gold"}}
bossbar set blockseed:isle color white
bossbar set blockseed:isle max 160
bossbar set blockseed:isle value 160
bossbar set blockseed:isle name {"translate": "blockseed.boss.the_cold_wind", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.the_cold_wind", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.frostspire", "color": "white"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
