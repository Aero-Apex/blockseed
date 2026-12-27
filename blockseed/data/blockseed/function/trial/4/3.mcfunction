summon minecraft:piglin_brute ~4.7 ~ ~12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:golden_axe",count:1}},drop_chances:{mainhand:0f},IsImmuneToZombification:1b}
summon minecraft:piglin_brute ~-5.2 ~ ~11.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:golden_axe",count:1}},drop_chances:{mainhand:0f},IsImmuneToZombification:1b}
summon minecraft:piglin_brute ~-12.1 ~ ~4.7 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:golden_axe",count:1}},drop_chances:{mainhand:0f},IsImmuneToZombification:1b}
summon minecraft:piglin_brute ~-11.9 ~ ~-5.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:golden_axe",count:1}},drop_chances:{mainhand:0f},IsImmuneToZombification:1b}
summon minecraft:blaze ~-4.7 ~ ~-12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:blaze ~5.2 ~ ~-11.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:blaze ~12.1 ~ ~-4.7 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:blaze ~11.9 ~ ~5.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
bossbar set blockseed:trial max 8
bossbar set blockseed:trial value 8
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.4"}, "3"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
