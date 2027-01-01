# 1310: Festivals, playgrounds, stations and rip currents are heard

Date: 2027-01-01. Status: accepted.

## Context

Decision 1200 gave a sound to what was new then. Fire stations with crews inside, roundabouts and
potholes, playgrounds, trees to sit in, flowers to pick, shops that come and go, festivals and rip
currents came after it. Much of that was silent, and some of it borrowed a sound: the door of an
engine bay was the door of a garage.

## Decision

- **Eighteen sounds** are added to `ow-sound`, made and measured like the others, four of them
  tunes of eight bars or so: one for each festival.
- **Six new kinds of noise** are said by the server, as no client could tell: `StationTones`,
  `BayDoor`, `Puddle`, `CoastSiren`, `AlarmOff` and `Snip`.
- **A crew is called out once.** The tones sound as the first of a station drives out; others
  that leave it within half a minute were called by the same tones.
- **The coast has sirens.** When a storm surge begins, or people are warned of a tsunami, every
  player hears the siren at the lifeguards' station nearest to them wail eight times. Each wail is
  said anew a little before the one before it ends.
- **A hole splashes** when a wheel falls into it on ground more than half wet.
- **What people go out to is worked out, not sent** (`play/sound/outings.rs`). A client sees how
  far a swing leans, and hears it creak where it turns, louder the farther it goes. A seesaw bumps
  as an end comes down, and someone on a slide is heard by how fast they go.
- **A festival's music comes from the nearest gate**, whose colour says which festival it is. It
  is silent without power, while a band or drums play near by, and within 20 m of a guitar. The lanterns of the
  two nearest garlands rustle with the wind.
- **A shop that opens soon is worked in** from eight to five, seven tenths of the time.
- **A rip current is heard** within 90 m as broken, hurried water where it runs against the
  waves, as loud as it is strong.
- **People asleep snore**: the player themselves, and one in three of others who lie in the same
  house. Others who swim are heard at each stroke, and an ambulance that backs beeps.

## Consequences

- The version of the play messages goes up, as with every new kind of noise.
- Something else that leans or turns about its own right can be heard through `Outings::leans`.
- A new festival needs a tune in `tune_of`.
- Whatever makes an `Around` fills `fitted_out` and `rip`.

## Left out

The voices of people at a festival as a crowd of its own, a rip heard by someone under water,
wheels through the puddles that are drawn on a street, the creak of a branch under somebody who
sits still, and crews who talk in their station.
