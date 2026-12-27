summon minecraft:ravager ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:1000d},{id:"minecraft:scale",base:1.8d},{id:"minecraft:attack_damage",base:24d},{id:"minecraft:movement_speed",base:0.34d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:1000f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_gardener", "color": "gold"}}
bossbar set blockseed:trial max 1000
bossbar set blockseed:trial value 1000
bossbar set blockseed:trial name {"translate": "blockseed.boss.the_gardener", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.the_gardener", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
