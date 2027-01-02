# 0751: People work and sit in halls, and players use them

Status: accepted.

## Context

A room to walk into with nobody in it, and nothing to do, is seen once.

## Decision

- **People are put in only near a player** (55 m) and only while the place is open: one at the desk,
  and some on the seats. They are figures and no townspeople: they have no home, and leave no trace.
- **Every seat is a `Bench` for one**, so that sitting down, resting and getting up are the same code
  as in the street (0139). A bench now says how people sit on it, and a chair where one gets up to.
- **The desk opens a panel**, as a shopkeeper does. A clinic sees to wounds, a hotel gives a night's
  rest, a gym gets breath and warmth back, a church has candles, a salon cuts hair, an office gives
  an errand, a library and a school tell and ask facts of this coast, and everybody knows the way to
  the nearest shop. Prices are the rule set `halls`.
- **Restaurants and cafés have tables for two** to either side of the counter, as things of the
  server, put out near a player and solid.
- **Somebody right at a free seat sits down**, and is not served from there: 0.8 m decides.
- Facts told as such were checked: the pier (1909, carousel building 1916), Pacific Palisades (1922),
  the ranch of Will Rogers (1944), the Getty Villa (1974) and the Eames House (1949).

## Consequences

- Nothing in the messages, saves or recordings changed.
- Time does not pass in a hotel, and a haircut does not change how a player looks.
- Whoever sits in a hall does not get up, or answer.
