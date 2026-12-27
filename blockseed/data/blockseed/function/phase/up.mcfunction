scoreboard players set #step bs 0
scoreboard players set #gift bs 1
execute if score #phase bs matches 10.. run return 1
scoreboard players add #phase bs 1
function blockseed:phase/use
function blockseed:phase/tell with storage blockseed:s now
