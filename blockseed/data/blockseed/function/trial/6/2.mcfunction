summon minecraft:ravager ~9.1 ~ ~9.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:ravager ~-3.5 ~ ~12.5 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:ravager ~-12.6 ~ ~3.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:evoker ~-9.1 ~ ~-9.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:evoker ~3.5 ~ ~-12.5 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:evoker ~12.6 ~ ~-3.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
bossbar set blockseed:trial max 6
bossbar set blockseed:trial value 6
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.6"}, "2"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
