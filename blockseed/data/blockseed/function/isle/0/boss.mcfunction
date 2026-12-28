summon minecraft:bee ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle0","apotheosis:boss_uncommon","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:90d},{id:"minecraft:scale",base:4.0d},{id:"minecraft:attack_damage",base:3d},{id:"minecraft:movement_speed",base:0.42d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:90f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.hive_queen", "color": "gold"}}
bossbar set blockseed:isle color yellow
bossbar set blockseed:isle max 90
bossbar set blockseed:isle value 90
bossbar set blockseed:isle name {"translate": "blockseed.boss.hive_queen", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.hive_queen", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.honeyfall", "color": "yellow"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
