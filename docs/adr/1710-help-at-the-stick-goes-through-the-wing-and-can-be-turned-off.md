# 1710: Help at the stick goes through the wing, and can be turned off

Date: 2027-01-01. Status: accepted.

## Context

Few people landed an aeroplane. Keys press a stick all the way or not at all, and nobody feels in
them how the wing takes the air. A pilot made in software, who sees everything a third of a second
late and has only keys, landed the light aeroplane 3 to 5 times out of ten and the jet 7 to 8.

## Decision

- `SteadyRules` in `ow-flight` is a steady hand on the stick. Let go, the aeroplane goes on the way
  it was going. A held stick leans it only as far as it can well be turned, and it levels by itself.
  It is kept from stalling, and with the engines idling it is let down softly over the ground.
- It works by trim, stick and roll, as a pilot would. It never gives the wing more than it has: an
  aeroplane that is too slow still goes down.
- It is on unless a player turns it off, on the page "Driving and flying" of the help settings. The
  choice travels with every input (`PlayerInput::flies_by_hand`), so the server and the player's own
  side work out the same flight.
- An operator takes it from everybody with the rule `steady_hand.allowed`.
- Near the ground a wing now carries more and drags less, as real ones do, and the jet's air brakes
  put its weight on the wheels once it is down.

## Consequences

- The same pilot lands 9 or 10 times out of ten in both (`tests/beginner.rs` holds that).
- Messages of play have a new number.
- Gliders, seaplanes and new aeroplanes get the help with nothing added. Wingsuits do not have it.
