# 0013: People, shops and belongings

Status: accepted, 2026-12-19.

## Context

The second stage of phase 4 gives the world people on its streets, shops a
player can walk into and buy from, things to carry and use, and a search
that finds a place by name and shows the way. The phase gate asks that a
player "buys an item in a shop".

## Decision

- **Four new core crates**, added to `ci/layers.txt` after `ow-flight`, in
  this order:
  - `ow-inventory` (no dependencies): a catalogue of items read from text,
    and what a person carries, with money in whole cents and a limit in
    kilograms.
  - `ow-economy` (`ow-math`, `ow-rules`, `ow-inventory`): kinds of shop,
    invented names, stock, prices, opening hours and trades, with
    `EconomyRules` under `economy.`.
  - `ow-routes` (no dependencies): a search over names, and roads as a
    graph with the shortest way for a walker or a driver.
  - `ow-agents` (`ow-math`): who a person is, what the hour has them
    doing, what they need, how they walk a line and what they say.
- **Built tiles are format version 2.** A tile gains `places`: each names
  one of the tile's buildings, a wall, how far along the wall its door is,
  the floor's height, a kind and a seed. Version 1 tiles are still read
  and have no places. The meaning of `kind` belongs to the writer and the
  reader, not to `ow-built`; this project uses `ShopKind`'s index.
- **A door is a hole in the wall and a room behind it.** `buildings_mesh`
  cuts the doorway, and gives the building inside faces, a floor at the
  door's height and a ceiling. The same mesh is drawn and collided with,
  so a walker goes in on any physics adapter that has triangle meshes.
- **Names are invented, never copied.** The pipeline keeps only where a
  real place is and what kind of thing it sells. A shop's name comes from
  its kind and seed through `shop_name`, the same on the server and on
  every client, so nothing about a real business is stored or shown.
- **Shops and people live on the server, with the tiles.** The play
  server makes a shop for every place in the built tiles around the
  players and puts its keeper at a counter inside the door; it puts
  people on the roads of the same tiles. Both go when their tile goes. A
  shop's stock is kept for the session. How many people are out follows
  the hour of the day.
- **Gear has to be carried.** The parachute, wingsuit, jetpack and
  grappling line work only while their item is in the player's inventory.
  `economy.starter_gear` (default 1) starts every player with all four so
  the stage 1 checks and gates are unchanged. The jetpack's tank is now
  the player's and is refilled from a can.
- **Play messages are version 3.** `PlayerInput` gains a chosen line (0 to
  9) with a press count, and presses of the belongings control.
  `PlayerStatus` gains money and a `panel`: up to twelve lines of text the
  player chooses from by number. A shop's shelves, the player's
  belongings and a talk with someone are all panels, so a client needs no
  knowledge of any of them.
- **Speech is scripted, with the dialogue port as an option.** The server
  shows the scripted line at once. If a dialogue adapter says it is
  available it is asked for a better line, which replaces the scripted
  one when it arrives. Directions are never reworded.
- **Search and routes are the client's.** The viewer already holds the
  names and roads of the tiles it draws. It finds the nearest best match
  for a typed name among place names and shops, builds a road graph
  around the two ends, and shows the way on the small map, as a line on
  the ground and as a distance and a time.

## Consequences

- A place in a tile is one per building. A building with several real
  businesses shows one.
- The floor of a shop is level at the door's height. On a slope the
  ground can stand above the floor at the back of the room.
- Rooms are bare apart from the counter and are lit only by the sky.
- People follow a road and turn round at its end. They have a daily
  routine and needs in `ow-agents`, but the server does not yet plan
  their day from them; that waits for traffic and the day cycle in stage
  3. They have no physics body, so a car passes through them.
- A shop buys back in `ow-economy`, but no panel offers it yet.
- A road graph joins a bridge to the road beneath it, since the data
  cannot tell them apart.
- Version 2 play clients and servers refuse version 3 by the number.

## Alternatives considered

- **A widget for menus in the interface port.** Lines of text chosen by
  number need nothing new from any interface adapter and work the same in
  a browser, on a desktop and headless. A richer menu can come later
  behind the same panel.
- **Routes on the server through the navigation port.** The server would
  need every road a route might use, far beyond what it loads to collide
  with. The client already has them.
- **Keeping real business names.** They are someone else's marks, they go
  out of date, and the Palisades is shown as it was before January 2025.
