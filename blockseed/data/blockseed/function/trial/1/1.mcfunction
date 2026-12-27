summon minecraft:zombie ~12.0 ~ ~5.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:zombie ~-5.1 ~ ~12.0 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:zombie ~-12.0 ~ ~-5.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:zombie ~5.1 ~ ~-12.0 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
bossbar set blockseed:trial max 4
bossbar set blockseed:trial value 4
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.1"}, "1"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
