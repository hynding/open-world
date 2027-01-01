# 1331: A tent stays in the bag it came from, and dreams are of the day

Date: 2027-01-01. Status: accepted.

## Context

A player could sleep only in a bed of their own. Saves would need a new version to keep
where a tent stands.

## Decision

- **A tent is bought, pitched with the use control on open, level ground and packed up with crouch
  and use.** While it stands it is still listed in its owner's bag, so a save needs nothing new: a
  tent that stood when a game was saved is in the bag when it is opened.
- **Anybody who stands by it may sleep in it, and so may whoever sits in a parked car.** It is the
  same sleep as in bed.
- **Whoever wakes may be told a dream**, one line, mostly of what they did that day: a wave, a
  train, a tunnel, a fall. The server notes those things as they happen and forgets them in the
  morning.

## Consequences

- After a break in the connection a tent may have to be pitched again.
- New things worth dreaming of are added to `Lived` and `DREAMS`, in both phrase books.

## Left out

Camp sites, fires to light, a tent for two that moves, and dreams that are seen.
