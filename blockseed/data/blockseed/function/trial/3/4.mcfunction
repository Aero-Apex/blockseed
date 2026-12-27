summon minecraft:stray ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:220d},{id:"minecraft:scale",base:1.7d},{id:"minecraft:attack_damage",base:6d},{id:"minecraft:movement_speed",base:0.32d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:220f,equipment:{mainhand:{id:"minecraft:bow",count:1},head:{id:"minecraft:diamond_helmet",count:1},chest:{id:"minecraft:diamond_chestplate",count:1},legs:{id:"minecraft:diamond_leggings",count:1},feet:{id:"minecraft:diamond_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.whiteout", "color": "gold"}}
bossbar set blockseed:trial max 220
bossbar set blockseed:trial value 220
bossbar set blockseed:trial name {"translate": "blockseed.boss.whiteout", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.whiteout", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
