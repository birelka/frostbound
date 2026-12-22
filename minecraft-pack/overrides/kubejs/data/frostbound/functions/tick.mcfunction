execute store result score #day frostbound run time query day
scoreboard players add #day frostbound 1
execute if score #day frostbound matches 3.. as @a unless entity @s[advancements={frostbound:day_3=true}] run advancement grant @s only frostbound:day_3
execute if score #day frostbound matches 7.. as @a unless entity @s[advancements={frostbound:day_7=true}] run advancement grant @s only frostbound:day_7
execute if score #day frostbound matches 14.. as @a unless entity @s[advancements={frostbound:day_14=true}] run advancement grant @s only frostbound:day_14
execute if score #day frostbound matches 21.. as @a unless entity @s[advancements={frostbound:day_21=true}] run advancement grant @s only frostbound:day_21
execute if score #day frostbound matches 30.. as @a unless entity @s[advancements={frostbound:day_30=true}] run advancement grant @s only frostbound:day_30
execute if score #day frostbound matches 45.. as @a unless entity @s[advancements={frostbound:day_45=true}] run advancement grant @s only frostbound:day_45
execute if score #day frostbound matches 60.. as @a unless entity @s[advancements={frostbound:day_60=true}] run advancement grant @s only frostbound:day_60
execute as @a[advancements={minecraft:end/kill_dragon=true}] unless entity @s[advancements={frostbound:dragon=true}] run advancement grant @s only frostbound:dragon
execute if score #day frostbound matches 8 unless score #storm frostbound_event matches 8 run function frostbound:calendar/start_storm
execute if score #day frostbound matches 18 unless score #storm frostbound_event matches 18 run function frostbound:calendar/start_storm
execute if score #day frostbound matches 28 unless score #storm frostbound_event matches 28 run function frostbound:calendar/start_storm
execute if score #day frostbound matches 38 unless score #storm frostbound_event matches 38 run function frostbound:calendar/start_storm
execute if score #day frostbound matches 48 unless score #storm frostbound_event matches 48 run function frostbound:calendar/start_storm
execute if score #day frostbound matches 11 unless score #clear frostbound_event matches 11 run function frostbound:calendar/end_storm
execute if score #day frostbound matches 21 unless score #clear frostbound_event matches 21 run function frostbound:calendar/end_storm
execute if score #day frostbound matches 31 unless score #clear frostbound_event matches 31 run function frostbound:calendar/end_storm
execute if score #day frostbound matches 41 unless score #clear frostbound_event matches 41 run function frostbound:calendar/end_storm
execute if score #day frostbound matches 51 unless score #clear frostbound_event matches 51 run function frostbound:calendar/end_storm
time add 4
