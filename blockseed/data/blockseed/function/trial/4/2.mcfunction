summon minecraft:magma_cube ~9.1 ~ ~9.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],Size:3}
summon minecraft:magma_cube ~-0.2 ~ ~13.0 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],Size:3}
summon minecraft:magma_cube ~-9.3 ~ ~9.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],Size:3}
summon minecraft:magma_cube ~-13.0 ~ ~-0.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],Size:3}
summon minecraft:wither_skeleton ~-9.1 ~ ~-9.3 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:stone_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:wither_skeleton ~0.2 ~ ~-13.0 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:stone_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:wither_skeleton ~9.3 ~ ~-9.1 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:stone_sword",count:1}},drop_chances:{mainhand:0f}}
summon minecraft:wither_skeleton ~13.0 ~ ~0.2 {Tags:["blockseed.foe"],PersistenceRequired:1b,attributes:[{id:"minecraft:follow_range",base:64d}],equipment:{mainhand:{id:"minecraft:stone_sword",count:1}},drop_chances:{mainhand:0f}}
bossbar set blockseed:trial max 8
bossbar set blockseed:trial value 8
bossbar set blockseed:trial name {"translate": "blockseed.trial.wave", "with": [{"translate": "blockseed.trial.4"}, "2"]}
playsound minecraft:entity.evoker.prepare_summon hostile @a ~ ~ ~ 1 0.8
