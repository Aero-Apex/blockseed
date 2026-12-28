summon minecraft:blaze ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle4","apotheosis:boss_epic","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:420d},{id:"minecraft:scale",base:2.2d},{id:"minecraft:attack_damage",base:10d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:420f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.furnace_heart", "color": "gold"}}
bossbar set blockseed:isle color red
bossbar set blockseed:isle max 420
bossbar set blockseed:isle value 420
bossbar set blockseed:isle name {"translate": "blockseed.boss.furnace_heart", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.furnace_heart", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.cinderhold", "color": "#ff8080"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
