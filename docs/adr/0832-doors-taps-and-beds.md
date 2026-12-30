# 0832: Doors, taps and beds in a house are worked where they are

Status: accepted. Builds on 0831 and 0620.

## Decision

- `ow_built::home_parts` says where the doors between rooms, the taps and the bed of a house are,
  from the same plan that draws them. Most houses gain a bathroom with a door, a basin and a shower.
- The server hangs the doors and keeps what runs (`play/server/town/fixtures.rs`). A door between
  rooms has a body while it is still and none while it swings, and gets none back while somebody
  stands there.
- E works whatever is nearest, with what is behind the player counted as farther. It comes before a
  car or the front door only when it is nearer than they are.
- Running water is a model as long as the water falls. It stops after 20 s. A shower brings the
  body back to its usual warmth.
- E beside the bed sleeps until whichever comes first of the morning and the evening.

## Consequences

- Doors and taps are not saved: every door is shut and every tap off when a game is carried on.
- Clients draw doors as plain things, and take one that is shut for a box in their way.
- A new kind of thing to work in a house is a part in `home_parts` and a line in `fixtures.rs`.
