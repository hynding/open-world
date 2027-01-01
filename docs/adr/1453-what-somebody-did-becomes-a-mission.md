# 1453: What somebody did in free play becomes a mission

Date: 2027-01-01. Status: accepted. Builds on 1450.

## Context

The plan asks that a session of free play can be turned into a scenario. A
recording (0014) holds every key pressed. It plays back the same, and nobody can
take part in it.

## Decision

- **The player asks for it beforehand**, and play goes on as it was. The client
  notes what it is told anyway, twice a second: where they are and how, what
  they drive, whom they talk to, and the weather, the hour, the power, the sea
  and the shaking of the ground.
- **Only what matters is kept** (`Trace`): places where they stayed or turned,
  getting into and out of a vehicle, talks, and each change of the sky or the
  ground with its time. At the end it is thinned out to what a mission has
  room for, and places that were only passed go first.
- **Each of these becomes a scene**, those they talked to become people of the
  mission with an empty talk to fill in, and the vehicle stands where it was
  got into. The changes become a timeline (1451).
- **The result is a draft like any other**, with words that say what to do and
  not what it means. Its maker gives it those.

## Consequences

- Nothing is noted unless it was asked for, and nothing leaves the player's
  machine before they share it.
- What was bought, broken or built is not noted.
