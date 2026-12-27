summon minecraft:stray ~12.0 ~ ~5.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:stray ~-1.1 ~ ~13.0 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:stray ~-12.7 ~ ~2.9 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:stray ~-6.7 ~ ~-11.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:stray ~8.5 ~ ~-9.8 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:bow",count:1}},drop_chances:{mainhand:0f}}
bossbar set blockseed:trial max 5
bossbar set blockseed:trial value 5
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.3"}, "1"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
