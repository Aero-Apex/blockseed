summon minecraft:vindicator ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:140d},{id:"minecraft:scale",base:1.5d},{id:"minecraft:attack_damage",base:8d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:140f,equipment:{mainhand:{id:"minecraft:iron_axe",count:1},head:{id:"minecraft:iron_helmet",count:1},chest:{id:"minecraft:iron_chestplate",count:1},legs:{id:"minecraft:iron_leggings",count:1},feet:{id:"minecraft:iron_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.rustjaw", "color": "gold"}}
bossbar set blockseed:trial max 140
bossbar set blockseed:trial value 140
bossbar set blockseed:trial name {"translate": "blockseed.boss.rustjaw", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.rustjaw", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
