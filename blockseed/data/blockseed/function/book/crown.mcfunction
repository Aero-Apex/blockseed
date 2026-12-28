scoreboard players set #crown bs 1
title @a times 5 40 15
title @a subtitle {"translate": "blockseed.crown.text", "color": "gray"}
title @a title {"translate": "blockseed.crown", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 0.8 1
function blockseed:book/glow
execute at @s run summon minecraft:firework_rocket ~ ~1 ~ {LifeTime:20,FireworksItem:{id:"minecraft:firework_rocket",count:1,components:{"minecraft:fireworks":{explosions:[{shape:"large_ball",colors:[I;16766812,16774550],fade_colors:[I;16777215],has_trail:1b,has_twinkle:1b}]}}}}
