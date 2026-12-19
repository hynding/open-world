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
- **Rules**: `destruction.*` (enabled, strength_scale, energy_share,
  least_speed_m_s, debris_seconds, most_pieces, repair_seconds,
  repair_dollars_per_tonne) are in force now. `fire.*` is defined with
  the model and comes into force with fire in the next stage.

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

- Only trees take damage, and only from the player's car. Buildings,
  street fittings, vehicles themselves, fire spreading and repair come
  in the next stages; `Condition` and `ObjectKind` already have room for
  them.
- Saving and loading are reached from the applications' options, not
  from a key or a menu in play.
