# 0011: Physics and play

Status: accepted, 2026-12-19.

## Context

Phase 3 puts a player in the world: a person who walks, runs, jumps and
swims, a car to drive, loose things to kick, a small map, sounds, and
scenarios that teach the controls. Its gate asks that a player can go
anywhere in the region without falling through, and that the same headless
test passes on the null physics adapter and on a real one.

## Decision

- **Play is simulated on the server half.** The physics port is a server
  port, so the play session (`ow-runtime::play::PlayServer`) is a server
  module. A client sends what its player asks for (`PlayerInput`, magic
  `OWPI`) every frame over unreliable delivery; the server answers each
  player with their own `PlayerStatus` (`OWPS`) every tick, and everybody
  with the snapshot. The client draws, follows the entity the status names
  and plays sounds from the status. Single player is the same path over the
  loopback network, so multiplayer in phase 6 adds prediction, not a second
  design.
- **Five new core crates**, added to `ci/layers.txt` after `ow-sky`, each
  depending only on `ow-math` and, where named, the crates before it:
  - `ow-rules`: rule sets as lines of `name value` text, laid over one
    another, with a macro that turns a list of named numbers into a struct.
    A name nobody knows under a known prefix is an error, so a misspelt rule
    is reported, not ignored.
  - `ow-ocean`: sea level, tide and a sum of waves, and how much of a body
    is under water. The same maths will draw the surface and float things.
  - `ow-character` (uses `ow-rules`): a person moved as pure maths against
    a `Surroundings` trait (ground, water, a sweep for walls), and the
    camera rig that follows.
  - `ow-vehicles` (uses `ow-rules`): a car as pure maths. Given the body's
    motion and what each wheel touches it returns forces and where they act.
  - `ow-scenario` (uses `ow-rules`): scenarios as text, their steps and
    goals, and a runner that watches what the player does.
- **The person is kinematic and does not need a physics adapter.** The
  server answers `Surroundings` from the terrain tiles it holds, and adds
  ray and shape casts from the physics port when the adapter has collisions
  (roofs, decks, walls). On the null adapter the person still stands, walks
  and swims on the terrain data alone.
- **The car is one dynamic body in the physics port.** Wheels are rays, not
  bodies. Each tick the server reads the body's state, finds what each
  wheel touches (a ray cast, or the terrain data when the adapter has no
  collisions), asks `ow-vehicles` for forces and applies them at points on
  the body. The null adapter integrates forces, gravity, mass and inertia,
  so the same car drives on it.
- **The physics port grew** `apply_force_at_point`, `body_mass`,
  `cast_shape` and the capability `shape_casts`. The null adapter and the
  conformance checks grew with it: free fall, mass and inertia from
  colliders, force over mass, off-centre force, torque, and sweeps where
  the adapter has collisions.
- **Collision streams with the tiles.** The server keeps the finest terrain
  and built tile under each player and car and the eight around it, gives
  each to the physics port as one static triangle mesh, and drops it when
  nobody has been near for ten seconds. A player waits, held in place,
  until the ground under them has arrived.
- **Local frames for the maths, Earth-centred for the port.** Character and
  car maths run in a frame rebuilt each tick where they stand (X east, Y
  up, Z south). Bodies in the physics port are in Earth-centred metres,
  gravity is pointed at the Earth's centre, and the port's origin follows
  the players.
- **The interface port takes pictures.** `Widget::Image` carries a small
  RGBA picture with a revision number; the small map is drawn into one on
  the client a few times a second.
- **Sounds are made, not shipped.** Footsteps, landings, splashes, the
  engine and the surf are synthesised as WAV bytes at start and handed to
  the audio port. Recorded sounds replace them when the asset pipeline has
  some.
- **The streamer gives way when memory is short.** When the tiles in use
  for a view do not fit the tier's budget, the streamer raises the error it
  accepts step by step until they do, and lowers it again when there is
  room. A view is settled only once it has stopped squeezing.
- **Water is drawn by the terrain layer.** A terrain tile with ground
  below sea level gets a second, flat, see-through mesh at the sea's level
  (`ow_terrain::build_water_mesh`), reaching a little under the shore so
  the rising ground draws the water's edge. All tiles share one water
  material. The surface does not move yet, so free play uses a calm sea;
  waves drawn and felt alike belong to the water work in the terrain plan.
- **One check for every physics adapter.** `ow_runtime::play::check_play`
  runs a scripted session on a made-up coast: stand, walk, get in, drive,
  steer, stop, get out, run into the sea, swim and come back, failing if
  anything goes under the ground. The runtime's tests call it on the null
  adapter and an adapter crate calls it on its own.

## Consequences

- Play costs nothing when it is off: without a `PlayServer` no status is
  sent, and the viewer is the fly camera it was.
- Without collisions a person walks through buildings and a car through
  everything but the ground. That is the null adapter's nature; the real
  adapter is what the gate shows.
- The person cannot yet be pushed by moving bodies, and has no body of
  their own in the null adapter. Vehicles hitting people belongs to the
  conflict work in phase 5.
- Swimming needs ground below sea level. A tileset whose sea is flat at
  zero gives nowhere to swim; the Earth pipeline has to write a sea floor.
- A client's view of its own player lags by one tick plus the network.
  Prediction comes with multiplayer.
