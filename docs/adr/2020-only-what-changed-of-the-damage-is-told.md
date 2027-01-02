# 2020: Only what changed of the damage is told

Status: accepted
Date: 2027-01-02

## Context

Whenever anything broke or was mended, every player was sent the whole book of what is broken.
With little broken that is a kilobyte. After an earthquake of magnitude 7.5 the book holds 16,000
records, and each of 32 players was sent 1,100 kB a second for as long as houses went on falling.

## Decision

- **`DamageBook` remembers its last 4,096 changes,** and `DamageChanges` carries those since a
  revision. It is a message of its own, sent to those who were up to date.
- **The whole book is for whoever comes in,** and for whoever is further behind than that. Where
  it is too long for one message it goes in several, `DamageBook::in_messages`.
- A message that is added to what was there has to arrive, and in order, so both go over the
  reliable channel.

## Consequences

- The same town after the same earthquake takes 18 to 20 kB a second for each player.
- `check_busy_world` holds what a player has added up against what somebody is told who comes in
  later, on every physics engine.
- A client that loses count is told all again only when it joins again. None did in the runs of
  hours, in which the players without screens compare what each of them holds.
