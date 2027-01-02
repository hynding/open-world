# Open World Earth: realistic and customisable physics and events
_Mirrored from the plan document at https://claude.ai/artifact/KY7PBzL84YJ7FFVa2HLky8 on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The simulation uses real units and real-world values by default, and every value and rule sits in an editable rule set. Realism is the starting point and nothing is fixed in code. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Layers of customisation

A change is made at the lowest layer that can express it.

| Layer | What it changes | Example | Needs code |
| --- | --- | --- | --- |
| 1. World rule set | Global constants and scales | Gravity, air and water density, time speed, damage scale | No |
| 2. Materials and objects | Properties of each material and object type | Friction, bounce, density, strength, how easily it burns | No |
| 3. System tuning | Presets for one system | Realistic or arcade car handling, wingsuit glide, jetpack fuel | No |
| 4. Event rules | When events start and what they do | Chance of rain, a fire starting, traffic density by hour | No |
| 5. Scripts | New behaviour | A custom mission, a new kind of event, a new item effect | Script only |
| 6. Adapters | The library that does the work | A different physics library | Rust crate |

Rule sets are data files that load while the game runs. Two ship as presets, Realistic and Arcade, and players or server owners can save their own. In multiplayer the server’s rule set applies to everyone.

## Physical systems

| System | Realistic default | Core crate | Phase |
| --- | --- | --- | --- |
| Rigid bodies and joints | Real masses, friction and gravity at 9.81 m/s² | Physics port | 3 |
| Ropes and tethers | Length, stiffness and breaking strength | Physics port | 4 |
| Water | Buoyancy from displaced volume, drag, waves and tides from one shared ocean model | `ow-ocean` | 3 |
| Air | Drag and lift with sea-level air density, wind and gusts from the weather | `ow-weather` | 4 |
| Weather effects | Rain wets roads and lowers grip, wind moves smoke, fog cuts visibility | `ow-weather` | 4 |
| Sun and moon | Positions computed from date, time and location | `ow-time` | 1 |
| Destruction | Objects break by material strength and impact energy | `ow-destruction` | 5 |
| Fire | Spread by fuel, wind, slope and moisture | `ow-destruction` | 5 |
| Ground movement | Earthquakes as an optional event | `ow-scenario` | 7 |

The ocean model is shared so the surface that is drawn is the surface that boats and swimmers float on. Fire spread follows the approach of established wildfire models, which matters for the Pacific Palisades fire scenario.

## Events

An event is a trigger, a set of conditions and a list of effects, all written as data.

- **Sources.** Events come from the simulation itself, such as a crash; from schedules, such as rush hour; from scripts; and from optional live feeds, such as real weather.
- **Chains.** One event can cause others. A crash can bring an ambulance, block a lane and slow traffic.
- **People react.** Nearby people perceive events and respond according to their own rules.
- **Recorded.** Every event goes on a log. The log drives replays, saved games and scenario tests.
- **Editable.** Chance, timing, size and consequences of each event type are in the rule set.

## Keeping it trustworthy

- **Fixed time step and seeded randomness.** The same inputs give the same results, which replays and multiplayer both need.
- **Known-answer tests.** QA runs headless scenes with results that can be calculated by hand: fall time from a height, terminal velocity, braking distance, float height, glide distance. Each physics adapter must pass them under the Realistic rule set.
- **Limits on rule sets.** Each value has a valid range, so an extreme setting cannot crash the simulation.

## Decisions

- **Rule sets in single player.** Players can edit any value freely, within its valid range, and save their own rule sets.
- **Live weather.** Off by default. The default is the seeded climate model, which is repeatable and works offline. Live weather is an opt-in adapter.
- **Structural destruction.** Phase 5 covers props, small structures and houses by section. Collapse of large buildings by floor or section follows in phase 7.
