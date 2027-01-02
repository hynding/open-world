# Open World Earth: player character and traversal
_Mirrored from the plan document at https://claude.ai/artifact/EsK46SmDTJT5MPv1X4j8SB on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The player controls one character whose movement is a set of traversal modes. Each mode is a small state machine in the core that sends forces and queries through the physics port, so no mode depends on a physics library. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Traversal modes

Every movement style found in large open-world action games is covered, and each is scheduled in a roadmap phase.

| Mode | What the player can do | How it is simulated | Phase |
| --- | --- | --- | --- |
| On foot | Walk, run, sprint, crouch, jump, vault, climb ledges and ladders | A capsule moved by sweep tests, with step-up, slope limits and ground snapping | 3 |
| Surface swimming | Swim, tread water, enter and leave water from shore, boat or pier | Buoyancy from submerged volume, water drag, stroke impulses, wave height from the shared ocean model | 3 |
| Underwater diving | Dive, swim in any direction, use scuba gear, manage air and depth | Near-neutral buoyancy, drag in all directions, currents, air supply and depth as character stats | 4 |
| Freefall and parachute | Skydive, steer, open and steer a canopy, land | Drag from body area in freefall, then canopy area with glide and flare | 4 |
| Wingsuit | Glide, dive for speed, pull up, skim terrain | Lift and drag from airspeed and angle of attack, with wind from the weather model | 4 |
| Jetpack | Take off, hover, fly, land, run out of fuel | A steerable thrust force with a fuel budget | 4 |
| Grappling hook | Pull to a point, swing, reel in and out, tether two objects together | A rope constraint between two anchors with a winch that changes its length | 4 |
| Vehicle occupant | Enter, exit, change seats, bail out, stand on moving vehicles | Seat attachment, covered in the vehicles plan | 3 |
| Ragdoll and recovery | Be knocked down by impacts or falls, then get up | A jointed body driven by physics, blended back to animation | 5 |

Modes hand over to each other through explicit transitions, such as jumping from a plane into freefall, then wingsuit, then parachute, then swimming.

## Design

The core crate `ow-character` holds everything that defines how the character behaves, and adapters supply the bodies, input and animation.

- **Intents, not key presses.** The platform port turns keyboard, mouse, gamepad or touch input into plain intents such as move, look, jump and use. Controls are rebindable, and AI characters produce the same intents.
- **One state machine per mode.** Each mode reads intents and character stats, and outputs forces, target velocities and an animation state.
- **Physics through the port.** The modes need shape sweeps, ray casts, forces, joints and water queries. The physics port already lists these, and the conformance suite tests them.
- **A project-owned character controller.** Rapier’s [built-in controller](https://rapier.rs/docs/user_guides/templates/character_controller/) handles slopes, steps and ground snapping, but its own guide recommends copying and customising it. Owning the logic in the core also keeps it identical across physics adapters.
- **Animation as data.** The core outputs an animation state and parameters such as speed and lean. The render adapter plays glTF skeletal clips and handles foot placement.
- **Camera rigs in the core.** First-person and third-person cameras are pure maths with collision avoidance, so they behave the same in every renderer.
- **Stats.** Health, stamina, air and fuel are simple values that modes read and change.

## Realism and customisation

Every mode ships with a realistic preset in real units and an arcade preset, and each value is editable in a data file.

| Mode | Realistic default | Typical arcade change |
| --- | --- | --- |
| On foot | Human running speeds and jump heights, fall damage | Faster sprint, higher jumps, less fall damage |
| Diving | Limited air, slower movement at depth | Unlimited air |
| Freefall | Terminal velocity set by body drag | Greater steering authority |
| Wingsuit | Glide ratio near real suits | Much flatter glide, speed boosts |
| Jetpack | Short fuel burn | Long or unlimited fuel |
| Grappling hook | Rope length and strength limits | Longer range, instant reel |

The presets are part of the rule sets described in the physics and events plan.

## Multiplayer

The character controller runs the same code on client and server with a fixed time step. The client predicts its own character and the server corrects it, which the lightyear adapter supports.

## Decisions

- **Camera.** Both views are built. Third person is the default on foot and in vehicles, with first person one key press away.
- **Character.** Phase 3 ships one default character. From phase 4 the player builds their own from the combinable body, face, hair and clothing parts.
- **Models and animation.** Open libraries under CC0 and open motion capture sets come first. A pack is bought only for gaps those cannot fill, and every source is recorded with its licence.
