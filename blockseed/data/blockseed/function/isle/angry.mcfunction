execute as @e[type=#blockseed:angers,tag=blockseed.foe,distance=..90] at @s run data modify entity @s angry_at set from entity @p[distance=..48,gamemode=!spectator,gamemode=!creative] UUID
execute as @e[type=#blockseed:angers,tag=blockseed.foe,distance=..90] run data merge entity @s {HasStung:0b,anger_end_time:9000000000L}
