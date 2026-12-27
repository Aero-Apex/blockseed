scoreboard players set #heart bs 1
function blockseed:book/luck
title @a times 5 40 15
title @a subtitle {"translate": "blockseed.heart.text", "color": "gray"}
title @a title {"translate": "blockseed.heart", "color": "light_purple"}
playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 0.8 1
execute at @s run summon minecraft:firework_rocket ~ ~1 ~ {LifeTime:20,FireworksItem:{id:"minecraft:firework_rocket",count:1,components:{"minecraft:fireworks":{explosions:[{shape:"star",colors:[I;7583821,16766812],fade_colors:[I;16777215],has_trail:1b,has_twinkle:1b}]}}}}
