# Open World Earth: assemblies, moving parts and deconstruction
_Mirrored from the plan document at https://claude.ai/artifact/9jkAT4GnbrKMAcsZKWpdiL on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Every object in the world is a tree of parts held together by connections, and it comes apart the way a real object does: by being taken apart, by a connection failing, or by the material itself breaking. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md) and builds on the 3D model library plan.

## Connections

A connection joins two parts, allows a kind of movement, and has a strength.

| Connection | Movement allowed | Examples |
| --- | --- | --- |
| Fixed: weld, glue, bolt, screw, nail | None | A sign on a pole, a table leg, a wall panel |
| Hinge | Rotation about one axis, with limits | Doors, lids, gates, laptop screens |
| Slider | Movement along one axis | Drawers, sliding doors, pistons |
| Ball | Rotation in all directions | Hanging lamps, trailer couplings |
| Axle | Free spin | Wheels, propellers, fans |
| Spring and damper | Movement with resistance | Suspension, door closers, diving boards |
| Rope, chain and cable | Flexible, limited length | Tow lines, swings, mooring lines, power lines |
| Gear and belt | Linked rotation at a ratio | Bicycle chains, winches, fairground rides |
| Motor and actuator | Driven movement | Garage doors, cranes, lifts, barrier arms |
| Latch and lock | Fixed until released | Door latches, car bonnets, padlocks |

## Working systems inside objects

Parts can also be linked by function, so that machines work and can fail in believable ways.

| System | Carries | Example |
| --- | --- | --- |
| Power | Electricity from a battery, engine or the grid | A street light goes dark when its line is cut |
| Fluid | Fuel, water, air | A punctured tank leaks; a hydrant feeds a hose |
| Control | Signals from switches, buttons, levers, sensors | A lift button calls the lift; a crossing sensor changes the lights |
| Mechanical drive | Torque from an engine or motor | A damaged drive shaft leaves the engine running and the car still |

The Pacific Wheel on the Santa Monica Pier is the planned showcase: a motor, an axle, hinged gondolas, lighting on the power system and a control panel.

## Three ways an object comes apart

| Way | What happens | Reversible | Example |
| --- | --- | --- | --- |
| Disassembly | A connection is released with a suitable tool or by hand | Yes, parts can be refitted | Removing a wheel, unscrewing a panel, unhooking a trailer |
| Connection failure | Force or heat exceeds the connection’s strength | Repairable with a new connection | A door torn off in a crash, a sign blown down |
| Material failure | The part itself breaks | No, it becomes pieces | A window shatters, a beam snaps, a fence post splinters |

## How each material fails

Densities are real values and set the mass of every part. Strength is tuned per material in the rule set.

| Material | Density, kg/m³ | How it fails | What is left | Burns |
| --- | --- | --- | --- | --- |
| Glass | 2,500 | Shatters | Shards, then a cleared opening | No |
| Concrete | 2,400 | Cracks, then breaks into chunks, exposing steel bars | Rubble and dust | No |
| Brick and masonry | 1,900 | Breaks along mortar lines | Loose bricks | No |
| Steel | 7,850 | Bends and dents, tears at extremes | Deformed part | No, weakens with heat |
| Aluminium | 2,700 | Dents and tears more easily than steel | Deformed part | No, melts in fire |
| Wood | About 500 | Splinters along the grain | Planks and splinters | Yes |
| Plastic | About 1,050 | Cracks or deforms | Fragments | Yes, melts |
| Fabric and paper | Varies | Tears | Scraps | Yes |
| Rope and cable | Varies | Snaps or is cut | Two shorter lengths | Rope yes |
| Soil and sand | About 1,600 | Crumbles, shifts | Piles and craters | No |
| Plants | Varies | Branches break, trunks fall | Logs, branches, leaves | Yes |

## Structures

Buildings use the same part tree with a support graph on top.

- **Loads flow to the ground.** Each structural part knows what it rests on. When a support is removed, the load moves to its neighbours, and parts fall when nothing holds them.
- **Scope by building class.** Sheds, fences, kiosks, stalls and lifeguard towers are fully destructible. Houses lose walls, roofs, windows and can collapse by section. Large buildings take facade and interior damage, with collapse by floor or section added in phase 7.
- **Fire weakens structure.** Burning lowers the strength of wood and steel parts, so fires cause collapses in the right order.
- **Reference work.** The approach follows the pre-fractured, convex-piece method of [Müller, Chentanez and Kim](https://history.siggraph.org/?p=108389) and the support-stress idea used in commercial destruction games.

## Life cycle of a broken part

1. Intact.
2. Damaged: visible cracks, dents or scorch marks, lower strength.
3. Detached or fractured: a free physical piece.
4. Settled: at rest, physics switched off.
5. Merged: small pieces combine into a static debris pile to save memory.
6. Cleared: removed by clean-up crews, by time, or never, according to the rule set.

The change to the structure is saved permanently. Individual small shards are not.

## Performance rules

- Fracture shapes are computed offline in the model pipeline, not while playing.
- Each quality tier has a cap on active pieces, and the oldest and smallest settle first.
- Far from the player, destruction is a swap of the cell state with no physics.
- In multiplayer the server sends the break event and a seed, and each client produces identical pieces.

## Customisation

The rule set scales strength per material, turns destruction on or off per class, sets how long debris lasts, and sets repair speed and cost.

## Edge cases

- A player inside a collapsing structure is pushed clear of overlapping pieces before damage is applied.
- A vehicle on a bridge section that falls stays on that section as it drops.
- Debris that blocks a path updates the navigation data so people and traffic route around it.
- A damaged cell that streams out and back in restores from its saved changes.
- A player who joins late receives the saved changes, not the history of events.
- A rope attached to a part that detaches stays attached to the freed piece.
- A container that breaks releases its contents and any fluid it held.
- Saving during a collapse stores moving pieces and resumes them.

## Delivery by phase

| Phase | Delivered |
| --- | --- |
| 0 | The part tree and connection types in the model definition |
| 3 | Moving parts: doors, wheels, lids, switches, vehicles as assemblies |
| 4 | Working systems, disassembly with tools, ropes and tethers |
| 5 | Connection failure, material failure, structures, fire damage, debris life cycle |
| 7 | Section collapse of large buildings |

## Decisions

- **Large buildings.** Facade and interior damage in phase 5, collapse by floor or section in phase 7. The support graph is in the data format from phase 0, so the later step adds behaviour and not a new format.
- **Building and repair.** Repair and refitting of parts arrive with destruction in phase 5. A free building mode, where players place structures, is a phase 7 extension built on the same connections.
