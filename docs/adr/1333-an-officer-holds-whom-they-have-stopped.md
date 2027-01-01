# 1333: An officer holds whom they have stopped

Date: 2027-01-01. Status: accepted.

## Context

An officer who reached a player only said so, and the player could walk on while being told.
The plan wants police who take hold of people and do not strike them.

## Decision

- **An officer on foot who stops somebody on foot takes hold of them for four seconds**, or until
  they go to the station. Held players stand still, whatever they press.
- **Nine jumps break free.** That is held against them as driving on is, and the same officer is
  after them again a moment later.
- **Nobody is struck or hurt by an officer**, whatever a player does.
- **Nobody strikes somebody an officer holds.** They could not guard themselves.

## Consequences

- The penalty is paid at the moment of being stopped, as before; breaking free does not give it
  back, and being stopped again costs more. Rules `law.holds_s`, `law.struggles`,
  `law.shaken_off_s`; `law.holds_s = 0` has it as it was.

## Left out

Handcuffs, hands that are seen to hold, and help from friends.
