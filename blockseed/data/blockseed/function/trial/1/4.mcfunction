summon minecraft:husk ~0.0 ~ ~-6.0 {Tags:["blockseed.foe","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:70d},{id:"minecraft:scale",base:1.5d},{id:"minecraft:attack_damage",base:5d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:70f,equipment:{mainhand:{id:"minecraft:iron_sword",count:1},head:{id:"minecraft:chainmail_helmet",count:1},chest:{id:"minecraft:chainmail_chestplate",count:1},legs:{id:"minecraft:chainmail_leggings",count:1},feet:{id:"minecraft:chainmail_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.old_root", "color": "gold"}}
bossbar set blockseed:trial max 70
bossbar set blockseed:trial value 70
bossbar set blockseed:trial name {"translate": "blockseed.boss.old_root", "color": "gold"}
title @a[distance=..60] title {"translate": "blockseed.boss.old_root", "color": "gold"}
playsound minecraft:entity.wither.spawn hostile @a ~ ~ ~ 0.7 1.2
