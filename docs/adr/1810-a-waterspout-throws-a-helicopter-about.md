# 1810: A waterspout throws a helicopter about

Date: 2027-01-01. Status: accepted. Adds to 1701.

## Context

Air that moves is a part of what an aircraft flies in. A helicopter's controls say how fast it is to
go over the ground, and hold it there against any wind. So one in the very middle of a waterspout,
in air that whirls at 38 m/s, hung there as if it were a calm day.

## Decision

- **`Helicopter::whirled`** comes after each step of one in the air. Where the air whirls faster than
  11 m/s it is carried along with it, turned round and tipped over, the more so the faster the air
  is. It asks for `Weather::swirl` alone, so a storm's wind does nothing of the kind.
- **The server and the player's own client both do it**, as with every other step of a craft, or the
  picture would jerk back at each word of the server.
- **Its pilot can fly out.** It is never turned over, and the controls keep working against it.

## Consequences

- No rule, message or save changes. Recordings hold what was pressed, so one of a helicopter in a
  waterspout plays out otherwise than it did.
- A check of play flies one in, has it thrown about and flies it out, on every engine.
- Aeroplanes, parachutes and wings are borne by the air and need nothing of this.
- On 2027-01-02 helicopters came to lean further to hold their place, and the air carries them along
  by 0.54 of the way each second in place of 0.42, or a pilot could hold against it.
