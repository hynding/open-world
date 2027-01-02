# 2140: People on the street go somewhere, and somebody else comes when they have gone

Date: 2027-01-02. Status: accepted.

## Context

Everybody within 200 metres was written down twice a second for 400 seconds, on a mall and on a
quiet street, at four hours of the day. What gave them away as machines, the worst first:

1. On the quiet street somebody walked to where nobody sees them, was taken away, and stood at
   the same moment where they had set out. The same person came down the same block again and
   again, like a figure on a belt: 14 times in 400 seconds.
2. Where a road ended people tossed a coin. They turned round 9.6 times in a kilometre, and who
   walked 150 metres was no farther than a seventh of that from where they began.
3. On the mall people who had looked at a stall went on, saw the next one, and turned back to
   the first, without end: they knew only the last thing they had looked at.
4. The same people were out at every hour, and none of them was ever expected anywhere.

## Decision

- Everybody who walks goes somewhere (`Ways` and `Bound` in `town/bounds.rs`): to the shop where
  they are every day at the same time, to another one for something they need, home, or past the
  next streets. At the end of a road they take the way that brings them nearer. Where a path
  ends they step over to one close by.
- Close to half of all people who live here have a habit: one shop, one time of the day. Whoever
  has one is put out when it is due, whatever the share of people outdoors.
- Whoever walks out of sight is gone. Somebody else comes the other way from there, with a way
  of their own past the player. A place on the street is another person's each time.
- People know the last twelve things and people they had to do with (`Lately`).
- All of it is in the rules under `living`; `living.goals` 0 has the streets as they were.

## Consequences

- On the quiet street people turn round 1.5 times in a kilometre, and who walks 150 metres is
  0.93 of that away. On the mall it is 4.3 instead of 9.9 times, and 0.75 instead of 0.44.
- As many people are out as before. Over a few minutes twice as many different ones pass.
- Somebody a player talked to can be gone when they look for them a few streets on. They are
  found where they are every day.
- A check that waits for one certain person to come back has to go where that person goes.
