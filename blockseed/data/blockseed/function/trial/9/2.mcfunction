summon minecraft:breeze ~9.1 ~ ~9.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:breeze ~-1.6 ~ ~12.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:breeze ~-11.1 ~ ~6.8 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:creeper ~-12.2 ~ ~-4.5 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],powered:1b}
summon minecraft:creeper ~-4.1 ~ ~-12.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],powered:1b}
summon minecraft:creeper ~7.1 ~ ~-10.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],powered:1b}
summon minecraft:creeper ~12.9 ~ ~-1.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],powered:1b}
bossbar set blockseed:trial max 7
bossbar set blockseed:trial value 7
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.9"}, "2"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
