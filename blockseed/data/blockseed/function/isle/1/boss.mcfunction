summon minecraft:pillager ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle1","apotheosis:boss_uncommon","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:150d},{id:"minecraft:scale",base:1.6d},{id:"minecraft:attack_damage",base:6d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:150f,equipment:{mainhand:{id:"minecraft:crossbow",count:1},head:{id:"minecraft:iron_helmet",count:1},chest:{id:"minecraft:iron_chestplate",count:1},legs:{id:"minecraft:iron_leggings",count:1},feet:{id:"minecraft:iron_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_foreman", "color": "gold"}}
bossbar set blockseed:isle color blue
bossbar set blockseed:isle max 150
bossbar set blockseed:isle value 150
bossbar set blockseed:isle name {"translate": "blockseed.boss.the_foreman", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.the_foreman", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.rustworks", "color": "aqua"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
