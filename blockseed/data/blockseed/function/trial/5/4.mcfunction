summon minecraft:evoker ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:450d},{id:"minecraft:scale",base:1.6d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:450f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_listener", "color": "gold"}}
bossbar set blockseed:trial max 450
bossbar set blockseed:trial value 450
bossbar set blockseed:trial name {"translate": "blockseed.boss.the_listener", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.the_listener", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
