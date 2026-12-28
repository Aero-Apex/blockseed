execute store result score #v bs run random value 1..4
execute if score #v bs matches 1 at @r[distance=..60,gamemode=!spectator] run summon minecraft:lightning_bolt ~3 ~ ~-2
execute if score #v bs matches 2 at @r[distance=..60,gamemode=!spectator] run summon minecraft:lightning_bolt ~-3 ~ ~3
