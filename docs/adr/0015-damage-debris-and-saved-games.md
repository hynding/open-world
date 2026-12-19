# 0015: Damage, debris and saved games

Status: accepted, 2026-12-19.

## Context

Phase 5 lets the world be broken. Its gate asks that "damage survives a
tile unloading and reloading, and a save and load". The world is streamed
in tiles that are read-only and dropped when nobody is near, so damage
cannot live in the tiles, and there has been no saved game at all.

## Decision

- **One new core crate, `ow-destruction`** (`ow-math`, `ow-geo`,
  `ow-wire`, `ow-rules`), added to `ci/layers.txt` after `ow-wildlife`.
  It holds what things are made of (`Material`: density, the energy it
  takes to break a kilogram, how it gives way, how readily it burns), how
  much of a thing's strength a blow of some energy takes (`damage_from`),
  how a broken thing comes apart (`fracture`, `lengths`: seeded, so the
  same on every machine), what becomes of a loose piece (`Debris`: free,
  settled, cleared), and fire (`burn`, `catch_chance`). It has no clock
  and no random source of its own.
- **Damage is a record beside the tiles, not a change to them.** A thing
  is named by its tile and its place in the tile's list of its kind
  (`ObjectKey`), which is the same every time the tile is read. Its
  `Condition` (strength left, share burnt, whether burning, which wall
  sections are out) is kept in a `DamageBook` only while it is not as
  built. The book outlives the tile: when a tile is read again the
  server gives trunks only to the trees the book says still stand, and
  the client draws a stump for each that does not.
- **The book is sent whole.** It is a message of its own kind
  (`MessageKind::Damage`, told apart by the book's own leading bytes),
  sent in order and without loss to each player when they join and
  whenever it changes. The bytes are the same for the same damage
  whatever order it was done in.
- **Blows are counted by the server from what it already knows.** A car
  strikes a trunk when its box comes within reach of it, with the speed
  it had a tick before, so the count is the same on an adapter with
  collisions and on one without. A tree that is not brought down keeps
  the strength it has left; one that is comes down as lengths of trunk
  and a crown, which are ordinary bodies until they come to rest, then
  lie still, then are cleared away (`destruction.debris_seconds`,
  `destruction.most_pieces`). What breaking the tree took is taken from
  the car's speed.
- **A saved game holds the player and what has changed, nothing else**
  (`ow_session::SaveGame`, format `OWSV` version 1): the moment, the
  weather's seed, the world state, the player's place, facing, health,
  money and belongings, and the damage book. The ground, the buildings
  as built and the weather are made again from the tiles, the seed and
  the clock. The server keeps the save up to date as a resource of its
  world, once a second; `PlayConfig::load` starts a session from one.
- **Fire is a line in the same record.** A burning thing is one whose
  condition says so. Twice a second each burning tree in the tiles the
  session holds burns further, by its size and the rain, and may pass
  the fire from crown to crown, by the gap, the wind, the damp and the
  rain (`catch_chance`). Whether it passes is drawn from the session's
  seed, the step and the two trees, so the same session burns the same
  way every time. A tree that burns out is drawn as a black trunk and
  is no longer solid; rain as heavy as `fire.rain_stops_mm_h` puts fire
  out; anyone on foot within `fire.harm_within_m` of a burning thing
  loses health. A fire is started by a scenario's script
  (`light_fire(metres)`) or by a tool or a check leaving an `Ignite`
  request in the server's world. Nothing in free play starts one.
- **A vehicle is damaged by what stops it.** A car that loses speed
  harder than `destruction.crash_g` has crashed: it loses strength by
  the energy of the change (`crash`), everyone in it loses health beyond
  `destruction.crash_safe_m_s`, and bringing a tree down counts as the
  speed the tree took. Below `destruction.limp_below` the engine loses
  power, and with nothing left it does not go. The use key at a damaged
  car opens a panel: get in, or pay to have it mended
  (`destruction.repair_dollars_per_tonne`), which takes
  `destruction.repair_seconds` for a wreck while nobody drives it. The
  status message carries the car's damage (play messages version 5).
- **A wall gives way in sections.** A building's outline is divided
  into 32 sections counted round from its first corner
  (`ow_built::WALL_SECTIONS`), and a `Condition` has a bit for each. A
  car whose front reaches a wall strikes the section there with the
  energy of its speed toward the wall, so scraping along a wall does
  nothing. A low building with a pitched roof is taken to be timber and
  anything else masonry, since the tiles do not say: with the rules as
  shipped a car breaks a timber section at about 22 m/s and a masonry
  one at about 35 m/s. A section that gives way is drawn as a hole 3 m
  wide and 2.4 m high (`breach_of`, `buildings_mesh_as`), opening into
  the room if the building has one and into a dark hollow if not, and
  comes down as rubble outside it. The wall stays solid: the rubble is
  taken to block the gap, and the car is stopped and damaged as by any
  wall.
- **The save keeps the player's car** from version 2 on: where it
  stands, which way it faces and how much of its strength is left. A
  player who saved at the wheel wakes standing beside it. A version 1
  save still reads, and its car is parked afresh beside the player.
- **Rules**: `destruction.*` and `fire.*` are in force and are listed
  by `PlayServer::rules_in_force` with every other rule.

## Consequences

- Damage costs nothing for tiles nobody has touched and a few bytes for
  each thing that has been.
- The whole book is resent on every change. That is right for one
  player and a few hundred damaged things; with many players it should
  become a change per tile, sent to those near it (phase 6).
- A place in a tile's list means something only for one build of the
  tiles. A save does not yet say which tiles it was made on, so a save
  carried to rebuilt tiles could name the wrong tree.
- The client draws damage on the tiles the server collides with, the
  finest. A tree that is down is still drawn standing in the coarser
  tile seen from far away.
- Loose pieces are not saved: after a load a felled tree is a stump with
  nothing lying by it.
- A session carried on from a save is not recorded for replay.

## Not yet done

- Only trees and wall sections are broken, only trees burn, and only
  the player's car breaks them or is damaged. Street fittings neither
  break nor burn yet, buildings do not burn or fall down, and traffic,
  aircraft, boats and motorcycles take no damage; `Condition` and
  `ObjectKind` have room for fittings.
- A hole in a wall cannot be gone through, is the same size whatever
  struck it, is placed to the nearest thirty-second of the outline (so
  up to a few metres from the blow on a very large building), and
  cannot be mended. A building with every section gone still stands.
- Fire in a tile nobody is near waits until the tile is read again.
- Fire has no flames, smoke or sound of its own: a burning tree is
  drawn with a crown the colour of flame.
- Saving and loading are reached from the applications' options, not
  from a key or a menu in play.
