execute store result storage blockseed:q r.n int 1 run scoreboard players get #trial bs
function blockseed:trial/win with storage blockseed:q r
title @a[distance=..60] title {"translate": "blockseed.trial.victory", "color": "green"}
tellraw @a[distance=..60] {"translate": "blockseed.trial.won", "color": "green", "extra": [{"translate": "blockseed.trial.home", "color": "aqua", "underlined": true, "click_event": {"action": "run_command", "command": "trigger bsq set 5101"}}]}
playsound minecraft:ui.toast.challenge_complete master @a ~ ~ ~ 1 1
function blockseed:trial/end
