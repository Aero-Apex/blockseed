summon minecraft:wither_skeleton ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle5","apotheosis:boss_mythic","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:1000d},{id:"minecraft:scale",base:2.2d},{id:"minecraft:attack_damage",base:20d},{id:"minecraft:movement_speed",base:0.33d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:1000f,equipment:{mainhand:{id:"minecraft:netherite_sword",count:1},head:{id:"minecraft:netherite_helmet",count:1},chest:{id:"minecraft:netherite_chestplate",count:1},legs:{id:"minecraft:netherite_leggings",count:1},feet:{id:"minecraft:netherite_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_fallen_star", "color": "gold"}}
bossbar set blockseed:isle color purple
bossbar set blockseed:isle max 1000
bossbar set blockseed:isle value 1000
bossbar set blockseed:isle name {"translate": "blockseed.boss.the_fallen_star", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.the_fallen_star", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.starfall", "color": "#ffa6f2"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
