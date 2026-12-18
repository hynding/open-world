# Open World Earth: Scenarios and missions
_Mirrored from the plan document at https://claude.ai/artifact/8hAxp78NXVGDAZeHvPajPj on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

This plan covers the project goal of “simulated and scripted scenarios”. A scenario is a package that tells the simulator what world to start from, who and what is in it, what rules apply, and what should happen. Free play, missions, tutorials and headless experiments are all scenarios, so one system serves play, testing and research. Part of the plan set indexed in [Architecture and roadmap](architecture-and-roadmap.md).

## Scenario types

| Type | What it is | First phase |
| --- | --- | --- |
| Free play | The open world with ambient life and events, no objectives | 3 |
| Tutorial | Short guided scenarios that teach one control mode each (walk, drive, swim, fly, grapple) | 3 |
| Challenge | A timed or scored task: race, wingsuit course, delivery run, stunt jump, and from phase 5 activity scores such as surfing | 4 |
| Scripted mission | Staged objectives with a cast, dialogue and branching outcomes | 4 |
| Simulation experiment | A headless run with fixed seed and rules that records measurements, for example fire spread under a wind setting or traffic flow after a road closure | 4 |
| What-if event | A rare event started on purpose: earthquake, storm surge, wildfire, power cut | 5 |
| Historical scenario | A dated cell state and event timeline, for example Pacific Palisades before, during and after the January 2025 fire | 5, opt-in |
| Shared scenario | Any of the above run for several players, with co-operative or competitive scoring | 6 |

The Palisades fire scenario is built only when Steve explicitly asks for it. It depicts a real disaster that destroyed real homes, so it is opt-in, carries a content notice, shows no real people and no named private homes, and is never part of the default free play.

## What a scenario contains

- **Manifest**: id, title, version, author, required packages, supported player counts, content notices, licence.
- **World selection**: region, cell-state set (for example pre-fire), date and time of day, weather preset or weather timeline, season.
- **Rule set**: the physics and event rule set to apply, with overrides (gravity, damage, fuel, event frequencies). See [Realistic and customisable physics and events](physics-and-events.md).
- **Cast and props**: characters, vehicles and objects placed by coordinates or by rule (“nearest car park to the pier”), each with a stable name so scripts can refer to them.
- **Stages and objectives**: an ordered or branching graph of stages. Each stage has objectives, success and failure conditions, and optional time limits.
- **Triggers**: conditions that fire actions. Conditions cover volumes entered or left, time, entity state, event bus messages, player input intents and counters. Actions cover spawning, despawning, giving orders to characters, changing weather, starting events, showing interface messages, playing audio, moving to another stage and awarding scores.
- **Scripts**: optional script modules for logic that triggers cannot express, run through the scripting port (Rhai adapter first) inside a sandbox with time and memory limits.
- **Recording settings**: which measurements to record and whether to keep a replay.

Scenario definitions are data files in a package. The core (`ow-scenario` in open-world) defines the scenario model, the stage machine, the trigger evaluator and the measurement recorder using only the Rust standard library. Parsing the files, running scripts and drawing the interface are done through ports with adapters in open-world-earth.

## Mission building blocks

Missions are assembled from reusable patterns so that authors do not script common shapes from scratch.

- Go to a place, reach it within a time, or reach it unseen.
- Collect, deliver or return an object or vehicle, with a condition on its damage.
- Escort, follow, tail or lose a character or vehicle.
- Rescue: reach a swimmer, hiker or trapped person and bring them to safety (lifeguard, helicopter and boat variants).
- Race and time trial on foot, by bike, car, boat, aircraft or wingsuit, with checkpoints and ghost replays.
- Survey: photograph or scan listed targets from the ground or the air.
- Build or repair using the assembly system (from phase 5).
- Defend, clear or evade, using the conflict system with the default teen-level limits (from phase 5).
- Emergency response: firefighting, evacuation routing, traffic control and first aid during an event.
- Stunts: jumps, grapple chains, base jumps, landing accuracy.

