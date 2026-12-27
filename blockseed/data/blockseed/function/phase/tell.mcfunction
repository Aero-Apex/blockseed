title @a times 10 50 20
$title @a subtitle {translate:"$(line)",color:"gray"}
$title @a title {translate:"$(name)",color:"$(color)"}
$advancement grant @a only blockseed:phase/$(id)
$advancement grant @a only blockseed:q/journey/$(id)
execute if score #phase bs matches 17.. run advancement grant @a only blockseed:q/seed/wild
playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 0.6 1.3
