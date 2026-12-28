summon minecraft:drowned ~0.5 ~ ~0.5 {Tags:["blockseed.foe","blockseed.isle2","apotheosis:boss_rare","blockseed.boss"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:200d},{id:"minecraft:scale",base:1.7d},{id:"minecraft:attack_damage",base:6d},{id:"minecraft:movement_speed",base:0.28d},{id:"minecraft:follow_range",base:64d},{id:"minecraft:knockback_resistance",base:0.8d}],Health:200f,equipment:{mainhand:{id:"minecraft:trident",count:1},head:{id:"minecraft:iron_helmet",count:1},chest:{id:"minecraft:iron_chestplate",count:1},legs:{id:"minecraft:iron_leggings",count:1},feet:{id:"minecraft:iron_boots",count:1}},drop_chances:{mainhand:0f,head:0f,chest:0f,legs:0f,feet:0f},CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.captain_brine", "color": "gold"}}
bossbar set blockseed:isle color blue
bossbar set blockseed:isle max 200
bossbar set blockseed:isle value 200
bossbar set blockseed:isle name {"translate": "blockseed.boss.captain_brine", "color": "gold"}
title @a[distance=..48] title {"translate": "blockseed.boss.captain_brine", "color": "gold"}
title @a[distance=..48] subtitle {"translate": "blockseed.isle.coral", "color": "#9db4ff"}
playsound minecraft:entity.wither.spawn hostile @a[distance=..64] ~ ~ ~ 0.7 1.3
