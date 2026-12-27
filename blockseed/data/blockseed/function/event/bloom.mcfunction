scoreboard players set #rush bs 20
scoreboard players operation #more bs = #bloom bs
scoreboard players operation #more bs *= #ten bs
scoreboard players operation #rush bs += #more bs
bossbar set blockseed:phase style progress
title @a times 5 40 15
title @a subtitle {"translate": "blockseed.event.bloom.text", "color": "gray"}
title @a title {"translate": "blockseed.event.bloom", "color": "gold"}
playsound minecraft:block.amethyst_block.resonate master @a ~ ~ ~ 0.8 1
