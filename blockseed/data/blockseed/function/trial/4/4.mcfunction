summon minecraft:piglin_brute ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:360d},{id:"minecraft:scale",base:1.7d},{id:"minecraft:attack_damage",base:12d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:360f,equipment:{mainhand:{id:"minecraft:netherite_axe",count:1},head:{id:"minecraft:netherite_helmet",count:1},chest:{id:"minecraft:netherite_chestplate",count:1},legs:{id:"minecraft:netherite_leggings",count:1},feet:{id:"minecraft:netherite_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_cinder_king", "color": "gold"},IsImmuneToZombification:1b}
bossbar set blockseed:trial max 360
bossbar set blockseed:trial value 360
bossbar set blockseed:trial name {"translate": "blockseed.boss.the_cinder_king", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.the_cinder_king", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
