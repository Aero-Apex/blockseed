summon minecraft:skeleton ~4.7 ~ ~12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:skeleton ~-5.2 ~ ~11.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:skeleton ~-12.1 ~ ~4.7 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:zombie ~-11.9 ~ ~-5.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:iron_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:zombie ~-4.7 ~ ~-12.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:iron_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:zombie ~5.2 ~ ~-11.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:iron_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:spider ~12.1 ~ ~-4.7 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
summon minecraft:spider ~11.9 ~ ~5.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}]}
bossbar set blockseed:trial max 8
bossbar set blockseed:trial value 8
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.1"}, "3"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
