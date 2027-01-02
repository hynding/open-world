# Open World Earth: vehicles
_Mirrored from the plan document at https://claude.ai/artifact/EhUEgBbyWQVhfAceqQX2Dz on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Land, air and water vehicles share one design: the core computes the forces from a vehicle model, and the physics port moves the rigid body. The vehicle models therefore work unchanged with any physics library. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Vehicle classes

| Class | Examples | How it is simulated | Phase |
| --- | --- | --- | --- |
| Cars and trucks | Sedans, sports cars, pickups, buses | Suspension rays per wheel, a tyre grip curve, engine torque curve, gearbox and differential | 3 |
| Two-wheelers | Motorcycles, bicycles, scooters | The wheel model with lean and balance assistance | 4 |
| Boats | Speedboats, jet skis, sailboats | Buoyancy sampled at points on the hull, water drag, propeller or sail thrust, waves from the shared ocean model | 4 |
| Helicopters | Light and heavy helicopters | Rotor thrust with collective, cyclic and tail rotor control, ground effect | 4 |
| Fixed-wing aircraft | Light planes, jets, seaplanes | Lift and drag per wing and control surface, stall, engine thrust | 4 |
| Submersibles | Small submarines | Ballast buoyancy and thrusters | 5 |
| Rail | The Metro E Line into Santa Monica | Movement along a track path with stops | 7 |

Phase 3 delivers one car. The other classes arrive in phase 4 with the traversal modes that pair with them, such as bailing out of a plane into freefall.

## Design

The core crate `ow-vehicles` holds the models, and vehicles are defined as data.

- **Models as pure maths.** Drivetrain, tyre, aerodynamic and hydrodynamic models take the vehicle’s state and return forces. They have no dependency on a physics library.
- **Physics through the port.** The port supplies ray and shape casts for wheels, forces applied at a point, joints for trailers and doors, and water and air queries.
- **Not the library’s vehicle helper.** Rapier includes a ray-cast vehicle controller, but using it would tie handling to one library. It stays available as a reference for testing.
- **Vehicles as data files.** Mass, wheelbase, torque curve, wing area and similar values live in a definition file per vehicle. A new vehicle needs a model and a file, not code.
- **Shared with traffic.** AI drivers and pilots send the same steering, throttle and brake intents as the player.
- **Seats and roles.** Each vehicle lists its seats, entry points and what each seat controls.
- **Damage and fuel.** Parts have health and affect handling when damaged. Fuel is optional per rule set.

## Realism and customisation

Each class has a realistic preset and an arcade preset, and both are data.

| Area | Realistic default | Typical arcade change |
| --- | --- | --- |
| Tyres | Grip falls off past the limit, wet roads reduce grip | Wider grip limit, stability assistance |
| Engine and gearbox | Real torque curves and gear ratios | Stronger acceleration, automatic everything |
| Aircraft | Stall, wind and turbulence from the weather model | No stall, auto-levelling |
| Boats | Wave response and drag | Flatter ride, tighter turning |
| Damage | Deformation affects handling | Cosmetic only |

A high-fidelity flight model is a possible later adapter. JSBSim is the established open source flight dynamics library and could sit behind a flight-model interface for players who want simulator accuracy.

## Checks

QA tests each class against known results in a headless scene: braking distance from a set speed, top speed, turning circle, glide distance with the engine off, and float height in still water.

## Decisions

- **Designs.** All vehicles are original, generic designs with invented names. No real makes are licensed, which avoids trademark cost and risk.
- **Order.** The phase 3 car is a compact sedan. Phase 4 adds, in order, a motorcycle, a speedboat, a helicopter and a light plane, then the rest of each class.
- **Flight.** A convincing game flight model is the target. A simulator-grade model through JSBSim stays an optional later adapter.
