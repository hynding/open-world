# 0830: Whoever sleeps lies down, and may sleep the day

Date: 2026-12-30. Status: accepted. Amends 0342.

## Context

Sleep passed the night once everybody slept (0342). A player still stood at the door with a
list open, the sky changed within one frame, and somebody who wanted the evening had no way
to get there. A player sought by the police could lie down and wake to a calm morning.

## Decision

- **Sleep is something a player does.** They are `Sleeping`: they press nothing but the use
  control, which gets them up again and loses them no hours. Being knocked about wakes them.
- **Until the morning or the evening.** At home either can be chosen: `time.wakes_hour` as
  before, and `rest.evening_hour`, 7 in the evening. The bed and a hotel take whichever comes
  first. When sleepers wake at different hours, the first of them decides how far the clock
  goes.
- **Eyes shut.** The client darkens the picture while its player sleeps, and the clock is put
  forward `rest.falls_asleep_s` after the last one lay down, behind shut eyes.
- **Not while the police are after somebody.**
- **Where no night passes nobody is offered a bed**, as 0342 has it: a room only rests them.

## Consequences

- The messages of play carry one more activity. Saves do not change.
- The hours pass 2.5 s after everybody lies down, and players are up 1.5 s after that.

## Left out

The sleeper is not drawn in the bed. Dreams, and sleep in a tent or a car.
