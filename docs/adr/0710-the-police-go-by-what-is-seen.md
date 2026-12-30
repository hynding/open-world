# 0710: The police go by what somebody has seen

Date: 2026-12-30. Status: accepted. Amends 0017 and 0188.

## Context

The law knew everything. A car taken in an empty street at night brought an
officer as surely as one taken in a crowd, officers ran straight at a player
through whatever stood between, and getting away was only a matter of distance.

## Decision

- **Harm to things draws attention only if somebody sees it**: a person on the
  street, a driver who comes by or an officer within `law.witness_m` (45 m) with
  nothing solid in the line of sight. Harm to people is always reported, for they
  report it themselves. `law.witnesses 0` has everything noticed, as before.
- **Officers know where a player is only while one of them sees them.** They see
  up to `law.lose_beyond_m` (160 m), half that at night, and less far still when
  the player keeps low. A car's lights are seen at the full distance.
- **Out of sight, a player is looked for where they were seen last**, and then at
  places farther and farther round it. A minute of that unseen and they have
  got away. Officers who cannot come to that place give up after three times as
  long.
- **Officers run round walls**, by feeling ahead with rays. One whom nothing gets
  any nearer goes through in the end, rather than stand there for good.
- **A player always sees how things stand**: a line at the top says that the police
  have been called, look for them or see them. It is one byte of the player's
  status (play messages 86).

## Consequences

- Hiding behind a building, keeping low at night or waiting until nobody is about
  are worth doing.
- An engine without rays, such as the null one, sees by distance alone.
- People and drivers are asked only when something is done, not each tick.

## Left out

Witnesses who can be talked out of it, descriptions of a player, and patrols that
come by chance.
