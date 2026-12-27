scoreboard players set #step bs 0
scoreboard players set #gift bs 1
scoreboard players add @a bs_seeds 5
execute if score #phase bs matches 17.. run return 1
scoreboard players add #phase bs 1
function blockseed:phase/use
function blockseed:phase/tell with storage blockseed:s now
