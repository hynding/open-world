# 0850: Crews fetch whoever is stuck on a cliff or out at sea

Date: 2026-12-30. Status: accepted. Follows 0193, 0712 and 0713.

## Context

Lifeguards helped swimmers close to the beach. Nobody got stuck on a cliff or was
carried far out, and a player who was had to find their own way back, or lie hurt on a
bluff where no ambulance could drive.

## Decision

- **People get stuck now and then**: on the face of a cliff, or more than 110 m from
  the shore, within 260 m of a player, who is told how far and which way.
- **A helicopter comes for whoever is on a cliff.** It stands in the air over them,
  lets one of its crew down on a line, takes both up, and puts them down on the nearest
  level ground with room round it.
- **A boat comes for whoever is far out**, over water that is deep enough, and lets them
  out where they can stand. Where no boat gets through, the helicopter comes.
- **The same crews come for players.** The phone's line "I am stuck" is "Call for a
  rescue crew" on a cliff and in the sea. A crew also comes by itself for a player who
  lies badly hurt where no road leads, and flies them to the hospital.
- **By day a lifeguard fetches a player near a beach**, if a post is within reach. One
  also comes unasked to a player who is weak, or worn out in a rip current, and
  brings them in only if they press the use control.
- **Crews are moved by rule, not by the physics engine**, as traffic is, so they arrive
  everywhere the same way.
- **Whoever was fetched goes about the town again** as one of its people, if a player is
  near: they can be talked to and pushed over like anybody.
- **Nobody dies of it.** Whoever is not fetched within 7 minutes gets away alone.

## Consequences

- `PlayerActivity::Rescued` is new, so play messages have a new version (92 here).
- A player who leaves or saves on the line is kept where they were taken up.
- All numbers are in the `far_rescue` rules; `far_rescue.enabled` 0 turns it off.
- A whole search for free ground (`clear_around`) runs only when a call is made and when
  somebody is taken up, never every tick.

## Left out

Crews with ropes from the top of the cliff, being given care on the way, wind that
pushes the helicopter about, and a crew for whoever is stuck in a boat with no fuel.
