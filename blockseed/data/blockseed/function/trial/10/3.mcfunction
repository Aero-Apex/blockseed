summon minecraft:evoker ~4.7 ~ ~12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:500d},{id:"minecraft:scale",base:1.6d},{id:"minecraft:follow_range",base:64d}],Health:500f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_listener", "color": "gold"}}
summon minecraft:ravager ~-4.7 ~ ~-12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:max_health",base:900d},{id:"minecraft:scale",base:1.8d},{id:"minecraft:attack_damage",base:26d},{id:"minecraft:movement_speed",base:0.34d},{id:"minecraft:follow_range",base:64d}],Health:900f,CustomNameVisible:1b,CustomName:{"translate": "blockseed.boss.the_gardener", "color": "gold"}}
bossbar set blockseed:trial max 2
bossbar set blockseed:trial value 2
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.10"}, "3"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
