# 0833: Buildings have burglar alarms and halls have fire alarms

Status: accepted. Builds on 0710 and 0750.

## Decision

- **Which building has a burglar alarm** follows from its number and the rules `bells.house_share`
  and `bells.shop_share`. That of a shop or a hall is on while it is shut. That of a house is on
  unless a player owns it.
- **Any broken window or wall sets it off**, whoever or whatever broke it. It rings for
  `bells.rings_s`, with at most `bells.most` at a time.
- **An alarm is a witness.** What a player broke at a building whose alarm rings counts as seen.
- **A hall's fire alarm** goes off when a tree or gas burns within `bells.fire_within_m` of its door,
  or gas goes off within `bells.blast_within_m`. Whoever is on the floor of the door walks out, and
  they are back once it is quiet. Nothing makes a building burn: that waits for Steve's word.
- An alarm that rings is a replicated box over the door. The colour of its lamp says which kind it
  is. Clients sound and flash it, and calm lights keep the lamp lit without flashing.

## Consequences

- Alarms are not saved.
- Players in a hall are told by the prompt at its desk and by the bell. Nothing makes them leave.
