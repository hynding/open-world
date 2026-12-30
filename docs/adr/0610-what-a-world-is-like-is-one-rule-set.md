# 0610: What a world is like is one rule set

Date: 2026-12-30. Status: accepted.

## Context

Gravity was written into a dozen places as a constant, and the air and the water with it. A
world with another gravity could not be asked for, and a mod that tried would have had to change
each vehicle, tool and body on its own.

## Decision

- **`world.*` holds the gravity, the density of the air and of the water, the grip of the ground
  and how things bounce.** The defaults are the real ones at sea level. They live in a new crate
  at the bottom of the core, `ow-nature`, so that vehicles, characters and flight can be handed
  them.
- **Models keep their rules as they were made** and are fitted to the world with `in_world` where
  they are used. The server tells clients the rules as made, and both work out the same.
- **What a rule may be has bounds**, given with the rule (`=> (least, most)`), and a value outside
  them is refused with a message instead of being bent or breaking the engine.
- **`Globe` names five known places** (Earth, the Moon, Mars, Titan, Jupiter) with their published
  gravity and air.

## Consequences

- A walk, a jump, a fall, a parachute, a wing, a boat's drift, a tyre and a thrown rope follow
  one set of numbers. Muscles, engines and the strength of things stay as they are.
- Balls of the sports games, jets of water and wakes drawn by the client, the rhythm of the
  waves and the pier's rides keep to Earth. Springs of cars are designed for Earth's pull.
- `check_nature` jumps on Earth and on the Moon on every engine.
