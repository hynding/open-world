# 0012: Air, water and traversal gear

Status: accepted, 2026-12-19.

## Context

The first stage of phase 4 gives the player an aeroplane, a boat, a
motorcycle, diving, a parachute, a wingsuit, a jetpack and a grappling line.
The phase gate asks for one unbroken run from an aeroplane through freefall,
wingsuit and parachute into the sea.

## Decision

- **One new core crate, `ow-flight`**, added to `ci/layers.txt` after
  `ow-vehicles`. It depends on `ow-math` and `ow-rules` only and holds the
  air (density with height, gravity), a body in freefall, a parachute, a
  jetpack, and one fixed wing (`Flyer` with a `Wing`) that flies both the
  aeroplane and the wingsuit from different numbers.
- **Boats and motorcycles join `ow-vehicles`; the diver and the rope join
  `ow-character`.** They are the same kind of thing as what those crates
  already hold, so they need no crate of their own.
- **All of them are pure maths and need no physics adapter.** Each is
  stepped in a local frame under itself (east, up, south) from its own
  state, the controls, and what the server tells it about the ground, the
  sea and the air. They therefore behave the same on the null adapter and
  on a real one, and the headless checks `check_jump` and `check_gear` in
  `ow-runtime::play::check` run on both. The car stays a dynamic body, as
  decided in 0011.
- **The wing is a lift curve, not a table of speeds.** Lift rises with the
  angle of attack to a stall, drag is a parabola of lift, and the nose
  seeks a trim angle. Take-off run, climb, stall and glide come out of the
  numbers in the rule set. The check measures them instead of fixing them.
- **Play messages are version 2.** `PlayerInput` gains crouch, the pitch of
  the view, and presses for gear and the grappling line. `PlayerStatus`
  gains height over the surface, climb, fuel and air. `PlayerActivity` and
  `StandIn` gain the new activities and shapes. Old and new sides refuse
  each other by the version number.
- **Gear is a rule set.** `GearRules` on the server holds the rules of
  every craft and suit, with realistic and arcade presets, and takes
  overrides by name like the character and the car.

## Consequences

- An aeroplane, a boat and a motorcycle have no collider. They follow the
  terrain and the sea, and an aeroplane passes through a building. Solid
  craft come with destruction in phase 5, when hitting something has a
  result to show.
- There is no wind yet, so a parachute and a wing fly through still air.
  The models already take a wind vector, which weather supplies in stage
  three.
- The swing on the grappling line ignores walls between the player and the
  hook.
- The aeroplane has no fuel, and the new gear has no sounds.
