# Open World Earth: feature catalogue
_Mirrored from the plan document at https://claude.ai/artifact/YRP3WR9xgYvjcHEJFvUBjZ on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The world is planned as 169 features in 16 areas. Each has an identifier, its sub-features, the roadmap phase where it first works, and a plan document that describes it in depth. This catalogue is the checklist the Planner agent turns into tasks, and it is one part of the [architecture and roadmap](architecture-and-roadmap.md).

Phases run from 0, foundations, to 7, scale out. The first playable slice is the end of phase 3.

## World foundation

Detailed in the [architecture and roadmap](architecture-and-roadmap.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| WLD-01 | Round-Earth coordinates | Ellipsoid maths, 64-bit positions, floating origin, local flat frames | 1 |
| WLD-02 | Cell streaming | Quadtree cells, prioritised and cancellable loading, eviction | 1 |
| WLD-03 | Detail chain | Five distance bands, pixel-error selection, baked far meshes | 2 |
| WLD-04 | Hardware probe and tiers | Device report, tier choice, running governor, player override | 1 |
| WLD-05 | Caching | Disk and browser caches, offline play in visited areas | 1 |
| WLD-06 | Cell states | Named versions of a cell, swapped by scenarios | 2 |
| WLD-07 | Earth data pipeline | Source download, reprojection, tile building, licence manifest | 1 |
| WLD-08 | Regions | Region definition files, second region from configuration | 7 |

## Terrain and water

Detailed in [terrain, ground and water](terrain-ground-and-water.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| TER-01 | Height surface | Streamed height tiles, seamless level blending | 1 |
| TER-02 | Ground materials | Sand, soil, rock, grass, asphalt and more, each with physical properties | 2 |
| TER-03 | Cliffs and overhangs | Rock meshes over the height surface | 2 |
| TER-04 | Tunnels and caves | Openings in the surface with modelled interiors | 2 |
| TER-05 | Beaches | Wet and dry sand, tide line, dunes | 2 |
| TER-06 | Surface marks | Footprints, tyre tracks, skid and scorch marks | 4 |
| TER-07 | Deformation | Craters, ruts, piles, limited digging | 5 |
| TER-08 | Slope failure | Landslides and mudflows | 5 |
| TER-09 | Ocean waves | Wind-driven spectrum, swell, whitecaps | 2 |
| TER-10 | Shoreline and surf | Shoaling, breaking, run-up, foam, rideable waves | 2, surfing 5 |
| TER-11 | Tides and currents | Tide height by date, longshore and rip currents | 3 |
| TER-12 | Underwater | Light and visibility with depth, kelp, reefs, sea floor | 4 |
| TER-13 | Inland water | Pools, fountains, reservoirs, creeks, storm drains | 4 |
| TER-14 | Rain on the ground | Wetness, puddles, runoff, flooding | 4, flooding 5 |
| TER-15 | Water as a tool | Hydrants, hoses, sprinklers, aerial drops | 5 |

## Sky, weather and time

Detailed in [weather, sky, climate and time](weather-sky-climate-and-time.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| SKY-01 | Clock and calendar | Date, time zones, daylight saving, speed, pause, skip | 1 |
| SKY-02 | Sun, moon and stars | True positions, phases, star catalogue, light pollution | 1 |
| SKY-03 | Atmosphere | Sky colour, haze, sunsets, view from space | 1 |
| SKY-04 | Clouds | Volumetric layers by type, cloud shadows | 2 |
| SKY-05 | Weather states | Ten states including marine layer and Santa Ana wind, with fronts | 4 |
| SKY-06 | Wind | Wind field with gusts, shaped by terrain and buildings | 4 |
| SKY-07 | Rain and lightning | Rain, splashes, strikes, delayed thunder | 4 |
| SKY-08 | Temperature and humidity | Daily and seasonal cycles, coast and canyon differences | 4 |
| SKY-09 | Seasons | Day length, plant cycles, visitor numbers, sea temperature | 4 |
| SKY-10 | Smoke and air quality | Plumes on the wind, haze, ash | 5 |
| SKY-11 | Forecast and live weather | In-world forecast, optional real conditions | 4 |

## Plants and animals

Detailed in [plants, animals and ecosystems](plants-animals-and-ecosystems.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| LIF-01 | Habitats | Nine habitat types mapped from land data | 2 |
| LIF-02 | Plant placement | Street trees from records, natural plants by habitat rules | 2 |
| LIF-03 | Plant cycles | Wind sway, seasons, growth, regrowth | 4 |
| LIF-04 | Plant interaction | Pushing through, climbing, picking, felling, burning, breaking | 4 |
| LIF-05 | Wild mammals | Coyote, deer, bobcat, mountain lion, raccoon and others | 4 |
| LIF-06 | Birds | Land, shore and sea birds; flocking, perching, soaring, diving | 4 |
| LIF-07 | Marine life | Dolphins, sea lions, whales, fish schools, sharks, rays, shore life | 4 |
| LIF-08 | Reptiles and insects | Lizards, snakes, frogs, butterflies, bees, night insects | 4 |
| LIF-09 | Pets and horses | Owned animals, walking, riding | 4 |
| LIF-10 | Animal behaviour | Needs, daily rhythm, senses, reactions, player interaction | 4 |
| LIF-11 | Populations | Numbers per habitat, food web, limits | 4 |
| LIF-12 | Migration and recovery | Seasonal arrivals, flight from fire and flood, regrowth | 4 |

## People

Detailed in [people, behaviour and society](people-behaviour-and-society.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| PPL-01 | Population | Generated from census figures, visitors by season | 4 |
| PPL-02 | Identity | Name, combined appearance parts, voice, home, work, vehicle, traits | 4 |
| PPL-03 | Schedules | Daily and weekly routines | 4 |
| PPL-04 | Needs and goals | Six needs, goal scoring, action planning | 4 |
| PPL-05 | Senses and memory | Sight, hearing, attention, remembering and telling others | 4 |
| PPL-06 | Walking and crowds | Paths, crossings, queues, avoidance, groups | 3 |
| PPL-07 | Conversation | Greetings, trade, requests, arguments; scripted, then open | 4 |
| PPL-08 | Reactions | Curiosity, fear, anger, help; flee, film, call, intervene | 4 |
| PPL-09 | Occupations | Working roles that perform their jobs | 4 |
| PPL-10 | Emergency services | Calls, dispatch, travel, procedures | 4 |
| PPL-11 | Rules and consequences | Laws, enforcement, penalties, all configurable | 4 |
| PPL-12 | Reputation and relationships | Memory of the player, friends, rivals, employers | 5 |

## Structures

Detailed in [structures and the built environment](structures-and-the-built-environment.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| STR-01 | Building generation | Twelve classes from footprint, height and use | 2 |
| STR-02 | Architectural styles | Six local styles as kits and rules | 2 |
| STR-03 | Interiors | Far-view rooms, enterable rooms from templates | 2, enterable 4 |
| STR-04 | Working building parts | Doors, windows, lifts, escalators, lights, taps, alarms | 4 |
| STR-05 | Landmarks | Hand-built models of defining places | 2 |
| STR-06 | Roads and junctions | Lanes, markings, signals, crossings, lane graph | 2 |
| STR-07 | Paths, signs and parking | Sidewalks, bike lanes, trails, signs, meters, lots | 2 |
| STR-08 | Bridges, tunnels and freeways | Stacked roads, ramps, barriers, the pier | 2 |
| STR-09 | Transit | Bus routes and stops, rail line and station, bike share | 4 |
| STR-10 | Utilities | Eight networks that can be cut and repaired | 5 |
| STR-11 | Street furniture | Benches, lights, shelters, courts, towers and more | 2 |
| STR-12 | Building states | Before fire, burning, burnt, cleared, rebuilt, under construction | 5 |
| STR-13 | Building by hand | Floors, walls and ramps of lumber that hold one another, break and are saved | 7 |
| STR-14 | Sandcastles | Built a bucket at a time on the beach, trodden down by feet and cars, taken by the tide | 7 |

## Objects and deconstruction

Detailed in the [3D model library](model-library.md) and [assemblies, moving parts and deconstruction](assemblies-moving-parts-and-deconstruction.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| OBJ-01 | Model library | About 800 models by phase 3 and 3,460 by phase 7, in twelve categories | 2 onward |
| OBJ-02 | Model definition | Detail levels, collision, materials, parts, sockets, affordances, states | 0 |
| OBJ-03 | Model pipeline | Import, validate, simplify, collide, fracture, compress | 0 |
| OBJ-04 | Connections and moving parts | Ten connection types from hinge to motor | 3 |
| OBJ-05 | Working systems | Power, fluid, control and drive inside objects | 4 |
| OBJ-06 | Disassembly | Releasing connections with tools, refitting | 4 |
| OBJ-07 | Connection failure | Parts torn off by force or heat | 5 |
| OBJ-08 | Material failure | Shatter, crack, bend, splinter, tear, snap, crumble | 5 |
| OBJ-09 | Structural collapse | Support graph, load transfer, collapse by section | 5, large buildings 7 |
| OBJ-10 | Debris life cycle | Settle, merge, clear, with caps per tier | 5 |
| OBJ-11 | Fire | Ignition, spread, burning out, weakening structure | 5 |
| OBJ-12 | Repair and building | Refitting parts, repairing damage, placing objects | 5 |

## Player character

Detailed in [player character and traversal](player-character-and-traversal.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| CHR-01 | On foot | Walk, run, sprint, crouch, jump, vault | 3 |
| CHR-02 | Climbing | Ledges, ladders, trees, fences | 3 |
| CHR-03 | Swimming | Surface strokes, treading, entering and leaving water | 3 |
| CHR-04 | Diving | Free movement underwater, scuba, air and depth | 4 |
| CHR-05 | Freefall and parachute | Skydive, steer, canopy, landing | 4 |
| CHR-06 | Wingsuit | Glide, dive, pull up, terrain skimming | 4 |
| CHR-07 | Jetpack | Take off, hover, fly, fuel | 4 |
| CHR-08 | Grappling hook | Pull, swing, reel, tether objects | 4 |
| CHR-09 | Ragdoll and recovery | Knock-down by physics, getting up | 5 |
| CHR-10 | Stats | Health, stamina, air, temperature | 3 |
| CHR-11 | Appearance | Body, face, hair, clothing, worn gear | 4 |
| CHR-12 | Cameras | First person, third person, cinematic | 3 |

## Vehicles

Detailed in [vehicles](vehicles.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| VEH-01 | Cars and trucks | Suspension, tyres, engine, gearbox | 3 |
| VEH-02 | Two-wheelers | Motorcycles, bicycles, scooters, lean and balance | 4 |
| VEH-03 | Boats | Buoyancy, drag, thrust, sail | 4 |
| VEH-04 | Helicopters | Rotor model, ground effect | 4 |
| VEH-05 | Planes | Lift and drag per surface, stall, seaplanes | 4 |
| VEH-06 | Submersibles | Ballast and thrusters | 5 |
| VEH-07 | Rail | Track following, stations | 7 |
| VEH-08 | Seats and entry | Entry points, seat roles, bailing out, standing on vehicles | 3 |
| VEH-09 | Damage and fuel | Part health, handling effects, fuel and charging | 5 |
| VEH-10 | Traffic | AI drivers and pilots using the same controls, lane rules, parking | 4 |
| VEH-11 | Customisation | Paint, wheels, parts, performance tuning | 4 |

## Interaction and economy

Detailed in [interaction, equipment, people and shops](interaction-equipment-people-and-shops.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| INT-01 | Affordances | Actions each object offers, prompts, shared with AI | 3 |
| INT-02 | Carrying and props | Pick up, carry, throw, stack, attach | 3 |
| INT-03 | Inventory and equipment | Items, slots, worn gear, weight | 4 |
| INT-04 | Tools | Items that release connections, cut, lift, light, record | 4 |
| INT-05 | Shops and services | Browse, buy, sell, repair, refuel | 4 |
| INT-06 | Economy | Money, prices, stock, wages, jobs | 4 |
| INT-07 | Activities | Sports, beach and pier activities, races | 5 |
| INT-08 | In-world phone | Map, messages, camera, weather, services | 4 |
| INT-09 | Property | Homes, garages, owned vehicles, storage | 5 |
| INT-10 | Conflict | Hand to hand, tools as weapons, ranged equipment, cover, injury and recovery, limits set by rule set | 5 |

## Events

Detailed in [events and world patterns](events-and-world-patterns.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| EVT-01 | Patterns | Daily, tidal, weekly, seasonal, yearly, long-term rhythms | 4 |
| EVT-02 | Event system | Trigger, conditions, cast, stages, effects, response, aftermath | 4 |
| EVT-03 | Traffic events | Collisions, breakdowns, closures, pursuits | 4 |
| EVT-04 | Emergencies | Fires, medical calls, ocean and cliff rescues | 4 |
| EVT-05 | Weather events | Storms, floods, fog, heat, wind | 4 |
| EVT-06 | Wildfire | Ignition, spread, evacuation, containment, burn scar | 5 |
| EVT-07 | Ground events | Earthquakes, landslides, tsunami advisories | 7 |
| EVT-08 | Infrastructure failures | Power, water, signals, gas, telecoms | 5 |
| EVT-09 | Social events | Markets, concerts, races, film shoots, performers | 4 |
| EVT-10 | Nature events | Whale and dolphin sightings, grunion runs, glowing tides | 4 |
| EVT-11 | Director | Pacing near players, abstract resolution far away, caps | 4 |
| EVT-12 | Scenarios and replays | Scenario runner with stages and triggers, tutorials, missions, headless experiments, saved event sets and world states, event log playback | 3 runner, 4 missions and replays |

## World viewer

Detailed in [world viewer from globe to street](world-viewer.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| VWR-01 | Globe | Orbit, tilt, zoom from space to ground | 1 |
| VWR-02 | Map mode | Satellite, street and terrain layers | 2 |
| VWR-03 | Labels and symbols | Names and icons by zoom | 2 |
| VWR-04 | Minimap | Live map in the play view | 3 |
| VWR-05 | Search | Places and addresses | 4 |
| VWR-06 | Routes | Walking, driving and flying directions | 4 |
| VWR-07 | Markers and measuring | Pins, distance, height | 4 |
| VWR-08 | Time and state controls | Time of day, season, weather, world state | 4 |
| VWR-09 | Enter the world | Start playing at a chosen point | 3 |

## Physics and rules

Detailed in [realistic and customisable physics and events](physics-and-events.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| PHY-01 | Rule sets | Six layers, presets, live editing, valid ranges | 3 |
| PHY-02 | Rigid bodies and joints | Real masses, friction, the connection types | 3 |
| PHY-03 | Ropes, cloth and soft parts | Tethers, flags, canopies, cables | 4 |
| PHY-04 | Buoyancy and water forces | Displaced volume, drag, currents | 3 |
| PHY-05 | Aerodynamics | Lift, drag, wind, turbulence | 4 |
| PHY-06 | Repeatable simulation | Fixed step, seeded randomness | 0 |
| PHY-07 | Known-answer tests | Hand-calculable checks for each adapter | 3 |

## Controls, interface and sound

Detailed in [controls, interface and accessibility](controls-interface-and-accessibility.md) and [audio](audio.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| UIX-01 | Intents and devices | Keyboard, mouse, gamepad, touch, wheels, flight sticks | 3 |
| UIX-02 | Remapping and assists | Per mode and device, profiles, driving and flight help | 3 |
| UIX-03 | Play display | Minimap, compass, stats, prompts, notifications | 3 |
| UIX-04 | Menus | Inventory, map, shops, conversation, appearance, settings | 4 |
| UIX-05 | Photo mode and replay | Free camera, lens, event log replay | 4 |
| UIX-06 | Accessibility | Motor, vision, hearing, cognitive and comfort options | 3 onward |
| UIX-07 | Language and units | Translations, metric and imperial, right-to-left layout | 4 |
| UIX-08 | Positioned sound and ambience | Direction, distance, layers by place and time | 3 |
| UIX-09 | Physical and vehicle sound | Material pairs, engines, tyres, water | 3 |
| UIX-10 | Voices and music | Lines, reactions, crowd murmur, in-world music | 4 |

## Multiplayer and persistence

Detailed in [multiplayer, saves and persistence](multiplayer-saves-and-persistence.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| NET-01 | Authority and prediction | Server decides, client predicts and corrects, smoothing | 6 |
| NET-02 | Interest management | Per-client relevance by cell, priorities, data budget | 6 |
| NET-03 | Sessions and communication | Join, reconnect, invitations, text and voice | 6 |
| NET-04 | Fair play and administration | Server validation, roles, bans, console | 6 |
| NET-05 | World persistence | Per-cell differences, persistent individuals, reset rules | 5 |
| NET-06 | Saves | Slots, autosave, safe writes, versioning and migration | 5 |
| NET-07 | Large shared world | Several servers per map, player hand-over | 7 |

## Platform, performance and tools

Detailed in [rendering and performance engineering](rendering-and-performance.md) and [tools, modding and extensibility](tools-modding-and-extensibility.md).

| ID | Feature | Sub-features | Phase |
| --- | --- | --- | --- |
| PLT-01 | Quality tiers and budgets | Five tiers, frame and memory budgets per system | 0 |
| PLT-02 | Scene rendering | Culling and drawing on the graphics card, dense geometry, occlusion | 2 |
| PLT-03 | Performance measurement | Fixed camera paths in CI, live display | 1 |
| PLT-04 | Web client | Staged download, workers, browser storage, WebGPU limits | 0 |
| PLT-05 | Packages | Manifest, overrides, permissions, multiplayer sync | 4 |
| PLT-06 | Scripting interface | Events, entities, world, people, player, interface, storage | 4 |
| PLT-07 | Tools and editors | Pipelines, console, scenario and rule editors, replay viewer | 0 onward |
| PLT-08 | Adapters and conformance | Null adapters, test suite, second adapters | 0, second adapters 7 |
| PLT-09 | Agents and QA | Planner, Architect, Builder, QA, phase gates | 0 |

## How this catalogue is used

- A feature is done when its sub-features work on native and web and its edge cases, listed in its plan and in the [edge cases register](edge-cases-and-resilience.md), have tests.
- New features get the next identifier in their area. Identifiers are never reused.
- Sources behind the designs are in the [research references](research-references.md).
