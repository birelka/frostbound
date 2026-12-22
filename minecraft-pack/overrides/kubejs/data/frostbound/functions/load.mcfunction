execute unless data storage frostbound:state ready run scoreboard objectives add frostbound dummy
execute unless data storage frostbound:state events_ready run scoreboard objectives add frostbound_event dummy
data modify storage frostbound:state ready set value 1b
data modify storage frostbound:state events_ready set value 1b
