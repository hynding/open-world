# 0014: Weather, traffic, wildlife, scripts and replays

Status: accepted, 2026-12-19.

## Context

The third stage of phase 4 makes the world carry on by itself: a clock,
weather, cars on the roads and animals in the air and the sea. It also
lets a scenario carry logic of its own, and lets a session be recorded
and run again. The phase gate asks that "a simulated 24-hour day runs
with weather changes and traffic, and a scripted scenario replays
identically on the headless server".

## Decision

- **Three new core crates**, added to `ci/layers.txt` after `ow-agents`,
  in this order:
  - `ow-weather` (`ow-math`, `ow-sky`, `ow-rules`): a region's climate as
    a table of monthly averages, and the weather of any moment made from
    that table, a seed and the clock.
  - `ow-traffic` (`ow-rules`): how many cars the hour puts on a road, how
    fast each kind of road is driven in the weather, and a driver who
    follows what is ahead by the Intelligent Driver Model.
  - `ow-wildlife` (`ow-math`, `ow-rules`): species with a habitat, hours
    and weather they keep to, and a flock or pod that moves together by
    the three boid rules around a point that wanders.
- **Weather is a pure function of the seed and the clock.** Each local
  day gets a plan of a few spans drawn with a generator seeded by the
  day's number, and a moment's weather is its span eased in from the one
  before. Nothing is carried from tick to tick, so skipping time, a
  replay and every player in a shared world see the same sky, and the
  wetness of the ground is found by asking about the hours before.
  Rain comes in spells of three days so that storms cluster while each
  month's number of rainy days and total rain still average to the
  table's.
- **The server keeps the clock and tells it.** `PlayConfig` starts at a
  `WorldTime`; rules under `time.` set how fast it runs or hold an hour.
  Play messages are version 4: a status carries the world's time and the
  weather where the player is. The viewer's sun, sky, haze and exposure
  follow what the server says.
- **Weather reaches the rest through one sample.** The server reads the
  weather once a tick. Flight takes the wind at the flyer's height, cars
  lose grip on wet roads (`Car::surface_grip`), fewer people come out in
  rain and great heat, drivers slow for rain and fog, and birds sit out
  storms. A parked aeroplane is not moved by the wind.
- **Traffic and wildlife are local.** Lanes are made from the roads of
  the built tiles around the players, and cells a few hundred metres
  across each have one spot for a flock or a pod. Cars and animals are
  put out near the players and taken away far from them; which are out
  follows from numbers drawn once from the tile or the cell, so the same
  street is as busy each time it is visited at the same hour. Cars in
  traffic are kinematic bodies: a player's car hits them and a walker
  cannot pass through them.
- **A scenario may carry a script.** The text between `script` and
  `end script` is handed to the scripting adapter. The server calls
  `start`, `tick(seconds)`, `step_done(number)` and `finished` when the
  script defines them, and a `step script NAME | TEXT` step is done when
  `NAME()` returns true. The script reaches the world only through the
  host functions listed in `ow_runtime::play::HOST_FUNCTIONS`, each call
  has an operation budget, and a failure is logged once and otherwise
  ignored. `ow-scenario` only carries the text; it does not depend on
  the scripting port.
- **A recording is the start and the controls.** `Recording` (format
  `OWRP`, version 1) holds how a session started, the players present on
  every tick with their controls, and a 64-bit digest of the world every
  60 ticks. A server made with `PlayServer::replaying` takes its players
  and controls from the recording, takes the same digests and keeps a
  `ReplayOutcome` as a resource of its world. The digest covers the
  clock, the weather, every player, vehicle, person, car in traffic and
  animal, bit for bit.
- **Ports gain `settle`.** `StoragePort::settle` and
  `GeodataPort::settle` wait until every request made so far has its
  answer ready. A session that is recorded or replayed calls it each
  tick (`PlayConfig::lockstep`), so a tile arrives on the same tick every
  time whatever the disk does. Both have a default that does nothing,
  which is right for a source that answers at once; a source in a
  browser cannot wait, so a session there cannot be replayed exactly.
  The tile store sorts settled answers by request so that the order
  bodies are made in does not depend on which read finished first.
- **Every rule can be listed.** `PlayServer::rules_in_force` gives every
  rule the session reads with its value; written out it is a rule file
  that can be edited and given back.

## Consequences

- A replay is exact only on the same build and the same physics adapter.
  Rapier makes no promise across processors without its cross-platform
  mode, which is not turned on.
- The coast is not yet known to the server, so the weather is the
  shore's everywhere, corrected only for height. `Site::coast_m` is
  there for when it is.
- Weather is one sample for the whole session, taken where the first
  player is. Fronts that cross the map need a field, not a sample.
- Rain is told and felt but not drawn; the sea stays flat whatever the
  wind; clouds are a greyer sky and not shapes. These are owed to the
  renderer.
- Cars in traffic do not overtake, signal, park or obey lights; at the
  end of a lane each takes a road that leads on, chosen by its own
  number. They stop for people and vehicles in their lane.
- Cars do not give way where roads cross: two on crossing roads can pass
  through each other. On the real streets of Santa Monica a day's
  traffic came within half a metre, middle to middle.
- Shopkeepers stand at their counters through the night, though a closed
  shop sells nothing.
- Animals have no bodies and nothing collides with them.
- The generated dialogue port answers when it likes, so a session that
  uses it is not replayed exactly; it is off unless an adapter is given.

## Added with the first adapter that runs scripts

- `ow_conformance::check_script_runs` takes `ScriptSamples`: five small
  functions and a broken script written in the adapter's own language.
  It checks that every kind of value passes to the host and back
  unchanged, that the host is called once for each call made, that an
  error from the host or the script stops the call, that an endless
  script runs out of budget and leaves the adapter working, and that an
  unloaded script is gone. The port itself did not change: an adapter
  learns the host's function names from the calls, not from a list.
- `play::check::observe_day` lets a day pass on any set of server
  adapters and returns what each hour held, expecting nothing. An
  application with real map tiles uses it to show a day on real streets;
  `check_day` stays the check with expectations, in the made-up town.
- The count of people out on the street in both leaves out shopkeepers.

## Sources

- Treiber, Hennecke and Helbing, "Congested traffic states in empirical
  observations and microscopic simulations", Physical Review E 62 (2000):
  the driver model.
- Reynolds, "Flocks, herds and schools: a distributed behavioral model",
  SIGGRAPH 1987: the flocking rules.
- The climate table is rounded from the published monthly normals for
  Santa Monica Pier and Los Angeles International Airport, written from
  general knowledge and not checked against the source tables; the
  chances of low cloud, Santa Ana winds and heat waves are estimates.