Each pattern exposes parameters (targets, limits, rewards) and emits standard events so that scoring, interface prompts and achievements work without extra code.

## Running scenarios

- **Start and stop**: a scenario can start from the menu, from a place in the world (a marker or a character offering it), from the world viewer or from the command line. Leaving restores the free play state that was saved on entry.
- **Checkpoints**: stage boundaries are checkpoints. Failure offers retry from the last checkpoint or exit.
- **Determinism**: a scenario with a fixed seed, fixed rule set and recorded inputs replays the same way on the same build. This is the basis for replays and for automated tests. Cross-platform bit-exact results are not promised; tolerances are stated per measurement.
- **Headless runs**: the server app runs scenarios with no renderer, faster than real time, in batches with parameter sweeps. Results are written as tables for analysis.
- **Multiplayer**: the server owns scenario state. Objectives may be shared, per player or per team. Late joiners receive the current stage.

## Authoring

- Phase 3: scenarios written by hand as data files, with a validator that reports missing entities, unreachable stages and unknown triggers.
- Phase 4: an in-app scenario editor for placing cast and props, drawing trigger volumes, wiring stages and test-playing from any stage.
- Phase 5: a recorder that turns a free play session into a scenario starting point, and a timeline editor for weather and events.
- Phase 7: scenario sharing as package files, with the same signing and sandbox rules as other packages. See [Tools, modding and extensibility](tools-modding-and-extensibility.md).

## Scenarios as tests

From phase 3, when the scenario runner arrives, every phase gate is expressed as scenarios that run without a person. Earlier gates use plain automated tests. Examples: “drive the sedan along Ocean Avenue for five minutes with no frame over the budget”, “walk from the pier to the Promenade with no cell loaded late”, “start a brush fire in a 30 km/h wind and compare the burnt area with the reference range”. QA keeps these in the repository and continuous integration runs the short ones on every change and the long ones nightly.

## First scenario set

| Phase | Scenarios |
| --- | --- |
| 3 | Free play; five control tutorials; gate tests for walking, driving and swimming |
| 4 | Six challenges (pier to Palisades drive, coast cycle, open water swim, wingsuit course from the mountains, helicopter landing, boat slalom); three short missions (lifeguard rescue, lost dog, delivery run); two experiments (traffic after a closure, crowd flow on the pier) |
| 5 | What-if events (moderate earthquake, storm surge, brush fire, power cut); repair and firefighting missions; conflict missions at the default limits; activity challenges such as surf score |
| 6 | Shared versions of the races and rescues; one co-operative emergency response for up to eight players |
| 7 | Scenario sharing, community scenarios, and scenarios in each newly built region |

## Edge cases

- A required entity is destroyed or lost: the stage states whether that fails the mission, respawns the entity or moves on.
- The player leaves the scenario area: a warning, then pause or failure as the scenario defines.
- A scenario needs a package that is missing or a newer version: it is listed as unavailable with the reason, and never half-loads.
- A script overruns its time or memory limit: the script is stopped, the scenario ends cleanly and the error is logged with the script name.
- A trigger loop fires without end: a per-tick action limit stops it and reports the loop.
- The game is saved mid-scenario: stage, counters, cast state and script state are saved; scripts must keep state only in the scenario store so that this works.
- A player disconnects in a shared scenario: their objectives are reassigned or paused according to the scenario’s rule.

## Decisions

- One scenario system serves play, tutorials, tests and experiments.
- Triggers and patterns first, scripts only where needed, so most scenarios need no code.
- The Palisades fire historical scenario is opt-in and built only on Steve’s explicit request.
- Real people and named private homes never appear in any scenario.
- Mission content in the first release is light and varied (rescues, races, deliveries, emergencies) with conflict missions from phase 5 at the default limits.
